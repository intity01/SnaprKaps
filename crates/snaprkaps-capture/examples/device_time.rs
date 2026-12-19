//! Times creating a Direct3D 11 device in a fresh process. Presses no keys.
fn main() {
    let t = std::time::Instant::now();
    let gpu = snaprkaps_capture::Gpu::new();
    let first = t.elapsed().as_secs_f64() * 1000.0;
    let t = std::time::Instant::now();
    let second = snaprkaps_capture::Gpu::new();
    let again = t.elapsed().as_secs_f64() * 1000.0;
    println!(
        "first_device_ms={first:.1} second_device_ms={again:.1} ok={}",
        gpu.is_ok() && second.is_ok()
    );
}
