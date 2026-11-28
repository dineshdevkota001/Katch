use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    println!("cargo:rerun-if-env-changed=KATCH_PREFIX");
    CxxQtBuilder::new()
        .qml_module(QmlModule {
            uri: "com.dineshdevkota001.katch",
            rust_files: &["src/qt_bridge.rs"],
            qml_files: &[
                "qml/Main.qml",
                "qml/DownloadsPage.qml",
                "qml/DownloadRow.qml",
                "qml/AddPage.qml",
                "qml/SettingsPage.qml",
            ],
            ..Default::default()
        })
        .build();
    let prefix = std::env::var("KATCH_PREFIX").unwrap_or_else(|_| "/usr".to_string());
    println!(
        "cargo:rustc-env=KATCH_LOCALEDIR={}/share/locale",
        prefix.trim_end_matches('/')
    );
}
