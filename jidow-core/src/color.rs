#[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Debug)]
pub struct Color([u8; 4]);

impl Color {
    pub fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self([r, g, b, a])
    }

    pub fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self([r, g, b, 0xFF])
    }

    pub fn rgb_from_u32(x: u32) -> Self {
        let [r, g, b, _]: [u8; 4] = unsafe { std::mem::transmute(x) };
        Self::rgb(r, g, b)
    }
}