use crate::{key::MouseButton::*, Pos};

mod input;
use input::MouseInput as Input;

pub fn release(btn: crate::key::MouseButton) -> bool {
    let input = match btn {
        Left => Input::new().left_up(),
        Right => Input::new().right_up(),
        Wheel => Input::new().mid_up(),
    };
    input.send()
}

pub fn press(btn: crate::key::MouseButton) -> bool {
    let input = match btn {
        Left => Input::new().left_down(),
        Right => Input::new().right_down(),
        Wheel => Input::new().mid_down(),
    };
    input.send()
}

pub fn click(btn: crate::key::MouseButton) -> bool {
    press(btn) && release(btn)
}

pub fn pos() -> crate::Pos {
    todo!()
}

pub fn set_pos(pos: Pos) -> bool {
    Input::new().set_pos(pos).send()
}

pub fn set_move(dx: i32, dy: i32) -> bool {
    Input::new().set_move(dx, dy).send()
}

pub fn wheel_up(count: usize) -> bool {
    Input::new().wheel((count * 120) as i32).send()
}

pub fn wheel_down(count: usize) -> bool {
    Input::new().wheel(-((count * 120) as i32)).send()
}
