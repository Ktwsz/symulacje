use egui::{Sense, Ui};

use crate::{
    common::{Cell, Grid, draw_to_canvas},
    simulation::{SimulationGrid, SimulationSteps},
};

pub struct SimulationView {
    grid: Grid,
    steps: SimulationSteps,
    agents_positions: Vec<Vec<(usize, usize, Cell)>>,

    current_iter: usize,
    max_iter: usize,

    animation_time: Option<f64>,
}

impl SimulationView {
    pub fn new(grid: &Grid, agent_count: usize, max_iter: usize) -> Self {
        let mut simulation = SimulationGrid::from_grid(grid, agent_count);
        let mut grid = grid.clone();
        let mut agents_positions = vec![vec![(0, 0, Cell::Agent(None)); simulation.agents.len()]];

        for (i, a) in simulation.agents.iter().enumerate() {
            grid[a.x][a.y] = Cell::Agent(None);
            agents_positions[0][i] = (a.x, a.y, Cell::Agent(None));
        }

        Self {
            grid,
            agents_positions,
            steps: simulation.run(max_iter).steps,
            current_iter: 0,
            max_iter,
            animation_time: None,
        }
    }

    pub fn ui_grid(&mut self, ui: &mut Ui) -> egui::Response {
        let (response, painter) =
            ui.allocate_painter(ui.available_size_before_wrap(), Sense::empty());

        let cell_width = response.rect.width() / (self.grid.len() as f32);
        let cell_height = response.rect.height() / (self.grid.first().unwrap().len() as f32);

        if let Some(mut old_time) = self.animation_time {
            let new_time = ui.input(|i| i.time);

            old_time += 1.0 / 20.0;
            while old_time < new_time {
                self.current_iter += 1;
                self.apply_step_forward();

                self.animation_time = Some(old_time);
                old_time += 1.0 / 20.0;
            }

            ui.request_repaint();
        }

        draw_to_canvas(&painter, &self.grid, cell_width, cell_height);

        response
    }

    pub fn ui_panel(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            if !self.is_animation_playing() {
                if ui.button("first").clicked() {
                    let prev_iter = self.current_iter;
                    self.current_iter = 0;
                    self.apply_step_backward(prev_iter);
                }

                if ui.button("previous").clicked() {
                    if self.current_iter > 0 {
                        self.current_iter -= 1;
                        self.apply_step_backward(self.current_iter + 1);
                    }
                }

                if ui.button("play").clicked() {
                    self.animation_time = Some(ui.input(|i| i.time));
                }

                if ui.button("next").clicked() {
                    if self.current_iter < self.max_iter {
                        self.current_iter += 1;
                        self.apply_step_forward();
                    }
                }

                if ui.button("last").clicked() {
                    for _ in self.current_iter..self.max_iter {
                        self.current_iter += 1;
                        self.apply_step_forward();
                    }
                }
            } else {
                if ui.button("stop").clicked() {
                    self.animation_time = None;
                }
            }
        });
    }

    fn is_animation_playing(&self) -> bool {
        self.animation_time.is_some()
    }

    fn apply_step_backward(&mut self, prev_iter: usize) {
        for &(x, y, _) in &self.agents_positions[prev_iter] {
            if self.grid[x][y] != Cell::Exit {
                self.grid[x][y] = Cell::Empty;
            }
        }

        for &(x, y, cell) in &self.agents_positions[self.current_iter] {
            if self.grid[x][y] != Cell::Exit {
                self.grid[x][y] = cell;
            }
        }
    }

    fn apply_step_forward(&mut self) {
        if self.current_iter == self.agents_positions.len() {
            self.agents_positions
                .push(self.agents_positions.last().unwrap().clone());
        }

        let current_steps = self
            .steps
            .iter()
            .filter_map(|&(i, id, x, y, cell)| {
                if i == self.current_iter {
                    Some((id, x, y, cell))
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();

        for &(id, _, _, _) in &current_steps {
            let (x, y, _) = self.agents_positions[self.current_iter - 1][id];
            self.grid[x][y] = Cell::Empty;
        }

        for (id, x, y, cell) in current_steps {
            self.agents_positions[self.current_iter][id] = (x, y, cell);
            if self.grid[x][y] != Cell::Exit {
                self.grid[x][y] = cell;
            }
        }
    }
}
