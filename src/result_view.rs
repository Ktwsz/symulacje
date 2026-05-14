use egui::{Sense, Ui};

use crate::{
    common::{Grid, draw_to_canvas_greyscale},
    simulation::SimulationGrid,
};

pub struct ResultView {
    time: f64,
    evacuated_agents: f64,
    immobilized_agents: f64,
    congestion: Vec<Vec<f64>>,
}

impl ResultView {
    pub fn new(grid: &Grid, agent_count: usize, max_iter: usize) -> Self {
        let mut final_congestion = vec![vec![0.0; grid.first().unwrap().len()]; grid.len()];
        let mut final_time = 0.0;
        let mut final_evacuated_agents = 0.0;
        let mut final_immobilized_agents = 0.0;
        let mut simulation = SimulationGrid::from_grid(grid, agent_count);
        for _ in 0..10 {
            let results = simulation.run(max_iter);

            final_time += results.time as f64;
            final_evacuated_agents += results.evacuated_agents as f64;
            final_immobilized_agents += results.immobilized_agents as f64;

            for (x, row) in simulation.congestion.iter().enumerate() {
                for (y, cell) in row.iter().enumerate() {
                    final_congestion[x][y] += *cell;
                }
            }
        }

        divide_by_10(&mut final_congestion);

        Self {
            time: final_time / 10.0,
            evacuated_agents: final_evacuated_agents / 10.0,
            immobilized_agents: final_immobilized_agents / 10.0,
            congestion: final_congestion,
        }
    }

    pub fn ui_grid(&mut self, ui: &mut Ui) -> egui::Response {
        let (response, painter) =
            ui.allocate_painter(ui.available_size_before_wrap(), Sense::empty());

        let cell_width = response.rect.width() / (self.congestion.len() as f32);
        let cell_height = response.rect.height() / (self.congestion.first().unwrap().len() as f32);

        draw_to_canvas_greyscale(&painter, &self.congestion, cell_width, cell_height);

        response
    }

    pub fn ui_panel(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label(format!("Evacuation time: {}", self.time));
            ui.label(format!("Agents evacuated: {}", self.evacuated_agents));
            ui.label(format!("Immobilized agents: {}", self.immobilized_agents));
        });
    }
}

fn divide_by_10(congestion: &mut Vec<Vec<f64>>) {
    for row in congestion {
        for cell in row {
            *cell /= 10.0;
        }
    }
}
