//! The shared palettes and the status line the theme setting shows.

use std::borrow::Cow;

use super::Catalog;

/// Adds the eight shared palettes to a normal launch, installed into the
/// themes folder as files on the first one.
pub fn enable_desktop_themes(catalog: &mut Catalog) {
    catalog.enable_desktop_themes(fastframe_theme::DesktopThemes {
        slug: "ytnative",
        // The shared library asks for these; it reads them only on a Linux
        // desktop this application does not follow.
        omarchy_template: fastframe_theme::omarchy::BASE_TEMPLATE,
        omarchy_previous_templates: &[],
        presets: true,
    });
}

/// The status line under the theme setting, empty when all is well.
pub fn catalog_status(catalog: &Catalog, selected: Option<&str>) -> Cow<'static, str> {
    use fastframe_theme::{Problem, Status};
    match catalog.status(selected) {
        None => Cow::Borrowed(""),
        Some(Status::Loading) => Cow::Borrowed("Loading palettes…"),
        Some(Status::SelectedUnavailable) => Cow::Borrowed(
            "The selected palette is unavailable; keeping the last usable appearance.",
        ),
        Some(Status::Problem(Problem::Unreadable)) => {
            Cow::Borrowed("The themes folder could not be read.")
        }
        Some(Status::Problem(Problem::TooManyEntries)) => {
            Cow::Borrowed("The themes folder has more than 512 entries.")
        }
        Some(Status::Problem(Problem::TooManyThemes)) => {
            Cow::Borrowed("Only the first 128 palettes in the folder are listed.")
        }
        Some(Status::Problem(_)) => Cow::Borrowed("The palettes could not be listed."),
    }
}
