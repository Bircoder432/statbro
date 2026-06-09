use skim::prelude::*;
use std::borrow::Cow;
use url::Url;

#[derive(Debug, Clone, PartialEq)]
pub enum EntryKind {
    Directory,
    File,
}

#[derive(Debug, Clone)]
pub struct Entry {
    pub name: String,
    pub url: Url,
    pub kind: EntryKind,
}

impl Entry {
    pub fn new(name: String, url: Url, kind: EntryKind) -> Self {
        Self { name, url, kind }
    }
}

impl SkimItem for Entry {
    fn text<'a>(&'a self) -> Cow<'a, str> {
        Cow::Borrowed(&self.name)
    }
}
