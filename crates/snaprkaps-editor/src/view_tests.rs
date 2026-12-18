use super::*;

#[test]
fn an_editor_window_with_news_is_due_when_the_loop_looks() {
    let gpu = Gpu::new().expect("a Direct3D device");
    let (base, config) = (Image::filled(8, 8, [0; 4]), Config::default());
    let (outer, opened) = (place::centered(400.0, 300.0), (Instant::now(), false));
    let view = View::open(&gpu, base, None, &config, outer, opened).expect("window");
    win::with_inbox(view.hwnd, |ib| ib.dirty = true);
    let now = Instant::now(); // the loop notes the time first and asks after
    std::thread::sleep(Duration::from_millis(2));
    assert!(view.next_paint().is_some_and(|due| due <= now));
}
