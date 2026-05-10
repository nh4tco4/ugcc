pub struct MatrixInputPage {
    size_input_buffer: String,
    matrix_size: usize,
    matrix: Vec<Vec<bool>>,
    result: Option<Vec<Vec<usize>>>,
}

impl MatrixInputPage {
    pub fn new(matrix_size: usize) -> Self {
        Self {
            size_input_buffer: matrix_size.to_string(),
            matrix_size,
            matrix: vec![vec![false; matrix_size]; matrix_size],
            result: None,
        }
    }

    pub fn change_size(&mut self, new_size: usize) {
        self.matrix = vec![vec![false; new_size]; new_size];
        self.matrix_size = new_size;
        self.result = None;
    }

    pub fn toggle_edge(&mut self, i: usize, j: usize) {
        let new_val = !self.matrix[i][j];
        self.matrix[i][j] = new_val;
        self.matrix[j][i] = new_val;
    }
}

pub fn render_matrix_input(page_state: &mut MatrixInputPage, ui: &mut egui::Ui) {
    egui::CentralPanel::default().show_inside(ui, |ui| {
        ui.heading("Input matrix");

        ui.horizontal(|ui| {
            ui.label("Matrix size:");
            let response = ui.text_edit_singleline(&mut page_state.size_input_buffer);

            if response.changed() {
                if let Ok(new_size) = page_state.size_input_buffer.trim().parse::<usize>() {
                    if new_size > 0 && new_size < 100 && new_size != page_state.matrix_size {
                        page_state.change_size(new_size);
                    }
                }
            }
        });

        let matrix_size = page_state.matrix_size;
        ui.separator();

        let old_spacing = ui.style().spacing.item_spacing;
        ui.style_mut().spacing.item_spacing = egui::Vec2::splat(4.0);

        egui::Grid::new("matrix_grid")
            .spacing(egui::Vec2::new(-20.0, 0.0))
            .show(ui, |ui| {
                ui.label("");
                for j in 0..matrix_size {
                    ui.label(format!("{}", j));
                }
                ui.end_row();

                for i in 0..matrix_size {
                    ui.label(format!("{}", i));
                    for j in 0..matrix_size {
                        if ui.checkbox(&mut page_state.matrix[i][j], "").changed() {
                            let val = page_state.matrix[i][j];
                            page_state.matrix[i][j] = val;
                            page_state.matrix[j][i] = val;
                        }
                    }
                    ui.end_row();
                }
            });

        ui.style_mut().spacing.item_spacing = old_spacing;

        ui.separator();

        if ui.button("Find connected components").clicked() {
            page_state.result = Some(find_components(&page_state.matrix));
        }

        if let Some(result) = &page_state.result {
            ui.label(format!("Connected components: {:?}", result));
        }
    });
}

pub fn find_components(matrix: &[Vec<bool>]) -> Vec<Vec<usize>> {
    let graph = matrix_to_list(matrix);
    let n = graph.len();
    let mut visited = vec![false; n];
    let mut components = Vec::new();

    for v in 0..n {
        if !visited[v] {
            let mut component = Vec::new();
            dfs(&graph, &mut visited, v, &mut component);
            components.push(component);
        }
    }
    components
}

fn matrix_to_list(matrix: &[Vec<bool>]) -> Vec<Vec<usize>> {
    let matrix_len = matrix.len();
    let mut list = vec![vec![]; matrix_len];

    for i in 0..matrix_len {
        for j in 0..matrix_len {
            if matrix[i][j] {
                list[i].push(j);
            }
        }
    }
    list
}

fn dfs(graph: &[Vec<usize>], visited: &mut [bool], vertice: usize, component: &mut Vec<usize>) {
    visited[vertice] = true;
    component.push(vertice);

    for &v in &graph[vertice] {
        if !visited[v] {
            dfs(graph, visited, v, component);
        }
    }
}
