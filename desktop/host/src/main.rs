//! tulpa-ui-host: the native side of tulpa-ui-desktop.
//!
//! It speaks JSON lines on stdin/stdout with the Tulpa process that started it:
//!
//! in   {"op":"open","title":"…","width":800,"height":600}     (window mode)
//!      {"op":"frame","ops":[…],"background":"#07090d"}         draw a display list
//!      {"op":"measure","id":7,"texts":[["Hello",14,"normal","mono"],…]}   (family optional)
//!      {"op":"png","id":8,"path":"out.png"}                    save the last frame
//!      {"op":"title","title":"…"}                              rename the window
//!      {"op":"image","key":"k","w":2,"h":1,"data":"<base64 RGBA>"}  keep pixels that
//!                                       {"op":"image","key":"k","x":…,"y":…,"w":…,"h":…} ops draw
//!      {"op":"clipboard_set","text":"…"}  {"op":"clipboard_get","id":9}
//!      {"op":"cursor","cursor":"text"}    the pointer's shape (default, pointer, text, grab, grabbing,
//!                                         move, crosshair, wait, not-allowed, ew/ns/nwse/nesw-resize)
//!      {"op":"close"}
//! out  {"reply":7,"sizes":[[w,h],…]}  {"reply":8,"ok":true}  {"reply":9,"text":"…"}
//!      {"type":"click","x":…,"y":…}  {"type":"resize","width":…,"height":…}
//!      {"type":"key","key":"a","text":"A","ctrl":false,"shift":true,"alt":false,"meta":false,"repeat":false}
//!      {"type":"mousedown"|"mousemove"|"mouseup","x":…,"y":…,"button":"left","clicks":1,…modifiers}
//!      {"type":"wheel","x":…,"y":…,"dx":…,"dy":…}  {"type":"close"}
//!      {"type":"hover","x":…,"y":…}   the pointer moved with no button held (at most one per frame)
//!      {"type":"leave"}               the pointer left the window
//!      {"type":"drop","paths":[…],"x":…,"y":…}   files dropped on the window
//!      {"type":"focus","focused":true|false}
//!
//! `key` is the key without modifiers (a lowercase letter, a digit, or a name such as "Enter",
//! "ArrowLeft", "Backspace", "F5"); `text` is the text the key types, when it types any, so
//! shortcuts read `key` and text input reads `text`. `mousemove` is only sent while a button is
//! held (drags). `wheel` deltas are in logical pixels, positive dy = scroll content up (towards
//! the end of a document). A close request is reported, not acted on: the Tulpa side decides
//! (it may ask to save first) and sends {"op":"close"}.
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

/// System clipboard, with an in-process fallback when there isn't one (headless, no display).
struct Clipboard {
    sys: Option<arboard::Clipboard>,
    local: String,
}

impl Clipboard {
    fn new(system: bool) -> Clipboard {
        Clipboard { sys: if system { arboard::Clipboard::new().ok() } else { None }, local: String::new() }
    }
    fn get(&mut self) -> String {
        if let Some(c) = self.sys.as_mut() {
            if let Ok(t) = c.get_text() {
                return t;
            }
        }
        self.local.clone()
    }
    fn set(&mut self, t: &str) {
        self.local = t.to_string();
        if let Some(c) = self.sys.as_mut() {
            let _ = c.set_text(t.to_string());
        }
    }
}

struct Canvas {
    fonts: draw::Fonts,
    clipboard: Clipboard,
    pixmap: Pixmap,
    last_ops: Vec<J>,
    background: Color,
    /// device pixels per logical pixel (HiDPI); display lists are in logical pixels
    scale: f64,
    /// images the image ops draw, by key
    images: std::collections::HashMap<String, Pixmap>,
}

impl Canvas {
    fn new(w: u32, h: u32, system_clipboard: bool) -> Canvas {
        Canvas {
            fonts: draw::Fonts::load(),
            clipboard: Clipboard::new(system_clipboard),
            pixmap: Pixmap::new(w.max(1), h.max(1)).unwrap(),
            last_ops: vec![],
            background: Color::from_rgba8(7, 9, 13, 255),
            scale: 1.0,
            images: std::collections::HashMap::new(),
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
            draw::render(&mut self.pixmap, &self.last_ops, &self.fonts, self.background, &self.images);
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
        draw::render(&mut self.pixmap, &scaled, &self.fonts, self.background, &self.images);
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
            Some("image") => {
                let key = m.get("key").and_then(J::as_str).unwrap_or("").to_string();
                let (w, h) = (
                    m.get("w").and_then(J::as_u64).unwrap_or(0) as u32,
                    m.get("h").and_then(J::as_u64).unwrap_or(0) as u32,
                );
                let b64 = m.get("data").and_then(J::as_str).unwrap_or("");
                // check the size before decoding: at most 4096 x 4096, and data that fits it
                let want = (w as u64) * (h as u64) * 4;
                if key.is_empty() || w == 0 || h == 0 || w > 4096 || h > 4096 || (b64.len() as u64) > want / 3 * 4 + 8 {
                    return true;
                }
                let data = draw::b64_decode(b64);
                // a picture that doesn't decode leaves the ones already kept alone
                if let Some(pm) = draw::pixmap_rgba(w, h, &data) {
                    // at most 256 images and 256 MiB; other keys make room
                    let size = |p: &tiny_skia::Pixmap| (p.width() as u64) * (p.height() as u64) * 4;
                    self.images.remove(&key);
                    let mut total: u64 = self.images.values().map(size).sum();
                    while !self.images.is_empty() && (self.images.len() >= 256 || total + want > 256 << 20) {
                        if let Some(k) = self.images.keys().next().cloned() {
                            if let Some(old) = self.images.remove(&k) {
                                total -= size(&old);
                            }
                        }
                    }
                    self.images.insert(key, pm);
                }
            }
            Some("image_drop") => {
                if let Some(k) = m.get("key").and_then(J::as_str) {
                    self.images.remove(k);
                }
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
                                    t.get(3).unwrap_or(&J::Null),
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
            Some("clipboard_get") => {
                emit(json!({"reply": m["id"], "text": self.clipboard.get()}));
            }
            Some("clipboard_set") => {
                let t = m.get("text").and_then(J::as_str).unwrap_or("");
                self.clipboard.set(t);
            }
            Some("close") => return false,
            _ => {}
        }
        true
    }
}

fn headless(w: u32, h: u32) {
    let mut c = Canvas::new(w, h, false);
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
    use winit::event::{ElementState, Event, MouseButton, MouseScrollDelta, WindowEvent};
    use winit::event_loop::{ControlFlow, EventLoopBuilder};
    use winit::keyboard::{Key, ModifiersState};
    use winit::platform::modifier_supplement::KeyEventExtModifierSupplement;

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
    let mut canvas = Canvas::new(size.width, size.height, true);
    canvas.scale = scale;
    let mut cursor = (0.0f64, 0.0f64);
    let mut mods = ModifiersState::empty();
    let mut held: Vec<MouseButton> = vec![];
    let mut hover_pending = false;
    let mut dropped: Vec<J> = vec![];
    // multi-click detection: (time, position, count)
    let mut last_press: Option<(std::time::Instant, (f64, f64), u32)> = None;
    let mods_json = |m: ModifiersState| {
        json!({"ctrl": m.control_key(), "shift": m.shift_key(), "alt": m.alt_key(), "meta": m.super_key()})
    };
    let with_mods = |mut j: J, m: ModifiersState| {
        if let (Some(o), J::Object(mm)) = (j.as_object_mut(), mods_json(m)) {
            o.extend(mm);
        }
        j
    };
    let button_name = |b: MouseButton| match b {
        MouseButton::Left => "left",
        MouseButton::Right => "right",
        MouseButton::Middle => "middle",
        _ => "other",
    };
    emit(json!({"type": "resize", "width": size.width as f64 / scale, "height": size.height as f64 / scale}));
    event_loop
        .run(move |event, elwt| {
            elwt.set_control_flow(ControlFlow::Wait);
            match event {
                Event::UserEvent(m) => {
                    if m["op"] == "title" {
                        win.set_title(m["title"].as_str().unwrap_or(""));
                        return;
                    }
                    if m["op"] == "cursor" {
                        win.set_cursor_icon(cursor_icon(m["cursor"].as_str().unwrap_or("default")));
                        return;
                    }
                    if !canvas.handle(&m) {
                        elwt.exit();
                    }
                    if m["op"] == "frame" {
                        win.request_redraw();
                    }
                }
                Event::WindowEvent { event, .. } => match event {
                    WindowEvent::CloseRequested => {
                        // the Tulpa side answers with {"op":"close"} (or not, to keep the window)
                        emit(json!({"type": "close"}));
                    }
                    WindowEvent::ModifiersChanged(m) => {
                        mods = m.state();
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
                        if !held.is_empty() {
                            emit(with_mods(
                                json!({"type": "mousemove", "x": cursor.0, "y": cursor.1, "button": button_name(held[0])}),
                                mods,
                            ));
                        } else {
                            // hover: sent when the pointer settles each loop turn (AboutToWait), not per motion event
                            hover_pending = true;
                        }
                    }
                    WindowEvent::CursorLeft { .. } => {
                        hover_pending = false;
                        emit(json!({"type": "leave"}));
                    }
                    WindowEvent::HoveredFile(_) => {}
                    WindowEvent::DroppedFile(path) => {
                        dropped.push(json!(path.to_string_lossy()));
                    }
                    WindowEvent::MouseInput { state, button, .. } => {
                        let name = button_name(button);
                        if state == ElementState::Pressed {
                            let now = std::time::Instant::now();
                            let clicks = match last_press {
                                Some((t, p, n))
                                    if now.duration_since(t).as_millis() < 450
                                        && (p.0 - cursor.0).abs() < 5.0
                                        && (p.1 - cursor.1).abs() < 5.0 =>
                                {
                                    n % 3 + 1
                                }
                                _ => 1,
                            };
                            last_press = Some((now, cursor, clicks));
                            if !held.contains(&button) {
                                held.push(button);
                            }
                            emit(with_mods(
                                json!({"type": "mousedown", "x": cursor.0, "y": cursor.1, "button": name, "clicks": clicks}),
                                mods,
                            ));
                        } else {
                            held.retain(|b| *b != button);
                            emit(with_mods(
                                json!({"type": "mouseup", "x": cursor.0, "y": cursor.1, "button": name}),
                                mods,
                            ));
                            if button == MouseButton::Left {
                                emit(json!({"type": "click", "x": cursor.0, "y": cursor.1}));
                            }
                        }
                    }
                    WindowEvent::MouseWheel { delta, .. } => {
                        let (dx, dy) = match delta {
                            MouseScrollDelta::LineDelta(x, y) => (-x as f64 * 48.0, -y as f64 * 48.0),
                            MouseScrollDelta::PixelDelta(p) => {
                                let sc = win.scale_factor();
                                (-p.x / sc, -p.y / sc)
                            }
                        };
                        emit(with_mods(json!({"type": "wheel", "x": cursor.0, "y": cursor.1, "dx": dx, "dy": dy}), mods));
                    }
                    WindowEvent::Focused(f) => {
                        if !f {
                            held.clear();
                        }
                        emit(json!({"type": "focus", "focused": f}));
                    }
                    WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                        let key = match event.key_without_modifiers() {
                            Key::Character(s) => s.to_lowercase(),
                            Key::Named(n) => format!("{n:?}"),
                            _ => String::new(),
                        };
                        // the typed text, without control characters (Ctrl+A types U+0001 on some platforms)
                        let text: String = event
                            .text
                            .as_deref()
                            .unwrap_or("")
                            .chars()
                            .filter(|c| !c.is_control())
                            .collect();
                        let typed = if mods.control_key() || mods.super_key() || text.is_empty() {
                            J::Null
                        } else {
                            J::String(text)
                        };
                        emit(with_mods(
                            json!({"type": "key", "key": key, "text": typed, "repeat": event.repeat}),
                            mods,
                        ));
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
                Event::AboutToWait => {
                    // coalesce: one hover and one drop (of every file dropped together) per loop turn
                    if hover_pending {
                        hover_pending = false;
                        emit(json!({"type": "hover", "x": cursor.0, "y": cursor.1}));
                    }
                    if !dropped.is_empty() {
                        emit(json!({"type": "drop", "paths": std::mem::take(&mut dropped), "x": cursor.0, "y": cursor.1}));
                    }
                }
                _ => {}
            }
        })
        .expect("event loop run");
}

/// A tulpa-ui Style cursor value -> winit's cursor icon.
fn cursor_icon(name: &str) -> winit::window::CursorIcon {
    use winit::window::CursorIcon as C;
    match name {
        "pointer" => C::Pointer,
        "text" => C::Text,
        "grab" => C::Grab,
        "grabbing" => C::Grabbing,
        "move" => C::Move,
        "crosshair" => C::Crosshair,
        "wait" => C::Wait,
        "not-allowed" => C::NotAllowed,
        "ew-resize" => C::EwResize,
        "ns-resize" => C::NsResize,
        "nwse-resize" => C::NwseResize,
        "nesw-resize" => C::NeswResize,
        _ => C::Default,
    }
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
