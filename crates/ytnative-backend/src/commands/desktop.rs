use crate::{Context, Event};
use ytnative_core::model::Video;
use ytnative_i18n::Locale;

pub(super) async fn set_alerts_every(context: &Context, minutes: u32) {
    // Replace the timer: an abort is safe for a task that only
    // sleeps and sends.
    let mut guard = context.alerts_timer.lock().await;
    if let Some(timer) = guard.take() {
        timer.abort();
    }
    if minutes > 0 {
        let context = context.clone();
        *guard = Some(tokio::spawn(async move {
            // The first check comes soon after start, not only
            // after a full interval.
            tokio::time::sleep(std::time::Duration::from_secs(60)).await;
            context.send(Event::CheckAlerts);
            loop {
                tokio::time::sleep(std::time::Duration::from_secs(u64::from(minutes) * 60)).await;
                context.send(Event::CheckAlerts);
            }
        }));
    }
}

/// Shows a desktop notification. Blocking (D-Bus on Linux): call off the runtime.
pub(crate) fn show_notification(summary: &str, body: &str) -> bool {
    // macOS: without an application set, mac-notification-sys asks AppleScript
    // for the bundle id of an app named "use_default" before its first
    // notification, triggering a "Where is use_default?" prompt. Name ours once.
    #[cfg(target_os = "macos")]
    {
        static APPLICATION: std::sync::Once = std::sync::Once::new();
        APPLICATION.call_once(|| {
            if notify_rust::set_application("local.ytnative.YTNative").is_err() {
                log::warn!("could not name the notifying application");
            }
        });
    }
    notify_rust::Notification::new()
        .appname("YTNative")
        .summary(summary)
        .body(body)
        .icon("ytnative")
        .show()
        .is_ok()
}

pub(super) fn notify(videos: Vec<Video>, language: Locale) {
    // notify-rust's zbus backend blocks on D-Bus; off the runtime.
    tokio::task::spawn_blocking(move || {
        let (summary, body) = ytnative_logic::alerts::notify_text(&videos, language);
        if !show_notification(&summary, &body) {
            log::warn!("the desktop notification failed");
        }
    });
}
