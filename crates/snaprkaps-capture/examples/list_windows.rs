//! Prints how many windows a click could pick and how long listing them takes.
//! Reads only; moves no mouse and presses no keys.

fn main() {
    snaprkaps_capture::monitors::enable_per_monitor_dpi();
    let mut times = Vec::new();
    let mut n = 0;
    for _ in 0..20 {
        let t = std::time::Instant::now();
        n = snaprkaps_capture::toplevel::visible_windows(std::process::id()).len();
        times.push(t.elapsed().as_secs_f64() * 1000.0);
    }
    times.sort_by(f64::total_cmp);
    println!(
        "windows={n} median_ms={:.3} max_ms={:.3}",
        times[times.len() / 2],
        times[times.len() - 1]
    );
}
