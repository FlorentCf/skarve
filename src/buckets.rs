//! Files in buckets: those of Amazon S3 and of all services that work like it, of Google Cloud
//! Storage, and of Azure Blob Storage.
//!
//! In the whole program, such a file is known by an address like `s3://bucket/folder/file.tif`. It
//! becomes the address of a server only when a request is sent, and gets a signature then if there
//! are keys. So neither of them can show up in a message, or in the identity of a raster.
use crate::{per_process::PerProcess, xml::Element};
use anyhow::{Context, Result, ensure};
use keys::{Keys, Settings};
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, percent_decode_str, utf8_percent_encode};
use reqwest::{
    Method, Url,
    blocking::Response,
    header::{self, HeaderMap, HeaderName, HeaderValue},
};
use std::{
    collections::HashMap,
    io::Read,
    sync::{Arc, Mutex, PoisonError},
    time::{Duration, Instant},
};

mod aws;
mod azure;
mod google;
mod keys;
mod listing;
mod signature;

pub(crate) use listing::matching;

/// Whose buckets they are.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Cloud {
    Amazon,
    Google,
    Azure,
}

/// How addresses begin. Other programs have more than one word for some.
const BEGINNINGS: [(&str, Cloud); 10] = [
    ("s3://", Cloud::Amazon),
    ("s3a://", Cloud::Amazon),
    ("gs://", Cloud::Google),
    ("gcs://", Cloud::Google),
    ("az://", Cloud::Azure),
    ("azure://", Cloud::Azure),
    ("abfs://", Cloud::Azure),
    ("abfss://", Cloud::Azure),
    ("wasb://", Cloud::Azure),
    ("wasbs://", Cloud::Azure),
];

/// The characters that stay as they are in the address of a file. The servers sign the others in
/// this form, too.
const PLAIN: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');
const PLAIN_PATH: &AsciiSet = &PLAIN.remove(b'/');

/// Write a name as a part of an address.
fn encode(text: &str) -> String {
    utf8_percent_encode(text, PLAIN).to_string()
}

/// Write the name of a file with its folders as a part of an address.
pub(crate) fn encode_path(name: &str) -> String {
    utf8_percent_encode(name, PLAIN_PATH).to_string()
}

fn split(location: &str) -> Option<(Cloud, &str)> {
    let mut all = BEGINNINGS.into_iter();
    all.find_map(|(beginning, cloud)| Some((cloud, location.strip_prefix(beginning)?)))
}

/// Whether this is the address of a file in a bucket.
pub(crate) fn is_address(location: &str) -> bool {
    split(location).is_some()
}

/// The name of a file in a bucket with its folders, for the address of the file. `None` if this is
/// the address of something else.
pub(crate) fn name_of(location: &str) -> Option<&str> {
    let (_, rest) = split(location)?;
    Some(rest.split_once('/').map_or("", |(_, name)| name))
}

/// The address by which the rest of this program knows a file in a bucket.
pub(crate) fn address(location: &str) -> Result<Url> {
    find(location)?.url()
}

/// Read an address that somebody wrote. If the settings for buckets have changed since the last
/// time, the new ones count from now on.
fn find(location: &str) -> Result<Place> {
    let place = Place::parse(location)?;
    let settings = place.cloud.settings();
    with_state(place.cloud, |state| {
        if state.settings != settings {
            *state = State::new(place.cloud, settings);
        }
    });
    Ok(place)
}

/// A file in a bucket.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Place {
    cloud: Cloud,
    /// The storage account at Azure, or its server. Empty for the others.
    account: String,
    bucket: String,
    /// The name of the file with its folders, as a part of an address.
    path: String,
    query: Option<String>,
}

impl Place {
    /// Read an address that somebody wrote. In a name, every character stands for itself: `?`, `#`
    /// and `%` too.
    fn parse(location: &str) -> Result<Self> {
        let (cloud, rest) = split(location).context("this is not the address of a bucket")?;
        let (bucket, name) = rest.split_once('/').unwrap_or((rest, ""));
        let [account, bucket, name] = match cloud {
            Cloud::Azure => azure::parts(bucket, name, &azure::Azure::new(cloud.settings()))?,
            _ => [String::new(), bucket.to_owned(), name.to_owned()],
        };
        let is_name = |b: u8| b.is_ascii_alphanumeric() || b"-._$".contains(&b);
        ensure!(
            (1..=255).contains(&bucket.len())
                && bucket.bytes().all(is_name)
                && !bucket.starts_with('.')
                && !bucket.ends_with('.')
                && !bucket.contains(".."),
            "{bucket:?} is not the name of a bucket"
        );
        ensure!(
            !name.chars().any(char::is_control),
            "the name of a file in a bucket has characters that are not allowed"
        );
        // On their way to the server, these would lead to another file.
        ensure!(
            name.split('/').all(|folder| ![".", ".."].contains(&folder)),
            "the name of a file in a bucket cannot have a folder . or .."
        );
        Ok(Self {
            cloud,
            account,
            bucket,
            path: encode_path(&name),
            query: None,
        })
    }

    fn url(&self) -> Result<Url> {
        let Self {
            account,
            bucket,
            path,
            ..
        } = self;
        let address = match self.cloud {
            Cloud::Amazon => format!("s3://{bucket}/{path}"),
            Cloud::Google => format!("gs://{bucket}/{path}"),
            Cloud::Azure => format!("az://{account}/{bucket}/{path}"),
        };
        Url::parse(&address).context("the address of a file in a bucket is not valid")
    }

    /// The other way round. `None` for the address of a server.
    pub fn of(url: &Url) -> Option<Self> {
        let cloud = match url.scheme() {
            "s3" => Cloud::Amazon,
            "gs" => Cloud::Google,
            "az" => Cloud::Azure,
            _ => return None,
        };
        let host = url.host_str()?.to_owned();
        let path = url.path();
        let path = path.strip_prefix('/').unwrap_or(path);
        let (account, bucket, path) = match cloud {
            Cloud::Azure => {
                let (bucket, path) = path.split_once('/').unwrap_or((path, ""));
                (host, bucket.to_owned(), path)
            }
            _ => (String::new(), host, path),
        };
        let name = percent_decode_str(path).decode_utf8_lossy();
        Some(Self {
            cloud,
            account,
            bucket,
            path: encode_path(&name),
            query: url.query().map(str::to_owned),
        })
    }

    /// The address of the file on a server, given that of its bucket there.
    fn at(&self, bucket: &str) -> Result<Url> {
        // Without a name, it is the bucket itself.
        let slash = if self.path.is_empty() { "" } else { "/" };
        let url = Url::parse(&format!("{bucket}{slash}{}", self.path));
        let mut url = url.context("the address of the server for a bucket is not valid")?;
        url.set_query(self.query.as_deref());
        Ok(url)
    }
}

/// How this computer is set up to use one of the clouds.
trait Setup: Send + Sync {
    /// The address of a file on a server.
    fn address(&self, place: &Place, region: &str) -> Result<Url>;

    /// Where buckets are and signatures are valid, as long as no server says something else.
    fn region(&self) -> String;

    /// What every request says.
    fn headers(&self) -> Vec<(&'static str, String)>;

    /// The keys that somebody has set up here. `None` if there are none.
    fn keys(&self, account: &str) -> Result<Option<Keys>>;

    /// The keys that this computer gets because it belongs to the cloud, or because somebody is
    /// logged in. To look for them takes a while.
    fn keys_of_computer(&self) -> Result<Option<Keys>>;

    /// What to do if there are no keys.
    fn advice(&self) -> &'static str;
}

impl Cloud {
    /// The settings of this cloud, as they are now.
    fn settings(self) -> Settings {
        match self {
            Self::Amazon => Settings::read(&aws::NAMES, aws::files),
            Self::Google => Settings::read(&google::NAMES, google::files),
            Self::Azure => Settings::read(&azure::NAMES, azure::files),
        }
    }

    fn setup(self, settings: Settings) -> Arc<dyn Setup> {
        match self {
            Self::Amazon => Arc::new(aws::Amazon::new(settings)),
            Self::Google => Arc::new(google::Google::new(settings)),
            Self::Azure => Arc::new(azure::Azure::new(settings)),
        }
    }
}

/// How long to believe that a bucket does not allow something.
const DOUBT: Duration = Duration::from_secs(60);
/// How long before their end to get new keys.
const MARGIN: u64 = 300;

/// What earlier answers have shown about a bucket.
#[derive(Clone, Default)]
struct Known {
    region: Option<String>,
    /// Whether the last request that was allowed had a signature.
    allowed: Option<bool>,
    /// When requests without and with a signature were refused.
    refused: [Option<Instant>; 2],
}

impl Known {
    /// Whether it is of no use to ask with a signature, or without one.
    fn is_closed(&self, with_signature: bool) -> bool {
        let last = self.refused[usize::from(with_signature)];
        self.allowed != Some(with_signature) && last.is_some_and(|last| last.elapsed() < DOUBT)
    }
}

/// Keys, or why there are none.
struct Found {
    keys: Result<Option<Arc<Keys>>, String>,
    asked: Instant,
}

impl Found {
    /// Whether it is time to look again.
    fn is_old(&self, are_of_computer: bool) -> bool {
        let age = self.asked.elapsed();
        match &self.keys {
            Ok(Some(keys)) => keys.ends_within(MARGIN) && age > Duration::from_secs(5),
            Ok(None) => are_of_computer && age > DOUBT,
            Err(_) => age > Duration::from_secs(5),
        }
    }
}

/// What a process knows about one of the clouds, as long as nobody changes the settings. Those are
/// not read for every request, because other threads could be changing them.
struct State {
    settings: Settings,
    setup: Arc<dyn Setup>,
    /// By storage account, and whether they are those of the computer.
    keys: HashMap<(String, bool), Found>,
    buckets: HashMap<String, Known>,
}

impl State {
    fn new(cloud: Cloud, settings: Settings) -> Self {
        Self {
            setup: cloud.setup(settings.clone()),
            settings,
            keys: HashMap::new(),
            buckets: HashMap::new(),
        }
    }

    fn bucket(&mut self, place: &Place) -> &mut Known {
        if self.buckets.len() > 10_000 {
            self.buckets.clear();
        }
        let name = format!("{}/{}", place.account, place.bucket);
        self.buckets.entry(name).or_default()
    }

    /// Cached keys for a bucket if fresh, otherwise the `Setup` needed to fetch them without holding
    /// the global cloud lock across network I/O or subprocesses.
    fn cached_keys(
        &self,
        place: &Place,
        of_computer: bool,
        force_refresh: bool,
    ) -> Option<Result<Option<Arc<Keys>>, String>> {
        let key = keys_cache_key(place, of_computer);
        let found = self.keys.get(&key)?;
        if force_refresh && found.asked.elapsed() > Duration::from_secs(5) {
            return None;
        }
        (!found.is_old(of_computer)).then(|| found.keys.clone())
    }

    fn store_keys(
        &mut self,
        place: &Place,
        of_computer: bool,
        mut keys: Result<Option<Arc<Keys>>, String>,
    ) -> Result<Option<Arc<Keys>>, String> {
        if self.keys.len() > 1024 {
            self.keys.clear();
        }
        let key = keys_cache_key(place, of_computer);
        let old = self.keys.remove(&key).map(|found| found.keys);
        if let (Err(_), Some(Ok(Some(old)))) = (&keys, old)
            && !old.ends_within(0)
        {
            // They still work.
            keys = Ok(Some(old));
        }
        let asked = Instant::now();
        self.keys.insert(
            key,
            Found {
                keys: keys.clone(),
                asked,
            },
        );
        keys
    }
}

fn keys_cache_key(place: &Place, of_computer: bool) -> (String, bool) {
    let account = if of_computer {
        String::new()
    } else {
        place.account.clone()
    };
    (account, of_computer)
}

/// Fetch keys for a bucket without holding the cloud state mutex across blocking I/O.
fn first_keys(
    place: &Place,
    also_of_computer: bool,
    force_refresh: bool,
) -> Result<Option<Arc<Keys>>, String> {
    let mut trouble = None;
    for of_computer in [false, true] {
        if of_computer && !also_of_computer {
            break;
        }
        let cached_or_setup = with_state(place.cloud, |state| {
            match state.cached_keys(place, of_computer, force_refresh) {
                Some(cached) => Ok(cached),
                None => Err(Arc::clone(&state.setup)),
            }
        });
        let found = match cached_or_setup {
            Ok(cached) => cached,
            Err(setup) => {
                let fetched = match of_computer {
                    true => setup.keys_of_computer(),
                    false => setup.keys(&place.account),
                }
                .map(|keys| keys.map(Arc::new))
                .map_err(|error| format!("{error:#}"));
                with_state(place.cloud, |state| {
                    state.store_keys(place, of_computer, fetched)
                })
            }
        };
        match found {
            Ok(Some(keys)) => return Ok(Some(keys)),
            Ok(None) => {}
            Err(error) => trouble = trouble.or_else(|| Some(error)),
        }
    }
    trouble.map_or(Ok(None), Err)
}

/// Do something with what is known about a cloud.
fn with_state<T>(cloud: Cloud, task: impl FnOnce(&mut State) -> T) -> T {
    static STATES: [PerProcess<Mutex<Option<State>>>; 3] = [const { PerProcess::new() }; 3];
    let state = STATES[cloud as usize].get();
    let mut state = state.lock().unwrap_or_else(PoisonError::into_inner);
    task(state.get_or_insert_with(|| State::new(cloud, cloud.settings())))
}

/// Why the server of a bucket refuses something, for an error. It is a part of the answer.
#[derive(Clone)]
struct Why(String);

/// What to add to an error about an answer. Empty if there is nothing to say.
pub(crate) fn why(answer: &Response) -> &str {
    let why = answer.extensions().get::<Why>();
    why.map_or("", |why| &why.0)
}

/// An answer that says no.
struct Refusal {
    answer: Response,
    /// What the server says about it.
    said: String,
    /// Where the keys are from that signed the request.
    signed: Option<String>,
}

/// One request for a file in a bucket. It can take several tries, because an address does not say
/// where the bucket is, and whether its server wants a signature.
pub(crate) struct Visit {
    place: Place,
    setup: Arc<dyn Setup>,
    region: Option<String>,
    /// What the next request is signed with.
    keys: Option<Arc<Keys>>,
    /// Why there are none, although they are set up.
    trouble: Option<String>,
    refusals: Vec<Refusal>,
    /// How often a server said that the bucket is somewhere else.
    moves: u32,
    /// Whether cached keys were already refreshed after an auth refusal on this visit.
    refreshed: bool,
    /// Whether the caller has something else to show.
    is_signed: bool,
}

impl Visit {
    /// `headers` are those that the caller wants to send.
    pub fn new(place: Place, headers: &HeaderMap) -> Self {
        let is_signed = headers.contains_key(header::AUTHORIZATION);
        let (setup, known) = with_state(place.cloud, |state| {
            (Arc::clone(&state.setup), state.bucket(&place).clone())
        });
        let found = match known.allowed {
            _ if is_signed => Ok(None),
            Some(false) => Ok(None),
            // To look for those of the computer can take long, and most buckets that need no
            // keys that are set up need none at all.
            allowed => first_keys(&place, allowed == Some(true), false),
        };
        let (keys, trouble) = match found {
            Ok(keys) => (keys, None),
            Err(trouble) => (None, Some(trouble)),
        };
        Self {
            setup,
            region: known.region,
            keys,
            trouble,
            refusals: Vec::new(),
            moves: 0,
            refreshed: false,
            is_signed,
            place,
        }
    }

    fn region(&self) -> String {
        self.region.clone().unwrap_or_else(|| self.setup.region())
    }

    /// Where to send the next request. What it has to say is added to its headers.
    pub fn next(&self, method: &Method, headers: &mut HeaderMap) -> Result<Url> {
        let region = self.region();
        let mut url = self.setup.address(&self.place, &region)?;
        for (name, value) in self.setup.headers() {
            let value = HeaderValue::from_str(&value).context("a setting for buckets")?;
            headers.entry(name).or_insert(value);
        }
        if let Some(keys) = &self.keys {
            keys.sign(method, &mut url, headers, &region)?;
        }
        Ok(url)
    }

    /// Look at the answer to a request. `None` if another one can have a better answer.
    pub fn judge(&mut self, mut answer: Response) -> Result<Option<Response>> {
        let status = answer.status();
        let with_signature = self.keys.is_some();
        if !(status.is_client_error() || status.is_redirection()) {
            if status.is_success() {
                self.remember(|known| known.allowed = Some(with_signature));
            }
            return Ok(Some(answer));
        }
        let said = Said::read(&mut answer);
        if let Some(region) = said.region.filter(|region| *region != self.region())
            && self.moves < 2
        {
            self.moves += 1;
            self.remember(|known| known.region = Some(region.clone()));
            self.region = Some(region);
            return Ok(None);
        }
        ensure!(
            !["NoSuchBucket", "ContainerNotFound"].contains(&&said.code[..]),
            "there is no bucket {}",
            self.place.bucket
        );
        let is_refused = match status.as_u16() {
            401 | 403 => true,
            // The signature is wrong.
            400 => with_signature,
            // Azure does not tell strangers that there is something.
            404 | 409 if !with_signature => {
                ["ResourceNotFound", "PublicAccessNotPermitted"].contains(&&said.code[..])
            }
            _ => false,
        };
        if !is_refused {
            if matches!(status.as_u16(), 404 | 412 | 416) {
                self.remember(|known| known.allowed = Some(with_signature));
            }
            return Ok(Some(answer));
        }
        if with_signature
            && !self.refreshed
            && !self.is_signed
            && matches!(status.as_u16(), 401 | 403)
        {
            self.refreshed = true;
            let previous = self.keys.as_ref().map(Arc::as_ptr);
            if let Ok(Some(fresh)) = first_keys(&self.place, true, true)
                && Some(Arc::as_ptr(&fresh)) != previous
            {
                self.keys = Some(fresh);
                return Ok(None);
            }
        }
        self.remember(|known| known.refused[usize::from(with_signature)] = Some(Instant::now()));
        self.refusals.push(Refusal {
            answer,
            said: said.message,
            signed: self.keys.take().map(|keys| keys.from.clone()),
        });
        if self.refusals.len() == 1 && !self.is_signed && self.has_other_way(with_signature) {
            return Ok(None);
        }
        // The answer to a request with a signature says more.
        let at = self
            .refusals
            .iter()
            .position(|refusal| refusal.signed.is_some());
        let mut refusal = self.refusals.swap_remove(at.unwrap_or(0));
        let why = self.explain(&refusal);
        refusal.answer.extensions_mut().insert(Why(why));
        Ok(Some(refusal.answer))
    }

    /// Whether to ask once more: with a signature if there was none, and the other way round.
    fn has_other_way(&mut self, had_signature: bool) -> bool {
        let place = &self.place;
        let closed = with_state(place.cloud, |state| {
            state.bucket(place).is_closed(!had_signature)
        });
        if closed {
            return false;
        }
        if had_signature {
            self.keys = None;
            return true;
        }
        let (is_open, keys, trouble) = match first_keys(place, true, false) {
            Ok(keys) => (keys.is_some(), keys, None),
            Err(trouble) => (false, None, Some(trouble)),
        };
        self.keys = keys;
        self.trouble = self.trouble.take().or(trouble);
        is_open
    }

    /// Say why there is nothing better, and what can help.
    fn explain(&self, refusal: &Refusal) -> String {
        let Refusal { said, signed, .. } = refusal;
        let keys = match (signed, &self.trouble) {
            _ if self.is_signed => String::new(),
            (Some(from), _) => format!(" It was asked with {from}."),
            (None, Some(trouble)) => format!(" There are no keys to ask with: {trouble}"),
            (None, None) => format!(" It was asked without keys. {}", self.setup.advice()),
        };
        let colon = if said.is_empty() { "." } else { ": " };
        let end = if said.is_empty() || said.ends_with('.') {
            ""
        } else {
            "."
        };
        format!("{colon}{said}{end}{keys}")
    }

    /// Remember something about the bucket, unless the caller has other keys than everybody else.
    fn remember(&self, change: impl FnOnce(&mut Known)) {
        if !self.is_signed {
            with_state(self.place.cloud, |state| change(state.bucket(&self.place)));
        }
    }
}

/// What a server says in an answer that has no file.
#[derive(Default)]
struct Said {
    code: String,
    message: String,
    /// Where the bucket is, or signatures have to be from.
    region: Option<String>,
}

impl Said {
    fn read(answer: &mut Response) -> Self {
        let mut text = Vec::new();
        // Without it, the status says enough.
        let _ = answer.take(1 << 16).read_to_end(&mut text);
        let header = |name: &'static str| {
            let value = answer.headers().get(HeaderName::from_static(name));
            value.and_then(|value| Some(value.to_str().ok()?.to_owned()))
        };
        let mut said = Self::parse(&String::from_utf8_lossy(&text));
        if said.code.is_empty() {
            said.code = header("x-ms-error-code").unwrap_or_default();
        }
        let is_region = |region: &String| {
            let is_right = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
            (1..=40).contains(&region.len()) && region.bytes().all(is_right)
        };
        // It becomes a part of an address, which gets a signature.
        said.region = header("x-amz-bucket-region")
            .or(said.region)
            .filter(is_region);
        said
    }

    fn parse(text: &str) -> Self {
        let Some(error) = Element::parse(text.trim_start_matches('\u{feff}')) else {
            return Self::default();
        };
        let value = |name| error.text_of(name).unwrap_or_default().trim();
        // At Azure, more lines have the number of the request and the time.
        let message = [value("Message"), value("Details")];
        let message = message.map(|text| text.lines().next().unwrap_or_default().trim());
        let mut message = message.join(" ").trim().to_owned();
        message.truncate(message.floor_char_boundary(400));
        let region = Some(value("Region").to_owned()).filter(|region| !region.is_empty());
        Self {
            code: value("Code").to_owned(),
            message,
            region,
        }
    }
}

#[cfg(test)]
mod tests;
