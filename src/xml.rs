//! Reads the XML that GDAL writes into raster files and next to them.

/// Elements that may lie within each other.
const MAX_DEPTH: usize = 64;

#[derive(Debug, Default)]
pub(crate) struct Element {
    name: String,
    attributes: Vec<(String, String)>,
    elements: Vec<Element>,
    /// All text of the element itself, without the text of the elements in it.
    pub text: String,
}

impl Element {
    /// The first element of a document. `None` if this is not XML.
    pub fn parse(document: &str) -> Option<Self> {
        let mut open = vec![Self::default()];
        let mut rest = document;
        while let Some((text, markup)) = rest.split_once('<') {
            open.last_mut()?.text += &unescape(text);
            rest = if let Some(comment) = markup.strip_prefix("!--") {
                comment.split_once("-->")?.1
            } else if let Some(plain) = markup.strip_prefix("![CDATA[") {
                let (plain, rest) = plain.split_once("]]>")?;
                open.last_mut()?.text += plain;
                rest
            } else if markup.starts_with(['?', '!']) {
                markup.split_once('>')?.1
            } else if let Some(end) = markup.strip_prefix('/') {
                let (name, rest) = end.split_once('>')?;
                let done = open
                    .pop()
                    .filter(|element| element.name == name.trim_end())?;
                open.last_mut()?.elements.push(done);
                rest
            } else {
                let (element, is_empty, rest) = Self::start(markup)?;
                if is_empty {
                    open.last_mut()?.elements.push(element);
                } else {
                    open.push(element);
                    if open.len() > MAX_DEPTH {
                        return None;
                    }
                }
                rest
            };
        }
        let document = open.pop().filter(|_| open.is_empty())?;
        document.elements.into_iter().next()
    }

    /// An element without its content, whether it has none, and what follows it.
    fn start(markup: &str) -> Option<(Self, bool, &str)> {
        let end = markup.find(|c: char| c.is_whitespace() || c == '/' || c == '>')?;
        let (name, mut rest) = markup.split_at(end);
        let mut element = Self {
            name: name.to_owned(),
            ..Self::default()
        };
        loop {
            rest = rest.trim_start();
            if let Some(rest) = rest.strip_prefix("/>") {
                return Some((element, true, rest));
            }
            if let Some(rest) = rest.strip_prefix('>') {
                return Some((element, false, rest));
            }
            let (name, value) = rest.split_once('=')?;
            let value = value.trim_start();
            let quote = value.chars().next().filter(|c| matches!(c, '"' | '\''))?;
            let (value, after) = value[1..].split_once(quote)?;
            let attribute = (name.trim_end().to_owned(), unescape(value));
            element.attributes.push(attribute);
            rest = after;
        }
    }

    pub fn is(&self, name: &str) -> bool {
        self.name.eq_ignore_ascii_case(name)
    }

    pub fn attribute(&self, name: &str) -> Option<&str> {
        let mut attributes = self.attributes.iter();
        let (_, value) = attributes.find(|(n, _)| n.eq_ignore_ascii_case(name))?;
        Some(value)
    }

    pub fn all<'a>(&'a self, name: &str) -> impl Iterator<Item = &'a Self> {
        self.elements.iter().filter(move |element| element.is(name))
    }

    /// Text of the first element with this name in this one, if it has any.
    pub fn text_of(&self, name: &str) -> Option<&str> {
        let element = self.all(name).next()?;
        Some(element.text.trim()).filter(|text| !text.is_empty())
    }

    /// Text of an element in others that are in this one.
    pub fn find(&self, path: &[&str]) -> Option<&str> {
        match path {
            [] => None,
            [name] => self.text_of(name),
            [name, rest @ ..] => self.all(name).find_map(|element| element.find(rest)),
        }
    }
}

/// Replace entities such as `&lt;` by what they stand for. Unknown ones stay.
pub(crate) fn unescape(text: &str) -> String {
    let mut plain = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, entity)) = rest.split_once('&') {
        plain += before;
        let limit = entity.floor_char_boundary(entity.len().min(12));
        let known = entity[..limit].find(';').and_then(|semi| {
            let (name, after) = (&entity[..semi], &entity[semi + 1..]);
            let c = match name {
                "lt" => '<',
                "gt" => '>',
                "amp" => '&',
                "quot" => '"',
                "apos" => '\'',
                _ => {
                    let number = name.strip_prefix('#')?;
                    let code = match number.strip_prefix(['x', 'X']) {
                        Some(number) => u32::from_str_radix(number, 16),
                        None => number.parse(),
                    };
                    char::from_u32(code.ok()?)?
                }
            };
            Some((c, after))
        });
        (plain, rest) = match known {
            Some((c, after)) => (plain + c.encode_utf8(&mut [0; 4]), after),
            None => (plain + "&", entity),
        };
    }
    plain + rest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_document_is_read() {
        let document = Element::parse(
            "\u{feff}<?xml version='1.0'?><!-- <a> --><PAMDataset kind = \"a &amp; b\">\n\
             <SRS x='1' >EPSG:3857</SRS><Empty/><!-- --><b>1<c>2</c>3<![CDATA[<&amp;]]></b >\
             <b>&lt;&#65;&#x42;&no;</b></PAMDataset>\n",
        );
        let document = document.unwrap();
        assert!(document.is("PAMDataset"));
        assert_eq!(document.attribute("Kind"), Some("a & b"));
        assert_eq!(document.text_of("srs"), Some("EPSG:3857"));
        assert_eq!(document.text_of("Empty"), None);
        assert_eq!(document.text_of("none"), None);
        let texts: Vec<_> = document.all("b").map(|b| b.text.as_str()).collect();
        assert_eq!(texts, ["13<&amp;", "<AB&no;"]);
    }

    #[test]
    fn anything_else_is_not() {
        for text in [
            "",
            "text",
            "<a",
            "<a>",
            "<a b>",
            "<a b=c/>",
            "<a b='c/>",
            "<a></b>",
            "</a>",
            "<a><b></a></b>",
            "<!-- <a/>",
            "<a><![CDATA[</a>",
            "<",
            "<é",
            "<a b=é/>",
        ] {
            assert!(Element::parse(text).is_none(), "{text}");
        }
        assert!(Element::parse(&"<a>".repeat(100_000)).is_none());
    }

    #[test]
    fn unclosed_ampersands_are_linear_time() {
        let many = "&".repeat(200_000);
        assert_eq!(unescape(&many).len(), many.len());
    }
}
