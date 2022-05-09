mod key;
mod input;

pub struct Commands;
pub struct KeyboardCommand;
pub struct CursorCommand;
pub struct ScreenCommand;

impl crate::Keyboard for KeyboardCommand {
    fn up(&self, key: crate::KeyCode) {
        todo!()
    }

    fn down(&self, key: crate::KeyCode) {
        todo!()
    }

    fn press(&self, key: crate::KeyCode, dur: Option<std::time::Duration>, count: Option<usize>) {
        todo!()
    }

    fn input(&self, text: &str) {
        todo!()
    }
}

impl crate::Cursor for CursorCommand {
    fn click(&self, part: crate::key::MousePart, dur: Option<std::time::Duration>, count: Option<usize>) {
        todo!()
    }

    fn press(&self, part: crate::key::MousePart) {
        todo!()
    }

    fn release(&self, part: crate::key::MousePart) {
        todo!()
    }

    fn pos(&self) -> crate::Pos {
        todo!()
    }

    fn move_to(&self, pos: crate::Pos) {
        todo!()
    }

    fn scroll_up(&self, count: usize) {
        todo!()
    }

    fn scroll_down(&self, count: usize) {
        todo!()
    }
}

impl crate::Screen for ScreenCommand {
    fn image(&self, pos1: crate::Pos, pos2: crate::Pos) -> crate::Image {
        todo!()
    }

    fn color(&self, pos: crate::Pos) -> crate::Color {
        todo!()
    }

    fn find_image(&self, e: &crate::Image) -> Vec<crate::Pos> {
        todo!()
    }

    fn find_color(&self, c: crate::Color) -> Vec<crate::Pos> {
        todo!()
    }

    fn width(&self) -> usize {
        todo!()
    }

    fn height(&self) -> usize {
        todo!()
    }
}

impl crate::Commands for Commands {
    fn sleep(&self, dur: Option<std::time::Duration>) {
        todo!()
    }

    fn cursor(&self) -> Box<dyn crate::Cursor> {
        Box::new(CursorCommand)
    }

    fn screen(&self) -> Box<dyn crate::Screen> {
        Box::new(ScreenCommand)
    }

    fn keyboard(&self) -> Box<dyn crate::Keyboard> {
        Box::new(KeyboardCommand)
    }
}
