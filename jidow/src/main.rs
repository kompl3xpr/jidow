#![allow(unused)]

use eframe::{
    egui::{self, SidePanel, TextEdit},
    run_native, App, NativeOptions,
};
use jidow_script;
use std::sync::mpsc::Receiver;

const EXAMPLE: &str = r#"~~~~ Here's an example script! ~~~~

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
    selected: String,
    script: String,
    message: String,
}

impl Jidow {
    pub fn new() -> Self {
        Self {
            selected: "Example".into(),
            script: String::from(EXAMPLE),
            message: String::new(),
        }
    }
}

impl App for Jidow {
    fn update(&mut self, ctx: &eframe::egui::Context, _frame: &mut eframe::Frame) {
        let left = SidePanel::left("left")
            .resizable(false)
            .default_width(150.0);
        left.show(ctx, |ui| {
            // ui.label("Scripts:");
            // ui.menu_button(self.selected.clone(), |ui| {
            //     if ui.selectable_label(self.selected == "Example", "Example").clicked() {
            //         self.selected = String::from("Example");
            //     }
            //     if ui.selectable_label(self.selected == "Others", "Others").clicked() {
            //         self.selected = String::from("Others");
            //     }
            // });
        });

        let center = egui::CentralPanel::default();
        center.show(ctx, |ui| {
            ui.add(
                TextEdit::multiline(&mut self.script)
                    .desired_rows(20)
                    .desired_width(f32::INFINITY)
                    .code_editor(),
            );
            if ui.button("Run").clicked() {
                self.message.clear();
                match jidow_script::parse(&self.script) {
                    Ok(ast) => match jidow_script::run(&ast) {
                        Err(err) => self.message = format!("{:?}", err),
                        _ => (),
                    },
                    Err(_) => todo!(),
                }
            }
            ui.label(&self.message);
        });
    }
}

fn main() {
    jidow_script::init_output_channel();
    let app = Jidow::new();
    let options = NativeOptions {
        resizable: false,
        ..Default::default()
    };
    run_native("Jidow", options, Box::new(|_| Box::new(app)));
}
