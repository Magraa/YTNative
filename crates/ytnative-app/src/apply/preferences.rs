//! Actions on the settings: language and fonts.

use crate::{App, DevicePlaylist, Page, theme};

impl App {
    pub(super) fn set_language(&mut self, ctx: &egui::Context, language: ytnative_i18n::Locale) {
        self.state.settings.language = language;
        self.state.osd = None;
        self.state.notice = None;
        if let Some(Page::Playlist { id, .. }) = &self.state.page
            && DevicePlaylist::is_local_id(id)
        {
            let id = id.clone();
            self.sync_local_playlist_page(&id);
        }
        self.save_settings();
        ctx.request_repaint();
    }

    pub(super) fn set_interface_font(&mut self, ctx: &egui::Context, choice: theme::InterfaceFont) {
        self.state.settings.interface_font = choice.clone();
        self.save_settings();
        // The search for other scripts' faces runs again; once the
        // first has finished it answers at once.
        let fonts = theme::SystemFonts::find(choice);
        self.fonts = (!fonts.install(ctx)).then_some(fonts);
        self.state.interface_font_missing = theme::face_missing();
        ctx.request_repaint();
    }
}

pub(super) fn copy_font_report(ctx: &egui::Context) {
    // fc-match runs off the interface thread; nothing is sent, the text only
    // goes to the clipboard.
    let ctx = ctx.clone();
    let _ = std::thread::Builder::new()
        .name("ytnative-font-report".into())
        .spawn(move || {
            ctx.copy_text(ytnative_appearance::font_report::Report::gather().text());
            ctx.request_repaint();
        });
}
