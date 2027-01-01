//! An owned, tightly packed, top-down 32-bit BGRA image.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    /// `width * height * 4` bytes, B G R A per pixel, top row first.
    pub data: Vec<u8>,
}

impl Image {
    /// Wraps `data`; `None` when its length does not match the size.
    pub fn from_bgra(width: u32, height: u32, data: Vec<u8>) -> Option<Self> {
        (width > 0 && height > 0 && data.len() == width as usize * height as usize * 4).then_some(
            Self {
                width,
                height,
                data,
            },
        )
    }

    /// A single-colour image, for tests.
    pub fn filled(width: u32, height: u32, bgra: [u8; 4]) -> Self {
        let data = bgra.repeat(width as usize * height as usize);
        Self {
            width,
            height,
            data,
        }
    }

    pub fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let i = (y as usize * self.width as usize + x as usize) * 4;
        [
            self.data[i],
            self.data[i + 1],
            self.data[i + 2],
            self.data[i + 3],
        ]
    }

    /// Whether no pixel lets anything show through.
    pub fn is_opaque(&self) -> bool {
        self.data.chunks_exact(4).all(|px| px[3] == 0xFF)
    }

    /// The pixels as RGBA with their alpha.
    pub fn to_rgba_alpha(&self) -> Vec<u8> {
        let mut out = self.data.clone();
        out.chunks_exact_mut(4).for_each(|px| px.swap(0, 2));
        out
    }

    /// The picture on a white page, for places that cannot show transparency.
    pub fn on_white(&self) -> Image {
        let mut out = self.clone();
        for px in out.data.chunks_exact_mut(4).filter(|px| px[3] != 0xFF) {
            let a = u32::from(px[3]);
            for c in &mut px[..3] {
                *c = ((u32::from(*c) * a + 255 * (255 - a) + 127) / 255) as u8;
            }
            px[3] = 0xFF;
        }
        out
    }

    /// Same pixels as RGBA, alpha forced to 255.
    pub fn to_rgba(&self) -> Vec<u8> {
        let mut out = self.data.clone();
        for px in out.chunks_exact_mut(4) {
            px.swap(0, 2);
            px[3] = 0xFF;
        }
        out
    }

    /// Builds an image from RGBA pixels, alpha forced to 255.
    pub fn from_rgba(width: u32, height: u32, mut rgba: Vec<u8>) -> Option<Self> {
        for px in rgba.chunks_exact_mut(4) {
            px.swap(0, 2);
            px[3] = 0xFF;
        }
        Self::from_bgra(width, height, rgba)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_must_match() {
        assert!(Image::from_bgra(2, 2, vec![0; 16]).is_some());
        assert!(Image::from_bgra(2, 2, vec![0; 15]).is_none());
        assert!(Image::from_bgra(0, 2, vec![]).is_none());
    }

    #[test]
    fn rgba_round_trip_swaps_red_and_blue() {
        let img = Image::from_bgra(1, 1, vec![1, 2, 3, 0]).unwrap();
        assert_eq!(img.to_rgba(), vec![3, 2, 1, 255]);
        let back = Image::from_rgba(1, 1, img.to_rgba()).unwrap();
        assert_eq!(back.pixel(0, 0), [1, 2, 3, 255]);
    }
}
