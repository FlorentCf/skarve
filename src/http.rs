//! Requests to servers, for rasters that are somewhere else.
//!
//! What fails for a moment is asked for again. What arrives is used only if the server says that
//! it is still the same file. Connections use the proxy and trust the certificates that this
//! computer is set up with, like those of other programs.
use crate::{
    buckets::{self, Place, Visit},
    io::{HTTP_SCRATCH_BYTES, RemoteLimits, RemoteMetrics, RemoteRange},
    model::check_cancel,
    per_process::{Own, PerProcess},
    source::HttpOptions,
};
use anyhow::{Context, Error, Result, anyhow, bail, ensure};
use reqwest::{
    Certificate, Method, StatusCode, Url,
    blocking::{Client, Response},
    header::{self, HeaderMap, HeaderName, HeaderValue},
};
use std::{
    borrow::Cow,
    collections::{VecDeque, hash_map::RandomState},
    env,
    ffi::OsString,
    fs,
    hash::BuildHasher,
    io::Read,
    net::IpAddr,
    sync::{
        Mutex, PoisonError,
        atomic::{AtomicBool, Ordering::Relaxed},
    },
    thread,
    time::{Duration, Instant},
};

/// How often to try again if nothing else is asked for, and how often at most.
pub const RETRIES: u32 = 6;
pub const MAX_RETRIES: u32 = 10;
/// How many redirects a source can follow at most.
pub const MAX_REDIRECTS: usize = 10;
/// How many requests a source can send at the same time.
pub const MAX_CONCURRENCY: usize = 64;
/// How often to try again at an address where nothing has ever answered. It may be wrong.
const FIRST_RETRIES: u32 = 2;
/// The first pause before another try. Each one is twice as long as the last, up to a limit.
const PAUSE: Duration = Duration::from_millis(250);
const LONGEST_PAUSE: Duration = Duration::from_secs(8);
/// How long a server can ask to wait.
const LONGEST_WAIT: Duration = Duration::from_secs(30);
/// A server that sends fewer bytes per second than this has stopped, for all we can tell.
const SLOWEST: f64 = 16_384.0;
/// Details are kept about this many requests.
const MAX_RANGES: usize = 65_536;

/// Settings of a computer that decide how its programs reach servers.
const SETTINGS: [&str; 12] = [
    "HTTPS_PROXY",
    "https_proxy",
    "HTTP_PROXY",
    "http_proxy",
    "ALL_PROXY",
    "all_proxy",
    "NO_PROXY",
    "no_proxy",
    "SSL_CERT_FILE",
    "SSL_CERT_DIR",
    CERTIFICATES[0],
    CERTIFICATES[1],
];
/// Files with certificates to trust, besides the ones of the system and of `SSL_CERT_FILE`.
const CERTIFICATES: [&str; 2] = ["CURL_CA_BUNDLE", "REQUESTS_CA_BUNDLE"];

/// Whether something is the address of a file on a server or in a bucket, and not its path here.
pub(crate) fn is_url(location: &str) -> bool {
    location.starts_with("https://")
        || location.starts_with("http://")
        || buckets::is_address(location)
}

/// The path of a file, without what follows a `?` in the address of a server, which can be secret.
pub(crate) fn path_of(location: &str) -> Cow<'_, str> {
    if let Some(name) = buckets::name_of(location) {
        return name.into();
    }
    let url = Url::parse(location).ok().filter(|_| is_url(location));
    url.map_or(location.into(), |url| url.path().to_owned().into())
}

/// Connections to one server, for all sources that wait for it equally long.
#[derive(PartialEq)]
struct Way {
    /// Only scheme, host and port. Credentials belong to a request, and are never kept here.
    origin: String,
    timeout: Duration,
    settings: Vec<Option<OsString>>,
}

/// A client for a server. The last eight are shared by all sources of this process.
pub(crate) fn shared_client(url: &Url, timeout: Duration) -> Result<Client> {
    static LAST: PerProcess<Mutex<VecDeque<(Way, Client)>>> = PerProcess::new();
    if env::var("SKARVE_HTTP_SHARED_POOL").as_deref() == Ok("0") {
        return new_client(url, timeout);
    }
    let way = Way {
        origin: url.origin().ascii_serialization(),
        timeout,
        settings: SETTINGS.map(env::var_os).to_vec(),
    };
    let mut last = LAST.get().lock().unwrap_or_else(PoisonError::into_inner);
    let known = last.iter().position(|(known, _)| *known == way);
    let entry = match known.and_then(|i| last.remove(i)) {
        Some(entry) => entry,
        None => (way, new_client(url, timeout)?),
    };
    let client = entry.1.clone();
    if last.len() == 8 {
        // Sources that use it keep it.
        last.pop_front();
    }
    last.push_back(entry);
    Ok(client)
}

fn new_client(url: &Url, timeout: Duration) -> Result<Client> {
    let build = |certificates: Vec<Certificate>| {
        // The time counts from one step to the next: to an answer, and then to more of its bytes.
        // A limit for the whole would fail on slow connections, however well they work.
        let mut client = Client::builder()
            // Some servers refuse programs that do not say who they are.
            .user_agent(concat!("skarve/", env!("CARGO_PKG_VERSION")))
            .timeout(timeout)
            .redirect(reqwest::redirect::Policy::none())
            .tcp_nodelay(true)
            .pool_max_idle_per_host(MAX_CONCURRENCY)
            .pool_idle_timeout(Duration::from_secs(30));
        if is_near(url) {
            client = client.no_proxy();
        }
        for certificate in certificates {
            client = client.add_root_certificate(certificate);
        }
        client.build()
    };
    // One certificate that is not valid would make all of them useless.
    build(named_certificates())
        .or_else(|_| build(Vec::new()))
        .map_err(|error| anyhow!("cannot set up connections: {}", cause(&error)))
}

fn named_certificates() -> Vec<Certificate> {
    let files = CERTIFICATES.iter().filter_map(env::var_os);
    files
        .filter_map(|file| Certificate::from_pem_bundle(&fs::read(file).ok()?).ok())
        .flatten()
        .collect()
}

/// Whether an address belongs to this computer or to its own network cable, which a proxy somewhere
/// else cannot reach. Clouds have servers there that tell a computer who it is.
fn is_near(url: &Url) -> bool {
    let host = url.host_str().unwrap_or_default();
    let is_near = |address: IpAddr| match address {
        IpAddr::V4(address) => address.is_loopback() || address.is_link_local(),
        IpAddr::V6(address) => {
            address.is_loopback()
                || address.is_unicast_link_local()
                || address.segments()[..2] == [0xfd00, 0xec2]
        }
    };
    let address = host.trim_matches(['[', ']']).parse::<IpAddr>();
    ["localhost", "metadata.google.internal"].contains(&host) || address.is_ok_and(is_near)
}

/// What a server says about a file. If it says something else later, the file has changed.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Version {
    pub length: u64,
    pub etag: String,
    /// When the file was changed, if that matters because the ETag is not a strong one.
    pub modified: String,
}

impl Version {
    /// Whether every change of the file gives another version. Otherwise, one within the same
    /// second may not.
    pub fn is_certain(&self) -> bool {
        is_strong(&self.etag)
    }

    /// What the version is known by, for names of sources.
    pub fn kind(&self) -> &'static str {
        if self.is_certain() { "etag" } else { "weak" }
    }

    /// What distinguishes the file at an address from all others.
    pub fn digest_input(&self, url: &Url) -> Vec<u8> {
        let mut input = [url.as_str(), &self.etag, &self.modified]
            .concat()
            .into_bytes();
        input.extend(self.length.to_le_bytes());
        input
    }

    /// The ETag that a request can insist on.
    fn condition(&self) -> Option<&str> {
        self.is_certain().then_some(&self.etag)
    }

    fn check(&self, found: &Self) -> Result<()> {
        ensure!(self.etag == found.etag, "the remote source changed ETag");
        ensure!(self == found, "the remote source changed");
        Ok(())
    }
}

fn is_strong(etag: &str) -> bool {
    etag.len() >= 2 && etag.starts_with('"') && etag.ends_with('"')
}

/// The numbers of a source, which several threads can change.
pub(crate) trait Account: Sync {
    fn change(&self, change: &mut dyn FnMut(&mut RemoteMetrics));
}

impl Account for Mutex<&mut RemoteMetrics> {
    fn change(&self, change: &mut dyn FnMut(&mut RemoteMetrics)) {
        change(&mut self.lock().unwrap_or_else(PoisonError::into_inner));
    }
}

/// On whose account requests are made, and what can stop them.
#[derive(Clone, Copy)]
pub(crate) struct Task<'a> {
    pub account: &'a dyn Account,
    pub stops: &'a [&'a AtomicBool],
}

impl<'a> Task<'a> {
    fn check(&self) -> Result<()> {
        self.stops.iter().try_for_each(|stop| check_cancel(stop))
    }

    fn change<T>(&self, change: impl FnOnce(&mut RemoteMetrics) -> T) -> T {
        let (mut change, mut result) = (Some(change), None);
        self.account.change(&mut |metrics| {
            result = change.take().map(|change| change(metrics));
        });
        result.expect("an account changes once")
    }

    /// Count a request, if the source may still make it.
    fn admit(&self, limits: &RemoteLimits, ask: &Ask) -> Result<Sent<'a>> {
        self.check()?;
        let (first, bytes) = match ask.part {
            Some(Part::From(first, bytes)) => (first, bytes),
            Some(Part::Last(bytes)) => (0, bytes),
            None => (0, 0),
        };
        self.change(|metrics| {
            check_budget(limits, metrics, bytes)?;
            metrics.requests += 1;
            if ask.method == Method::HEAD {
                metrics.head_requests += 1;
            } else {
                metrics.get_requests += 1;
            }
            metrics.expected_bytes += bytes;
            anyhow::Ok(())
        })?;
        Ok(Sent {
            task: *self,
            range: (ask.method == Method::GET).then_some((first, bytes)),
            missing: bytes,
            started: Instant::now(),
            accepted: false,
        })
    }
}

/// Check that a source may make one more request, for so many bytes.
pub(crate) fn check_budget(
    limits: &RemoteLimits,
    metrics: &RemoteMetrics,
    bytes: u64,
) -> Result<()> {
    ensure!(
        metrics.requests - metrics.budget_requests_base < limits.max_requests,
        "HTTP request budget exhausted: `http.max_requests` allows {} for a query",
        limits.max_requests
    );
    check_download_budget(limits, metrics, bytes)
}

fn check_download_budget(limits: &RemoteLimits, metrics: &RemoteMetrics, bytes: u64) -> Result<()> {
    let received = metrics.received_bytes - metrics.budget_received_bytes_base;
    ensure!(
        received
            .checked_add(metrics.expected_bytes)
            .and_then(|sum| sum.checked_add(bytes))
            .is_some_and(|sum| sum <= limits.max_download_bytes),
        "HTTP download budget exhausted: `http.max_download_bytes` allows {} for a query",
        limits.max_download_bytes
    );
    Ok(())
}

/// A request that is counted. It has failed, unless somebody accepts the answer.
struct Sent<'a> {
    task: Task<'a>,
    /// The first byte of the file and how many, if any bytes of it were asked for.
    range: Option<(u64, u64)>,
    /// How many bytes have not arrived yet.
    missing: u64,
    started: Instant,
    accepted: bool,
}

impl Sent<'_> {
    /// The answer will have so many bytes.
    fn expect(&mut self, limits: &RemoteLimits, bytes: u64) -> Result<()> {
        self.range = Some((0, bytes));
        self.missing = bytes;
        self.task.change(|metrics| {
            let result = check_download_budget(limits, metrics, bytes);
            metrics.expected_bytes += bytes;
            result
        })
    }

    fn arrived(&mut self, limits: &RemoteLimits, bytes: usize) -> Result<()> {
        let expected = self.missing.min(bytes as u64);
        self.missing -= expected;
        self.task.change(|metrics| {
            metrics.expected_bytes -= expected;
            metrics.received_bytes += bytes as u64;
            check_download_budget(limits, metrics, 0)
        })
    }

    fn accept(mut self) {
        self.accepted = true;
    }

    /// The answer says that the file is somewhere else.
    fn redirected(mut self) {
        self.range = None;
        self.accepted = true;
    }
}

impl Drop for Sent<'_> {
    fn drop(&mut self) {
        self.task.change(|metrics| {
            metrics.expected_bytes -= self.missing;
            metrics.request_ms += self.started.elapsed().as_secs_f64() * 1000.0;
            metrics.failed_requests += u64::from(!self.accepted);
            if let Some((offset, length)) = self.range
                && metrics.ranges.len() < MAX_RANGES
            {
                metrics.ranges.push(RemoteRange {
                    offset,
                    length,
                    accepted: self.accepted,
                });
            }
        });
    }
}

/// Some bytes of a file.
#[derive(Clone, Copy)]
enum Part {
    /// The first one, and how many.
    From(u64, u64),
    /// So many at the end of the file.
    Last(u64),
}

/// What to ask a server for.
struct Ask<'a> {
    method: Method,
    url: &'a Url,
    part: Option<Part>,
    /// Only if the file still has this ETag.
    etag: Option<&'a str>,
}

impl Ask<'_> {
    fn is_like(&self, (method, url): &(Method, Url)) -> bool {
        self.method == *method && self.url == url
    }
}

/// Why a request did not work.
enum Trouble {
    /// The next one can work.
    Passing(Setback),
    /// The next one would fail too, or nobody wants it.
    Lasting(Error),
}

struct Setback {
    why: String,
    /// How long the server asks to wait.
    wait: Duration,
    /// Whether a good part of the answer has arrived, and need not be sent again.
    progress: bool,
}

impl From<Error> for Trouble {
    fn from(error: Error) -> Self {
        Self::Lasting(error)
    }
}

impl Trouble {
    fn passing(why: impl Into<String>) -> Self {
        Self::Passing(Setback {
            why: why.into(),
            wait: Duration::ZERO,
            progress: false,
        })
    }
}

/// What a server has at an address.
pub(crate) enum Whole {
    /// The bytes of a file. The version is an error if the server does not say enough about it.
    File(Vec<u8>, Result<Version>),
    Missing,
    /// The server does not allow to read this. Some say so as well if there is no such file.
    Hidden(Error),
}

/// The servers of a source, and how it asks them.
pub(crate) struct Server {
    pub limits: RemoteLimits,
    /// Sent to the address that the caller gave, and to no other server.
    pub headers: HeaderMap,
    allow_http: bool,
    redirects: usize,
    needs_strong_etag: bool,
    /// Whether a server has ever answered.
    has_answered: AtomicBool,
    /// Whether requests without a body (HEAD) are no use here.
    without_head: AtomicBool,
    /// Whether it is no use to ask for the end of a file without knowing its length.
    without_ends: AtomicBool,
    clients: Mutex<Vec<(String, Own<Client>)>>,
    /// Where servers said that files are now. This can depend on the kind of request.
    moved: Mutex<VecDeque<((Method, Url), Url)>>,
}

impl Server {
    pub fn new(limits: RemoteLimits, options: Option<&HttpOptions>) -> Result<Self> {
        Ok(Self {
            limits,
            headers: options.map_or_else(|| Ok(HeaderMap::new()), headers)?,
            allow_http: options.is_none_or(|options| options.allow_http),
            redirects: options.map_or(0, |options| options.redirects),
            needs_strong_etag: options.is_none_or(|options| options.require_strong_etag),
            has_answered: AtomicBool::new(false),
            without_head: AtomicBool::new(false),
            without_ends: AtomicBool::new(false),
            clients: Mutex::default(),
            moved: Mutex::default(),
        })
    }

    /// Check an address where a file may be.
    pub fn address(&self, location: &str) -> Result<Url> {
        match buckets::is_address(location) {
            true => buckets::address(location),
            false => self.address_of_server(location),
        }
    }

    fn address_of_server(&self, location: &str) -> Result<Url> {
        let url = Url::parse(location).context("invalid URL of a remote source")?;
        ensure!(
            matches!(url.scheme(), "http" | "https"),
            "remote source must use HTTP(S)"
        );
        ensure!(
            url.scheme() == "https" || self.allow_http,
            "plain HTTP requires explicit allow_http"
        );
        ensure!(
            url.username().is_empty() && url.password().is_none() && url.fragment().is_none(),
            "a URL cannot have a user, a password or a fragment"
        );
        Ok(url)
    }

    /// The length and the version of a file, or `None` if the server has no such file.
    pub fn describe(&self, url: &Url, task: &Task) -> Result<Option<Version>> {
        self.describe_if(url, None, task)
    }

    fn describe_if(&self, url: &Url, etag: Option<&str>, task: &Task) -> Result<Option<Version>> {
        // The signature of an address is often valid for only one kind of request.
        if url.query().is_none() && !self.without_head.load(Relaxed) {
            let ask = Ask {
                method: Method::HEAD,
                url,
                part: None,
                etag,
            };
            let found = self.persist(task, || {
                let (answer, sent) = self.send(&ask, task)?;
                let found = match answer.status() {
                    _ if is_missing(&answer) => Some(None),
                    StatusCode::OK => self.version_of_whole(answer.headers())?.map(Some),
                    other if is_changed(other) => return Err(refusal(&answer).into()),
                    _ => None,
                };
                sent.accept();
                Ok(found)
            })?;
            if let Some(found) = found {
                return Ok(found);
            }
            self.without_head.store(true, Relaxed);
        }
        Ok(self.start(url, 1, etag, task)?.map(|(version, _)| version))
    }

    /// Check that a file is still what it was.
    pub fn verify(&self, url: &Url, version: &Version, task: &Task) -> Result<()> {
        let found = self.describe_if(url, version.condition(), task)?;
        let result = found
            .context("the remote source is gone")
            .and_then(|found| version.check(&found));
        if result.is_err() {
            // The server did answer, but not what it should.
            task.change(|metrics| metrics.failed_requests += 1);
        }
        result
    }

    /// The version and the first bytes of a file, or `None` if the server has no such file.
    pub fn start(
        &self,
        url: &Url,
        bytes: usize,
        etag: Option<&str>,
        task: &Task,
    ) -> Result<Option<(Version, Vec<u8>)>> {
        let part = Part::From(0, bytes as u64);
        let ask = Ask {
            method: Method::GET,
            url,
            part: Some(part),
            etag,
        };
        self.persist(task, || {
            let (answer, sent) = self.send(&ask, task)?;
            if is_missing(&answer) {
                sent.accept();
                return Ok(None);
            }
            let version = self.check_part(&answer, part)?;
            let length = version.length.min(bytes as u64) as usize;
            Ok(Some((version, self.receive_all(answer, length, sent)?)))
        })
    }

    /// The version and the last bytes of a file, or `None` if the server has no such file.
    pub fn end(&self, url: &Url, bytes: usize, task: &Task) -> Result<Option<(Version, Vec<u8>)>> {
        let part = Part::Last(bytes as u64);
        let ask = Ask {
            method: Method::GET,
            url,
            part: Some(part),
            etag: None,
        };
        if !self.without_ends.load(Relaxed) {
            let found = self.persist(task, || {
                let (answer, sent) = self.send(&ask, task)?;
                if is_missing(&answer) {
                    sent.accept();
                    return Ok(Some(None));
                }
                let version = match self.check_part(&answer, part) {
                    Ok(version) => version,
                    Err(error)
                        if matches!(
                            answer.status(),
                            StatusCode::OK | StatusCode::RANGE_NOT_SATISFIABLE
                        ) || (answer.status() == StatusCode::BAD_REQUEST
                            && buckets::why(&answer).is_empty())
                            || (answer.status() == StatusCode::PARTIAL_CONTENT
                                && error
                                    .to_string()
                                    .contains("remote Content-Range does not match")) =>
                    {
                        // Some servers send the whole file, the beginning, or say that this is not possible.
                        sent.accept();
                        return Ok(None);
                    }
                    Err(error) => return Err(error.into()),
                };
                let length = version.length.min(bytes as u64) as usize;
                let body = self.receive_all(answer, length, sent)?;
                Ok(Some(Some((version, body))))
            })?;
            if let Some(found) = found {
                return Ok(found);
            }
            self.without_ends.store(true, Relaxed);
        }
        let Some(version) = self.describe(url, task)? else {
            return Ok(None);
        };
        let length = version.length.min(bytes as u64);
        let body = self.read(url, &version, version.length - length, length, task)?;
        Ok(Some((version, body)))
    }

    /// A part of a file. If a connection fails, the next one continues where it stopped.
    pub fn read(
        &self,
        url: &Url,
        version: &Version,
        offset: u64,
        length: u64,
        task: &Task,
    ) -> Result<Vec<u8>> {
        let whole = usize::try_from(length).context("HTTP range too large for host")?;
        let mut body = Vec::with_capacity(whole);
        self.persist(task, || {
            let before = body.len();
            let part = Part::From(offset + before as u64, (whole - before) as u64);
            let ask = Ask {
                method: Method::GET,
                url,
                part: Some(part),
                etag: version.condition(),
            };
            let (answer, mut sent) = self.send(&ask, task)?;
            version.check(&self.check_part(&answer, part)?)?;
            let mut result = self.receive(answer, whole, &mut body, &mut sent);
            if result.is_ok() && body.len() < whole {
                result = Err(Trouble::passing("the connection was cut off"));
            }
            if let Err(Trouble::Passing(setback)) = &mut result {
                setback.progress = body.len() - before >= HTTP_SCRATCH_BYTES;
            }
            result.map(|()| sent.accept())
        })?;
        task.change(|metrics| metrics.accepted_bytes += length);
        Ok(body)
    }

    /// A whole file of at most `most` bytes.
    pub fn whole(&self, url: &Url, most: usize, task: &Task) -> Result<Whole> {
        let ask = Ask {
            method: Method::GET,
            url,
            part: None,
            etag: None,
        };
        self.persist(task, || {
            let (answer, mut sent) = self.send(&ask, task)?;
            match answer.status() {
                StatusCode::OK => check_encoding(answer.headers())?,
                _ if is_missing(&answer) => {
                    sent.accept();
                    return Ok(Whole::Missing);
                }
                StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN | StatusCode::NOT_FOUND => {
                    return Ok(Whole::Hidden(refusal(&answer)));
                }
                StatusCode::CONFLICT if !buckets::why(&answer).is_empty() => {
                    return Ok(Whole::Hidden(refusal(&answer)));
                }
                _ => return Err(refusal(&answer).into()),
            }
            if let Some(length) = number(answer.headers(), header::CONTENT_LENGTH) {
                if length > most as u64 {
                    return Err(anyhow!("it has {length} bytes, and may have {most}").into());
                }
                sent.expect(&self.limits, length)?;
            }
            let headers = answer.headers().clone();
            let mut body = Vec::new();
            self.receive(answer, most, &mut body, &mut sent)?;
            sent.range = Some((0, body.len() as u64));
            sent.accept();
            task.change(|metrics| metrics.accepted_bytes += body.len() as u64);
            let version = self.version(&headers, body.len() as u64);
            Ok(Whole::File(body, version))
        })
    }

    /// Try until it works, or until it has failed too often.
    fn persist<T>(
        &self,
        task: &Task,
        mut attempt: impl FnMut() -> Result<T, Trouble>,
    ) -> Result<T> {
        let mut failures = 0;
        loop {
            let setback = match attempt() {
                Ok(value) => return Ok(value),
                Err(Trouble::Lasting(error)) => return Err(error),
                Err(Trouble::Passing(setback)) => setback,
            };
            if setback.progress {
                failures = 0;
            }
            let retries = if self.has_answered.load(Relaxed) {
                self.limits.retries
            } else {
                self.limits.retries.min(FIRST_RETRIES)
            };
            if failures >= retries {
                let times = match retries {
                    0 => String::new(),
                    1 => ", also at a second try".to_owned(),
                    n => format!(", also after {n} more tries"),
                };
                bail!("{}{times}", setback.why);
            }
            let budget = task.change(|metrics| check_budget(&self.limits, metrics, 0));
            if let Err(spent) = budget {
                bail!("{}; {spent}", setback.why);
            }
            pause(failures, setback.wait, task)?;
            task.change(|metrics| metrics.retries += 1);
            failures += 1;
        }
    }

    /// Send a request, and go where the server says that the file is.
    fn send<'a>(&self, ask: &Ask, task: &Task<'a>) -> Result<(Response, Sent<'a>), Trouble> {
        if let Some(place) = Place::of(ask.url) {
            return self.send_to_bucket(place, ask, task);
        }
        let known = self.moved_to(ask);
        let mut from_before = known.is_some();
        let mut url = known.unwrap_or_else(|| ask.url.clone());
        let mut redirects = 0;
        loop {
            let sent = task.admit(&self.limits, ask)?;
            let headers = self.headers_of(ask, url.origin() == ask.url.origin())?;
            let request = self.client(&url)?.request(ask.method.clone(), url.clone());
            let answer = request.headers(headers).send();
            let status = answer.as_ref().map(Response::status);
            if from_before && !status.is_ok_and(|s| s.is_success() || is_changed(s)) {
                // Where a server sends its visitors often works only for some minutes.
                self.forget(&url);
            }
            let answer = self.look_at(answer, task)?;
            let status = answer.status();
            if from_before && status.is_client_error() && !is_changed(status) {
                sent.redirected();
                (url, from_before) = (ask.url.clone(), false);
                continue;
            }
            if !matches!(status.as_u16(), 301 | 302 | 303 | 307 | 308) {
                if redirects > 0 && status.is_success() {
                    self.remember(ask, url);
                }
                return Ok((answer, sent));
            }
            if redirects == self.redirects {
                return Err(match redirects {
                    0 => anyhow!("the server says that the file is somewhere else (HTTP {status}); `http.redirects` allows to go there"),
                    n => anyhow!("the server redirects more than {n} times"),
                }.into());
            }
            let place = answer.headers().get(header::LOCATION);
            let place = place.and_then(|place| url.join(place.to_str().ok()?).ok());
            let mut place =
                place.context("the server redirects to an address that is not valid")?;
            place.set_fragment(None);
            // This never leads to a bucket, which could need the keys of this computer.
            url = self
                .address_of_server(place.as_str())
                .context("after a redirect")?;
            redirects += 1;
            sent.redirected();
        }
    }

    /// Send a request for a file in a bucket, in the way that its server wants.
    fn send_to_bucket<'a>(
        &self,
        place: Place,
        ask: &Ask,
        task: &Task<'a>,
    ) -> Result<(Response, Sent<'a>), Trouble> {
        let mut visit = Visit::new(place, &self.headers);
        loop {
            let sent = task.admit(&self.limits, ask)?;
            let mut headers = self.headers_of(ask, true)?;
            let url = visit.next(&ask.method, &mut headers)?;
            let request = self.client(&url)?.request(ask.method.clone(), url);
            let answer = self.look_at(request.headers(headers).send(), task)?;
            if let Some(answer) = visit.judge(answer)? {
                return Ok((answer, sent));
            }
            sent.redirected();
        }
    }

    /// The headers of a request, with those of the caller if they are for this server.
    fn headers_of(&self, ask: &Ask, with_own: bool) -> Result<HeaderMap> {
        let mut headers = if with_own {
            self.headers.clone()
        } else {
            HeaderMap::new()
        };
        headers.insert(
            header::ACCEPT_ENCODING,
            HeaderValue::from_static("identity"),
        );
        if let Some(part) = ask.part {
            let bytes = match part {
                Part::From(first, length) => format!("bytes={first}-{}", first + length - 1),
                Part::Last(length) => format!("bytes=-{length}"),
            };
            headers.insert(header::RANGE, HeaderValue::from_str(&bytes)?);
        }
        if let Some(etag) = ask.etag {
            let etag = HeaderValue::from_str(etag).context("the ETag is not valid")?;
            headers.insert(header::IF_MATCH, etag);
        }
        Ok(headers)
    }

    /// Whether there is an answer, and one that would not be better a moment later.
    fn look_at(&self, answer: reqwest::Result<Response>, task: &Task) -> Result<Response, Trouble> {
        task.check()?;
        let answer = answer.map_err(|error| self.trouble(&error, error.is_connect()))?;
        self.has_answered.store(true, Relaxed);
        let status = answer.status();
        if is_passing(status) {
            let seconds = number(answer.headers(), header::RETRY_AFTER).unwrap_or(0);
            return Err(Trouble::Passing(Setback {
                why: format!("the server cannot answer now (HTTP {status})"),
                wait: Duration::from_secs(seconds).min(LONGEST_WAIT),
                progress: false,
            }));
        }
        Ok(answer)
    }

    fn client(&self, url: &Url) -> Result<Client> {
        let origin = url.origin().ascii_serialization();
        let make = || shared_client(url, Duration::from_secs(self.limits.timeout_seconds));
        let mut clients = self.clients.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((_, client)) = clients.iter_mut().find(|(known, _)| *known == origin) {
            // Its connections need a thread of the process that made them.
            return client.renew(make).cloned();
        }
        let client = make()?;
        if clients.len() == 4 {
            clients.remove(0);
        }
        clients.push((origin, Own::new(client.clone())));
        Ok(client)
    }

    /// Where a file was the last time that it was not at its address.
    fn moved_to(&self, ask: &Ask) -> Option<Url> {
        let moved = self.moved.lock().unwrap_or_else(PoisonError::into_inner);
        let entry = moved.iter().rfind(|(from, _)| ask.is_like(from))?;
        Some(entry.1.clone())
    }

    fn forget(&self, place: &Url) {
        let mut moved = self.moved.lock().unwrap_or_else(PoisonError::into_inner);
        moved.retain(|(_, known)| known != place);
    }

    fn remember(&self, ask: &Ask, place: Url) {
        let mut moved = self.moved.lock().unwrap_or_else(PoisonError::into_inner);
        moved.retain(|(from, _)| !ask.is_like(from));
        if moved.len() == 64 {
            moved.pop_front();
        }
        moved.push_back(((ask.method.clone(), ask.url.clone()), place));
    }

    /// Why there was no answer, or not a whole one. An address is never part of it, because it can
    /// contain a signature.
    fn trouble(&self, error: &dyn std::error::Error, is_connect: bool) -> Trouble {
        let cause = cause(error);
        if cause.contains("certificate") {
            return Trouble::Lasting(anyhow!(
                "the certificate of the server is not trusted ({cause}); SSL_CERT_FILE can name a file with others to trust"
            ));
        }
        let seconds = self.limits.timeout_seconds;
        Trouble::passing(if cause.contains("timed out") {
            format!("the server did not answer for {seconds} seconds")
        } else if is_connect {
            format!("no connection to the server ({cause})")
        } else {
            format!("the connection was cut off ({cause})")
        })
    }

    /// The bytes of an answer that has so many.
    fn receive_all(
        &self,
        answer: Response,
        length: usize,
        mut sent: Sent,
    ) -> Result<Vec<u8>, Trouble> {
        let mut body = Vec::with_capacity(length);
        self.receive(answer, length, &mut body, &mut sent)?;
        if body.len() < length {
            return Err(Trouble::passing("the connection was cut off"));
        }
        (sent.task).change(|metrics| metrics.accepted_bytes += length as u64);
        sent.accept();
        Ok(body)
    }

    /// Add the bytes of an answer to `body`, which may then have at most `most` bytes.
    fn receive(
        &self,
        answer: Response,
        most: usize,
        body: &mut Vec<u8>,
        sent: &mut Sent,
    ) -> Result<(), Trouble> {
        let (started, before) = (Instant::now(), body.len());
        let mut reader = answer.take((most - before) as u64 + 1);
        let mut chunk = vec![0; HTTP_SCRATCH_BYTES];
        loop {
            sent.task.check()?;
            let read = reader.read(&mut chunk);
            let arrived = sent.arrived(&self.limits, *read.as_ref().unwrap_or(&0));
            sent.task.check()?;
            arrived?;
            let count = read.map_err(|error| self.trouble(&error, false))?;
            if count == 0 {
                return Ok(());
            }
            if body.len() + count > most {
                return Err(anyhow!("the server sends more bytes than it should").into());
            }
            body.extend_from_slice(&chunk[..count]);
            let arrived = (body.len() - before) as f64;
            let allowed = self.limits.timeout_seconds as f64 + arrived / SLOWEST;
            if started.elapsed().as_secs_f64() > allowed {
                return Err(Trouble::passing("the server sends next to nothing"));
            }
        }
    }

    /// Check that an answer has the bytes that were asked for, up to the end of the file. Return
    /// the version of the file.
    fn check_part(&self, answer: &Response, part: Part) -> Result<Version> {
        // Look at this first. The whole file could be very large.
        ensure!(
            answer.status() == StatusCode::PARTIAL_CONTENT,
            refusal(answer)
        );
        let headers = answer.headers();
        check_encoding(headers)?;
        let range = text(headers, header::CONTENT_RANGE);
        let total = range
            .rsplit_once('/')
            .and_then(|(_, total)| total.parse::<u64>().ok());
        let total = total.context("the server does not say which bytes it sends")?;
        let (first, end) = match part {
            Part::From(first, length) => (first, total.min(first.saturating_add(length))),
            Part::Last(length) => (total.saturating_sub(length), total),
        };
        ensure!(
            end > first && range == format!("bytes {first}-{}/{total}", end - 1),
            "remote Content-Range does not match the request"
        );
        ensure!(
            number(headers, header::CONTENT_LENGTH).is_none_or(|length| length == end - first),
            "remote Content-Length does not match the request"
        );
        self.version(headers, total)
    }

    /// The version that an answer without a body describes, unless it does not say everything.
    fn version_of_whole(&self, headers: &HeaderMap) -> Result<Option<Version>> {
        let length = number(headers, header::CONTENT_LENGTH).filter(|&length| length > 0);
        length
            .map(|length| self.version(headers, length))
            .transpose()
    }

    fn version(&self, headers: &HeaderMap, length: u64) -> Result<Version> {
        let (etag, mut modified) = (text(headers, header::ETAG), String::new());
        if !is_strong(etag) {
            ensure!(
                !self.needs_strong_etag,
                "the remote source has no strong ETag, which would tell when it changes"
            );
            modified = text(headers, header::LAST_MODIFIED).to_owned();
            ensure!(
                !etag.is_empty() || !modified.is_empty(),
                "the server does not tell when the remote source changes"
            );
        }
        Ok(Version {
            length,
            etag: etag.to_owned(),
            modified,
        })
    }
}

/// The headers that a caller wants to send, such as a password.
fn headers(options: &HttpOptions) -> Result<HeaderMap> {
    ensure!(
        options.headers.len() + options.header_env.len() <= 32,
        "too many HTTP authentication headers"
    );
    let mut headers = HeaderMap::new();
    let mut insert = |name: &str, value: &str| {
        ensure!(
            name.len() <= 128 && value.len() <= 8192,
            "HTTP header exceeds budget"
        );
        let name = HeaderName::from_bytes(name.as_bytes()).context("invalid HTTP header name")?;
        let own = [
            header::RANGE,
            header::IF_MATCH,
            header::ACCEPT_ENCODING,
            header::HOST,
            header::CONTENT_LENGTH,
        ];
        ensure!(
            !own.contains(&name),
            "reserved HTTP header cannot be overridden"
        );
        let value =
            HeaderValue::from_str(value).map_err(|_| anyhow!("invalid HTTP header value"))?;
        ensure!(
            headers.insert(name, value).is_none(),
            "duplicate HTTP header"
        );
        Ok(())
    };
    for (name, value) in &options.headers {
        insert(name, value)?;
    }
    for (name, variable) in &options.header_env {
        let is_name = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
        ensure!(
            (1..=128).contains(&variable.len()) && variable.bytes().all(is_name),
            "invalid credential environment variable name"
        );
        let value = env::var(variable)
            .map_err(|_| anyhow!("configured credential environment variable is unavailable"))?;
        insert(name, &value)?;
    }
    Ok(headers)
}

fn text(headers: &HeaderMap, name: HeaderName) -> &str {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
}

fn number(headers: &HeaderMap, name: HeaderName) -> Option<u64> {
    text(headers, name).parse().ok()
}

fn check_encoding(headers: &HeaderMap) -> Result<()> {
    ensure!(
        ["", "identity"].contains(&text(headers, header::CONTENT_ENCODING)),
        "HTTP content encoding is unsupported"
    );
    Ok(())
}

/// Whether a server that gives this status can work again soon.
pub(crate) fn is_passing(status: StatusCode) -> bool {
    matches!(
        status.as_u16(),
        408 | 429 | 500 | 502 | 503 | 504 | 520..=524
    )
}

/// Whether the server says that the file is not the same any more.
fn is_changed(status: StatusCode) -> bool {
    [
        StatusCode::PRECONDITION_FAILED,
        StatusCode::RANGE_NOT_SATISFIABLE,
    ]
    .contains(&status)
}

/// Whether a server says that it has no such file, and not only that it would not say so.
fn is_missing(answer: &Response) -> bool {
    answer.status() == StatusCode::NOT_FOUND && buckets::why(answer).is_empty()
}

/// Why an answer is of no use.
fn refusal(answer: &Response) -> Error {
    let (status, more) = (answer.status(), buckets::why(answer));
    let why = match status.as_u16() {
        416 => "the server has no such bytes: the remote source is empty, or has changed",
        _ if is_changed(status) => "the remote source changed",
        200 => "the server sends only whole files, and not a part of one: download the file first",
        400 | 401 | 403 | 404 | 409 if !more.is_empty() => {
            "the server does not allow this, or it has no such file"
        }
        401 | 403 => "the server does not allow this",
        404 | 410 => "the server has no such file",
        _ => "the server gives an answer that is of no use",
    };
    anyhow!("{why} (HTTP {status}){more}")
}

/// The first cause of an error, which says the most. It does not contain the address.
pub(crate) fn cause(error: &dyn std::error::Error) -> String {
    let mut cause = error.source();
    let mut text = error.to_string();
    text.truncate(text.find(" for url (").unwrap_or(text.len()));
    while let Some(error) = cause {
        text = error.to_string();
        cause = error.source();
    }
    text
}

/// Wait before another try: longer after each failure, and not equally long in all threads.
fn pause(failures: u32, at_least: Duration, task: &Task) -> Result<()> {
    let longest = PAUSE
        .saturating_mul(1 << failures.min(16))
        .min(LONGEST_PAUSE);
    let part = RandomState::new().hash_one(0) as f64 / u64::MAX as f64;
    let end = Instant::now() + longest.mul_f64(0.5 + part / 2.0).max(at_least);
    loop {
        task.check()?;
        let left = end.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Ok(());
        }
        thread::sleep(left.min(Duration::from_millis(20)));
    }
}

#[cfg(test)]
pub(crate) mod tests;
