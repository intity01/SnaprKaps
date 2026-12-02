//! Moving captured pixels out of GPU-mapped memory.

use snaprkaps_annotate::Image;
use snaprkaps_capture::readback::Mapped;

/// Copies mapped pixels into a tightly packed image the toast and editor can own.
pub fn to_image(m: &Mapped) -> Option<Image> {
    let v = m.view();
    let row = v.width as usize * 4;
    let mut data = Vec::with_capacity(row * v.height as usize);
    for y in 0..v.height as usize {
        data.extend_from_slice(v.data.get(y * v.stride..y * v.stride + row)?);
    }
    // Capture alpha is meaningless; make it opaque so nothing shows through later.
    for px in data.chunks_exact_mut(4) {
        px[3] = 255;
    }
    Image::from_bgra(v.width, v.height, data)
}
