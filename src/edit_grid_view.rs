use crate::{
    common::{Cell, Grid, draw_to_canvas},
    result_view::ResultView,
    simulation_view::SimulationView,
};

use std::{
    fs::OpenOptions,
    io::{Read, Write},
    sync::{Arc, Mutex},
};

use egui::{Frame, Sense, Ui};

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(default)]
pub struct EditGrid {
    grid_width: usize,
    grid_height: usize,
    lines: Grid,

    agent_count: usize,
    max_iter: usize,

    grid_name: String,

    #[serde(skip)]
    paint_cell: Cell,

    #[serde(skip)]
    simulation_result: Arc<Mutex<Option<SimulationView>>>,

    #[serde(skip)]
    result_view: Arc<Mutex<Option<ResultView>>>,
}

impl Default for EditGrid {
    fn default() -> Self {
        Self {
            grid_width: 100,
            grid_height: 100,
            lines: vec![vec![Default::default(); 100]; 100],
            agent_count: 100,
            max_iter: 10_000,
            grid_name: String::from("Test"),
            paint_cell: Default::default(),
            simulation_result: Arc::new(Mutex::new(None)),
            result_view: Arc::new(Mutex::new(None)),
        }
    }
}

impl EditGrid {
    /// Called once before the first frame.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // This is also where you can customize the look and feel of egui using
        // `cc.egui_ctx.set_visuals` and `cc.egui_ctx.set_fonts`.

        // Load previous app state (if any).
        // Note that you must enable the `persistence` feature for this to work.
        if let Some(storage) = cc.storage {
            eframe::get_value(storage, eframe::APP_KEY).unwrap_or_default()
        } else {
            Default::default()
        }
    }

    pub fn ui_content(&mut self, ui: &mut Ui) -> egui::Response {
        let (response, painter) =
            ui.allocate_painter(ui.available_size_before_wrap(), Sense::click_and_drag());

        let cell_width = response.rect.width() / (self.grid_width as f32);
        let cell_height = response.rect.height() / (self.grid_height as f32);

        if (response.clicked() || response.dragged())
            && let Some(pointer_pos) = response.ctx.input(|i| i.pointer.latest_pos())
        {
            let mut x = f32::floor(pointer_pos[0] / cell_width) as usize;
            let mut y = f32::floor(pointer_pos[1] / cell_height) as usize;

            x = usize::min(x, self.grid_width - 1);
            y = usize::min(y, self.grid_height - 1);

            self.lines[x][y] = self.paint_cell;
        }

        draw_to_canvas(&painter, &self.lines, cell_width, cell_height);

        response
    }

    pub fn resize_width(&mut self) {
        self.lines
            .resize(self.grid_width, vec![Default::default(); self.grid_height]);
    }

    pub fn resize_height(&mut self) {
        self.lines
            .iter_mut()
            .for_each(|row| row.resize(self.grid_height, Default::default()));
    }
}

impl eframe::App for EditGrid {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, self);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::right("tools")
            .min_size(300.0)
            .show_inside(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Width: ");
                    ui.add(
                        egui::DragValue::from_get_set(|val| {
                            if let Some(val) = val {
                                self.grid_width = f64::floor(val) as usize;
                                self.resize_width();
                            }
                            self.grid_width as f64
                        })
                        .range(1..=100),
                    );
                });
                ui.horizontal(|ui| {
                    ui.label("Height: ");
                    ui.add(
                        egui::DragValue::from_get_set(|val| {
                            if let Some(val) = val {
                                self.grid_height = f64::floor(val) as usize;
                                self.resize_height();
                            }
                            self.grid_height as f64
                        })
                        .range(1..=100),
                    );
                });
                ui.horizontal(|ui| {
                    ui.radio_value(&mut self.paint_cell, Cell::Empty, "Empty");
                    ui.radio_value(&mut self.paint_cell, Cell::Wall, "Wall");
                    ui.radio_value(&mut self.paint_cell, Cell::Exit, "Exit");
                });
                ui.add(egui::TextEdit::singleline(&mut self.grid_name));
                ui.horizontal(|ui| {
                    if ui.button("Save").clicked() {
                        let serialized = serde_json::to_string(&self).unwrap();
                        let mut file = OpenOptions::new()
                            .write(true)
                            .create(true)
                            .open(&self.grid_name)
                            .expect("file should open");
                        let _ = file.write(serialized.as_bytes());
                    }

                    if ui.button("Load").clicked() {
                        let mut file = OpenOptions::new()
                            .read(true)
                            .open(&self.grid_name)
                            .expect("file should open");
                        let mut serialized = String::new();
                        let _ = file.read_to_string(&mut serialized);
                        let deserialized: EditGrid = serde_json::from_str(&serialized).unwrap();
                        self.grid_width = deserialized.grid_width;
                        self.grid_height = deserialized.grid_height;
                        self.lines = deserialized.lines;
                        self.grid_name = deserialized.grid_name;
                    }
                });

                ui.horizontal(|ui| {
                    ui.label("Number of agents: ");
                    ui.add(egui::DragValue::new(&mut self.agent_count).range(1..=1_000_000));
                });

                ui.horizontal(|ui| {
                    ui.label("Max iterations: ");
                    ui.add(egui::DragValue::new(&mut self.max_iter).range(1..=1_000_000_000));
                });

                if ui.button("Run").clicked() {
                    *self.simulation_result.lock().unwrap() = Some(SimulationView::new(
                        &self.lines,
                        self.agent_count,
                        self.max_iter,
                    ));
                }
                if ui.button("Results").clicked() {
                    *self.result_view.lock().unwrap() = Some(ResultView::new(
                        &self.lines,
                        self.agent_count,
                        self.max_iter,
                    ));
                }
            });

        egui::CentralPanel::default().show_inside(ui, |ui| {
            Frame::canvas(ui.style()).show(ui, |ui| {
                self.ui_content(ui);
            });
        });

        if let Some(_) = *self.simulation_result.lock().unwrap() {
            let sim_result = Arc::clone(&self.simulation_result);
            ui.show_viewport_deferred(
                egui::ViewportId::from_hash_of("simulation-run"),
                egui::ViewportBuilder::default()
                    .with_inner_size([1800.0, 1200.0])
                    .with_min_inner_size([800.0, 600.0]),
                move |ui, class| {
                    if class == egui::ViewportClass::EmbeddedWindow {
                        return;
                    }

                    {
                        let mut guard = sim_result.lock().unwrap();
                        let sim_view = guard.as_mut().unwrap();

                        egui::Panel::right("tools")
                            .min_size(300.0)
                            .show_inside(ui, |ui| {
                                sim_view.ui_panel(ui);
                            });

                        egui::CentralPanel::default().show_inside(ui, |ui| {
                            Frame::canvas(ui.style()).show(ui, |ui| {
                                sim_view.ui_grid(ui);
                            });
                        });
                    }

                    if ui.input(|i| i.viewport().close_requested()) {
                        let _ = (*sim_result.lock().unwrap()).take();
                    }
                },
            );
        }

        if let Some(_) = *self.result_view.lock().unwrap() {
            let result_view = Arc::clone(&self.result_view);
            ui.show_viewport_deferred(
                egui::ViewportId::from_hash_of("simulation-run"),
                egui::ViewportBuilder::default()
                    .with_inner_size([1800.0, 1200.0])
                    .with_min_inner_size([800.0, 600.0]),
                move |ui, class| {
                    if class == egui::ViewportClass::EmbeddedWindow {
                        return;
                    }

                    {
                        let mut guard = result_view.lock().unwrap();
                        let view = guard.as_mut().unwrap();

                        egui::Panel::right("tools")
                            .min_size(300.0)
                            .show_inside(ui, |ui| {
                                view.ui_panel(ui);
                            });

                        egui::CentralPanel::default().show_inside(ui, |ui| {
                            Frame::canvas(ui.style()).show(ui, |ui| {
                                view.ui_grid(ui);
                            });
                        });
                    }

                    if ui.input(|i| i.viewport().close_requested()) {
                        let _ = (*result_view.lock().unwrap()).take();
                    }
                },
            );
        }
    }
}
