//! tulpa-ui-host: the native side of tulpa-ui-desktop.
//!
//! It speaks JSON lines on stdin/stdout with the Tulpa process that started it:
//!
//! in   {"op":"open","title":"…","width":800,"height":600}     (window mode)
//!      {"op":"frame","ops":[…],"background":"#07090d"}         draw a display list
//!      {"op":"measure","id":7,"texts":[["Hello",14,"normal"],…]}
//!      {"op":"png","id":8,"path":"out.png"}                    save the last frame
//!      {"op":"close"}
//! out  {"reply":7,"sizes":[[w,h],…]}  {"reply":8,"ok":true}
//!      {"type":"click","x":…,"y":…}  {"type":"resize","width":…,"height":…}
//!      {"type":"key","key":"a"}  {"type":"close"}
//!
//! `--headless WIDTH HEIGHT` renders off-screen (tests, CI, snapshots); otherwise it opens a
//! window with winit and presents frames with softbuffer.

mod draw;

use serde_json::{json, Value as J};
use std::io::{BufRead, Write};
use std::num::NonZeroU32;
use std::rc::Rc;
use tiny_skia::{Color, Pixmap};

fn emit(j: J) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{j}");
    let _ = out.flush();
}

struct Canvas {
    fonts: draw::Fonts,
    pixmap: Pixmap,
    last_ops: Vec<J>,
    background: Color,
    /// device pixels per logical pixel (HiDPI); display lists are in logical pixels
    scale: f64,
}

impl Canvas {
    fn new(w: u32, h: u32) -> Canvas {
        Canvas {
            fonts: draw::Fonts::load(),
            pixmap: Pixmap::new(w.max(1), h.max(1)).unwrap(),
            last_ops: vec![],
            background: Color::from_rgba8(7, 9, 13, 255),
            scale: 1.0,
        }
    }

    fn resize(&mut self, w: u32, h: u32) {
        if w > 0 && h > 0 && (w != self.pixmap.width() || h != self.pixmap.height()) {
            self.pixmap = Pixmap::new(w, h).unwrap();
            self.redraw();
        }
    }

    fn redraw(&mut self) {
        if (self.scale - 1.0).abs() < 1e-6 {
            draw::render(&mut self.pixmap, &self.last_ops, &self.fonts, self.background);
            return;
        }
        let sc = self.scale;
        let scaled: Vec<J> = self
            .last_ops
            .iter()
            .map(|op| {
                let mut o = op.clone();
                for k in ["x", "y", "w", "h", "radius", "border_width", "size"] {
                    if let Some(v) = o.get(k).and_then(J::as_f64) {
                        o[k] = json!(v * sc);
                    }
                }
                o
            })
            .collect();
        draw::render(&mut self.pixmap, &scaled, &self.fonts, self.background);
    }

    /// Handles a request; returns false on close.
    fn handle(&mut self, m: &J) -> bool {
        match m.get("op").and_then(J::as_str) {
            Some("frame") => {
                if let Some(bg) = m.get("background").and_then(|c| draw::parse_color(c, 1.0)) {
                    self.background = bg;
                }
                self.last_ops = m.get("ops").and_then(J::as_array).cloned().unwrap_or_default();
                self.redraw();
            }
            Some("measure") => {
                let sizes: Vec<J> = m
                    .get("texts")
                    .and_then(J::as_array)
                    .map(|a| {
                        a.iter()
                            .map(|t| {
                                let (w, h) = self.fonts.measure(
                                    t[0].as_str().unwrap_or(""),
                                    t[1].as_f64().unwrap_or(14.0) as f32,
                                    &t[2],
                                );
                                json!([w, h])
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                emit(json!({"reply": m["id"], "sizes": sizes}));
            }
            Some("png") => {
                let path = m.get("path").and_then(J::as_str).unwrap_or("frame.png");
                let r = self.pixmap.save_png(path);
                emit(json!({"reply": m["id"], "ok": r.is_ok(), "error": r.err().map(|e| e.to_string())}));
            }
            Some("close") => return false,
            _ => {}
        }
        true
    }
}

fn headless(w: u32, h: u32) {
    let mut c = Canvas::new(w, h);
    let stdin = std::io::stdin();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let Ok(m) = serde_json::from_str::<J>(&line) else { continue };
        if m["op"] == "open" {
            c.resize(
                m["width"].as_u64().unwrap_or(w as u64) as u32,
                m["height"].as_u64().unwrap_or(h as u64) as u32,
            );
            continue;
        }
        if !c.handle(&m) {
            break;
        }
    }
}

fn window() {
    use winit::event::{ElementState, Event, MouseButton, WindowEvent};
    use winit::event_loop::{ControlFlow, EventLoopBuilder};

    // the first message must be "open"
    let stdin = std::io::stdin();
    let mut lines = stdin.lock().lines();
    let open: J = loop {
        match lines.next() {
            Some(Ok(l)) => {
                if let Ok(m) = serde_json::from_str::<J>(&l) {
                    if m["op"] == "open" {
                        break m;
                    }
                }
            }
            _ => return,
        }
    };
    drop(lines);
    let (w, h) = (
        open["width"].as_u64().unwrap_or(800) as u32,
        open["height"].as_u64().unwrap_or(600) as u32,
    );
    let event_loop = EventLoopBuilder::<J>::with_user_event().build().expect("event loop");
    let proxy = event_loop.create_proxy();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines() {
            let Ok(line) = line else { break };
            if let Ok(m) = serde_json::from_str::<J>(&line) {
                if proxy.send_event(m).is_err() {
                    return;
                }
            }
        }
        let _ = proxy.send_event(json!({"op": "close"}));
    });
    let win = Rc::new(
        winit::window::WindowBuilder::new()
            .with_title(open["title"].as_str().unwrap_or("Tulpa UI"))
            .with_inner_size(winit::dpi::LogicalSize::new(w, h))
            .build(&event_loop)
            .expect("window"),
    );
    let scale = win.scale_factor();
    let context = softbuffer::Context::new(win.clone()).expect("softbuffer context");
    let mut surface = softbuffer::Surface::new(&context, win.clone()).expect("softbuffer surface");
    let size = win.inner_size();
    let mut canvas = Canvas::new(size.width, size.height);
    canvas.scale = scale;
    let mut cursor = (0.0f64, 0.0f64);
    emit(json!({"type": "resize", "width": size.width as f64 / scale, "height": size.height as f64 / scale}));
    event_loop
        .run(move |event, elwt| {
            elwt.set_control_flow(ControlFlow::Wait);
            match event {
                Event::UserEvent(m) => {
                    if !canvas.handle(&m) {
                        elwt.exit();
                    }
                    win.request_redraw();
                }
                Event::WindowEvent { event, .. } => match event {
                    WindowEvent::CloseRequested => {
                        emit(json!({"type": "close"}));
                        elwt.exit();
                    }
                    WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                        canvas.scale = scale_factor;
                        canvas.redraw();
                        win.request_redraw();
                    }
                    WindowEvent::Resized(s) => {
                        canvas.resize(s.width, s.height);
                        let sc = win.scale_factor();
                        emit(json!({"type": "resize", "width": s.width as f64 / sc, "height": s.height as f64 / sc}));
                        win.request_redraw();
                    }
                    WindowEvent::CursorMoved { position, .. } => {
                        let sc = win.scale_factor();
                        cursor = (position.x / sc, position.y / sc);
                    }
                    WindowEvent::MouseInput { state: ElementState::Released, button: MouseButton::Left, .. } => {
                        emit(json!({"type": "click", "x": cursor.0, "y": cursor.1}));
                    }
                    WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                        let key = match &event.logical_key {
                            winit::keyboard::Key::Character(s) => s.to_string(),
                            winit::keyboard::Key::Named(n) => format!("{n:?}"),
                            _ => String::new(),
                        };
                        emit(json!({"type": "key", "key": key}));
                    }
                    WindowEvent::RedrawRequested => {
                        let s = win.inner_size();
                        let (Some(nw), Some(nh)) = (NonZeroU32::new(s.width), NonZeroU32::new(s.height)) else {
                            return;
                        };
                        if surface.resize(nw, nh).is_err() {
                            return;
                        }
                        canvas.resize(s.width, s.height);
                        if let Ok(mut buf) = surface.buffer_mut() {
                            let px = canvas.pixmap.data();
                            for (i, out) in buf.iter_mut().enumerate() {
                                let j = i * 4;
                                if j + 2 < px.len() {
                                    *out = (px[j] as u32) << 16 | (px[j + 1] as u32) << 8 | px[j + 2] as u32;
                                }
                            }
                            let _ = buf.present();
                        }
                    }
                    _ => {}
                },
                _ => {}
            }
        })
        .expect("event loop run");
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--headless") => {
            let w = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(800);
            let h = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(600);
            headless(w, h)
        }
        Some("--version") => println!("tulpa-ui-host {}", env!("CARGO_PKG_VERSION")),
        _ => window(),
    }
}
