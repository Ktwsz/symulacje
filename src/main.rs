use symulacje::edit_grid_view::EditGrid;

fn main() -> eframe::Result {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1800.0, 1200.0])
            .with_min_inner_size([1800.0, 1200.0]),
        ..Default::default()
    };
    eframe::run_native(
        "MSD",
        native_options,
        Box::new(|cc| Ok(Box::new(EditGrid::new(cc)))),
    )
}
