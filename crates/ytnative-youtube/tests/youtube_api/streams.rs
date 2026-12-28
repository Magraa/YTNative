//! Streams YouTube names and then refuses.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use ytnative_youtube::{resolve, ytdlp::StreamUrls};

/// Answers each request the way YouTube does for a refused stream: a small
/// range is served and the player's is not. Returns the ranges asked for.
fn serve(requests: usize, refuse: bool) -> (String, std::thread::JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/videoplayback", listener.local_addr().unwrap());
    let served = std::thread::spawn(move || {
        (0..requests)
            .map(|_| {
                let (mut stream, _) = listener.accept().unwrap();
                let range = BufReader::new(&stream)
                    .lines()
                    .map(|line| line.unwrap().to_lowercase())
                    .take_while(|line| !line.is_empty())
                    .find_map(|line| line.strip_prefix("range: ").map(str::to_owned))
                    .unwrap_or_default();
                let status = if refuse && range != "bytes=0-1" {
                    "403 Forbidden"
                } else {
                    "206 Partial Content"
                };
                write!(
                    stream,
                    "HTTP/1.1 {status}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                )
                .unwrap();
                range
            })
            .collect()
    });
    (url, served)
}

fn streams(url: &str, request_size: Option<u64>) -> StreamUrls {
    StreamUrls {
        primary_url: url.to_owned(),
        audio_url: None,
        user_agent: Some("synthetic".to_owned()),
        request_size,
        expires_at: i64::MAX,
    }
}

#[test]
fn yt14_a_refused_stream_is_noticed_with_the_range_the_player_asks_for() {
    let (url, served) = serve(2, true);
    assert!(resolve::refused(&streams(&url, Some(10_485_760))));
    assert!(resolve::refused(&streams(&url, None)));
    assert_eq!(served.join().unwrap(), ["bytes=0-10485759", "bytes=0-"]);

    let (url, served) = serve(1, false);
    assert!(!resolve::refused(&streams(&url, Some(10_485_760))));
    served.join().unwrap();
    // Out of reach is not refused: the player gets to try.
    assert!(!resolve::refused(&streams("http://127.0.0.1:9/", None)));
}
