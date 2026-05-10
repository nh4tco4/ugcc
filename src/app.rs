use egui::{ThemePreference, epaint::WHITE_UV};

use crate::{
    matrix_input_page::{self, MatrixInputPage},
    render_matrix_input,
};

/// We derive Deserialize/Serialize so we can persist app state on shutdown.
pub struct App {
    // Example stuff:
    current_page: CurrentPage,
    matrix_input: MatrixInputPage,
}

pub enum CurrentPage {
    InputMatrix,
    ShowGraph,
}

impl Default for App {
    fn default() -> Self {
        Self {
            current_page: CurrentPage::InputMatrix,
            matrix_input: MatrixInputPage::new(4),
        }
    }
}

impl App {
    /// Called once before the first frame.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // `cc.egui_ctx.set_visuals` and `cc.egui_ctx.set_fonts`.
        cc.egui_ctx.set_theme(ThemePreference::Light);
        Default::default()
    }
}

impl eframe::App for App {
    /// Called by the framework to save state before shutdown.
    fn save(&mut self, _storage: &mut dyn eframe::Storage) {}

    /// Called each time the UI needs repainting, which may be many times per second.
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::top("top_panel").show_inside(ui, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                let is_web = cfg!(target_arch = "wasm32");
                if !is_web {
                    ui.menu_button("File", |ui| {
                        if ui.button("Quit").clicked() {
                            ui.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    });
                    ui.add_space(16.0);
                }

                egui::widgets::global_theme_preference_buttons(ui);
            });
        });

        render_matrix_input(&mut self.matrix_input, ui);

        // egui::CentralPanel::default().show_inside(ui, |ui| {
        //     ui.heading("eframe template");

        //     ui.horizontal(|ui| {
        //         ui.label("Write something: ");
        //         ui.text_edit_singleline(&mut self.label);
        //     });

        //     ui.add(egui::Slider::new(&mut self.value, 0.0..=10.0).text("value"));
        //     if ui.button("Increment").clicked() {
        //         self.value += 1.0;
        //     }

        //     ui.separator();

        //     ui.add(egui::github_link_file!(
        //         "https://github.com/emilk/eframe_template/blob/main/",
        //         "Source code."
        //     ));
        // });
    }
}
