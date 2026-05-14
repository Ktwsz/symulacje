use egui::{Color32, Painter, Pos2, Rect};

#[derive(serde::Deserialize, serde::Serialize, Copy, Clone, PartialEq)]
pub enum Distress {
    Accident,
    Hysteria(i32),
    Disorientation(i32),
}

#[derive(serde::Deserialize, serde::Serialize, Clone, Copy, PartialEq)]
pub enum Cell {
    Empty,
    Wall,
    Exit,
    Agent(Option<Distress>),
}

impl Default for Cell {
    fn default() -> Self {
        Self::Empty
    }
}

impl Into<Color32> for &Cell {
    fn into(self) -> Color32 {
        match self {
            Cell::Empty => Color32::from_rgb(0, 0, 0),
            Cell::Wall => Color32::from_rgb(255, 0, 0),
            Cell::Exit => Color32::from_rgb(0, 255, 0),
            Cell::Agent(None) => Color32::from_rgb(0, 255, 255),
            Cell::Agent(Some(Distress::Accident)) => Color32::from_rgb(255, 0, 255),
            Cell::Agent(Some(Distress::Hysteria(_))) => Color32::from_rgb(255, 255, 255),
            Cell::Agent(Some(Distress::Disorientation(_))) => Color32::from_rgb(255, 242, 0),
        }
    }
}

pub type Grid = Vec<Vec<Cell>>;

pub fn draw_to_canvas(painter: &Painter, grid: &Grid, cell_width: f32, cell_height: f32) {
    let mut shapes = Vec::new();
    for (x, row) in grid.iter().enumerate() {
        for (y, v) in row.iter().enumerate() {
            if *v != Cell::Empty {
                shapes.push(egui::Shape::rect_filled(
                    Rect::from_points(&[
                        Pos2::new(x as f32 * cell_width, y as f32 * cell_height),
                        Pos2::new((x + 1) as f32 * cell_width, y as f32 * cell_height),
                        Pos2::new((x + 1) as f32 * cell_width, (y + 1) as f32 * cell_height),
                        Pos2::new(x as f32 * cell_width, (y + 1) as f32 * cell_height),
                    ]),
                    0,
                    v,
                ));
            }
        }
    }

    painter.extend(shapes);
}

pub fn draw_to_canvas_greyscale(
    painter: &Painter,
    grid: &Vec<Vec<f64>>,
    cell_width: f32,
    cell_height: f32,
) {
    let mut shapes = Vec::new();
    for (x, row) in grid.iter().enumerate() {
        for (y, v) in row.iter().enumerate() {
            shapes.push(egui::Shape::rect_filled(
                Rect::from_points(&[
                    Pos2::new(x as f32 * cell_width, y as f32 * cell_height),
                    Pos2::new((x + 1) as f32 * cell_width, y as f32 * cell_height),
                    Pos2::new((x + 1) as f32 * cell_width, (y + 1) as f32 * cell_height),
                    Pos2::new(x as f32 * cell_width, (y + 1) as f32 * cell_height),
                ]),
                0,
                Color32::from_rgb(
                    f64::floor(256.0 * v) as u8,
                    f64::floor(256.0 * v) as u8,
                    f64::floor(256.0 * v) as u8,
                ),
            ));
        }
    }

    painter.extend(shapes);
}
