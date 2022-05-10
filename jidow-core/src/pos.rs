#[derive(Clone, Copy, PartialEq, PartialOrd)]
pub struct Pos([f32; 2]);
impl Pos {
    pub fn x(self) -> f32 {
        unsafe { *self.0.get_unchecked(0) }
    }

    pub fn y(self) -> f32 {
        unsafe { *self.0.get_unchecked(1) }
    }
}