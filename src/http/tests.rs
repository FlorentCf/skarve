//! A server that follows a script shows what happens when something goes wrong.
use super::*;
use std::{
    io::Write,
    net::{Shutdown, TcpListener, TcpStream},
    sync::mpsc,
    thread::JoinHandle,
};

/// What the server does with a request.
pub(crate) enum Reply {
    /// Send this, and close the connection. The client hears about that, or it could use the
    /// connection once more.
    Text(String),
    /// Send this, and then nothing for so long.
    Hold(String, Duration),
}

impl From<&str> for Reply {
    fn from(text: &str) -> Self {
        Self::Text(text.to_owned())
    }
}

impl From<String> for Reply {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

/// A server that gives one reply after another. `requests` returns what it was asked.
pub(crate) struct Script {
    pub address: String,
    thread: JoinHandle<()>,
    asked: mpsc::Receiver<String>,
}

impl Script {
    pub fn new(replies: impl IntoIterator<Item = impl Into<Reply>>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}/raster", listener.local_addr().unwrap());
        let replies: Vec<Reply> = replies.into_iter().map(Into::into).collect();
        let (sender, asked) = mpsc::channel();
        let thread = thread::spawn(move || {
            for reply in replies {
                let (mut stream, _) = listener.accept().unwrap();
                sender.send(read_request(&mut stream)).unwrap();
                let (text, time) = match reply {
                    Reply::Text(text) => (text, Duration::ZERO),
                    Reply::Hold(text, time) => (text, time),
                };
                let text = text.replacen("\r\n", "\r\nConnection: close\r\n", 1);
                // A client that gives up closes the connection.
                let _ = stream.write_all(text.as_bytes());
                thread::sleep(time);
                let _ = stream.shutdown(Shutdown::Both);
            }
        });
        Self {
            address,
            thread,
            asked,
        }
    }

    fn url(&self) -> Url {
        Url::parse(&self.address).unwrap()
    }

    /// All requests, in small letters. The server must have used all of its replies.
    pub fn requests(self) -> Vec<String> {
        self.thread.join().unwrap();
        self.asked.iter().collect()
    }
}

fn read_request(stream: &mut TcpStream) -> String {
    let mut request = Vec::new();
    while !request.ends_with(b"\r\n\r\n") {
        let mut byte = [0];
        stream.read_exact(&mut byte).unwrap();
        request.push(byte[0]);
    }
    String::from_utf8(request).unwrap().to_ascii_lowercase()
}

/// A file of 300,000 characters, which are different at each place of a line.
fn file() -> String {
    ('a'..='z').cycle().take(300_000).collect()
}

/// The answer to a request for `length` bytes from `offset`. Only the first `sent` really come.
fn part(offset: usize, length: usize, sent: usize, headers: &str) -> String {
    let last = offset + length - 1;
    format!(
        "HTTP/1.1 206 Partial Content\r\nContent-Length: {length}\r\nContent-Range: bytes {offset}-{last}/300000\r\n{headers}\r\n\r\n{}",
        &file()[offset..offset + sent]
    )
}

fn status(status: &str) -> String {
    format!("HTTP/1.1 {status}\r\nContent-Length: 0\r\n\r\n")
}

const STRONG: &str = "ETag: \"1\"";

fn version() -> Version {
    Version {
        length: 300_000,
        etag: "\"1\"".into(),
        modified: String::new(),
    }
}

pub(crate) fn server(change: impl FnOnce(&mut HttpOptions)) -> Server {
    let mut options = HttpOptions {
        allow_http: true,
        retries: 3,
        ..HttpOptions::default()
    };
    change(&mut options);
    Server::new(RemoteLimits::from(&options), Some(&options)).unwrap()
}

/// Do something with a server. Return the numbers as well.
pub(crate) fn with<T>(run: impl FnOnce(&Task) -> T) -> (T, RemoteMetrics) {
    let mut metrics = RemoteMetrics::default();
    let result = run(&Task {
        account: &Mutex::new(&mut metrics),
        stops: &[],
    });
    assert_eq!(metrics.expected_bytes, 0, "all requests are over");
    (result, metrics)
}

fn is_text_of_file(bytes: &[u8], offset: usize) -> bool {
    bytes == &file().as_bytes()[offset..offset + bytes.len()]
}

#[test]
fn a_busy_server_is_asked_again() {
    let script = Script::new([
        "HTTP/1.1 503 Slow Down\r\nRetry-After: 1\r\nContent-Length: 0\r\n\r\n".to_owned(),
        status("500 Internal Server Error"),
        status("429 Too Many Requests"),
        part(100, 50, 50, STRONG),
    ]);
    let started = Instant::now();
    let (bytes, metrics) =
        with(|task| server(|_| {}).read(&script.url(), &version(), 100, 50, task));
    assert!(is_text_of_file(&bytes.unwrap(), 100));
    assert!(started.elapsed() >= Duration::from_secs(1), "as asked");
    assert_eq!((metrics.requests, metrics.retries), (4, 3));
    assert_eq!((metrics.failed_requests, metrics.accepted_bytes), (3, 50));
    let requests = script.requests();
    assert!(requests.iter().all(|r| r.contains("range: bytes=100-149")));
    assert!(requests.iter().all(|r| r.contains("if-match: \"1\"")));
}

#[test]
fn a_download_continues_where_it_was_cut_off() {
    // More failures than tries, but each time a good part arrives.
    let script = Script::new([
        part(1_000, 250_000, 70_000, STRONG),
        part(71_000, 180_000, 90_000, STRONG),
        part(161_000, 90_000, 90_000, STRONG),
    ]);
    let server = server(|options| options.retries = 1);
    let (bytes, metrics) =
        with(|task| server.read(&script.url(), &version(), 1_000, 250_000, task));
    let bytes = bytes.unwrap();
    assert!(bytes.len() == 250_000 && is_text_of_file(&bytes, 1_000));
    assert_eq!(metrics.received_bytes, 250_000, "nothing comes twice");
    assert_eq!((metrics.accepted_bytes, metrics.retries), (250_000, 2));
    let ranges: Vec<_> = metrics
        .ranges
        .iter()
        .map(|r| (r.offset, r.accepted))
        .collect();
    assert_eq!(ranges, [(1_000, false), (71_000, false), (161_000, true)]);
    let requests = script.requests();
    assert!(requests[1].contains("range: bytes=71000-250999"));
    assert!(requests[2].contains("range: bytes=161000-250999"));
}

#[test]
fn a_file_that_changes_during_a_download_is_not_mixed() {
    let other = "ETag: \"2\"";
    let script = Script::new([
        part(0, 200_000, 100_000, STRONG),
        part(100_000, 100_000, 100_000, other),
    ]);
    let (result, metrics) =
        with(|task| server(|_| {}).read(&script.url(), &version(), 0, 200_000, task));
    assert_eq!(
        result.unwrap_err().to_string(),
        "the remote source changed ETag"
    );
    assert_eq!((metrics.requests, metrics.accepted_bytes), (2, 0));
    script.requests();
}

#[test]
fn nothing_is_asked_twice_that_cannot_work() {
    let longer = part(0, 10, 10, STRONG).replace("Content-Length: 10\r\n", "") + "more";
    for (reply, why) in [
        (status("404 Not Found"), "no such file (HTTP 404"),
        (status("403 Forbidden"), "does not allow this (HTTP 403"),
        (
            status("412 Precondition Failed"),
            "source changed (HTTP 412",
        ),
        (status("416 Range Not Satisfiable"), "has changed (HTTP 416"),
        (status("418 I'm a teapot"), "of no use (HTTP 418"),
        (
            "HTTP/1.1 200 OK\r\nContent-Length: 300000\r\nETag: \"1\"\r\n\r\n".to_owned(),
            "download the file first (HTTP 200",
        ),
        (status("302 Found"), "`http.redirects` allows"),
        (part(0, 10, 10, "ETag: \"2\""), "changed ETag"),
        (part(0, 10, 10, "ETag: W/\"1\""), "no strong ETag"),
        (part(0, 10, 10, "Server: x"), "no strong ETag"),
        (part(1, 10, 10, STRONG), "Content-Range does not match"),
        (
            part(0, 10, 10, STRONG).replace("Length: 10", "Length: 9"),
            "Content-Length does not match",
        ),
        (
            part(0, 10, 10, "ETag: \"1\"\r\nContent-Encoding: gzip"),
            "content encoding is unsupported",
        ),
        (longer, "more bytes than it should"),
    ] {
        let script = Script::new([reply]);
        let (result, metrics) =
            with(|task| server(|_| {}).read(&script.url(), &version(), 0, 10, task));
        let error = result.unwrap_err().to_string();
        assert!(error.contains(why), "{error}");
        assert!(!error.contains("127.0.0.1"), "an address can be a secret");
        assert_eq!((metrics.requests, metrics.failed_requests), (1, 1), "{why}");
        script.requests();
    }
}

#[test]
fn tries_come_to_an_end() {
    let busy = status("503 Service Unavailable");
    let script = Script::new([busy.clone(), busy.clone(), busy.clone()]);
    let limited = server(|options| options.retries = 2);
    let (result, metrics) = with(|task| limited.read(&script.url(), &version(), 0, 10, task));
    assert_eq!(
        result.unwrap_err().to_string(),
        "the server cannot answer now (HTTP 503 Service Unavailable), also after 2 more tries"
    );
    assert_eq!((metrics.requests, metrics.failed_requests), (3, 3));
    script.requests();

    // Each try counts, and nobody asks for more than a source may.
    let script = Script::new([busy.clone(), busy]);
    let limited = server(|options| options.max_requests = 2);
    let (result, metrics) = with(|task| limited.read(&script.url(), &version(), 0, 10, task));
    assert_eq!(
        result.unwrap_err().to_string(),
        "the server cannot answer now (HTTP 503 Service Unavailable); HTTP request budget \
         exhausted: `http.max_requests` allows 2 for a query"
    );
    assert_eq!((metrics.requests, metrics.retries), (2, 1));
    script.requests();
}

#[test]
fn an_address_that_never_answers_is_given_up_soon() {
    let unused = TcpListener::bind("127.0.0.1:0").unwrap().local_addr();
    let url = Url::parse(&format!("http://{}/raster", unused.unwrap())).unwrap();
    let patient = server(|options| options.retries = MAX_RETRIES);
    let (result, metrics) = with(|task| patient.describe(&url, task));
    let error = result.unwrap_err().to_string();
    assert!(
        error.starts_with("no connection to the server ("),
        "{error}"
    );
    assert!(error.ends_with(", also after 2 more tries"), "{error}");
    assert_eq!(metrics.requests, 3);
}

#[test]
fn a_server_may_be_slow_but_not_silent() {
    // It never answers.
    let script = Script::new([Reply::Hold(String::new(), Duration::from_millis(2_500))]);
    let once = server(|options| (options.retries, options.timeout_seconds) = (0, 2));
    let (result, _) = with(|task| once.read(&script.url(), &version(), 0, 10, task));
    assert_eq!(
        result.unwrap_err().to_string(),
        "the server did not answer for 2 seconds"
    );
    script.requests();

    // It stops in the middle.
    let script = Script::new([Reply::Hold(
        part(0, 100, 50, STRONG),
        Duration::from_millis(2_500),
    )]);
    let (result, metrics) = with(|task| once.read(&script.url(), &version(), 0, 100, task));
    assert_eq!(
        result.unwrap_err().to_string(),
        "the server did not answer for 2 seconds"
    );
    assert_eq!((metrics.received_bytes, metrics.accepted_bytes), (50, 0));
    script.requests();

    // It needs longer for everything than it may for the next piece.
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = Url::parse(&format!("http://{}/", listener.local_addr().unwrap())).unwrap();
    let thread = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        read_request(&mut stream);
        let text = part(0, 300_000, 300_000, STRONG);
        for piece in text.as_bytes().chunks(50_000) {
            stream.write_all(piece).unwrap();
            thread::sleep(Duration::from_millis(400));
        }
    });
    let started = Instant::now();
    let (bytes, _) = with(|task| once.read(&url, &version(), 0, 300_000, task));
    assert!(is_text_of_file(&bytes.unwrap(), 0));
    assert!(started.elapsed() > Duration::from_secs(2));
    thread.join().unwrap();
}

#[test]
fn waiting_ends_when_nobody_wants_the_answer_any_more() {
    let script = Script::new(["HTTP/1.1 503 Busy\r\nRetry-After: 30\r\nContent-Length: 0\r\n\r\n"]);
    let (stop, started) = (AtomicBool::new(false), Instant::now());
    let error = thread::scope(|scope| {
        scope.spawn(|| {
            thread::sleep(Duration::from_millis(200));
            stop.store(true, Relaxed);
        });
        let mut metrics = RemoteMetrics::default();
        let task = Task {
            account: &Mutex::new(&mut metrics),
            stops: &[&stop],
        };
        server(|_| {})
            .read(&script.url(), &version(), 0, 10, &task)
            .unwrap_err()
    });
    assert_eq!(error.to_string(), "cancelled");
    assert!(started.elapsed() < Duration::from_secs(5));
    script.requests();
}

fn redirect(url: &Url) -> String {
    format!("HTTP/1.1 302 Found\r\nLocation: {url}\r\nContent-Length: 0\r\n\r\n")
}

#[test]
fn a_file_is_found_where_the_server_says_and_only_there_without_the_password() {
    let there = Script::new([
        part(0, 10, 10, STRONG),
        part(10, 10, 10, STRONG),
        // The address does not work any longer.
        status("403 Forbidden"),
        part(20, 10, 10, STRONG),
        // It does not even answer.
        status("503 Service Unavailable"),
        part(30, 10, 10, STRONG),
    ]);
    let here = Script::new([
        redirect(&there.url()),
        redirect(&there.url()),
        redirect(&there.url()),
    ]);
    let server = server(|options| {
        options.redirects = 1;
        options
            .headers
            .insert("Authorization".into(), "secret".into());
    });
    let (_, metrics) = with(|task| {
        for offset in [0, 10, 20, 30] {
            let bytes = server.read(&here.url(), &version(), offset, 10, task);
            assert!(is_text_of_file(&bytes.unwrap(), offset as usize));
        }
    });
    assert_eq!((metrics.requests, metrics.retries), (9, 1));
    assert_eq!(metrics.failed_requests, 1, "only the one without an answer");
    assert_eq!((metrics.received_bytes, metrics.accepted_bytes), (40, 40));
    let requests = here.requests();
    assert!(requests.iter().all(|r| r.contains("authorization: secret")));
    let requests = there.requests();
    assert!(requests.iter().all(|r| !r.contains("secret")));
    assert!(requests.iter().all(|r| r.contains("if-match: \"1\"")));
}

#[test]
fn redirects_have_an_end_and_never_lead_to_an_open_connection() {
    let there = Script::new([redirect(&Url::parse("http://127.0.0.1:9/").unwrap())]);
    let here = Script::new([redirect(&there.url())]);
    let limited = server(|options| options.redirects = 1);
    let (result, _) = with(|task| limited.read(&here.url(), &version(), 0, 10, task));
    assert_eq!(
        result.unwrap_err().to_string(),
        "the server redirects more than 1 times"
    );
    (here.requests(), there.requests());

    let secure = server(|options| options.allow_http = false);
    for (address, why) in [
        ("http://example.org/", "requires explicit allow_http"),
        ("ftp://example.org/", "must use HTTP(S)"),
        ("https://a:b@example.org/", "cannot have a user"),
        ("https://example.org/#part", "cannot have a user"),
        ("example.org", "invalid URL"),
    ] {
        let error = secure.address(address).unwrap_err().to_string();
        assert!(error.contains(why), "{error}");
    }
}

#[test]
fn without_a_strong_etag_everything_that_is_known_has_to_stay_the_same() {
    let modified = "Last-Modified: Thu, 24 Dec 2026 12:00:00 GMT";
    let both = format!("ETag: W/\"1\"\r\n{modified}");
    let server = server(|options| options.require_strong_etag = false);
    let start = |headers: &str| {
        let script = Script::new([part(0, 1, 1, headers)]);
        let (found, _) = with(|task| server.start(&script.url(), 1, None, task));
        script.requests();
        found.map(|found| found.unwrap().0)
    };
    let weak = start(&both).unwrap();
    assert!(!weak.is_certain() && weak.kind() == "weak");
    let strong = start(&format!("{STRONG}\r\n{modified}")).unwrap();
    assert_eq!(strong, version(), "the time does not matter then");
    let error = start("Server: x").unwrap_err().to_string();
    assert!(error.contains("does not tell when"), "{error}");

    let later = both.replace("12:00:00", "12:00:01");
    for (headers, result) in [
        (both.as_str(), None),
        (&later, Some("the remote source changed")),
        ("ETag: W/\"1\"", Some("the remote source changed")),
        (modified, Some("the remote source changed ETag")),
    ] {
        let script = Script::new([part(5, 10, 10, headers)]);
        let (read, _) = with(|task| server.read(&script.url(), &weak, 5, 10, task));
        assert_eq!(read.err().map(|e| e.to_string()).as_deref(), result);
        let requests = script.requests();
        assert!(!requests[0].contains("if-match"), "it means strong ones");
    }
}

#[test]
fn a_server_that_only_knows_whole_requests_is_asked_for_one_byte() {
    let first = || part(0, 1, 1, STRONG);
    for unwanted in [
        status("405 Method Not Allowed"),
        status("403 Forbidden"),
        // It does not say how long the file is.
        "HTTP/1.1 200 OK\r\nETag: \"1\"\r\n\r\n".to_owned(),
        "HTTP/1.1 200 OK\r\nETag: \"1\"\r\nContent-Length: 0\r\n\r\n".to_owned(),
    ] {
        let script = Script::new([unwanted, first(), first()]);
        let server = server(|_| {});
        let (_, metrics) = with(|task| {
            let found = server.describe(&script.url(), task).unwrap();
            assert_eq!(found, Some(version()));
            server.verify(&script.url(), &version(), task).unwrap();
        });
        assert_eq!((metrics.head_requests, metrics.get_requests), (1, 2));
        assert_eq!((metrics.failed_requests, metrics.received_bytes), (0, 2));
        let requests = script.requests();
        assert!(requests[0].starts_with("head ") && requests[1].starts_with("get "));
        assert!(requests[2].contains("if-match: \"1\""));
    }

    // Signed addresses are often only good for one kind of request.
    let script = Script::new([first()]);
    let mut url = script.url();
    url.set_query(Some("signature=1"));
    let (found, metrics) = with(|task| server(|_| {}).describe(&url, task));
    assert_eq!(found.unwrap(), Some(version()));
    assert_eq!((metrics.head_requests, metrics.get_requests), (0, 1));
    script.requests();
}

#[test]
fn the_end_of_a_file_takes_one_request_where_the_server_knows_how() {
    let script = Script::new([part(299_990, 10, 10, STRONG), status("404 Not Found")]);
    let (url, server) = (script.url(), server(|_| {}));
    let ((found, missing), metrics) =
        with(|task| (server.end(&url, 10, task), server.end(&url, 10, task)));
    let (found, bytes) = found.unwrap().unwrap();
    assert_eq!(found, version());
    assert!(bytes.len() == 10 && is_text_of_file(&bytes, 299_990));
    assert!(missing.unwrap().is_none());
    assert_eq!((metrics.requests, metrics.failed_requests), (2, 0));
    assert_eq!((metrics.received_bytes, metrics.accepted_bytes), (10, 10));
    assert!(script.requests()[0].contains("range: bytes=-10\r\n"));

    // Other servers send everything, the beginning, or an error. They are not asked again.
    let whole = "HTTP/1.1 200 OK\r\nETag: \"1\"\r\nContent-Length: 300000\r\n\r\nabc";
    for unknown in [
        whole.to_owned(),
        part(0, 11, 11, STRONG),
        status("416 Range Not Satisfiable"),
        status("400 Bad Request"),
    ] {
        let size = "HTTP/1.1 200 OK\r\nETag: \"1\"\r\nContent-Length: 300000\r\n\r\n";
        let end = || part(299_990, 10, 10, STRONG);
        let (first, second) = ([unknown, size.into(), end()], [size.into(), end()]);
        let script = Script::new(first.into_iter().chain(second));
        let (url, server) = (script.url(), self::server(|_| {}));
        let (_, metrics) = with(|task| {
            for _ in 0..2 {
                let (found, bytes) = server.end(&url, 10, task).unwrap().unwrap();
                assert_eq!(found, version());
                assert!(bytes.len() == 10 && is_text_of_file(&bytes, 299_990));
            }
        });
        assert_eq!((metrics.requests, metrics.failed_requests), (5, 0));
        assert_eq!(metrics.received_bytes, 20);
        let requests = script.requests();
        assert!(requests[1].starts_with("head ") && requests[3].starts_with("head "));
        assert!(requests[4].contains("range: bytes=299990-299999\r\n"));
    }
}

#[test]
fn a_file_that_is_not_there_is_no_error_unless_it_was_there() {
    let missing = || status("404 Not Found");
    let script = Script::new([missing(), missing(), missing(), missing()]);
    let (url, server) = (script.url(), server(|_| {}));
    let (_, metrics) = with(|task| {
        assert_eq!(server.describe(&url, task).unwrap(), None);
        assert!(server.start(&url, 10, None, task).unwrap().is_none());
        let whole = server.whole(&url, 10, task).unwrap();
        assert!(matches!(whole, Whole::Missing));
        let error = server.verify(&url, &version(), task).unwrap_err();
        assert_eq!(error.to_string(), "the remote source is gone");
    });
    assert_eq!((metrics.requests, metrics.failed_requests), (4, 1));
    script.requests();

    let script = Script::new([status("403 Forbidden")]);
    let (whole, metrics) = with(|task| server.whole(&script.url(), 10, task));
    assert!(matches!(whole.unwrap(), Whole::Hidden(why) if why.to_string().contains("403")));
    assert_eq!(metrics.failed_requests, 1);
    script.requests();
}

#[test]
fn a_whole_file_has_a_limit_even_if_the_server_does_not_say_how_long_it_is() {
    let known = "HTTP/1.1 200 OK\r\nETag: \"1\"\r\nContent-Length: 20\r\n\r\n";
    let unknown = "HTTP/1.1 200 OK\r\nETag: \"1\"\r\nConnection: close\r\n\r\n";
    let text = &file()[..20];
    let exhausted =
        "HTTP download budget exhausted: `http.max_download_bytes` allows 19 for a query";
    for (head, most, budget, why) in [
        (known, 20, 20, None),
        (unknown, 20, 20, None),
        (known, 19, 100, Some("it has 20 bytes, and may have 19")),
        (
            unknown,
            19,
            100,
            Some("the server sends more bytes than it should"),
        ),
        (known, 100, 19, Some(exhausted)),
        (unknown, 100, 19, Some(exhausted)),
    ] {
        let script = Script::new([format!("{head}{text}")]);
        let server = server(|options| options.max_download_bytes = budget);
        let (whole, metrics) = with(|task| server.whole(&script.url(), most, task));
        match whole {
            Ok(Whole::File(bytes, found)) => {
                assert!(why.is_none() && bytes == text.as_bytes());
                assert_eq!(found.unwrap().length, 20);
                assert_eq!((metrics.received_bytes, metrics.accepted_bytes), (20, 20));
            }
            Ok(_) => panic!("there is a file"),
            Err(error) => assert_eq!(Some(error.to_string().as_str()), why),
        }
        assert_eq!(metrics.requests, 1);
        script.requests();
    }
}

#[test]
fn addresses_near_this_computer_need_no_proxy() {
    for (address, expected) in [
        ("http://localhost:80/", true),
        ("http://127.0.0.1/", true),
        ("http://127.1.2.3/", true),
        ("http://[::1]:8000/", true),
        ("http://169.254.169.254/latest", true),
        ("http://[fd00:ec2::254]/latest", true),
        ("http://metadata.google.internal/", true),
        ("http://[fd00:ec3::254]/latest", false),
        ("http://localhost.example.org/", false),
        ("http://10.0.0.1/", false),
        ("https://example.org/", false),
    ] {
        let url = Url::parse(address).unwrap();
        assert_eq!(is_near(&url), expected, "{address}");
    }
}
