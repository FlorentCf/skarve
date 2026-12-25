//! Signatures, which tell the server of a bucket who sends a request, and that nobody has changed it.
use reqwest::{Method, Url};
use ring::{digest, hmac};
use std::{
    fmt::Write,
    time::{SystemTime, UNIX_EPOCH},
};

/// A moment in UTC.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Moment {
    /// Seconds since the beginning of 1970.
    pub seconds: u64,
}

impl Moment {
    pub fn now() -> Self {
        let since = SystemTime::now().duration_since(UNIX_EPOCH);
        Self {
            seconds: since.map_or(0, |since| since.as_secs()),
        }
    }

    pub fn after(self, seconds: u64) -> Self {
        Self {
            seconds: self.seconds + seconds,
        }
    }

    /// Year, month and day. The year begins in March here, so that a leap day is its last one.
    fn date(self) -> [u64; 3] {
        let days = self.seconds / 86_400 + 719_468;
        let (era, day) = (days / 146_097, days % 146_097);
        let year = (day - day / 1460 + day / 36_524 - day / 146_096) / 365;
        let day = day - (365 * year + year / 4 - year / 100);
        let month = (5 * day + 2) / 153;
        let day = day - (153 * month + 2) / 5 + 1;
        let is_next = month >= 10;
        let month = if is_next { month - 9 } else { month + 3 };
        [era * 400 + year + u64::from(is_next), month, day]
    }

    fn time(self) -> [u64; 3] {
        let second = self.seconds % 86_400;
        [second / 3600, second / 60 % 60, second % 60]
    }

    /// Such as `20130524T000000Z`.
    pub fn compact(self) -> String {
        let ([year, month, day], [hour, minute, second]) = (self.date(), self.time());
        format!("{year:04}{month:02}{day:02}T{hour:02}{minute:02}{second:02}Z")
    }

    /// Such as `Fri, 24 May 2013 00:00:00 GMT`.
    pub fn in_words(self) -> String {
        const DAYS: [&str; 7] = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];
        const MONTHS: [&str; 12] = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ];
        let ([year, month, day], [hour, minute, second]) = (self.date(), self.time());
        let weekday = DAYS[(self.seconds / 86_400 % 7) as usize];
        let month = MONTHS[month as usize - 1];
        format!("{weekday}, {day:02} {month} {year:04} {hour:02}:{minute:02}:{second:02} GMT")
    }

    /// Read a time such as `2013-05-24T00:00:00Z`, also with a fraction of a second.
    pub fn parse(text: &str) -> Option<Self> {
        let number = |from: usize, to: usize| text.get(from..to)?.parse::<u64>().ok();
        let is_right = |(at, mark): (usize, &str)| text.get(at..at + 1) == Some(mark);
        let marks = [(4, "-"), (7, "-"), (10, "T"), (13, ":"), (16, ":")];
        let [year, month, day] = [number(0, 4)?, number(5, 7)?, number(8, 10)?];
        let [hour, minute, second] = [number(11, 13)?, number(14, 16)?, number(17, 19)?];
        let rest = text[19..].trim_start_matches(|c: char| c == '.' || c.is_ascii_digit());
        // The time zone, which can also be written as hours and minutes.
        let (sign, zone) = match rest {
            "Z" | "z" | "" => (1, 0),
            _ => {
                let hours = rest.get(1..3)?.parse::<i64>().ok()?;
                let minutes = rest.get(rest.len() - 2..)?.parse::<i64>().ok()?;
                (
                    if rest.starts_with('-') { -1 } else { 1 },
                    3600 * hours + 60 * minutes,
                )
            }
        };
        let is_date = marks.into_iter().all(is_right) && (1970..=9999).contains(&year);
        if !is_date || !(1..=12).contains(&month) || !(1..=31).contains(&day) || hour > 24 {
            return None;
        }
        let (year, month) = if month > 2 {
            (year, month - 3)
        } else {
            (year - 1, month + 9)
        };
        let days = year * 365 + year / 4 - year / 100 + year / 400 + (153 * month + 2) / 5 + day;
        let seconds = (days - 719_469) * 86_400 + hour * 3600 + minute * 60 + second;
        Some(Self {
            seconds: seconds.checked_add_signed(-sign * zone)?,
        })
    }
}

pub(super) fn hex(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(2 * bytes.len());
    for byte in bytes {
        let _ = write!(text, "{byte:02x}");
    }
    text
}

pub(super) fn sha256(bytes: &[u8]) -> String {
    hex(digest::digest(&digest::SHA256, bytes).as_ref())
}

pub(super) fn hmac(key: &[u8], text: &str) -> hmac::Tag {
    hmac::sign(&hmac::Key::new(hmac::HMAC_SHA256, key), text.as_bytes())
}

/// Who signs requests in the way of AWS (version 4), and for what.
pub(super) struct Signer<'a> {
    pub id: &'a str,
    pub secret: &'a str,
    pub region: &'a str,
    pub service: &'a str,
}

impl Signer<'_> {
    /// The header `Authorization` for a request. The names of the headers have small letters, and
    /// are in order. `body` is the SHA-256 of what is sent.
    pub fn sign(
        &self,
        method: &Method,
        url: &Url,
        headers: &[(&str, &str)],
        body: &str,
        time: Moment,
    ) -> String {
        let time = time.compact();
        let mut query: Vec<&str> = url.query().unwrap_or_default().split('&').collect();
        query.sort_unstable();
        let query = query.join("&");
        let lines = headers
            .iter()
            .map(|(name, value)| format!("{name}:{}\n", value.trim()));
        let lines = lines.collect::<String>();
        let names: Vec<&str> = headers.iter().map(|(name, _)| *name).collect();
        let names = names.join(";");
        let request = format!(
            "{method}\n{}\n{query}\n{lines}\n{names}\n{body}",
            url.path()
        );

        let scope = [&time[..8], self.region, self.service, "aws4_request"];
        let first = hmac(format!("AWS4{}", self.secret).as_bytes(), scope[0]);
        let key = scope[1..]
            .iter()
            .fold(first, |key, part| hmac(key.as_ref(), part));
        let scope = scope.join("/");
        let text = format!(
            "AWS4-HMAC-SHA256\n{time}\n{scope}\n{}",
            sha256(request.as_bytes())
        );
        let signature = hex(hmac(key.as_ref(), &text).as_ref());
        format!(
            "AWS4-HMAC-SHA256 Credential={}/{scope}, SignedHeaders={names}, Signature={signature}",
            self.id
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moments_are_written_and_read() {
        for (seconds, compact, in_words) in [
            (0, "19700101T000000Z", "Thu, 01 Jan 1970 00:00:00 GMT"),
            (
                951_782_399,
                "20000228T235959Z",
                "Mon, 28 Feb 2000 23:59:59 GMT",
            ),
            (
                951_782_400,
                "20000229T000000Z",
                "Tue, 29 Feb 2000 00:00:00 GMT",
            ),
            (
                951_868_800,
                "20000301T000000Z",
                "Wed, 01 Mar 2000 00:00:00 GMT",
            ),
            (
                1_369_353_600,
                "20130524T000000Z",
                "Fri, 24 May 2013 00:00:00 GMT",
            ),
            (
                4_107_542_399,
                "21000228T235959Z",
                "Sun, 28 Feb 2100 23:59:59 GMT",
            ),
            (
                4_107_542_400,
                "21000301T000000Z",
                "Mon, 01 Mar 2100 00:00:00 GMT",
            ),
        ] {
            let moment = Moment { seconds };
            assert_eq!(moment.compact(), compact);
            assert_eq!(moment.in_words(), in_words);
            let [date, time] = [&compact[..8], &compact[9..15]];
            let long = format!(
                "{}-{}-{}T{}:{}:{}",
                &date[..4],
                &date[4..6],
                &date[6..],
                &time[..2],
                &time[2..4],
                &time[4..]
            );
            for end in ["Z", ".123456Z", "+00:00", ""] {
                assert_eq!(
                    Moment::parse(&(long.clone() + end)),
                    Some(moment),
                    "{long}{end}"
                );
            }
        }
        let summer = Moment::parse("2013-05-24T02:30:00+02:30");
        assert_eq!(summer.map(|moment| moment.seconds), Some(1_369_353_600));
        for wrong in [
            "",
            "2013-05-24",
            "2013-13-24T00:00:00Z",
            "2013-05-24 00:00:00Z",
            "now",
        ] {
            assert_eq!(Moment::parse(wrong), None, "{wrong}");
        }
        for day in 0..60_000 {
            let moment = Moment {
                seconds: day * 86_400 + day,
            };
            let text = moment.compact();
            let long = format!(
                "{}-{}-{}T{}:{}:{}Z",
                &text[..4],
                &text[4..6],
                &text[6..8],
                &text[9..11],
                &text[11..13],
                &text[13..15]
            );
            assert_eq!(Moment::parse(&long), Some(moment), "{long}");
        }
    }

    /// The examples in the documentation of Amazon S3. These keys belong to nobody.
    #[test]
    fn signatures_are_those_that_amazon_expects() {
        let id = concat!("AKIA", "IOSFODNN7EXAMPLE");
        let signer = Signer {
            id,
            secret: "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY",
            region: "us-east-1",
            service: "s3",
        };
        let time = Moment {
            seconds: 1_369_353_600,
        };
        let nothing = sha256(b"");
        let own = [
            ("host", "examplebucket.s3.amazonaws.com"),
            ("range", "bytes=0-9"),
            ("x-amz-content-sha256", &nothing),
            ("x-amz-date", "20130524T000000Z"),
        ];
        let signature = |path: &str, with_range: bool| {
            let url = Url::parse(&format!("https://examplebucket.s3.amazonaws.com{path}")).unwrap();
            let headers: Vec<_> = (own.into_iter())
                .filter(|(name, _)| with_range || *name != "range")
                .collect();
            signer.sign(&Method::GET, &url, &headers, &nothing, time)
        };
        assert_eq!(
            signature("/test.txt", true),
            format!(
                "AWS4-HMAC-SHA256 Credential={id}/20130524/us-east-1/s3/aws4_request, \
                 SignedHeaders=host;range;x-amz-content-sha256;x-amz-date, \
                 Signature=f0e8bdb87c964420e857bd35b5d6ed310bd44f0170aba48dd91039c6036bdb41"
            )
        );
        for (path, expected) in [
            (
                "/?lifecycle=",
                "fea454ca298b7da1c68078a5d1bdbfbbe0d65c699e0f91ac7a200a0136783543",
            ),
            (
                "/?prefix=J&max-keys=2",
                "34b48302e7b5fa45bde8084f4b7868a86f0a534bc59db6670ed5711ef69dc6f7",
            ),
        ] {
            let found = signature(path, false);
            assert!(
                found.ends_with(&format!("Signature={expected}")),
                "{path}: {found}"
            );
        }
    }
}
