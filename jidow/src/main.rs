#![allow(unused)]

use eframe::{
    egui::{self, Button, ScrollArea, SidePanel, TextEdit, WidgetText, Slider},
    epaint::Color32,
    run_native, App, NativeOptions,
};
use jidow_script;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};

const EXAMPLE: &str = r#"~ Thanks for using Jidow!
~ Here are some example codes!

let i be Cursor.position

for i in range: 0 10000000 do
    if i = 10 do
        break
    Cursor.move: 10 10
    lclick:
    sleep: 0h0s500ms ~ or just write `500ms`
    if i % 2 = 0 do
        continue
    print: i "->" Screen.color: Cursor.position

print: "Position:" i ~ which is defined in Line 4
"#;

struct Jidow {
    repeated: bool,
    times: usize,
    is_running: Arc<AtomicBool>,
    output: Arc<Mutex<String>>,
    selected: String,
    script: String,
    message: Arc<Mutex<String>>,
}

impl Jidow {
    pub fn new(output: Arc<Mutex<String>>) -> Self {
        Self {
            repeated: false,
            times: 1,
            is_running: Arc::new(AtomicBool::new(false)),
            output,
            selected: "Example".into(),
            script: String::from(EXAMPLE),
            message: Arc::new(Mutex::new(String::new())),
        }
    }
}

impl App for Jidow {
    fn update(&mut self, ctx: &eframe::egui::Context, _frame: &mut eframe::Frame) {
        let left = SidePanel::left("left")
            .resizable(false)
            .default_width(150.0);
        left.show(ctx, |ui| {
            egui::global_dark_light_mode_buttons(ui);
            ui.separator();
            ui.label("Scripts:");
            ui.menu_button(self.selected.clone(), |ui| {
                if ui.selectable_label(self.selected == "Example", "Example").clicked() {
                    self.selected = String::from("Example");
                }
                if ui.selectable_label(self.selected == "Others", "Others").clicked() {
                    self.selected = String::from("Others");
                }
            });
        });

        let center = egui::CentralPanel::default();
        center.show(ctx, |ui| {
            ScrollArea::both()
                .max_height(300.0)
                .max_width(500.0)
                .show(ui, |ui| {
                    ui.add(
                        TextEdit::multiline(&mut self.script)
                            .desired_rows(20)
                            .desired_width(f32::INFINITY)
                            .code_editor(),
                    );
                });
            ui.add_space(10.0);
            ScrollArea::neither()
                .id_source("buttons")
                .max_width(500.0)
                .show(ui, |ui| {
                    ui.columns(3, |columns| {
                        if !self.is_running.load(Ordering::Acquire) {
                            if columns[0].button("Run").clicked() {
                                self.message.lock().unwrap().clear();
                                self.is_running.store(true, Ordering::Relaxed);
                                let message = self.message.clone();
                                let is_running = self.is_running.clone();
                                let script = self.script.clone();
                                std::thread::spawn(move || {
                                    match jidow_script::parse(&script) {
                                        Err(err) => *message.lock().unwrap() = format!("{}", err),
                                        Ok(ast) => match jidow_script::run(&ast) {
                                            Err(err) => {
                                                *message.lock().unwrap() = format!("{}", err)
                                            }
                                            Ok(()) => message.lock().unwrap().clear(),
                                        },
                                    }
                                    is_running.store(false, Ordering::Release);
                                });
                            }
                        }
                        if columns[1].button("Clear Output").clicked() {
                            self.output.lock().unwrap().clear();
                        }
                        columns[2].menu_button("Settings", |ui| {
                            ui.checkbox(&mut self.repeated, "Repeated");
                            if !self.repeated {
                                ui.add(Slider::new(&mut self.times, 0..=100).suffix(" times"));
                            }
                        });
                    });
                });

            ui.add_space(10.0);
            ScrollArea::both()
                .id_source("output")
                .max_height(100.0)
                .max_width(500.0)
                .show(ui, |ui| {
                    ui.add(
                        TextEdit::multiline(&mut *self.output.lock().unwrap())
                            .desired_rows(5)
                            .desired_width(f32::INFINITY)
                            .code_editor()
                            .interactive(false),
                    );
                });
            ui.add_space(10.0);
            ui.label(WidgetText::from(&*self.message.lock().unwrap()).color(Color32::RED));
        });
    }
}

fn main() {
    let rx = jidow_script::init_output_channel().unwrap();
    let output = Arc::new(Mutex::new(String::new()));
    {
        let output = Arc::clone(&output);
        std::thread::spawn(move || {
            while let Ok(s) = rx.recv() {
                output.lock().unwrap().push_str(&s);
            }
        });
    }
    let app = Jidow::new(output);
    let options = NativeOptions {
        resizable: false,
        ..Default::default()
    };
    run_native("Jidow", options, Box::new(|_| Box::new(app)));
}
