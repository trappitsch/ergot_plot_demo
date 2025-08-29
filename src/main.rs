use ergot_plot_demo::PlotDemoApp;

#[tokio::main]
async fn main() {
    let native_options = eframe::NativeOptions::default();
    eframe::run_native(
        "My egui App",
        native_options,
        Box::new(|cc| Ok(Box::new(PlotDemoApp::new(cc)))),
    )
    .unwrap();
}
