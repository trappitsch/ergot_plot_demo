use std::sync::mpsc;

use eframe::egui;
use egui_plot::{Line, Plot, PlotPoints};

use crate::datastream::run_stream;

pub struct PlotDemoApp {
    data: Vec<[f64; 2]>,
    rx: mpsc::Receiver<[f64; 2]>,
}

impl PlotDemoApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let (tx, rx) = mpsc::channel();
        let tx = tx.clone();
        let ctx = cc.egui_ctx.clone();
        run_stream(ctx, tx);
        Self { data: vec![], rx }
    }
}

impl eframe::App for PlotDemoApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("ergot streaming data demo!");

            // Handles the data vector... kind of ugly as we extend a vector. Too slow in the end?
            if let Ok(dt) = self.rx.try_recv() {
                self.data.push(dt);
                let plt_pnts = PlotPoints::new(self.data.clone());
                let line = Line::new("sin", plt_pnts);

                Plot::new("my_plot")
                    .view_aspect(2.0)
                    .show(ui, |plot_ui| plot_ui.line(line));
            };
        });
    }
}
