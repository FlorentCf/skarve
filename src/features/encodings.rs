//! What the bytes of texts in older files mean.
use super::unsupported;
use anyhow::{Result, bail};
use encoding_rs::{UTF_8, WINDOWS_1252};
use std::borrow::Cow;

/// How a file stores its texts.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Encoding {
    /// UTF-8, or Windows-1252 for a text that is not. Most files that do not name their encoding
    /// have one of the two.
    Unnamed,
    /// One that browsers know.
    Common(&'static encoding_rs::Encoding),
    /// A code page of DOS with this number.
    Dos(u16),
    /// One with this name, which nobody here knows.
    Unknown(String),
}

/// The characters for the bytes from 128 on in code pages of DOS.
#[rustfmt::skip]
const DOS: [(u16, &str); 9] = [
    (
        437,
        "ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜ¢£¥₧ƒáíóúñÑªº¿⌐¬½¼¡«»░▒▓│┤╡╢╖╕╣║╗╝╜╛┐\
         └┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀αßΓπΣσµτΦΘΩδ∞φε∩≡±≥≤⌠⌡÷≈°∙·√ⁿ²■\u{a0}",
    ),
    (
        737,
        "ΑΒΓΔΕΖΗΘΙΚΛΜΝΞΟΠΡΣΤΥΦΧΨΩαβγδεζηθικλμνξοπρσςτυφχψ░▒▓│┤╡╢╖╕╣║╗╝╜╛┐\
         └┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀ωάέήϊίόύϋώΆΈΉΊΌΎΏ±≥≤ΪΫ÷≈°∙·√ⁿ²■\u{a0}",
    ),
    (
        850,
        "ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜø£Ø×ƒáíóúñÑªº¿®¬½¼¡«»░▒▓│┤ÁÂÀ©╣║╗╝¢¥┐\
         └┴┬├─┼ãÃ╚╔╩╦╠═╬¤ðÐÊËÈıÍÎÏ┘┌█▄¦Ì▀ÓßÔÒõÕµþÞÚÛÙýÝ¯´\u{ad}±‗¾¶§÷¸°¨·¹³²■\u{a0}",
    ),
    (
        852,
        "ÇüéâäůćçłëŐőîŹÄĆÉĹĺôöĽľŚśÖÜŤťŁ×čáíóúĄąŽžĘę¬źČş«»░▒▓│┤ÁÂĚŞ╣║╗╝Żż┐\
         └┴┬├─┼Ăă╚╔╩╦╠═╬¤đĐĎËďŇÍÎě┘┌█▄ŢŮ▀ÓßÔŃńňŠšŔÚŕŰýÝţ´\u{ad}˝˛ˇ˘§÷¸°¨˙űŘř■\u{a0}",
    ),
    (
        857,
        "ÇüéâäàåçêëèïîıÄÅÉæÆôöòûùİÖÜø£ØŞşáíóúñÑĞğ¿®¬½¼¡«»░▒▓│┤ÁÂÀ©╣║╗╝¢¥┐\
         └┴┬├─┼ãÃ╚╔╩╦╠═╬¤ºªÊËÈ\u{fffd}ÍÎÏ┘┌█▄¦Ì▀ÓßÔÒõÕµ\u{fffd}×ÚÛÙìÿ¯´\u{ad}±\u{fffd}¾¶§÷¸°¨·¹³²■\u{a0}",
    ),
    (
        860,
        "ÇüéâãàÁçêÊèÍÔìÃÂÉÀÈôõòÚùÌÕÜ¢£Ù₧ÓáíóúñÑªº¿Ò¬½¼¡«»░▒▓│┤╡╢╖╕╣║╗╝╜╛┐\
         └┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀αßΓπΣσµτΦΘΩδ∞φε∩≡±≥≤⌠⌡÷≈°∙·√ⁿ²■\u{a0}",
    ),
    (
        861,
        "ÇüéâäàåçêëèÐðÞÄÅÉæÆôöþûÝýÖÜø£Ø₧ƒáíóúÁÍÓÚ¿⌐¬½¼¡«»░▒▓│┤╡╢╖╕╣║╗╝╜╛┐\
         └┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀αßΓπΣσµτΦΘΩδ∞φε∩≡±≥≤⌠⌡÷≈°∙·√ⁿ²■\u{a0}",
    ),
    (
        863,
        "ÇüéâÂà¶çêëèïî‗À§ÉÈÊôËÏûù¤ÔÜ¢£ÙÛƒ¦´óú¨¸³¯Î⌐¬½¼¾«»░▒▓│┤╡╢╖╕╣║╗╝╜╛┐\
         └┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀αßΓπΣσµτΦΘΩδ∞φε∩≡±≥≤⌠⌡÷≈°∙·√ⁿ²■\u{a0}",
    ),
    (
        865,
        "ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜø£Ø₧ƒáíóúñÑªº¿⌐¬½¼¡«¤░▒▓│┤╡╢╖╕╣║╗╝╜╛┐\
         └┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀αßΓπΣσµτΦΘΩδ∞φε∩≡±≥≤⌠⌡÷≈°∙·√ⁿ²■\u{a0}",
    ),
];

impl Encoding {
    /// The encoding with a name as in `.cpg` files, such as `UTF-8`, `1252` or `ISO-8859-2`.
    pub fn named(name: &str) -> Self {
        let name = name.trim();
        let small = name.to_ascii_lowercase();
        let words: String = small.chars().filter(char::is_ascii_alphanumeric).collect();
        if ["", "ansi", "system", "oem"].contains(&&words[..]) || words.contains("utf8") {
            return Self::Unnamed;
        }
        let digits = words.trim_start_matches(|c: char| c.is_ascii_alphabetic());
        let number = digits.parse::<u16>().ok();
        let found = match (words.strip_suffix(digits).unwrap_or(""), number) {
            ("ldid", Some(code)) => return Self::of_dbase(code.try_into().unwrap_or(0)),
            ("" | "iso", _) if digits.starts_with("8859") && digits.len() > 4 => {
                Self::common(&format!("iso-8859-{}", &digits[4..]))
            }
            ("" | "cp" | "windows" | "win" | "ansi" | "ms" | "ibm" | "dos" | "oem", Some(page)) => {
                Self::page(page)
            }
            _ => None,
        };
        let found = found.or_else(|| Self::common(&small));
        found.unwrap_or_else(|| Self::Unknown(name.to_owned()))
    }

    fn common(label: &str) -> Option<Self> {
        let found = encoding_rs::Encoding::for_label(label.as_bytes())?;
        Some(if found == UTF_8 {
            Self::Unnamed
        } else {
            Self::Common(found)
        })
    }

    /// The code page of Windows, DOS or Macintosh with a number.
    fn page(page: u16) -> Option<Self> {
        if DOS.iter().any(|(known, _)| *known == page) {
            return Some(Self::Dos(page));
        }
        let label = match page {
            866 => "ibm866",
            874 => "windows-874",
            932 => "shift_jis",
            936 => "gbk",
            949 | 51949 => "euc-kr",
            950 | 951 => "big5",
            1250..=1258 => return Self::common(&format!("windows-{page}")),
            10000 => "macintosh",
            10007 => "x-mac-cyrillic",
            20127 => "ascii",
            20866 => "koi8-r",
            21866 => "koi8-u",
            28591..=28606 => return Self::common(&format!("iso-8859-{}", page - 28590)),
            51932 => "euc-jp",
            54936 => "gb18030",
            65001 => "utf-8",
            _ => return None,
        };
        Self::common(label)
    }

    /// The encoding that a dBase file names with a number in its header.
    pub fn of_dbase(language: u8) -> Self {
        let page = match language {
            1 | 11 | 13 | 15 | 17 | 21 | 24 | 25 | 27 => 437,
            2 | 10 | 14 | 16 | 18 | 20 | 22 | 26 | 29 | 37 | 55 => 850,
            3 | 88 | 89 => 1252,
            4 => 10000,
            8 | 23 | 102 => 865,
            19 | 123 => 932,
            28 | 108 => 863,
            31 | 34 | 35 | 64 | 100 | 135 => 852,
            36 => 860,
            38 | 101 => 866,
            77 | 122 => 936,
            78 | 121 => 949,
            79 | 120 => 950,
            80 | 124 => 874,
            103 => 861,
            106 | 134 => 737,
            107 | 136 => 857,
            150 => 10007,
            200 => 1250,
            201 => 1251,
            202 => 1254,
            203 => 1253,
            204 => 1257,
            // 87 means whatever the computer uses that wrote the file.
            _ => return Self::Unnamed,
        };
        Self::page(page).unwrap_or(Self::Unnamed)
    }

    pub fn decode<'a>(&self, bytes: &'a [u8]) -> Result<Cow<'a, str>> {
        if bytes.is_ascii() {
            return Ok(String::from_utf8_lossy(bytes));
        }
        Ok(match self {
            Self::Unnamed => match std::str::from_utf8(bytes) {
                Ok(text) => text.into(),
                // The last character of a long UTF-8 text may be cut off at the DBF column width.
                // Require the valid prefix to already contain non-ASCII UTF-8 so Windows-1252 names
                // ending in an accented byte (e.g. "Saint-André") are not truncated.
                Err(error)
                    if error.error_len().is_none()
                        && error.valid_up_to() > 0
                        && !bytes[..error.valid_up_to()].is_ascii() =>
                {
                    String::from_utf8_lossy(&bytes[..error.valid_up_to()])
                }
                Err(_) => WINDOWS_1252.decode_without_bom_handling(bytes).0,
            },
            Self::Common(encoding) => encoding.decode_without_bom_handling(bytes).0,
            Self::Dos(page) => {
                let table = DOS.iter().find(|(known, _)| known == page);
                let table: Vec<char> = table.map_or("", |(_, table)| table).chars().collect();
                let of = |byte: &u8| match byte.checked_sub(128) {
                    Some(at) => table.get(usize::from(at)).copied().unwrap_or('\u{fffd}'),
                    None => char::from(*byte),
                };
                bytes.iter().map(of).collect::<String>().into()
            }
            Self::Unknown(name) => bail!(unsupported(format!(
                "its texts are in {name:?}, an encoding that is not known here"
            ))),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodings_have_many_names() {
        let known = |name: &str, bytes: &[u8]| match Encoding::named(name) {
            Encoding::Unknown(_) => None,
            encoding => Some(encoding.decode(bytes).unwrap().into_owned()),
        };
        for name in ["UTF-8", "utf8", "65001", " UTF-8\r\n", ""] {
            assert_eq!(
                known(name, "Žilina".as_bytes()).as_deref(),
                Some("Žilina"),
                "{name}"
            );
            assert_eq!(
                known(name, b"Orl\xe9ans").as_deref(),
                Some("Orléans"),
                "{name}"
            );
        }
        for name in ["1250", "CP1250", "windows-1250", "ANSI 1250", "LDID/200"] {
            assert_eq!(
                known(name, b"\x8eilina").as_deref(),
                Some("Žilina"),
                "{name}"
            );
        }
        for name in [
            "ISO-8859-2",
            "8859-2",
            "88592",
            "ISO 88592",
            "28592",
            "latin2",
        ] {
            assert_eq!(
                known(name, b"\xaeilina").as_deref(),
                Some("Žilina"),
                "{name}"
            );
        }
        for name in ["932", "Shift_JIS", "cp932", "LDID/19"] {
            assert_eq!(
                known(name, b"\x93\x8c\x8b\x9e").as_deref(),
                Some("東京"),
                "{name}"
            );
        }
        assert_eq!(known("936", b"\xb1\xb1\xbe\xa9").as_deref(), Some("北京"));
        assert_eq!(
            known("EUC-KR", b"\xbc\xad\xbf\xef").as_deref(),
            Some("서울")
        );
        assert_eq!(known("Big5", b"\xa5x\xa5_").as_deref(), Some("台北"));
        assert_eq!(
            known("850", b"Orl\x82ans \xa9").as_deref(),
            Some("Orléans ®")
        );
        assert_eq!(known("852", b"\xa6ilina").as_deref(), Some("Žilina"));
        assert_eq!(
            known("866", b"\x8c\xae\xe1\xaa\xa2\xa0").as_deref(),
            Some("Москва")
        );
        assert_eq!(
            Encoding::named("no such"),
            Encoding::Unknown("no such".into())
        );
        assert!(Encoding::named("no such").decode(b"plain").is_ok());
        let error = Encoding::named("no such").decode(b"\xff").unwrap_err();
        assert!(error.is::<crate::features::Unsupported>());
        // The end of a text that did not fit into its column.
        let cut = &"Saint-Étienne-lès-Remiremont".as_bytes()[..17];
        assert_eq!(known("", cut).as_deref(), Some("Saint-Étienne-l"));
        // Windows-1252 names ending in accented bytes (0xC2..=0xF4) must not be truncated as UTF-8.
        assert_eq!(known("", b"Saint-Andr\xe9").as_deref(), Some("Saint-André"));
        assert_eq!(known("", b"Bogot\xe1").as_deref(), Some("Bogotá"));
        assert_eq!(
            known("", b"Franche-Comt\xe9").as_deref(),
            Some("Franche-Comté")
        );
        assert_eq!(known("", b"Wei\xdf").as_deref(), Some("Weiß"));
        assert_eq!(known("", b"Lule\xe5").as_deref(), Some("Luleå"));
        assert!(DOS.iter().all(|(_, table)| table.chars().count() == 128));
    }
}
