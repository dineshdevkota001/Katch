#![allow(dead_code)]

mod application;
mod attempt_gate;
mod backend_debug;
mod bounded_file;
mod caption_intake;
mod content_range;
mod cookies;
mod dash_subtitle;
mod dash_subtitle_stpp;
mod direct_resource_intake;
mod download;
mod download_cli;
mod download_fetch;
mod download_intake;
mod download_net;
mod download_pieces;
mod download_rate;
mod download_row;
mod download_store;
mod engine_msg;
mod event_nonce;
mod extension_server;
mod file_names;
mod gallery_argv;
mod gallery_card;
#[cfg(test)]
mod gallery_integration_tests;
mod gallery_probe;
mod gallery_progress;
mod gallery_runner;
mod gallery_tools;
mod inline_gallery;
mod install_help;
mod install_progress;
mod live_capture_state;
mod manifest;
mod manifest_destination;
mod manifest_intake;
mod manifest_plan;
mod manifest_publish;
mod manifest_recovery;
mod manifest_runner;
mod manifest_types;
mod manifest_writer;
mod media_types;
mod mp4_reader;
mod net_types;
mod qt_bridge;
mod referrer;
mod runtime;
mod settings;
mod staged_file;
mod subprocess_proxy;
mod ui_exec;
mod ui_logic;
mod update_cache;
mod video;
mod video_argv;
mod video_cache;
mod video_plan;
mod video_playlist_cache;
mod video_prefs;
mod video_probe;
mod video_progress;
mod video_quality;
mod video_runner;
mod video_spawn;
mod video_staging;
mod video_tools;
mod video_types;
mod window;
#[cfg(test)]
mod window_tests;
mod xdg;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QUrl};

pub const APP_ID: &str = "com.dineshdevkota001.katch";

fn init_locale() {
    let compiled = env!("KATCH_LOCALEDIR").to_string();
    let dir = std::env::var("KATCH_LOCALEDIR")
        .ok()
        .into_iter()
        .chain(["/app/share/locale".to_string(), compiled])
        .find(|d| std::path::Path::new(d).exists())
        .unwrap_or_default();
    gettextrs::bindtextdomain("katch", dir).ok();
    gettextrs::textdomain("katch").ok();
}

fn main() {
    tracing_subscriber::fmt::init();
    backend_debug::init();
    init_locale();

    if !crate::settings::AppSettings::new()
        .impersonate_browser()
        .is_empty()
        && let Ok(libs) = video_tools::resolve_libraries()
    {
        let bin = libs.youtube;
        runtime::tokio_rt().spawn(async move {
            video_tools::ytdlp_supports_impersonation(&bin).await;
        });
    }
    runtime::tokio_rt().spawn(async {
        if let Ok(Ok(bin)) = runtime::tokio_rt()
            .spawn_blocking(video_tools::resolve_ytdlp)
            .await
        {
            let _ = video_tools::ensure_ytdlp_version(&bin).await;
        }
    });
    runtime::tokio_rt().spawn(async {
        video_tools::prewarm_deno_probe().await;
    });

    let args: Vec<String> = std::env::args().skip(1).collect();
    application::start();
    application::open_arguments(args);

    let mut app = QGuiApplication::new();
    let mut engine = QQmlApplicationEngine::new();
    if let Some(engine) = engine.as_mut() {
        engine.load(&QUrl::from(
            "qrc:/qt/qml/com/dineshdevkota001/katch/qml/Main.qml",
        ));
    }
    if let Some(app) = app.as_mut() {
        app.exec();
    }
}
