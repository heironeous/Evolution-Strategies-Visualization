use std::path::PathBuf;

use es_vis::functions::TestFunctionType;
use es_vis::gui::{AppLaunchOptions, EsVisApp};

fn parse_function(name: &str) -> Option<TestFunctionType> {
    let lower = name.to_lowercase();
    TestFunctionType::ALL.into_iter().find(|f| {
        f.id().to_lowercase() == lower || f.display_name().to_lowercase() == lower
    })
}

fn parse_cli_args() -> AppLaunchOptions {
    let mut opts = AppLaunchOptions::default();
    let mut args = std::env::args().skip(1);

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--screenshot" => {
                if let Some(p) = args.next() {
                    opts.screenshot_path = Some(PathBuf::from(p));
                }
            }
            "--function" => {
                if let Some(name) = args.next() {
                    opts.initial_function = parse_function(&name);
                }
            }
            "--generations" => {
                if let Some(n) = args.next().and_then(|s| s.parse::<usize>().ok()) {
                    opts.auto_run_generations = n;
                }
            }
            "--seed" => {
                if let Some(s) = args.next().and_then(|s| s.parse::<u64>().ok()) {
                    opts.fixed_seed = Some(s);
                }
            }
            _ => {}
        }
    }

    opts
}

fn main() -> eframe::Result<()> {
    let launch_opts = parse_cli_args();

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Evolutionary Strategies Visualizer")
            .with_inner_size([1280.0, 840.0])
            .with_min_inner_size([980.0, 680.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Evolutionary Strategies Visualizer",
        native_options,
        Box::new(move |cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::light());
            Ok(Box::new(EsVisApp::new(launch_opts)))
        }),
    )
}
