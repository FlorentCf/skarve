//! Buckets of Amazon S3, and of all services that work like it. Settings and keys are looked for
//! where the programs of Amazon do that, and in the same order.
use super::{
    Place, Setup,
    keys::{Keys, Kind, Question, Settings, form, pair_of, read_file, read_json, run, sign, words},
    signature::{Moment, Signer, hex},
};
use crate::xml::Element;
use anyhow::{Context, Result, bail, ensure};
use reqwest::{Method, Url};
use ring::digest;
use serde_json::Value;
use std::{collections::HashMap, fs, net::IpAddr, path::PathBuf};

pub(super) const NAMES: [&str; 32] = [
    "AWS_ACCESS_KEY_ID",
    "AWS_SECRET_ACCESS_KEY",
    "AWS_SESSION_TOKEN",
    "AWS_NO_SIGN_REQUEST",
    "AWS_REQUEST_PAYER",
    "AWS_REGION",
    "AWS_DEFAULT_REGION",
    "AWS_PROFILE",
    "AWS_DEFAULT_PROFILE",
    "AWS_CONFIG_FILE",
    "AWS_SHARED_CREDENTIALS_FILE",
    "AWS_ENDPOINT_URL",
    "AWS_ENDPOINT_URL_S3",
    "AWS_ENDPOINT_URL_STS",
    "AWS_ENDPOINT_URL_SSO",
    "AWS_IGNORE_CONFIGURED_ENDPOINT_URLS",
    // These are of GDAL.
    "AWS_S3_ENDPOINT",
    "AWS_HTTPS",
    "AWS_VIRTUAL_HOSTING",
    "AWS_ROLE_ARN",
    "AWS_ROLE_SESSION_NAME",
    "AWS_WEB_IDENTITY_TOKEN_FILE",
    "AWS_CONTAINER_CREDENTIALS_RELATIVE_URI",
    "AWS_CONTAINER_CREDENTIALS_FULL_URI",
    "AWS_CONTAINER_AUTHORIZATION_TOKEN",
    "AWS_CONTAINER_AUTHORIZATION_TOKEN_FILE",
    "AWS_EC2_METADATA_DISABLED",
    "AWS_EC2_METADATA_SERVICE_ENDPOINT",
    "AWS_EC2_METADATA_SERVICE_ENDPOINT_MODE",
    // A change of these can bring other results of the programs that hand out keys.
    "PATH",
    "HOME",
    "USERPROFILE",
];

/// The files `config` and `credentials` of the programs of Amazon.
pub(super) fn files(settings: &Settings) -> Vec<PathBuf> {
    let place = |variable: &str, name: &str| match settings.get(variable) {
        Some(path) => match path.strip_prefix("~/") {
            Some(path) => settings.at_home(path),
            None => path.into(),
        },
        None => settings.at_home(&format!(".aws/{name}")),
    };
    vec![
        place("AWS_CONFIG_FILE", "config"),
        place("AWS_SHARED_CREDENTIALS_FILE", "credentials"),
    ]
}

/// The content of these files: the settings of each section by their names.
#[derive(Default)]
struct Sections(HashMap<String, HashMap<String, String>>);

impl Sections {
    /// Read the two files. What is in the second one counts more.
    fn read(config: &str, credentials: &str) -> Self {
        let mut all = Self::parse(config, true);
        for (name, section) in Self::parse(credentials, false).0 {
            let known = all.0.entry(name).or_default();
            if section.contains_key("aws_access_key_id") {
                // This belongs to other keys.
                known.remove("aws_session_token");
            }
            known.extend(section);
        }
        all
    }

    fn parse(text: &str, is_config: bool) -> Self {
        let mut all = Self::default();
        let (mut section, mut parent, mut parent_indent) = (String::new(), String::new(), 0usize);
        for raw_line in text.trim_start_matches('\u{feff}').lines() {
            let indent = raw_line
                .bytes()
                .take_while(|b| *b == b' ' || *b == b'\t')
                .count();
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with(['#', ';']) {
                continue;
            }
            if let Some((name, _)) = line.strip_prefix('[').and_then(|line| line.split_once(']')) {
                let name = name.replace(['"', '\''], "");
                let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
                section = match is_config && name != "default" {
                    true => name,
                    false => format!("profile {name}"),
                };
                all.0.entry(section.clone()).or_default();
                parent.clear();
                parent_indent = 0;
                continue;
            }
            let Some((name, value)) = line.split_once('=') else {
                continue;
            };
            let name = name.trim().to_ascii_lowercase();
            let value = if name == "credential_process" {
                value.trim().to_owned()
            } else {
                let notes = [" #", " ;", "\t#", "\t;"].map(|mark| value.find(mark));
                let end = notes.into_iter().flatten().min();
                value[..end.unwrap_or(value.len())].trim().to_owned()
            };
            let is_inner = indent > parent_indent && !parent.is_empty();
            let name = match is_inner {
                true => format!("{parent}.{name}"),
                false => {
                    let has_inner = value.is_empty();
                    if has_inner {
                        parent = name.clone();
                        parent_indent = indent;
                    } else {
                        parent.clear();
                        parent_indent = 0;
                    }
                    name
                }
            };
            (all.0.entry(section.clone()).or_default()).insert(name, value);
        }
        all
    }

    fn get(&self, section: &str, name: &str) -> Option<&str> {
        let value = self.0.get(section)?.get(name)?;
        (!value.is_empty()).then_some(value)
    }
}

pub(super) struct Amazon {
    settings: Settings,
    sections: Sections,
}

impl Amazon {
    pub fn new(settings: Settings) -> Self {
        let text = files(&settings).into_iter().map(|file| {
            let bytes = fs::read(file).unwrap_or_default();
            String::from_utf8_lossy(&bytes).into_owned()
        });
        let text: Vec<String> = text.collect();
        Self {
            sections: Sections::read(&text[0], &text[1]),
            settings,
        }
    }

    /// The name of the profile that somebody has chosen.
    fn chosen(&self) -> Option<&str> {
        self.settings.first(&["AWS_PROFILE", "AWS_DEFAULT_PROFILE"])
    }

    fn of_profile(&self, name: &str) -> Option<&str> {
        let profile = self.chosen().unwrap_or("default");
        self.sections.get(&format!("profile {profile}"), name)
    }

    /// The server that somebody has set for a service, instead of that of Amazon.
    fn endpoint(&self, service: &str) -> Option<&str> {
        let settings = &self.settings;
        if settings.is_on("AWS_IGNORE_CONFIGURED_ENDPOINT_URLS") == Some(true) {
            return None;
        }
        let variable = format!("AWS_ENDPOINT_URL_{}", service.to_uppercase());
        let of_service = || {
            let section = format!("services {}", self.of_profile("services")?);
            self.sections
                .get(&section, &format!("{service}.endpoint_url"))
        };
        settings
            .first(&[&variable, "AWS_ENDPOINT_URL"])
            .or_else(of_service)
            .or_else(|| self.of_profile("endpoint_url"))
    }

    /// The address of a bucket on a server that is not one of Amazon, if somebody has set one.
    fn elsewhere(&self, bucket: &str) -> Result<Option<String>> {
        let settings = &self.settings;
        let own = self.endpoint("s3");
        let of_gdal = settings.get("AWS_S3_ENDPOINT");
        let Some(server) = own.or(of_gdal) else {
            return Ok(None);
        };
        let is_plain = settings.is_on("AWS_HTTPS") == Some(false);
        let server = match (server.contains("://"), is_plain) {
            (true, _) => server.to_owned(),
            (false, true) => format!("http://{server}"),
            (false, false) => format!("https://{server}"),
        };
        let url = Url::parse(&server).ok();
        let url = url.filter(|url| {
            ["http", "https"].contains(&url.scheme())
                && url.query().is_none()
                && url.fragment().is_none()
                && url.username().is_empty()
                && url.password().is_none()
        });
        let url = url.context("the endpoint for S3 is not an address such as https://host")?;
        let host = url.host_str().unwrap_or_default();
        // The programs of Amazon write the bucket behind the address of another server, and GDAL
        // in front of its name, if it has one.
        let has_name = url.domain().is_some_and(|name| name != "localhost");
        let style = match self.of_profile("s3.addressing_style") {
            Some("virtual") => Some(true),
            Some("path") => Some(false),
            _ => None,
        };
        let style = settings.is_on("AWS_VIRTUAL_HOSTING").or(style);
        let is_dns_label = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
        let can_host = bucket.len() <= 63 && bucket.bytes().all(is_dns_label);
        let is_in_front = can_host && has_name && style.unwrap_or(own.is_none());
        let mut start = url.clone();
        if is_in_front {
            let host = format!("{bucket}.{host}");
            start.set_host(Some(&host)).context("the endpoint for S3")?;
        }
        let start = start.as_str().trim_end_matches('/');
        Ok(Some(match is_in_front {
            true => start.to_owned(),
            false => format!("{start}/{bucket}"),
        }))
    }

    fn keys_of(&self, profile: &str, users: &mut Vec<String>) -> Result<Option<Keys>> {
        let section = format!("profile {profile}");
        let get = |name: &str| self.sections.get(&section, name);
        let from = format!("the keys of the profile {profile}");
        // A role can be taken by keys of the same profile.
        let role = get("role_arn").filter(|_| !users.iter().any(|user| user == profile));
        if let Some(role) = role {
            if let Some(file) = get("web_identity_token_file") {
                return self
                    .with_token(role, get("role_session_name"), file)
                    .map(Some);
            }
            if get("mfa_serial").is_some() {
                return from_aws(profile).map(Some);
            }
            users.push(profile.to_owned());
            let own = match (get("source_profile"), get("credential_source")) {
                (Some(source), _) => self.keys_of(source, users)?,
                (None, Some("Environment")) => self.from_environment(),
                (None, Some("EcsContainer")) => self.from_container()?,
                (None, Some("Ec2InstanceMetadata")) => self.from_machine()?,
                _ => bail!("it has a role, but does not say who takes it"),
            };
            let own = own.context("there are no keys to take its role with")?;
            let name = get("role_session_name").unwrap_or("skarve");
            let mut fields = vec![("RoleArn", role), ("RoleSessionName", name)];
            fields.extend(get("external_id").map(|id| ("ExternalId", id)));
            fields.extend(get("duration_seconds").map(|time| ("DurationSeconds", time)));
            return self
                .take_role("AssumeRole", &fields, Some(&own), from)
                .map(Some);
        }
        if let Some((account, role)) = get("sso_account_id").zip(get("sso_role_name")) {
            // The programs of Amazon can make a login longer that has an end.
            let keys = self.after_login(profile, account, role);
            return keys
                .or_else(|error| from_aws(profile).map_err(|_| error))
                .map(Some);
        }
        if let Some((id, secret)) = get("aws_access_key_id").zip(get("aws_secret_access_key")) {
            let token = get("aws_session_token").map(str::to_owned);
            let (id, secret) = (id.to_owned(), secret.to_owned());
            return Ok(Some(Keys::new(Kind::Pair { id, secret, token }, from)));
        }
        if let Some(command) = get("credential_process") {
            let words = words(command)?;
            let (program, arguments) = words.split_first().context("its command is empty")?;
            let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
            return pair_of(&run(program, &arguments)?, from).map(Some);
        }
        if get("login_session").is_some() {
            return from_aws(profile).map(Some);
        }
        Ok(None)
    }

    fn from_environment(&self) -> Option<Keys> {
        let get = |name: &str| self.settings.get(name).map(str::to_owned);
        let kind = Kind::Pair {
            id: get("AWS_ACCESS_KEY_ID")?,
            secret: get("AWS_SECRET_ACCESS_KEY")?,
            token: get("AWS_SESSION_TOKEN"),
        };
        Some(Keys::new(kind, "the keys in AWS_ACCESS_KEY_ID"))
    }

    /// Exchange the token of another service, such as Kubernetes, for keys.
    fn with_token(&self, role: &str, name: Option<&str>, file: &str) -> Result<Keys> {
        let token = read_file(file)?;
        let fields = [
            ("RoleArn", role),
            ("RoleSessionName", name.unwrap_or("skarve")),
            ("WebIdentityToken", token.trim()),
        ];
        let from = format!("keys for the token in {file}");
        self.take_role("AssumeRoleWithWebIdentity", &fields, None, from)
    }

    fn take_role(
        &self,
        action: &str,
        fields: &[(&str, &str)],
        own: Option<&Keys>,
        from: String,
    ) -> Result<Keys> {
        let mut fields = fields.to_vec();
        fields.extend([("Action", action), ("Version", "2011-06-15")]);
        let region = self.region();
        let server = self.endpoint("sts").map(str::to_owned);
        let server = server.unwrap_or_else(|| format!("https://sts.{}", domain(&region)));
        let mut question = Question::post(&server, &fields)?;
        if let Some(Keys {
            kind: Kind::Pair { id, secret, token },
            ..
        }) = own
        {
            let signer = Signer {
                id,
                secret,
                region: &region,
                service: "sts",
            };
            let body = form(&fields);
            let Question { url, headers, .. } = &mut question;
            sign(
                &signer,
                token.as_deref(),
                &Method::POST,
                url,
                headers,
                body.as_bytes(),
            )?;
        }
        let answer = question.ask()?;
        let read = Element::parse(&answer.text).unwrap_or_default();
        ensure!(
            answer.status.is_success(),
            "nobody may take this role with them (HTTP {}): {}",
            answer.status,
            read.find(&["Error", "Message"])
                .unwrap_or("the server does not say why")
        );
        let result = format!("{action}Result");
        let get = |name: &str| {
            let value = read.find(&[&result, "Credentials", name]);
            value.with_context(|| format!("the answer for the role has no {name}"))
        };
        let kind = Kind::Pair {
            id: get("AccessKeyId")?.to_owned(),
            secret: get("SecretAccessKey")?.to_owned(),
            token: Some(get("SessionToken")?.to_owned()),
        };
        let mut keys = Keys::new(kind, from);
        keys.until = Moment::parse(get("Expiration")?);
        Ok(keys)
    }

    /// Get the keys of a profile whose user has logged in with `aws sso login`.
    fn after_login(&self, profile: &str, account: &str, role: &str) -> Result<Keys> {
        let own = format!("profile {profile}");
        let session = self.sections.get(&own, "sso_session");
        let place = session.map_or(own, |session| format!("sso-session {session}"));
        let start = self.sections.get(&place, "sso_start_url");
        let region = self.sections.get(&place, "sso_region");
        let region = region.context("it has no `sso_region`")?;
        let known_as = session.or(start).context("it has no `sso_start_url`")?;
        let file = digest::digest(&digest::SHA1_FOR_LEGACY_USE_ONLY, known_as.as_bytes());
        let file = format!(".aws/sso/cache/{}.json", hex(file.as_ref()));

        let login = format!("log in with `aws sso login --profile {profile}`");
        let read = read_file(self.settings.at_home(&file)).ok();
        let read = read.and_then(|text| read_json::<Value>(&text).ok());
        let read = read.with_context(|| format!("nobody is logged in; {login}"))?;
        let until = read["expiresAt"].as_str().unwrap_or_default();
        let until = Moment::parse(&until.replace("UTC", "Z"));
        let is_valid = until.is_some_and(|until| until.seconds > Moment::now().seconds);
        let token = read["accessToken"].as_str().filter(|_| is_valid);
        let token = token.with_context(|| format!("the login is over; {login}"))?;

        let server = self.endpoint("sso").map(str::to_owned);
        let server = server.unwrap_or_else(|| format!("https://portal.sso.{}", domain(region)));
        let fields = form(&[("role_name", role), ("account_id", account)]);
        let server = server.trim_end_matches('/');
        let question = Question::get(&format!("{server}/federation/credentials?{fields}"))?;
        let answer = question.with("x-amz-sso_bearer_token", token)?.ask()?;
        ensure!(answer.status != 401, "the login is over; {login}");
        ensure!(
            answer.status.is_success(),
            "this login may not have the role {role} (HTTP {})",
            answer.status
        );
        let read: Value = read_json(&answer.text)?;
        let read = &read["roleCredentials"];
        let get = |name: &str| {
            let value = read[name].as_str().map(str::to_owned);
            value.with_context(|| format!("the answer for the role has no {name}"))
        };
        let kind = Kind::Pair {
            id: get("accessKeyId")?,
            secret: get("secretAccessKey")?,
            token: get("sessionToken").ok(),
        };
        let mut keys = Keys::new(kind, format!("the keys of the profile {profile}"));
        keys.until = read["expiration"].as_u64().map(|time| Moment {
            seconds: time / 1000,
        });
        Ok(keys)
    }

    /// The keys of a container at Amazon, if this is one.
    fn from_container(&self) -> Result<Option<Keys>> {
        let near = self.settings.get("AWS_CONTAINER_CREDENTIALS_RELATIVE_URI");
        let near = near.map(|path| format!("http://169.254.170.2{path}"));
        let full = self.settings.get("AWS_CONTAINER_CREDENTIALS_FULL_URI");
        let Some(address) = near.or_else(|| full.map(str::to_owned)) else {
            return Ok(None);
        };
        let mut question = Question::get(&address)?;
        let host = question.url.host_str().unwrap_or_default();
        let address = host.trim_matches(['[', ']']).parse::<IpAddr>();
        let is_near = host == "localhost"
            || address.is_ok_and(|address| address.is_loopback())
            || ["169.254.170.2", "169.254.170.23", "[fd00:ec2::23]"].contains(&host);
        ensure!(
            is_near || question.url.scheme() == "https",
            "the keys of this container would travel without encryption"
        );
        let token = match self.settings.get("AWS_CONTAINER_AUTHORIZATION_TOKEN_FILE") {
            Some(file) => Some(read_file(file)?),
            None => (self.settings.get("AWS_CONTAINER_AUTHORIZATION_TOKEN")).map(str::to_owned),
        };
        if let Some(token) = token {
            question = question.with("authorization", token.trim())?;
        }
        let answer = question.ask()?;
        ensure!(
            answer.status.is_success(),
            "this container gets none (HTTP {})",
            answer.status
        );
        pair_of(&answer.text, "the keys of this container").map(Some)
    }

    /// The keys of a computer at Amazon (EC2), if this is one that has some.
    fn from_machine(&self) -> Result<Option<Keys>> {
        if self.settings.is_on("AWS_EC2_METADATA_DISABLED") == Some(true) {
            return Ok(None);
        }
        let mode = self.settings.get("AWS_EC2_METADATA_SERVICE_ENDPOINT_MODE");
        let is_new = mode.is_some_and(|mode| mode.eq_ignore_ascii_case("ipv6"));
        let server = if is_new {
            "http://[fd00:ec2::254]"
        } else {
            "http://169.254.169.254"
        };
        let server = self
            .settings
            .get("AWS_EC2_METADATA_SERVICE_ENDPOINT")
            .unwrap_or(server);
        let server = server.trim_end_matches('/');
        let question = |path: &str| Question::get(&format!("{server}/latest/{path}"));

        let mut first = question("api/token")?.to_somebody_near();
        first.method = Method::PUT;
        let first = first.with("x-aws-ec2-metadata-token-ttl-seconds", "300")?;
        // Elsewhere, nobody answers, or somebody else.
        let token = match first.ask() {
            Ok(answer) if answer.status.is_success() => answer.text,
            _ => return Ok(None),
        };
        let ask = |path: &str| {
            let question = question(path)?.to_somebody_near();
            question.with("x-aws-ec2-metadata-token", &token)?.ask()
        };
        let roles = ask("meta-data/iam/security-credentials/")?;
        let role = roles.text.lines().next().unwrap_or_default().trim();
        if !roles.status.is_success() || role.is_empty() {
            return Ok(None);
        }
        let answer = ask(&format!("meta-data/iam/security-credentials/{role}"))?;
        pair_of(
            &answer.text,
            format!("the keys of the role {role} of this computer"),
        )
        .map(Some)
    }
}

/// Keys from the program `aws`, which knows some ways that this one does not.
fn from_aws(profile: &str) -> Result<Keys> {
    let arguments = ["configure", "export-credentials", "--profile", profile];
    let program = if cfg!(windows) { "aws.exe" } else { "aws" };
    let found = run(program, &arguments);
    let found = found.context("only the program `aws` can get them, from version 2.9 on")?;
    pair_of(&found, format!("the keys of the profile {profile}"))
}

/// What the names of all servers in a region end with.
fn domain(region: &str) -> String {
    let end = if region.starts_with("cn-") { ".cn" } else { "" };
    format!("{region}.amazonaws.com{end}")
}

impl Setup for Amazon {
    fn address(&self, place: &Place, region: &str) -> Result<Url> {
        let bucket = &place.bucket;
        if let Some(start) = self.elsewhere(bucket)? {
            return place.at(&start);
        }
        let is_plain = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
        ensure!(
            !region.is_empty() && region.bytes().all(is_plain),
            "{region:?} is not a region of Amazon"
        );
        // With a dot, the certificate of the server would be for another name.
        place.at(&match bucket.bytes().all(is_plain) {
            true => format!("https://{bucket}.s3.{}", domain(region)),
            false => format!("https://s3.{}/{bucket}", domain(region)),
        })
    }

    fn region(&self) -> String {
        let known = self.settings.first(&["AWS_REGION", "AWS_DEFAULT_REGION"]);
        known
            .or_else(|| self.of_profile("region"))
            .unwrap_or("us-east-1")
            .to_owned()
    }

    fn headers(&self) -> Vec<(&'static str, String)> {
        let payer = self.settings.get("AWS_REQUEST_PAYER");
        payer
            .map(|payer| ("x-amz-request-payer", payer.to_owned()))
            .into_iter()
            .collect()
    }

    fn keys(&self, _: &str) -> Result<Option<Keys>> {
        if self.settings.is_on("AWS_NO_SIGN_REQUEST") == Some(true) {
            return Ok(None);
        }
        let get = |name: &str| self.settings.get(name);
        let token = get("AWS_ROLE_ARN").zip(get("AWS_WEB_IDENTITY_TOKEN_FILE"));
        let of_profile = ["source_profile", "credential_source"];
        let takes_role = (self.of_profile("role_arn")).is_some()
            && of_profile
                .iter()
                .any(|name| self.of_profile(name).is_some());
        let env_role = takes_role && self.of_profile("credential_source") == Some("Environment");
        if !env_role && let Some(keys) = self.from_environment() {
            return Ok(Some(keys));
        }
        if let Some((role, file)) = token.filter(|_| !takes_role) {
            return self
                .with_token(role, get("AWS_ROLE_SESSION_NAME"), file)
                .map(Some);
        }
        let profile = self.chosen().unwrap_or("default");
        let section = format!("profile {profile}");
        ensure!(
            self.chosen().is_none() || self.sections.0.contains_key(&section),
            "the files of AWS have no profile {profile}"
        );
        let found = self.keys_of(profile, &mut Vec::new());
        if let Some(keys) = found.with_context(|| format!("the profile {profile} of AWS"))? {
            return Ok(Some(keys));
        }
        self.from_container()
    }

    fn keys_of_computer(&self) -> Result<Option<Keys>> {
        match self.settings.is_on("AWS_NO_SIGN_REQUEST") {
            Some(true) => Ok(None),
            _ => self.from_machine(),
        }
    }

    fn advice(&self) -> &'static str {
        "AWS_ACCESS_KEY_ID and AWS_SECRET_ACCESS_KEY can set some, or AWS_PROFILE a profile that has them."
    }
}

#[cfg(test)]
mod tests;
