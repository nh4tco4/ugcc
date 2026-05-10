#[derive(Default)]
pub struct MatrixInputPage {
    matrix_size: usize,
    matrix: Vec<Vec<bool>>,
    pan: egui::Pos2,
}

impl MatrixInputPage {
    pub fn select_edge(&mut self, i: usize, j: usize) {
        if !self.matrix[i][j] {
            self.matrix[i][j] = true;
            self.matrix[j][i] = true;
        } else {
            self.matrix[i][j] = false;
            self.matrix[j][i] = false;
        }
    }
}

pub fn render_matrix_input(page_state: &mut MatrixInputPage, ui: &mut egui::Ui) {
    egui::CentralPanel::default().show_inside(ui, |ui| {
        ui.heading("Input matrix");
        let matrix_size = 4;

        for i in 0..matrix_size {
            for j in 0..matrix_size {}
        }

        ui.separator();
    });
}
