#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // hide console window on Windows in release

mod data;

use eframe::egui;
use egui_plot::{AxisTransform, AxisTransforms, Legend, Plot, PlotPoint, PlotPoints, Points};

use crate::data::{ProcessedBenchmarkData, process_benchmark_data};

fn main() -> eframe::Result {
    simple_logger::init_with_level(log::Level::Info).unwrap();

    let buf = std::fs::read_to_string("input.json").unwrap();
    let data = process_benchmark_data(serde_json::from_str(&buf).unwrap());
    log::info!("Loaded struct {:?}", data);

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1000.0, 1000.0]),
        ..Default::default()
    };

    eframe::run_native(
        "My egui App with a plot",
        options,
        Box::new(|_cc| Ok(Box::new(MyApp { data }))),
    )
}

struct MyApp {
    data: ProcessedBenchmarkData,
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            Plot::new("My Plot")
                .legend(Legend::default())
                .axis_transforms(AxisTransforms {
                    horizontal: AxisTransform::Logarithmic(10.0),
                    vertical: AxisTransform::Logarithmic(10.0),
                })
                .enumerated_label_formatter(|nearest_point, point| {
                    nearest_point.map(|(name, index)| {
                        let mtx_name = &self.data.inputs[index].0;
                        let nnz = point.x;
                        let gflops = point.y / 1e9;
                        format!("{name}\n{mtx_name}\nnnz = {nnz:.0}\n{gflops:.2} GFLOPs",)
                    })
                })
                .x_axis_formatter(|mark, _| format!("{:e}", mark.value))
                .y_axis_formatter(|mark, _| format!("{:e}", mark.value))
                .x_axis_label("Nonzeros")
                .y_axis_label("FLOP/s")
                .show(ui, |plot_ui| {
                    self.data.data.iter().for_each(|(name, data)| {
                        plot_ui.points(
                            Points::new(
                                name,
                                PlotPoints::Owned(
                                    data.iter()
                                        .map(|entry| PlotPoint {
                                            x: entry.input.nonzeros as f64,
                                            y: entry.flops_per_second,
                                        })
                                        .collect(),
                                ),
                            )
                            .radius(3.0),
                        );
                    });
                });
            // Remember the position of the plot
        });
    }
}
