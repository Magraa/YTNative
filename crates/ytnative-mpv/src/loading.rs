use super::{Error, LoadId, Mpv};

/// Pre-extracted direct media stream URLs or local files passed to
/// [`Mpv::load_direct`] without invoking `ytdl_hook`.
pub struct DirectLoad<'a> {
    pub primary_url: &'a str,
    pub audio_url: Option<&'a str>,
    pub user_agent: Option<&'a str>,
    pub sub_files: &'a [String],
    /// The most bytes to ask the server for at a time. YouTube slows a
    /// longer request down to about playback speed; yt-dlp says where that
    /// starts, and mpv's own hook passes it on the same way.
    pub request_size: Option<u64>,
    pub start: Option<f64>,
    pub paused: bool,
}

impl Mpv {
    /// Opens a YouTube link (or anything else mpv plays) in place of the
    /// current video, from `start` seconds when given (where it was left).
    /// It plays signed out: signed in, yt-dlp offers YouTube's web clients
    /// only, which hand out little more than one 360p stream without a PO
    /// token. [`Mpv::retry_signed_in`] covers what needs the session.
    pub fn load(&mut self, url: &str, start: Option<f64>) -> Result<(), Error> {
        self.load_with_browser_session(url, start, false)
    }

    pub fn has_browser_session(&self) -> bool {
        self.cookies_from_browser.is_some()
    }

    /// Whether this player holds a loaded, non-idle media file that can be
    /// paused in a warm tab slot and resumed immediately.
    pub fn has_loaded_file(&self) -> bool {
        self.playback_events.active && self.playback_events.loaded && !self.status.idle
    }

    /// Where the video mpv looked up itself starts, in seconds.
    pub fn load_start(&self) -> Option<f64> {
        self.current.as_ref().and_then(|(_, start)| *start)
    }

    /// Whether the active load used the configured browser session.
    pub fn is_signed_in(&self) -> bool {
        self.signed_in
    }

    /// Opens pre-extracted direct stream URLs without invoking `ytdl_hook`.
    /// Clears any stale `ytdl_hook` JSON so [`Mpv::take_ytdl_json`] will not report
    /// the previous video's metadata after this load finishes.
    pub fn load_direct(&mut self, spec: &DirectLoad<'_>) -> Result<(), Error> {
        self.current = None;
        self.signed_in = false;
        self.clear_ytdl_result();
        let options = direct_load_options(spec);
        self.load_with(spec.primary_url, &options)?;
        self.status.direct_stream = true;
        self.status.video_aspect = 0.0;
        self.set_paused(spec.paused)
    }

    /// Opens a fresh load using the configured browser session when requested.
    pub fn load_with_browser_session(
        &mut self,
        url: &str,
        start: Option<f64>,
        signed_in: bool,
    ) -> Result<(), Error> {
        self.current = Some((url.to_owned(), start));
        self.signed_in = signed_in && self.has_browser_session();
        match (start, self.lookup_option()) {
            (start, Some(option)) => {
                self.load_with(url, &format!("start={:.3},{option}", start.unwrap_or(0.0)))?
            }
            (Some(start), None) => self.load_with(url, &format!("start={start:.3}"))?,
            (None, None) => self.replace(&["loadfile", url, "replace"])?,
        }
        self.status.direct_stream = self.uses_quick_lookup();
        // Clear after `replace` drains earlier observations, so the previous
        // video's queued aspect cannot be applied to this load.
        self.status.video_aspect = 0.0;
        self.set_paused(false)
    }

    /// Loads the last video again through the browser's session, once,
    /// after YouTube refused it signed out (an age limit or a private video). False when there is no session or it was tried.
    pub fn retry_signed_in(&mut self) -> Result<bool, Error> {
        let (true, Some((url, start)), false) = (
            self.has_browser_session(),
            self.current.clone(),
            self.signed_in,
        ) else {
            return Ok(false);
        };
        self.load_with_browser_session(&url, start, true)?;
        Ok(true)
    }

    /// Opens `url` again at `position`, keeping it paused or playing: how a
    /// new quality takes effect. mpv asks yt-dlp for the streams again,
    /// through the session when the video needed it.
    pub fn reload(&mut self, url: &str, position: f64, paused: bool) -> Result<(), Error> {
        self.current = Some((url.to_owned(), Some(position)));
        let mut options = format!(
            "start={position:.3},pause={}",
            if paused { "yes" } else { "no" }
        );
        if let Some(option) = self.lookup_option() {
            options.push(',');
            options.push_str(&option);
        }
        self.load_with(url, &options)?;
        self.status.direct_stream = self.uses_quick_lookup();
        Ok(())
    }

    /// Asks yt-dlp for less from the next load on: `args` is its
    /// `--extractor-args` value, and `None` its ordinary, complete lookup.
    /// A signed-in load always takes the complete one. What the quick one
    /// leaves out are the automatic captions, so [`crate::Status`] marks
    /// the file as one that needs a reload to show them.
    pub fn set_quick_lookup(&mut self, args: Option<&'static str>) {
        self.quick_lookup = args;
    }

    /// Whether the active load, when yt-dlp made it, took the quick lookup.
    pub fn uses_quick_lookup(&self) -> bool {
        self.quick_lookup.is_some() && !self.signed_in
    }

    /// What this load adds to yt-dlp's options: the browser's session, or
    /// the quick lookup's arguments when signed out.
    fn lookup_option(&self) -> Option<String> {
        if self.signed_in {
            return self.cookies_from_browser.as_deref().map(session_option);
        }
        self.quick_lookup
            .map(|args| raw_option("extractor-args", args))
    }

    /// Unloads the video when its last tab closes and discards pending playback events.
    pub fn stop(&mut self) -> Result<(), Error> {
        self.replace(&["stop"])?;
        // Release ytdl_hook's cached extraction JSON (often several megabytes)
        // when no video is open. Missing properties on older mpv builds are harmless.
        self.clear_ytdl_result();
        self.stop_pending = true;
        self.status.video_aspect = 0.0;
        // Nothing left for a signed-in retry to reload.
        self.current = None;
        self.status.buffering = false;
        Ok(())
    }

    /// The browser whose YouTube session yt-dlp reads itself
    /// (`browser[+keyring][:profile]`) for a video refused signed out;
    /// `None` forgets it. The session never passes through a file.
    pub fn set_cookies_from_browser(&mut self, browser: Option<String>) {
        self.cookies_from_browser = browser;
    }

    fn clear_ytdl_result(&self) {
        let _ = self.command(&["del", "user-data/mpv/ytdl/json-subprocess-result"]);
    }

    /// Take the hook's extraction result once, on its matching `Loaded` event.
    pub fn take_ytdl_json(&self, load: LoadId) -> Option<String> {
        if load != self.load_id {
            return None;
        }
        if let Some(stdout) = self.get_property("user-data/mpv/ytdl/json-subprocess-result/stdout")
        {
            self.clear_ytdl_result();
            return Some(unquoted(stdout));
        }
        // Read as a whole, the result is JSON with yt-dlp's output inside.
        let result = self.get_property("user-data/mpv/ytdl/json-subprocess-result")?;
        self.clear_ytdl_result();
        let result: serde_json::Value = serde_json::from_str(&result).ok()?;
        result.get("stdout")?.as_str().map(str::to_owned)
    }
}

/// yt-dlp's options for every load. The format sort bounds the streams to
/// `resolution`: `res` is a format's smaller side, and `res:1080` prefers
/// the largest at or below 1080. The captions are the uploader's and
/// YouTube's automatic ones in `captions`' languages (base codes, "pt"),
/// plus the automatic captions in the video's own language (`-orig`); mpv
/// opens a track only once it is shown. A list value goes in brackets, mpv's quoting, so its
/// commas stay inside it.
pub(super) fn raw_options(resolution: u32, captions: &[String]) -> String {
    let mut languages: Vec<String> = captions
        .iter()
        .filter(|lang| !lang.is_empty() && lang.chars().all(|c| c.is_ascii_alphanumeric()))
        // The language, a region ("pt-BR") and one translation into it
        // ("pt-en"), not the translations' own regions ("pt-PT-de-DE").
        .map(|lang| format!("{lang}(-[a-zA-Z0-9]+)?"))
        .collect();
    languages.push(".*-orig".to_owned());
    // A finished live stream's chat replay is listed as captions.
    languages.push("-live_chat".to_owned());
    format!(
        "format-sort=res:{resolution},write-auto-subs=,sub-langs=[{}]",
        languages.join(",")
    )
}

/// The per-file option that adds the browser's session to yt-dlp's
/// options for one load.
fn session_option(browser: &str) -> String {
    raw_option("cookies-from-browser", browser)
}

/// A per-file option that adds one yt-dlp option to a single load. It goes
/// as `%length%value`, mpv's quoting in a `loadfile` option list, so a
/// comma in the value (a profile's name, a list) cannot split it.
fn raw_option(name: &str, value: &str) -> String {
    let option = format!("{name}={value}");
    format!("ytdl-raw-options-append=%{}%{option}", option.len())
}

/// Formats per-file `loadfile` options for a direct stream load, length-quoting
/// URLs and headers with `%<len>%` so commas or `=` inside them stay intact.
fn direct_load_options(spec: &DirectLoad<'_>) -> String {
    // Not `ytdl=no`, which would unload mpv's ytdl script: the next video
    // could then load before the script is back, and fail as a web page.
    // `YTDL_HOOK_OPTIONS` keeps the script away from these streams.
    let mut parts = vec![format!("pause={}", if spec.paused { "yes" } else { "no" })];
    if let Some(start) = spec.start.filter(|s| s.is_finite() && *s > 0.0) {
        parts.push(format!("start={start:.3}"));
    }
    if let Some(audio) = spec.audio_url {
        parts.push(format!("audio-file=%{}%{audio}", audio.len()));
    }
    if let Some(ua) = spec.user_agent {
        parts.push(format!("user-agent=%{}%{ua}", ua.len()));
    }
    if let Some(size) = spec.request_size {
        // The first is for ffmpeg's network code, the second for the curl
        // one newer mpv builds use; mpv skips the one it does not know.
        parts.push(format!("stream-lavf-o-append=request_size={size}"));
        parts.push(format!("curl-max-request-size={size}"));
    }
    for sub in spec.sub_files {
        if !sub.is_empty() {
            parts.push(format!("sub-files-append=%{}%{sub}", sub.len()));
        }
    }
    parts.join(",")
}

/// mpv hands a user-data string back JSON-encoded, quotes and escapes
/// included; yt-dlp's own JSON is an object, so a string is unwrapped.
fn unquoted(value: String) -> String {
    serde_json::from_str::<String>(&value).unwrap_or(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn yt_dlp_output_is_read_through_mpv_quoting() {
        let json = r#"{"id": "abc", "formats": []}"#;
        let quoted = serde_json::to_string(json).unwrap();
        assert_eq!(unquoted(quoted), json);
        assert_eq!(unquoted(json.to_owned()), json);
    }

    #[test]
    fn direct_load_options_length_quote_urls_and_headers() {
        let subs = vec![
            "/downloads/My Video, Part 1 [dQw4w9WgXcQ].en.vtt".to_owned(),
            "/downloads/My Video, Part 1 [dQw4w9WgXcQ].pt-orig.vtt".to_owned(),
        ];
        let options = direct_load_options(&DirectLoad {
            primary_url: "https://video.example.invalid/stream?a=1,2",
            audio_url: Some("https://audio.example.invalid/a?x=1,2"),
            user_agent: Some("Mozilla/5.0 (X11; Linux, x86_64)"),
            sub_files: &subs,
            request_size: Some(10_485_760),
            start: Some(42.5),
            paused: true,
        });
        assert!(!options.contains("ytdl="));
        assert!(options.contains("pause=yes"));
        assert!(options.contains("start=42.500"));
        assert!(options.contains("audio-file=%37%https://audio.example.invalid/a?x=1,2"));
        assert!(options.contains("user-agent=%32%Mozilla/5.0 (X11; Linux, x86_64)"));
        assert!(options.contains("stream-lavf-o-append=request_size=10485760"));
        assert!(options.contains("curl-max-request-size=10485760"));
        assert!(options.contains(&format!("sub-files-append=%{}%{}", subs[0].len(), subs[0])));
        assert!(options.contains(&format!("sub-files-append=%{}%{}", subs[1].len(), subs[1])));

        let minimal = direct_load_options(&DirectLoad {
            primary_url: "https://video.example.invalid/s",
            audio_url: None,
            user_agent: None,
            sub_files: &[],
            request_size: None,
            start: Some(0.0),
            paused: false,
        });
        assert_eq!(minimal, "pause=no");
    }

    #[test]
    fn a_quick_lookup_is_quoted_and_never_joins_the_browser_session() {
        const ARGS: &str = "youtube:player_client=x;skip=hls,dash";
        let ctx = egui::Context::default();
        let mut player = Mpv::new(&ctx, 1080, 0.0, Vec::new()).unwrap();
        assert_eq!(player.lookup_option(), None);

        player.set_quick_lookup(Some(ARGS));
        let option = format!("extractor-args={ARGS}");
        assert_eq!(
            player.lookup_option().unwrap(),
            format!("ytdl-raw-options-append=%{}%{option}", option.len())
        );
        player.load("memory://synthetic", None).unwrap();
        assert!(player.status().direct_stream);
        player.reload("memory://synthetic", 3.0, true).unwrap();
        assert!(player.status().direct_stream);

        // The session's own lookup is the complete one.
        player.set_cookies_from_browser(Some("firefox:one".to_owned()));
        player
            .load_with_browser_session("memory://synthetic", None, true)
            .unwrap();
        assert!(!player.uses_quick_lookup() && !player.status().direct_stream);
        assert_eq!(
            player.lookup_option().unwrap(),
            "ytdl-raw-options-append=%32%cookies-from-browser=firefox:one"
        );

        player.set_quick_lookup(None);
        player.load("memory://synthetic", None).unwrap();
        assert!(!player.status().direct_stream);
        assert_eq!(player.lookup_option(), None);
    }
}
