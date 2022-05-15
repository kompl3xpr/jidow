use eframe::{
    egui::{self, TextEdit},
    run_native, App, NativeOptions,
};
use jidow_script::run_script;

const EXAMPLE: &str = r#"
let pos be Cursor.position:
print: "Position:" pos

let i be 0
while i < 10 do
    Cursor.move: 10 10
    lclick:
    sleep: $0s500ms
    print: (Screen.color: (Cursor.position:))
    set i to i + 1
"#;

struct Jidow {
    script: String,
    message: String,
}

impl Jidow {
    pub fn new() -> Self {
        Self {
            script: String::from(EXAMPLE),
            message: String::new(),
        }
    }
}

impl App for Jidow {
    fn update(&mut self, ctx: &eframe::egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add(TextEdit::multiline(&mut self.script).code_editor());
            if ui.button("Run").clicked() {
                if let Err(err) = run_script(&self.script) {
                    self.message.clear();
                    self.message += &format!("{:?}", err);
                }
            }
            ui.label(&self.message);
        });
    }
}

fn main() {
    run_native(
        "Jidow",
        NativeOptions::default(),
        Box::new(|_| Box::new(Jidow::new())),
    );
}
