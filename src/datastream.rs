use std::{sync::mpsc, time::Duration};

use eframe::egui;

/// Spawns a tokio task that simulates fetching data from an external source.
pub fn run_stream(ctx: egui::Context, tx: mpsc::Sender<[f64; 2]>) {
    tokio::spawn(async move {
        for i in 0..5000 {
            fetch_data(i, ctx.clone(), tx.clone()).await;
        }
    });
}

/// Simulates fetching the data from an external source as an async operation.
///
/// Instead of awaiting a few milliseconds for the next datapoint, this would probably wait for the
/// data from ergot.
async fn fetch_data(it: i32, ctx: egui::Context, tx: mpsc::Sender<[f64; 2]>) {
    let x = 0.01 * it as f64;
    let y = x.sin();
    tx.send([x, y]).expect("Receiver dropped...");
    ctx.request_repaint();
    tokio::time::sleep(Duration::from_millis(5)).await;
}
