//! Native Rune desktop controller for the embedded MiniMoon Media Server.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod backend;
mod messages;
mod state;
mod view;

use anyhow::{bail, Context, Result};
use minimoon_media_server::library::LibraryOptions;
use minimoon_media_server::settings::default_data_dir;
use minimoon_media_server::ServerOptions;
use minimoon_media_server_gui_types::desktop::display_path;
use rune::{App, AppSpec, ColorScheme};
use state::State;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::mpsc;
use tracing_subscriber::filter::LevelFilter;

const USAGE: &str = "usage: minimoon-media-server-rune [--data-dir <dir>] [--port <port>]";

fn options() -> Result<(PathBuf, ServerOptions)> {
    let mut data_dir = None;
    let mut port = None;
    let mut args = rune::extra_args().iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--data-dir" => data_dir = Some(PathBuf::from(args.next().context(USAGE)?)),
            "--port" => port = Some(args.next().context(USAGE)?.parse().context(USAGE)?),
            "-AppleLanguages" => {
                let _ = args.next();
            }
            arg if arg.starts_with("-psn_") => {}
            _ => bail!("unknown argument {arg}\n\n{USAGE}"),
        }
    }
    let dir = data_dir.map_or_else(default_data_dir, Ok)?;
    let mut options = ServerOptions::new(LibraryOptions::new(&dir));
    if let Some(port) = port {
        options.port = port;
    }
    Ok((dir, options))
}

fn main() -> Result<()> {
    rune::prewarm_gpu();
    let (data_dir, options) = options()?;
    use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(
            tracing_subscriber::filter::Targets::new()
                .with_default(LevelFilter::WARN)
                .with_target("lofty", LevelFilter::ERROR)
                .with_target("mdns_sd", LevelFilter::ERROR),
        )
        .init();

    let (commands, receiver) = mpsc::unbounded_channel();
    let main_commands = commands.clone();
    let data_path = display_path(&data_dir).display().to_string();
    let spec = AppSpec {
        poll: Some(state::poll),
        #[cfg(feature = "tooling")]
        scenes: view::SCENES,
        min_size: Some((620.0, 150.0)),
        ..AppSpec::new(
            messages::app_name(),
            (760.0, 640.0),
            State::default,
            view::view,
        )
    };
    rune::set_app_id("com.plastaq.minimoon-media-server");
    let app = App::new(spec)
        .color_scheme(ColorScheme::System)
        .on_quit_cleanup(Duration::from_secs(15), |s, cleanup, _| s.shutdown(cleanup));
    let handle = app.handle();
    let mut worker = Some((options, data_dir, receiver));
    let join = Arc::new(Mutex::new(None));
    let worker_join = Arc::clone(&join);
    app.init(move || {
        let mut state = State::new(data_path, Some(commands));
        state.native_window = !rune::is_headless();
        state
    })
    .on_ready(move |window| {
        let Some((options, dir, receiver)) = worker.take() else {
            return;
        };
        let app = handle.clone();
        let window = window.clone();
        let thread = std::thread::spawn(move || match tokio::runtime::Runtime::new() {
            Ok(runtime) => runtime.block_on(backend::serve(options, dir, receiver, app, window)),
            Err(error) => app.update(move |s, _| {
                s.status.phase = minimoon_media_server_gui_types::StatusPhase::Failed;
                s.status.error = Some(error.to_string());
            }),
        });
        *worker_join.lock().unwrap() = Some(thread);
        if !cfg!(debug_assertions) {
            handle.update(|s, _| s.check_updates(false));
        }
    })
    .run();
    // Also cover platforms where closing the last window simply returns from run().
    let _ = main_commands.send(backend::Command::Shutdown(None));
    if let Some(thread) = join.lock().unwrap().take() {
        thread
            .join()
            .map_err(|_| anyhow::anyhow!("server worker panicked"))?;
    }
    Ok(())
}
