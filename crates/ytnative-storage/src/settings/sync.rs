//! History sync and the new-upload check interval.

use serde::{Deserialize, Serialize};

/// How signed-in history relates to this device's history.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HistorySync {
    /// Keep the account and device lists separate, without reporting plays.
    #[default]
    Separate,
    /// Combine the lists only in YTNative.
    Merged,
    /// Combine the lists and report started playback to the active account.
    SendToYoutube,
}

pub(super) fn default_alerts_every() -> u32 {
    15
}

/// The allowed check intervals; any other value clamps to the nearest.
pub fn clamp_alerts_every(minutes: u32) -> u32 {
    const CHOICES: [u32; 4] = [5, 15, 30, 60];
    CHOICES
        .iter()
        .min_by_key(|choice| (choice.abs_diff(minutes), std::cmp::Reverse(**choice)))
        .copied()
        .unwrap_or(15)
}
