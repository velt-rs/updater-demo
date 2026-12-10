// Test app for Velt's updater: shows the running version and an update banner
// (check, download with progress, restart into the new version).
#![windows_subsystem = "windows"]

use velt::prelude::*;

static BALLAST: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/ballast.bin"));

/// What changed in this build – so a screenshot shows which version runs.
const WHATS_NEW: &str = "Installed by the Windows updater";

fn update_banner() -> Element {
    match update_status() {
        UpdateStatus::Idle => caption("Update check not started").test_id("status-idle"),
        UpdateStatus::Checking => caption("Checking for updates …").test_id("status-checking"),
        UpdateStatus::UpToDate { checked_at } => row()
            .gap(8.0)
            .items_center()
            .child(text(format!("Up to date (checked {checked_at} UTC)")).test_id("status-uptodate"))
            .child(button_outline("Check again").test_id("check-btn").on_click(|_| check_for_updates())),
        UpdateStatus::Available { version, notes, bundle_bytes, .. } => col()
            .gap(6.0)
            .child(
                row()
                    .gap(8.0)
                    .items_center()
                    .child(text(format!("Version {version} is available")).bold().test_id("status-available"))
                    .child(button_primary("Update").test_id("update-btn").on_click(|_| install_update())),
            )
            .child(caption(format!("{notes} – download {:.1} MB", bundle_bytes as f64 / 1e6))),
        UpdateStatus::Downloading { version, percent, done_bytes, total_bytes } => col()
            .gap(6.0)
            .child(
                text(format!(
                    "Downloading {version}: {percent} % ({:.1} of {:.1} MB)",
                    done_bytes as f64 / 1e6,
                    total_bytes as f64 / 1e6
                ))
                .test_id("status-downloading"),
            )
            .child(progress(percent as f32 / 100.0).w(320.0)),
        UpdateStatus::Verifying { version } => caption(format!("Verifying {version} …")).test_id("status-verifying"),
        UpdateStatus::ReadyToRestart { version, .. } => row()
            .gap(8.0)
            .items_center()
            .child(text(format!("Version {version} is ready")).bold().test_id("status-ready"))
            .child(button_primary("Restart").test_id("restart-btn").on_click(|_| relaunch_app())),
        UpdateStatus::Error(message) => col()
            .gap(6.0)
            .child(text(message).color(theme().destructive).test_id("status-error"))
            .child(button_outline("Check again").test_id("check-btn").on_click(|_| check_for_updates())),
    }
}

fn main() {
    let app = App::new(move |_cx| {
        col()
            .tw("w-full h-full bg-background items-center justify-center gap-4")
            .child(titlebar_spacer())
            .child(
                card()
                    .w(520.0)
                    .child(heading("Velt updater demo"))
                    .child(
                        text(format!("Running version {}", update_current_version()))
                            .font_size(28.0)
                            .bold()
                            .test_id("version"),
                    )
                    .child(caption(format!(
                        "What's new: {WHATS_NEW} · payload {} MB · Cargo version {}",
                        std::hint::black_box(BALLAST).len() >> 20,
                        env!("CARGO_PKG_VERSION")
                    )))
                    .child(update_banner()),
            )
    })
    .title("Velt Updater Demo")
    .size(760.0, 460.0);
    // Normally the feed comes from `velt bundle --update-url … --update-key …` (built in).
    // DEMO_AUTO_DOWNLOAD=1 uses the same values, but downloads updates without asking.
    let auto = std::env::var_os("DEMO_AUTO_DOWNLOAD").is_some_and(|v| v == "1");
    match velt::update::Config::embedded().filter(|_| auto) {
        Some(c) => app
            .updater(c.app_id, c.current_version, c.manifest_url, c.public_key.to_base64())
            .auto_download_updates(true)
            .run(),
        None => app.run(),
    }
}
