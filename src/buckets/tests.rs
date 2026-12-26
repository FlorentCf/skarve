//! What the tests in Python, which have a server that plays all clouds, cannot show.
use super::{keys::Kind, signature::Moment, *};
use crate::http::{
    Whole,
    tests::{Script, server, with},
};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

fn address_on_server(location: &str, values: &[(&'static str, &str)]) -> Result<String> {
    let place = Place::parse(location)?;
    assert_eq!(Place::of(&place.url()?), Some(place.clone()));
    let setup = place.cloud.setup(Settings::of(values));
    Ok(setup.address(&place, &setup.region())?.into())
}

#[test]
fn addresses_on_servers() {
    for (location, values, expected) in [
        (
            "s3://my-bucket/a/b c.tif",
            &[][..],
            "https://my-bucket.s3.us-east-1.amazonaws.com/a/b%20c.tif",
        ),
        (
            "s3a://my-bucket/50%/ü?#+&=.tif",
            &[("AWS_REGION", "eu-west-1"), ("AWS_DEFAULT_REGION", "x")],
            "https://my-bucket.s3.eu-west-1.amazonaws.com/50%25/%C3%BC%3F%23%2B%26%3D.tif",
        ),
        // The certificate of the server is not for names with a dot.
        (
            "s3://my.bucket/a",
            &[("AWS_DEFAULT_REGION", "cn-north-1")],
            "https://s3.cn-north-1.amazonaws.com.cn/my.bucket/a",
        ),
        (
            "s3://Old_One/a",
            &[],
            "https://s3.us-east-1.amazonaws.com/Old_One/a",
        ),
        (
            "s3://b/a//b",
            &[
                ("AWS_ENDPOINT_URL", "http://localhost:9000/x/"),
                ("AWS_HTTPS", "YES"),
            ],
            "http://localhost:9000/x/b/a//b",
        ),
        (
            "s3://b/a",
            &[
                ("AWS_ENDPOINT_URL", "https://a.com"),
                ("AWS_ENDPOINT_URL_S3", "https://b.com"),
            ],
            "https://b.com/b/a",
        ),
        (
            "s3://b/a",
            &[
                ("AWS_ENDPOINT_URL", "https://a.com"),
                ("AWS_VIRTUAL_HOSTING", "TRUE"),
            ],
            "https://b.a.com/a",
        ),
        // The settings of GDAL.
        (
            "s3://b/a",
            &[("AWS_S3_ENDPOINT", "a.com:81")],
            "https://b.a.com:81/a",
        ),
        (
            "s3://b/a",
            &[
                ("AWS_S3_ENDPOINT", "a.com"),
                ("AWS_VIRTUAL_HOSTING", "FALSE"),
            ],
            "https://a.com/b/a",
        ),
        (
            "s3://b.c/a",
            &[("AWS_S3_ENDPOINT", "a.com")],
            "https://a.com/b.c/a",
        ),
        (
            "s3://b/a",
            &[("AWS_S3_ENDPOINT", "127.0.0.1:9000"), ("AWS_HTTPS", "NO")],
            "http://127.0.0.1:9000/b/a",
        ),
        (
            "gs://my.bucket/a b",
            &[],
            "https://storage.googleapis.com/my.bucket/a%20b",
        ),
        (
            "gcs://b/a",
            &[("STORAGE_EMULATOR_HOST", "localhost:1")],
            "http://localhost:1/b/a",
        ),
        (
            "az://account.blob.core.windows.net/my-files/a b",
            &[],
            "https://account.blob.core.windows.net/my-files/a%20b",
        ),
        (
            "abfss://my-files@Account.dfs.core.windows.net/a/b",
            &[],
            "https://account.blob.core.windows.net/my-files/a/b",
        ),
        (
            "wasbs://$web@account.blob.core.chinacloudapi.cn/a",
            &[],
            "https://account.blob.core.chinacloudapi.cn/%24web/a",
        ),
        (
            "abfss://space@onelake.dfs.fabric.microsoft.com/my.Lakehouse/Files/a.tif",
            &[],
            "https://onelake.blob.fabric.microsoft.com/space/my.Lakehouse/Files/a.tif",
        ),
        (
            "az://c@account.blob.core.windows.net/a",
            &[(
                "AZURE_STORAGE_CONNECTION_STRING",
                "DefaultEndpointsProtocol=http;AccountName=account;BlobEndpoint=http://127.0.0.1:1/account;",
            )],
            "http://127.0.0.1:1/account/c/a",
        ),
        // Those of another account.
        (
            "az://c@other.blob.core.windows.net/a",
            &[(
                "AZURE_STORAGE_CONNECTION_STRING",
                "AccountName=a;BlobEndpoint=http://127.0.0.1:1/a",
            )],
            "https://other.blob.core.windows.net/c/a",
        ),
    ] {
        assert_eq!(
            address_on_server(location, values).unwrap(),
            expected,
            "{location}"
        );
    }
    for (location, values) in [
        ("s3://", &[][..]),
        ("s3://a b/c", &[]),
        ("s3://a@b/c", &[]),
        ("s3://a/../b", &[]),
        ("s3://a/b\n", &[]),
        ("s3://a/b", &[("AWS_REGION", "a.example.org/")]),
        ("s3://a/b", &[("AWS_ENDPOINT_URL", "ftp://a")]),
        ("az://a@b@account.blob.core.windows.net/b", &[]),
        // These servers would get to see tokens.
        ("az://a@account.blob.example.org/b", &[]),
        ("az://a@core.windows.net/b", &[]),
        ("az://account.blob.core.windows.net.example.org/a/b", &[]),
        ("az://a@account.blob.core.windows.net:80/b", &[]),
        ("az://a@example.org/.blob.core.windows.net/b", &[]),
    ] {
        assert!(address_on_server(location, values).is_err(), "{location}");
    }
}

#[test]
fn addresses_of_files_in_buckets() {
    for (location, name) in [
        ("s3://a/b/c?d#e", Some("b/c?d#e")),
        ("gs://a", Some("")),
        ("https://a/b", None),
        ("a/b", None),
        ("S3://a/b", None),
    ] {
        assert_eq!(name_of(location), name);
        assert_eq!(is_address(location), name.is_some());
    }
}

fn pair(id: &str, until: Option<Moment>) -> Keys {
    let kind = Kind::Pair {
        id: id.to_owned(),
        secret: "secret".to_owned(),
        token: None,
    };
    let mut keys = Keys::new(kind, format!("the keys {id}"));
    keys.until = until;
    keys
}

/// A cloud with one server. The computer gets the keys with these ids and ends, one after another.
struct Mock {
    server: String,
    ends: Vec<Option<Moment>>,
    asked: AtomicUsize,
}

impl Setup for Mock {
    fn address(&self, place: &Place, region: &str) -> Result<Url> {
        place.at(&format!("{}/{region}", self.server))
    }

    fn region(&self) -> String {
        "here-1".to_owned()
    }

    fn headers(&self) -> Vec<(&'static str, String)> {
        Vec::new()
    }

    fn keys(&self, _: &str) -> Result<Option<Keys>> {
        Ok(None)
    }

    fn keys_of_computer(&self) -> Result<Option<Keys>> {
        let asked = self.asked.fetch_add(1, Relaxed);
        let until = self.ends.get(asked).context("nobody answers")?;
        Ok(Some(pair(&format!("k{asked}"), *until)))
    }

    fn advice(&self) -> &'static str {
        "Ask somebody."
    }
}

/// Let a cloud be another one, for the whole process. So no two tests can use the same.
fn replace(cloud: Cloud, server: &str, ends: &[Option<Moment>]) {
    with_state(cloud, |state| {
        *state = State::new(cloud, Settings::default());
        state.setup = Arc::new(Mock {
            server: server.to_owned(),
            ends: ends.to_vec(),
            asked: AtomicUsize::new(0),
        });
    });
}

fn answer(status: &str, headers: &str, body: &str) -> String {
    let length = body.len();
    format!("HTTP/1.1 {status}\r\nContent-Length: {length}\r\n{headers}\r\n{body}")
}

#[test]
fn the_way_to_a_bucket_is_only_looked_for_once() {
    let denied = "<Error><Code>AccessDenied</Code><Message>Access Denied</Message></Error>";
    let elsewhere =
        "<Error><Code>AuthorizationHeaderMalformed</Code><Region>there-2</Region></Error>";
    let script = Script::new([
        // The first file.
        answer("403 Forbidden", "", denied),
        answer("400 Bad Request", "", elsewhere),
        answer("200 OK", "", "one"),
        // The second one.
        answer("503 Slow Down", "Retry-After: 0\r\n", ""),
        answer("200 OK", "", "two"),
        // A third one, which is not there. The server would only say so to its owner. That requests
        // without keys are refused is known.
        answer("403 Forbidden", "", denied),
        // A server cannot send requests, which have a signature, to any place that it wants.
        answer("301 Moved", "x-amz-bucket-region: a.example.org/?\r\n", ""),
    ]);
    replace(Cloud::Amazon, &script.address, &[None]);
    let place = Place::parse("s3://bucket/a").unwrap().url().unwrap();
    let server = server(|_| {});
    let read = || with(|task| server.whole(&place, 100, task));
    for (text, requests) in [("one", 3), ("two", 2)] {
        let (found, metrics) = read();
        assert!(matches!(found.unwrap(), Whole::File(bytes, _) if bytes == text.as_bytes()));
        assert_eq!(metrics.requests, requests);
    }
    let Whole::Hidden(why) = read().0.unwrap() else {
        panic!("nobody may read this")
    };
    let expected = "the server does not allow this, or it has no such file (HTTP 403 Forbidden): \
                    Access Denied. It was asked with the keys k0.";
    assert_eq!(why.to_string(), expected);
    let found = read().0.err().unwrap();
    assert!(found.to_string().contains("HTTP 301"), "{found}");

    let requests = script.requests();
    let regions = requests.iter().map(|request| {
        let path = request.split(' ').nth(1).unwrap().to_owned();
        let signed = request.split("credential=k0/").nth(1);
        (
            path,
            signed.map(|text| text.split('/').nth(1).unwrap().to_owned()),
        )
    });
    let expected = [
        ("here-1", None),
        ("here-1", Some("here-1")),
        ("there-2", Some("there-2")),
        ("there-2", Some("there-2")),
        ("there-2", Some("there-2")),
        ("there-2", Some("there-2")),
        ("there-2", Some("there-2")),
    ];
    let expected =
        expected.map(|(region, signed)| (format!("/raster/{region}/a"), signed.map(str::to_owned)));
    assert_eq!(regions.collect::<Vec<_>>(), expected);
}

#[test]
fn keys_that_end_are_replaced_before() {
    let place = Place::parse("gs://bucket/a").unwrap();
    let in_seconds = |seconds| Some(Moment::now().after(seconds));
    replace(
        Cloud::Google,
        "http://127.0.0.1:9",
        &[in_seconds(100), in_seconds(3600)],
    );
    // The name of the keys. They were asked for so many seconds before.
    let look = |age: u64| {
        with_state(Cloud::Google, |state| {
            for found in state.keys.values_mut() {
                let earlier = found.asked.checked_sub(Duration::from_secs(age));
                found.asked = earlier.expect("the computer runs for some minutes");
            }
        });
        first_keys(&place, true, false).map(|keys| keys.unwrap().from.clone())
    };
    assert_eq!(look(0).unwrap(), "the keys k0");
    // They end soon. But whoever hands them out could have no others yet.
    assert_eq!(look(1).unwrap(), "the keys k0");
    assert_eq!(look(5).unwrap(), "the keys k1");
    // These work for longer.
    assert_eq!(look(100).unwrap(), "the keys k1");
    let set_end = |end| {
        with_state(Cloud::Google, |state| {
            let found = state.keys.get_mut(&(String::new(), true)).unwrap();
            found.keys = Ok(Some(Arc::new(pair("k1", end))));
        })
    };
    // Nobody hands out others, but they still work.
    set_end(in_seconds(100));
    assert_eq!(look(10).unwrap(), "the keys k1");
    set_end(in_seconds(0));
    assert_eq!(look(10).unwrap_err(), "nobody answers");
}

#[test]
fn dot_buckets_and_edge_cases_are_handled_safely() {
    for bad in [
        "s3://./a.tif",
        "s3://../tenant-b/a.tif",
        "gs://../secret/a.tif",
        "s3://.hidden/a.tif",
        "s3://trailing./a.tif",
        "s3://a..b/a.tif",
    ] {
        assert!(Place::parse(bad).is_err(), "{bad}");
    }

    // Moment::parse handles +HH without double-counting hours as minutes, rejects bogus tz signs/digits.
    let base = Moment::parse("2026-01-01T12:00:00Z").unwrap();
    let plus2 = Moment::parse("2026-01-01T14:00:00+02").unwrap();
    assert_eq!(plus2, base);
    assert_eq!(Moment::parse("2026-01-01T14:00:00+02:00").unwrap(), base);
    assert!(Moment::parse("2026-01-01T12:00:00x02:00").is_none());
    assert!(Moment::parse("2026-01-01T12:00:00+02:99").is_none());

    // Azure App Service Managed Identity returns `expires_on` without `expires_in`.
    let mi = keys::token_of(r#"{"access_token":"tok","expires_on":"1900000000"}"#, "mi").unwrap();
    assert_eq!(mi.until.map(|m| m.seconds), Some(1_900_000_000));
    // Huge `expires_in` saturates without overflowing.
    let huge = keys::token_of(
        r#"{"access_token":"tok","expires_in":18446744073709551615}"#,
        "mi",
    )
    .unwrap();
    assert_eq!(huge.until.map(|m| m.seconds), Some(u64::MAX));

    // SigV4 canonical query sorting orders by (key, value): `a-b=1` must come AFTER `a=1`.
    let signer = signature::Signer {
        id: "ID",
        secret: "SECRET",
        region: "us-east-1",
        service: "s3",
    };
    let u1 = Url::parse("https://example.com/?a=1&a-b=1").unwrap();
    let u2 = Url::parse("https://example.com/?a-b=1&a=1").unwrap();
    let s1 = signer.sign(&Method::GET, &u1, &[("host", "example.com")], "e3b0", base);
    let s2 = signer.sign(&Method::GET, &u2, &[("host", "example.com")], "e3b0", base);
    assert_eq!(s1, s2);
}
