//! What tells the server of a bucket who asks, and how to get it.
use super::{
    azure, encode,
    signature::{Moment, Signer, sha256},
};
use crate::http;
use anyhow::{Context, Result, anyhow, bail, ensure};
use reqwest::{
    Method, StatusCode, Url,
    header::{AUTHORIZATION, HOST, HeaderMap, HeaderName, HeaderValue},
};
use serde::{Deserialize, de::DeserializeOwned};
use std::{
    env, fs,
    io::{self, Read},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::mpsc::{self, Receiver},
    thread,
    time::{Duration, Instant, SystemTime},
};

/// Settings of this computer: variables of the environment, and files.
#[derive(Clone, Default, PartialEq)]
pub(super) struct Settings {
    values: Vec<(&'static str, String)>,
    home: Option<PathBuf>,
    /// When each file was changed, and how long it is.
    stamps: Vec<Option<(SystemTime, u64)>>,
}

impl Settings {
    /// Read the variables with these names. `files` returns where the files are.
    pub fn read(names: &[&'static str], files: impl FnOnce(&Self) -> Vec<PathBuf>) -> Self {
        let value = |name: &&'static str| Some((*name, env::var(name).ok()?));
        let mut settings = Self {
            values: names.iter().filter_map(value).collect(),
            home: env::home_dir().filter(|home| home.is_absolute()),
            stamps: Vec::new(),
        };
        let stamp = |file: PathBuf| {
            let about = fs::metadata(file).ok()?;
            Some((about.modified().ok()?, about.len()))
        };
        settings.stamps = files(&settings).into_iter().map(stamp).collect();
        settings
    }

    #[cfg(test)]
    pub fn of(values: &[(&'static str, &str)]) -> Self {
        let values = values
            .iter()
            .map(|(name, value)| (*name, (*value).to_owned()));
        Self {
            values: values.collect(),
            ..Self::default()
        }
    }

    /// A path in the home folder of the user. Without one, there is no such file.
    pub fn at_home(&self, path: &str) -> PathBuf {
        let home = self.home.as_ref();
        home.map(|home| home.join(path)).unwrap_or_default()
    }

    /// The value of a variable, unless it is empty.
    pub fn get(&self, name: &str) -> Option<&str> {
        let (_, value) = self.values.iter().find(|(known, _)| *known == name)?;
        Some(value.trim()).filter(|value| !value.is_empty())
    }

    /// The first of some variables that has a value.
    pub fn first(&self, names: &[&str]) -> Option<&str> {
        names.iter().find_map(|name| self.get(name))
    }

    /// `None` if a variable says neither yes nor no.
    pub fn is_on(&self, name: &str) -> Option<bool> {
        match &self.get(name)?.to_ascii_lowercase()[..] {
            "yes" | "true" | "on" | "1" => Some(true),
            "no" | "false" | "off" | "0" => Some(false),
            _ => None,
        }
    }
}

/// What says who asks.
pub(super) enum Kind {
    /// They sign requests in the way of Amazon. A token belongs to those that have an end.
    Pair {
        id: String,
        secret: String,
        token: Option<String>,
    },
    /// Whoever has it may ask.
    Token(String),
    /// The secret of a storage account at Azure, which signs requests in another way.
    Account { name: String, secret: Vec<u8> },
    /// A signature of Azure that is a part of an address.
    Query(String),
}

pub(super) struct Keys {
    pub kind: Kind,
    /// When they stop to work, if that is known.
    pub until: Option<Moment>,
    /// What they are, for messages, such as "the keys in AWS_ACCESS_KEY_ID".
    pub from: String,
}

impl Keys {
    pub fn new(kind: Kind, from: impl Into<String>) -> Self {
        Self {
            kind,
            until: None,
            from: from.into(),
        }
    }

    pub fn ends_within(&self, seconds: u64) -> bool {
        let soon = Moment::now().seconds.saturating_add(seconds);
        self.until.is_some_and(|until| until.seconds <= soon)
    }

    /// Add to a request what the server wants to see.
    pub fn sign(
        &self,
        method: &Method,
        url: &mut Url,
        headers: &mut HeaderMap,
        region: &str,
    ) -> Result<()> {
        match &self.kind {
            Kind::Pair { id, secret, token } => {
                let signer = Signer {
                    id,
                    secret,
                    region,
                    service: "s3",
                };
                sign(&signer, token.as_deref(), method, url, headers, b"")?;
            }
            Kind::Token(token) => {
                headers.insert(AUTHORIZATION, secret_value(&format!("Bearer {token}"))?);
            }
            Kind::Account { name, secret } => azure::sign(name, secret, method, url, headers)?,
            Kind::Query(signature) => {
                let query = match url.query() {
                    Some(query) => format!("{query}&{signature}"),
                    None => signature.clone(),
                };
                url.set_query(Some(&query));
            }
        }
        Ok(())
    }
}

/// The value of a header that nobody should see.
pub(super) fn secret_value(text: &str) -> Result<HeaderValue> {
    let value = HeaderValue::from_str(text.trim());
    let mut value = value.map_err(|_| anyhow!("the keys have characters that are not allowed"))?;
    value.set_sensitive(true);
    Ok(value)
}

/// Sign a request in the way of Amazon.
pub(super) fn sign(
    signer: &Signer<'_>,
    token: Option<&str>,
    method: &Method,
    url: &Url,
    headers: &mut HeaderMap,
    body: &[u8],
) -> Result<()> {
    let (time, body) = (Moment::now(), sha256(body));
    let mut insert = |name: &'static str, value: &str| -> Result<()> {
        headers.insert(HeaderName::from_static(name), secret_value(value)?);
        Ok(())
    };
    insert("x-amz-date", &time.compact())?;
    insert("x-amz-content-sha256", &body)?;
    if let Some(token) = token {
        insert("x-amz-security-token", token)?;
    }
    let host = url.host_str().unwrap_or_default();
    let port = url.port().map(|port| format!(":{port}"));
    let host = format!("{host}{}", port.unwrap_or_default());
    // Proxies may change others on the way.
    let own = headers.iter().filter(|(name, _)| {
        let name = name.as_str();
        name.starts_with("x-amz-") || name.starts_with("x-goog-")
    });
    let own = own.map(|(name, value)| Ok((name.as_str(), value.to_str()?)));
    let mut signed = own.collect::<Result<Vec<_>>>()?;
    signed.push((HOST.as_str(), &host));
    signed.sort_unstable();
    let signature = signer.sign(method, url, &signed, &body, time);
    headers.insert(AUTHORIZATION, secret_value(&signature)?);
    Ok(())
}

/// Keys as other programs and servers of Amazon hand them out.
#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Handout {
    access_key_id: String,
    secret_access_key: String,
    #[serde(alias = "SessionToken")]
    token: Option<String>,
    expiration: Option<String>,
}

/// Read keys that are written as JSON.
pub(super) fn pair_of(json: &str, from: impl Into<String>) -> Result<Keys> {
    let found: Handout = read_json(json)?;
    let kind = Kind::Pair {
        id: found.access_key_id,
        secret: found.secret_access_key,
        token: found.token.filter(|token| !token.is_empty()),
    };
    let mut keys = Keys::new(kind, from);
    keys.until = found.expiration.and_then(|time| Moment::parse(&time));
    Ok(keys)
}

/// A token as the servers of Google and Azure hand it out.
#[derive(Deserialize)]
struct Ticket {
    access_token: String,
    /// In seconds. Some servers write it as text.
    #[serde(default)]
    expires_in: serde_json::Value,
    /// Unix epoch seconds (or ISO-8601) used by Azure App Service / Functions managed identity.
    #[serde(default)]
    expires_on: serde_json::Value,
}

/// Read a token that is written as JSON.
pub(super) fn token_of(json: &str, from: impl Into<String>) -> Result<Keys> {
    let found: Ticket = read_json(json)?;
    let duration = match &found.expires_in {
        serde_json::Value::String(text) => text.parse::<u64>().ok(),
        other => other.as_u64(),
    };
    let until = duration
        .map(|seconds| Moment {
            seconds: Moment::now().seconds.saturating_add(seconds),
        })
        .or_else(|| match &found.expires_on {
            serde_json::Value::String(text) => text
                .parse::<u64>()
                .ok()
                .map(|seconds| Moment { seconds })
                .or_else(|| Moment::parse(text)),
            other => other.as_u64().map(|seconds| Moment { seconds }),
        });
    let mut keys = Keys::new(Kind::Token(found.access_token), from);
    keys.until = until;
    Ok(keys)
}

/// Read JSON that can have secrets. They do not become a part of the error.
pub(super) fn read_json<T: DeserializeOwned>(text: &str) -> Result<T> {
    let read = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok();
    read.context("the answer is not what it should be")
}

/// Fields of a form, as a part of an address or as the body of a request.
pub(super) fn form(fields: &[(&str, &str)]) -> String {
    let fields = fields
        .iter()
        .map(|(name, value)| format!("{name}={}", encode(value)));
    fields.collect::<Vec<_>>().join("&")
}

/// A question to a server that hands out keys.
pub(super) struct Question {
    pub method: Method,
    pub url: Url,
    pub headers: HeaderMap,
    pub body: String,
    /// How long to wait for an answer.
    pub patience: Duration,
}

impl Question {
    pub fn get(url: &str) -> Result<Self> {
        Ok(Self {
            method: Method::GET,
            url: Url::parse(url).context("the address of a server for keys is not valid")?,
            headers: HeaderMap::new(),
            body: String::new(),
            patience: Duration::from_secs(20),
        })
    }

    pub fn post(url: &str, fields: &[(&str, &str)]) -> Result<Self> {
        let form_type = HeaderValue::from_static("application/x-www-form-urlencoded");
        let mut question = Self::get(url)?;
        question.method = Method::POST;
        question
            .headers
            .insert(reqwest::header::CONTENT_TYPE, form_type);
        question.body = form(fields);
        Ok(question)
    }

    /// Add a header with a value that nobody should see.
    pub fn with(mut self, name: &'static str, value: &str) -> Result<Self> {
        self.headers
            .insert(HeaderName::from_static(name), secret_value(value)?);
        Ok(self)
    }

    /// The question is for a computer that is either near, or not there at all.
    pub fn to_somebody_near(mut self) -> Self {
        self.patience = Duration::from_secs(1);
        self
    }

    pub fn ask(&self) -> Result<Answer> {
        let is_patient = self.patience > Duration::from_secs(1);
        let mut tries = 0;
        loop {
            tries += 1;
            let result = self.ask_once();
            let is_better_later = match &result {
                Ok(answer) => http::is_passing(answer.status),
                Err(_) => is_patient,
            };
            if !is_better_later || tries == 3 {
                return result;
            }
            thread::sleep(Duration::from_millis(300) * tries);
        }
    }

    fn ask_once(&self) -> Result<Answer> {
        let host = self.url.host_str().unwrap_or_default();
        let client = http::shared_client(&self.url, self.patience)?;
        let request = client.request(self.method.clone(), self.url.clone());
        let request = request
            .headers(self.headers.clone())
            .body(self.body.clone());
        let answer = request.send().map_err(|error| {
            anyhow!(
                "no connection to {host}, which has them ({})",
                http::cause(&error)
            )
        })?;
        let status = answer.status();
        let mut text = String::new();
        let read = answer.take(1 << 20).read_to_string(&mut text);
        read.with_context(|| format!("the connection to {host} was cut off"))?;
        Ok(Answer { status, text })
    }
}

pub(super) struct Answer {
    pub status: StatusCode,
    pub text: String,
}

/// The output of a program that hands out keys. It cannot ask the user for something.
pub(super) fn run(program: &str, arguments: &[&str]) -> Result<String> {
    // It may have to ask servers itself.
    run_for(program, arguments, Duration::from_secs(60))
}

fn run_for(program: &str, arguments: &[&str], patience: Duration) -> Result<String> {
    let child = Command::new(program)
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let mut child = child.with_context(|| format!("cannot run {program}"))?;
    let end = Instant::now() + patience;
    let output = text_of(child.stdout.take());
    let errors = text_of(child.stderr.take());
    // What the program has started can still have them open when it is over.
    let wait = |text: Receiver<String>| {
        let rest = end.saturating_duration_since(Instant::now());
        text.recv_timeout(rest).ok()
    };
    let output = wait(output);
    let status = loop {
        let status = child.try_wait();
        if let Some(status) = status.with_context(|| format!("cannot run {program}"))? {
            break status;
        }
        if Instant::now() > end {
            let _ = child.kill();
            let _ = child.wait();
            bail!(
                "{program} did not end within {} seconds",
                patience.as_secs()
            );
        }
        thread::sleep(Duration::from_millis(10));
    };
    if !status.success() {
        let errors = wait(errors).unwrap_or_default();
        let last = errors.lines().rfind(|line| !line.trim().is_empty());
        bail!(
            "{program} has failed: {}",
            last.unwrap_or("it does not say why")
        );
    }
    output.with_context(|| format!("the output of {program} has no end"))
}

/// Read what a program writes, in another thread. There can be more than fits into a pipe.
fn text_of(pipe: Option<impl Read + Send + 'static>) -> Receiver<String> {
    let (sender, text) = mpsc::channel();
    thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = pipe.map(|mut pipe| {
            let _ = pipe.by_ref().take(1 << 20).read_to_end(&mut bytes);
            // A program that writes more can fail if nobody reads it.
            io::copy(&mut pipe, &mut io::sink())
        });
        let _ = sender.send(String::from_utf8_lossy(&bytes).into_owned());
    });
    text
}

/// The parts of a command. Those with spaces are in quotes.
pub(super) fn words(command: &str) -> Result<Vec<String>> {
    let (mut words, mut word, mut quote) = (Vec::new(), None::<String>, None);
    let mut letters = command.chars();
    while let Some(letter) = letters.next() {
        match (letter, quote) {
            _ if quote == Some(letter) => quote = None,
            // On Windows, this is a part of paths, and only this mark is a quote.
            ('\\', None | Some('"')) if !cfg!(windows) => {
                let next = letters.next().context("a command ends with a backslash")?;
                word.get_or_insert_default().push(next);
            }
            ('"', None) => {
                quote = Some(letter);
                word.get_or_insert_default();
            }
            ('\'', None) if !cfg!(windows) => {
                quote = Some(letter);
                word.get_or_insert_default();
            }
            _ if letter.is_whitespace() && quote.is_none() => words.extend(word.take()),
            _ => word.get_or_insert_default().push(letter),
        }
    }
    ensure!(quote.is_none(), "a quote in a command has no end");
    words.extend(word);
    Ok(words)
}

/// Read a file with a secret.
pub(super) fn read_file(path: impl AsRef<Path>) -> Result<String> {
    let path = path.as_ref();
    fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_are_split() {
        let split = |text| words(text).unwrap();
        assert_eq!(
            split(" a  'b c'\td"),
            if cfg!(windows) {
                vec!["a", "'b", "c'", "d"]
            } else {
                vec!["a", "b c", "d"]
            }
        );
        assert_eq!(split(r#""a b" "" c"d e"f"#), ["a b", "", "cd ef"]);
        let backslash = split(r#"C:\a "b\\c""#);
        assert_eq!(
            backslash,
            if cfg!(windows) {
                [r"C:\a", r"b\\c"]
            } else {
                ["C:a", r"b\c"]
            }
        );
        assert!(words("a \"b").is_err());
        assert!(split("  ").is_empty());
    }

    #[test]
    fn programs_that_fail() {
        let error = run("skarve-has-no-such-program", &[]).unwrap_err();
        assert_eq!(error.to_string(), "cannot run skarve-has-no-such-program");
        if cfg!(unix) {
            let script = "echo out; echo first >&2; echo the reason >&2; echo >&2; exit 3";
            let error = run("sh", &["-c", script]).unwrap_err();
            assert_eq!(error.to_string(), "sh has failed: the reason");
            let script = "head -c 3000000 /dev/zero; head -c 3000000 /dev/zero >&2";
            assert_eq!(run("sh", &["-c", script]).unwrap().len(), 1 << 20);
            let run_for_a_moment = |script| {
                let moment = Duration::from_millis(300);
                let error = run_for("sh", &["-c", script], moment).unwrap_err();
                error.to_string()
            };
            let error = run_for_a_moment("exec sleep 5");
            assert_eq!(error, "sh did not end within 0 seconds");
            let error = run_for_a_moment("sleep 1 &");
            assert_eq!(error, "the output of sh has no end");
            // It gets no input.
            assert_eq!(
                run("sh", &["-c", "cat; echo \"$1\"", "", "a b"]).unwrap(),
                "a b\n"
            );
        }
    }

    #[test]
    fn answers_with_keys() {
        let json = r#"{"Version": 1, "AccessKeyId": "a", "SecretAccessKey": "b", "SessionToken": "",
                       "Expiration": "2013-05-24T00:00:00+00:00"}"#;
        let keys = pair_of(json, "here").unwrap();
        assert!(matches!(keys.kind, Kind::Pair { token: None, .. }));
        assert_eq!(
            keys.until,
            Some(Moment {
                seconds: 1_369_353_600
            })
        );
        assert!(keys.ends_within(0));
        let keys = token_of(r#"{"access_token": "a", "expires_in": "3599"}"#, "here").unwrap();
        assert!(!keys.ends_within(3500) && keys.ends_within(3600));
        // What is in an answer is not for everybody.
        let error = pair_of(r#"{"AccessKeyId": "a", "SecretAccessKey": 17}"#, "here").err();
        assert_eq!(
            error.unwrap().to_string(),
            "the answer is not what it should be"
        );
    }
}
