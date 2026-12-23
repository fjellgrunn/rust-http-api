//! Typed root-first Fjell routes and private JSON response metadata.
#![forbid(unsafe_code)]

use fjell_types::{Error, Id, Key, Result, check, kind};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdType {
    Text,
    Number,
}
#[derive(Clone, Debug)]
pub struct Segment {
    collection: String,
    kt: String,
    id_type: IdType,
}
impl Segment {
    pub fn new(collection: &str, kt: &str, id_type: IdType) -> Result<Self> {
        kind(collection)?;
        kind(kt)?;
        Ok(Self {
            collection: collection.to_string(),
            kt: kt.to_string(),
            id_type,
        })
    }
    fn parse(&self, value: &str) -> Result<Id> {
        check(
            !value.is_empty()
                && value.len() <= 256
                && value
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'),
            "unsupported path segment",
        )?;
        match self.id_type {
            IdType::Text => Ok(value.into()),
            IdType::Number => {
                let n = value
                    .parse::<i64>()
                    .map_err(|_| Error::Invalid("invalid integer"))?;
                check(n.to_string() == value, "noncanonical integer")?;
                Ok(n.into())
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct Route(Vec<Segment>);
impl Route {
    pub fn new(segments: Vec<Segment>) -> Result<Self> {
        check((1..=6).contains(&segments.len()), "invalid depth")?;
        Ok(Self(segments))
    }
    pub fn path(&self, key: &Key) -> Result<String> {
        check(key.loc().len() + 1 == self.0.len(), "wrong route depth")?;
        let pairs = key
            .loc()
            .iter()
            .rev()
            .map(|loc| (loc.kt.as_str(), &loc.lk))
            .chain(std::iter::once((key.kt(), key.pk())));
        let mut path = String::new();
        for (seg, (kt, id)) in self.0.iter().zip(pairs) {
            let value = match id {
                Id::Text(s) => s.clone(),
                Id::Number(n) => n.to_string(),
            };
            check(seg.kt == kt && seg.parse(&value)? == *id, "route mismatch")?;
            path.push_str(&format!("/{}/{}", seg.collection, value));
        }
        Ok(path)
    }
    pub fn parse(&self, path: &str) -> Result<Key> {
        let parts: Vec<_> = path.split('/').take(14).collect();
        check(
            parts[0].is_empty() && parts.len() == self.0.len() * 2 + 1,
            "wrong path",
        )?;
        let mut key: Option<Key> = None;
        for (i, seg) in self.0.iter().enumerate() {
            check(parts[2 * i + 1] == seg.collection, "wrong collection")?;
            let id = seg.parse(parts[2 * i + 2])?;
            key = Some(match key {
                None => Key::new(&seg.kt, id)?,
                Some(k) => k.child(&seg.kt, id)?,
            });
        }
        key.ok_or(Error::Invalid("empty route"))
    }
}

#[derive(Clone, Debug)]
pub struct Response {
    pub status: u16,
    pub body: String,
}
impl Response {
    pub const HEADERS: [(&'static str, &'static str); 2] = [
        ("Content-Type", "application/json"),
        ("Cache-Control", "private, no-store"),
    ];
    pub fn empty(status: u16) -> Self {
        Self {
            status,
            body: String::new(),
        }
    }
}
