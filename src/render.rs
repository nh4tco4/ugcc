pub mod canvas {
    use crate::models::{
        graph::{Graph, VertexKey},
        layout::Layout,
    };
    use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Stroke, Theme, Vec2};
    use nalgebra::Vector2;

    #[derive(Default)]
    pub struct GraphCanvas {
        pub pan: Vec2,
        pub zoom: f32,
    }

    impl GraphCanvas {
        pub fn new() -> Self {
            Self {
                pan: Vec2::ZERO,
                zoom: 0.75,
            }
        }

        pub fn handle_input(&mut self, response: &egui::Response) {
            if response.dragged_by(egui::PointerButton::Primary) {
                self.pan += response.drag_delta();
            }

            let zoom_delta = response.ctx.input(|i| i.zoom_delta());
            if zoom_delta != 1.0 && response.hover_pos().is_some() {
                let cursor_pos = response.hover_pos().unwrap();
                let center = response.rect.center();

                let old_zoom = self.zoom;
                let factor = (zoom_delta - 1.0) * 0.25;
                let new_zoom = (old_zoom * (1.0 + factor)).clamp(0.1, 6.0);

                let world_under_cursor = Vector2::new(
                    (cursor_pos.x - center.x - self.pan.x) / old_zoom,
                    (cursor_pos.y - center.y - self.pan.y) / old_zoom,
                );

                self.zoom = new_zoom;

                self.pan = Vec2::new(
                    cursor_pos.x - center.x - world_under_cursor.x * self.zoom,
                    cursor_pos.y - center.y - world_under_cursor.y * self.zoom,
                );
            }
        }
    }

    use std::collections::HashMap;

    pub fn draw_animated_graph(
        painter: &Painter,
        rect: Rect,
        graph: &Graph,
        current_layout: &Layout<VertexKey>,
        target_layout: Option<&Layout<VertexKey>>,
        animation_progress: f32,
        canvas: &GraphCanvas,
        title: Option<&str>,
        vertex_colors: Option<&HashMap<VertexKey, Color32>>,
    ) {
        let center = rect.center();

        if let Some(title) = title {
            painter.text(
                rect.min + Vec2::new(12., 12.),
                Align2::LEFT_TOP,
                title,
                FontId::proportional(16.0),
                Color32::BLACK,
            );
        }

        for (_, edge) in graph.edges.iter() {
            let pos1 = current_layout
                .get_pos(edge.source)
                .copied()
                .unwrap_or_default();
            let pos2 = current_layout
                .get_pos(edge.target)
                .copied()
                .unwrap_or_default();

            let screen1 = world_to_screen(pos1, center, canvas);
            let screen2 = world_to_screen(pos2, center, canvas);

            painter.line_segment(
                [screen1, screen2],
                Stroke::new(1.8, Color32::from_gray(100)),
            );
        }

        for (key, vertex) in graph.vertices.iter() {
            let mut pos = current_layout.get_pos(key).copied().unwrap_or_default();

            if let Some(target) = target_layout {
                if let Some(&tpos) = target.get_pos(key) {
                    pos = pos.lerp(&tpos, animation_progress);
                }
            }

            let screen_pos = world_to_screen(pos, center, canvas);

            let base_color = Color32::from_rgb(70, 130, 180);
            let fill_color = vertex_colors
                .and_then(|m| m.get(&key).copied())
                .unwrap_or(base_color);

            painter.circle_filled(screen_pos, 8.5, fill_color);

            let is_dark_mode = painter.ctx().theme() == Theme::Dark;
            let text_color = if is_dark_mode {
                Color32::WHITE
            } else {
                Color32::BLACK
            };

            painter.text(
                screen_pos + Vec2::new(0.0, -19.0),
                Align2::CENTER_BOTTOM,
                vertex.original_index.to_string(),
                FontId::proportional(13.0),
                text_color,
            );
        }
    }

    fn world_to_screen(world: Vector2<f32>, center: Pos2, canvas: &GraphCanvas) -> Pos2 {
        Pos2::new(
            center.x + world.x * canvas.zoom + canvas.pan.x,
            center.y + world.y * canvas.zoom + canvas.pan.y,
        )
    }
}

pub mod graph_input {
    use std::collections::HashMap;

    use super::canvas::{GraphCanvas, draw_animated_graph};
    use crate::models::{
        fdg::ForceDirected,
        graph::{Graph, VertexKey},
    };
    use egui::{Align2, CentralPanel, Color32, FontId, Ui, Vec2};

    pub struct GraphInputPage {
        pub size_input_buffer: String,
        pub matrix_size: usize,
        pub matrix: Vec<Vec<bool>>,

        pub live_graph: Option<Graph>,
        pub fdg: Option<ForceDirected>,
        pub live_canvas: GraphCanvas,

        pub animation_progress: f32,
        last_update_time: f64,
        needs_layout_update: bool,

        pub component_assignment: Option<HashMap<VertexKey, usize>>,
        pub component_colors: Vec<egui::Color32>,
    }

    impl GraphInputPage {
        pub fn new(initial_size: usize) -> Self {
            Self {
                size_input_buffer: initial_size.to_string(),
                matrix_size: initial_size,
                matrix: vec![vec![false; initial_size]; initial_size],
                live_graph: None,
                fdg: None,
                live_canvas: GraphCanvas::new(),
                animation_progress: 1.0,
                last_update_time: 0.0,
                needs_layout_update: false,
                component_assignment: None,
                component_colors: vec![],
            }
        }

        pub fn change_size(&mut self, new_size: usize) {
            self.matrix = vec![vec![false; new_size]; new_size];
            self.matrix_size = new_size;
            self.size_input_buffer = new_size.to_string();
            self.update_live_graph();
        }

        pub fn toggle_edge(&mut self, i: usize, j: usize) {
            let new_val = !self.matrix[i][j];
            self.matrix[i][j] = new_val;
            if i != j {
                self.matrix[j][i] = new_val;
            }
            self.update_live_graph();
        }

        pub fn update_live_graph(&mut self) {
            let new_graph = Graph::from_adjacency_matrix(self.matrix.clone(), false);

            match &mut self.fdg {
                Some(fdg) if fdg.graph.vertices.len() == new_graph.vertices.len() => {
                    fdg.graph = new_graph.clone();
                    self.live_graph = Some(new_graph);
                    self.needs_layout_update = true;
                }
                _ => {
                    let mut new_fdg = ForceDirected::new(new_graph.clone(), 0.96);
                    new_fdg.max_iter = 400;

                    if let (Some(old_fdg), Some(old_graph)) = (&self.fdg, &self.live_graph) {
                        let old_index_to_key: HashMap<usize, VertexKey> = old_graph
                            .vertices
                            .iter()
                            .map(|(k, v)| (v.original_index, k))
                            .collect();

                        for (new_key, vertex) in new_graph.vertices.iter() {
                            if let Some(&old_key) = old_index_to_key.get(&vertex.original_index) {
                                if let Some(pos) = old_fdg.layout.get_pos(old_key).copied() {
                                    new_fdg.layout.set_pos(new_key, pos);
                                }
                            }
                        }
                    }

                    self.fdg = Some(new_fdg);
                    self.live_graph = Some(new_graph);
                    self.needs_layout_update = true;
                }
            }

            self.animation_progress = 0.0;
            self.last_update_time = 0.0;
        }

        pub fn step_simulation(&mut self, steps: usize) {
            if let Some(fdg) = &mut self.fdg {
                let original_max_iter = fdg.max_iter;
                fdg.max_iter = steps;

                fdg.run();

                fdg.max_iter = original_max_iter;
                self.needs_layout_update = false;

                self.animation_progress = 0.0;
                self.last_update_time = 0.0;
            }
        }

        pub fn compute_components(&mut self) {
            if let Some(graph) = &self.live_graph {
                let components = graph.find_components();

                eprintln!("🔍 Найдено компонент: {}", components.len());
                for (idx, comp) in components.iter().enumerate() {
                    eprintln!("   Компонента #{}: {:?} вершин", idx, comp.len());
                }

                let mut assignment = HashMap::with_capacity(graph.vertices.len());
                for (comp_idx, comp_vertices) in components.iter().enumerate() {
                    for &vkey in comp_vertices {
                        assignment.insert(vkey, comp_idx);
                    }
                }

                self.component_assignment = Some(assignment);

                // Всегда перегенерируем палитру при изменении количества компонент
                if self.component_colors.len() != components.len() {
                    eprintln!("🎨 Генерация палитры: {} цветов", components.len());
                    self.component_colors = self.generate_palette(components.len());
                    for (i, color) in self.component_colors.iter().enumerate() {
                        eprintln!("   Цвет #{}: {:?}", i, color);
                    }
                }
            }
        }

        pub fn clear_components(&mut self) {
            self.component_assignment = None;
        }

        pub fn is_showing_components(&self) -> bool {
            self.component_assignment.is_some()
        }

        fn hsl_to_rgb(h: f32, s: f32, l: f32) -> (u8, u8, u8) {
            let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
            let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
            let m = l - c / 2.0;

            let (r, g, b) = match h as i32 {
                0..=59 => (c, x, 0.0),
                60..=119 => (x, c, 0.0),
                120..=179 => (0.0, c, x),
                180..=239 => (0.0, x, c),
                240..=299 => (x, 0.0, c),
                _ => (c, 0.0, x),
            };

            (
                ((r + m) * 255.0) as u8,
                ((g + m) * 255.0) as u8,
                ((b + m) * 255.0) as u8,
            )
        }

        fn generate_palette(&self, count: usize) -> Vec<egui::Color32> {
            (0..count)
                .map(|i| {
                    let hue = (i as f32 * 360.0) / count.max(1) as f32;
                    let (r, g, b) = Self::hsl_to_rgb(hue, 0.7, 0.5);
                    egui::Color32::from_rgb(r, g, b)
                })
                .collect()
        }

        pub fn get_vertex_color(&self, key: VertexKey, default: egui::Color32) -> egui::Color32 {
            if let (Some(_), Some(color_idx)) = (
                &self.component_assignment,
                self.component_assignment.as_ref().and_then(|a| a.get(&key)),
            ) {
                self.component_colors
                    .get(*color_idx)
                    .copied()
                    .unwrap_or(default)
            } else {
                default
            }
        }
    }

    pub fn render_graph_input(page: &mut GraphInputPage, ui: &mut Ui) {
        CentralPanel::default().show_inside(ui, |ui| {
            ui.heading("Ввод матрицы смежности");

            let canvas_height = ui.available_height();
            let canvas_size = Vec2::new(ui.available_width(), canvas_height);

            let (response, painter) =
                ui.allocate_painter(canvas_size, egui::Sense::click_and_drag());

            page.live_canvas.handle_input(&response);

            if let (Some(graph), Some(fdg)) = (&page.live_graph, &page.fdg) {
                let vertex_colors: Option<HashMap<VertexKey, Color32>> = if page
                    .is_showing_components()
                {
                    let mut map =
                        HashMap::with_capacity(page.live_graph.as_ref().unwrap().vertices.len());
                    for (&key, &comp_idx) in page.component_assignment.as_ref().unwrap().iter() {
                        if let Some(color) = page.component_colors.get(comp_idx) {
                            map.insert(key, *color);
                        }
                    }
                    Some(map)
                } else {
                    None
                };

                draw_animated_graph(
                    &painter,
                    response.rect,
                    graph,
                    &fdg.layout,
                    None,
                    page.animation_progress,
                    &page.live_canvas,
                    Some("Live Preview"),
                    vertex_colors.as_ref(),
                );
            } else {
                painter.text(
                    response.rect.center(),
                    Align2::CENTER_CENTER,
                    "Заполняйте матрицу — граф будет появляться здесь",
                    FontId::proportional(18.0),
                    Color32::GRAY,
                );
            }

            egui::Window::new("Матрица смежности")
                .default_pos([ui.available_width() * 0.66, 100.0])
                .default_size([420.0, 480.0])
                .resizable(true)
                .collapsible(false)
                .show(ui.ctx(), |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Размер:");
                        let resp = ui.text_edit_singleline(&mut page.size_input_buffer);
                        if resp.changed() {
                            if let Ok(n) = page.size_input_buffer.trim().parse::<usize>() {
                                if (1..=40).contains(&n) && n != page.matrix_size {
                                    page.change_size(n);
                                }
                            }
                        }
                    });

                    ui.separator();
                    render_matrix_grid(ui, page);
                    ui.separator();

                    ui.horizontal(|ui| {
                        if !page.is_showing_components() {
                            if ui.button("🔍 Найти компоненты связности").clicked()
                            {
                                page.compute_components();
                            }
                        } else {
                            if ui.button("🔙 Сбросить раскраску").clicked() {
                                page.clear_components();
                            }
                            ui.label("✓ Компоненты выделены цветом");
                        }
                        if ui.button("Очистить").clicked() {
                            page.matrix = vec![vec![false; page.matrix_size]; page.matrix_size];
                            page.update_live_graph();
                        }
                    });

                    // if page.is_showing_components() {
                    //     ui.group(|ui| {
                    //         ui.label("Компоненты связности:");
                    //         ui.horizontal_wrapped(|ui| {
                    //             if let Some(assignment) = &page.component_assignment {
                    //                 let mut seen = std::collections::HashSet::new();
                    //                 for (&vkey, &comp_idx) in assignment.iter() {
                    //                     if seen.insert(comp_idx) {
                    //                         let color = page
                    //                             .component_colors
                    //                             .get(comp_idx)
                    //                             .copied()
                    //                             .unwrap_or(egui::Color32::GRAY);
                    //                         ui.color_edit_button_srgba(color);
                    //                         ui.label(format!("#{}", comp_idx + 1));
                    //                     }
                    //                 }
                    //             }
                    //         });
                    //     });
                    // }
                });
        });

        if let Some(fdg) = &mut page.fdg {
            fdg.step();
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(16));
        }

        update_animation(page, ui);
    }

    fn render_matrix_grid(ui: &mut Ui, page: &mut GraphInputPage) {
        let size = page.matrix_size;

        let old_spacing = ui.style().spacing.item_spacing;
        ui.style_mut().spacing.item_spacing = egui::Vec2::new(4.0, 4.0);

        egui::Grid::new("adj_matrix_grid")
            .num_columns(size + 1)
            .spacing(egui::Vec2::new(8.0, 4.0))
            .show(ui, |ui| {
                ui.label("");
                for j in 0..size {
                    ui.label(format!("{:2}", j));
                }
                ui.end_row();

                for i in 0..size {
                    ui.label(format!("{:2}", i));

                    for j in 0..size {
                        let mut checked = page.matrix[i][j];

                        if ui.checkbox(&mut checked, "").changed() {
                            page.toggle_edge(i, j);
                        }
                    }
                    ui.end_row();
                }
            });

        ui.style_mut().spacing.item_spacing = old_spacing;
    }

    fn update_animation(page: &mut GraphInputPage, ui: &Ui) {
        let current_time = ui.ctx().input(|i| i.time);

        if page.animation_progress < 1.0 {
            let delta = (current_time - page.last_update_time) as f32;
            page.animation_progress = (page.animation_progress + delta * 4.0).min(1.0);
            page.last_update_time = current_time;

            ui.ctx().request_repaint();
        } else {
            page.last_update_time = current_time;
        }
    }
}
