#![allow(unused_mut, unused_variables, unused_imports, unused_parens, unused_braces, unused_assignments, dead_code, non_snake_case, non_camel_case_types, unreachable_code, while_true)]
use std::cell::RefCell;
use std::rc::Rc;
pub fn window_run(title: &str, dir: &str, seconds: i32, width: f64, height: f64) -> i32 {
    use tao::event::{Event, WindowEvent};
    use tao::event_loop::{ControlFlow, EventLoopBuilder};
    use tao::window::WindowBuilder;
    let mut loop_builder = EventLoopBuilder::<u32>::with_user_event();
    #[cfg(target_os = "linux")]
    { use tao::platform::unix::EventLoopBuilderExtUnix; loop_builder.with_any_thread(true); }
    #[cfg(target_os = "windows")]
    { use tao::platform::windows::EventLoopBuilderExtWindows; loop_builder.with_any_thread(true); }
    let event_loop = loop_builder.build();
    let state = window_env("UI_WINDOW_STATE");
    let mut wb = WindowBuilder::new().with_title(title).with_inner_size(tao::dpi::LogicalSize::new(width, height));
    if window_env("UI_WINDOW_ON_TOP") == "1" { wb = wb.with_always_on_top(true) }
    let min_w = window_env("UI_WINDOW_MIN_WIDTH").parse::<f64>().unwrap_or(0.0);
    let min_h = window_env("UI_WINDOW_MIN_HEIGHT").parse::<f64>().unwrap_or(0.0);
    if min_w > 0.0 && min_h > 0.0 { wb = wb.with_min_inner_size(tao::dpi::LogicalSize::new(min_w, min_h)) }
    let saved = window_state_read(&state);
    let screens: Vec<(i32, i32, i32, i32)> = event_loop.available_monitors().map(|m| {
        let (p, s) = (m.position(), m.size());
        (p.x, p.y, p.x + s.width as i32, p.y + s.height as i32)
    }).collect();
    let visible = saved.is_some_and(|(x, y, w, _)| screens.is_empty() || title_bar_visible((x, y), w as i32, &screens));
    if let Some((_, _, w, h)) = saved { wb = wb.with_inner_size(tao::dpi::PhysicalSize::new(w, h)) }
    let window = wb.build(&event_loop).expect("window");
    let place = move |w: &tao::window::Window| {
        if let (true, Some((x, y, _, _))) = (visible, saved) { w.set_outer_position(tao::dpi::PhysicalPosition::new(x, y)) }
    };
    let mut placed = !visible;
    let root = std::path::PathBuf::from(dir);
    let builder = wry::WebViewBuilder::new()
        .with_custom_protocol("app".into(), move |_id, request| window_serve(&root, request.uri().path()))
        .with_url("app://localhost/index.html");
    #[cfg(target_os = "linux")]
    let webview = { use tao::platform::unix::WindowExtUnix; use wry::WebViewBuilderExtUnix; builder.build_gtk(window.default_vbox().expect("vbox")).expect("webview") };
    #[cfg(not(target_os = "linux"))]
    let webview = builder.build(&window).expect("webview");
    let proxy = event_loop.create_proxy();
    std::thread::spawn(move || { let mut n = 0u32; loop { std::thread::sleep(std::time::Duration::from_millis(500)); n += 1; if proxy.send_event(n).is_err() { break } } });
    let last = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::NewEvents(tao::event::StartCause::Init) => place(&window),
            Event::UserEvent(n) => {
                if placed == false { place(&window); placed = true }
                if seconds > 0 && n as i32 >= seconds * 2 { #[cfg(target_os = "windows")] { std::process::exit(0) } *control_flow = ControlFlow::Exit; return }
                if seconds <= 0 { return }
                let last = last.clone();
                let _ = webview.evaluate_script_with_callback("document.body ? document.body.innerText : ''", move |text| { let mut seen = last.lock().unwrap(); if *seen != text { println!("WINDOW-TEXT {}", text); *seen = text } });
            }
            Event::WindowEvent { event: WindowEvent::Moved(_) | WindowEvent::Resized(_), .. } => {
                if placed { window_state_write(&state, &window) }
            }
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                if placed { window_state_write(&state, &window) }
                *control_flow = ControlFlow::Exit
            }
            _ => {}
        }
    })
}
fn title_bar_visible(place: (i32, i32), width: i32, screens: &[(i32, i32, i32, i32)]) -> bool {
    let (x, y) = place;
    let middle = y + 15;
    screens.iter().any(|(left, top, right, bottom)|
        (x + width).min(*right) - x.max(*left) >= 80 && *top <= middle && middle < *bottom)
}
fn window_env(k: &str) -> String { std::env::var(k).unwrap_or_default() }
fn window_state_read(path: &str) -> Option<(i32, i32, u32, u32)> {
    let text = std::fs::read_to_string(path).ok()?;
    let v: Vec<i64> = text.split_whitespace().filter_map(|x| x.parse().ok()).collect();
    if v.len() == 4 && v[2] > 0 && v[3] > 0 {
        Some((v[0] as i32, v[1] as i32, v[2] as u32, v[3] as u32))
    } else {
        None
    }
}
fn window_state_write(path: &str, window: &tao::window::Window) {
    if path.is_empty() { return }
    if let Ok(p) = window.outer_position() {
        let s = window.inner_size();
        let _ = std::fs::write(path, format!("{} {} {} {}", p.x, p.y, s.width, s.height));
    }
}
fn window_serve(root: &std::path::Path, path: &str) -> wry::http::Response<std::borrow::Cow<'static, [u8]>> {
    let rel = match path.trim_start_matches('/') { "" => "index.html", p => p };
    let kind = match rel.rsplit('.').next().unwrap_or("") {
        "html" => "text/html", "js" => "text/javascript", "wasm" => "application/wasm",
        "css" => "text/css", "json" => "application/json", _ => "application/octet-stream" };
    match if rel.contains("..") { None } else { std::fs::read(root.join(rel)).ok() } {
        Some(bytes) => wry::http::Response::builder().header("Content-Type", kind).body(std::borrow::Cow::Owned(bytes)).unwrap(),
        None => wry::http::Response::builder().status(404).body(std::borrow::Cow::Borrowed(&[][..])).unwrap(),
    }
}
fn spiral_main() -> i32 {
    let v0: i32 = { let var = |k: &str, d: &str| std::env::var(k).unwrap_or_else(|_| d.to_string()); window_run(&var("UI_WINDOW_TITLE", "html_ui"), &var("UI_WINDOW_DIR", "web/pkg"), var("UI_WINDOW_SECONDS", "0").parse().unwrap_or(0), var("UI_WINDOW_WIDTH", "480").parse().unwrap_or(480.0), var("UI_WINDOW_HEIGHT", "320").parse().unwrap_or(320.0)) };
    v0
}
fn main() { #[cfg(target_arch = "wasm32")] { spiral_main(); return; }
    let main = std::thread::Builder::new().stack_size(1 << 30).spawn(spiral_main).unwrap();
    std::process::exit(match main.join() { Ok(code) => code, Err(_) => 1 });
}
