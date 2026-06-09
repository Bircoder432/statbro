use crate::model::{Entry, EntryKind};
use anyhow::Result;
use scraper::{Html, Selector};
use url::Url;

fn parse_links(html: &str) -> Vec<(String, String)> {
    let document = Html::parse_document(html);
    let selector = Selector::parse("a").unwrap();

    let mut links = Vec::new();
    for element in document.select(&selector) {
        if let Some(href) = element.value().attr("href") {
            let name = element.text().collect::<String>().trim().to_string();

            if !name.is_empty() && !href.is_empty() {
                links.push((name, href.to_string()));
            }
        }
    }

    links
}

fn classify_kind(name: &str, href: &str) -> EntryKind {
    if href == ".." || href == "../" || name == ".." || href.ends_with('/') || name.ends_with('/') {
        EntryKind::Directory
    } else {
        EntryKind::File
    }
}

pub fn parse_directory(html: &str, base: &Url) -> Result<Vec<Entry>> {
    let links = parse_links(html);

    let mut entries = Vec::new();
    let mut parent_entry = None;

    for (name, href) in links {
        if href.starts_with("?") || href.starts_with("#") {
            continue;
        }

        let resolved_url = base.join(&href)?;
        let kind = classify_kind(&name, &href);
        let entry = Entry::new(name.clone(), resolved_url, kind);

        if name.eq_ignore_ascii_case("Parent Directory")
            || href == ".."
            || href == "../"
            || name == ".."
        {
            parent_entry = Some(entry);
        } else {
            entries.push(entry);
        }
    }

    entries.sort_by(|a, b| match (&a.kind, &b.kind) {
        (EntryKind::Directory, EntryKind::File) => std::cmp::Ordering::Less,
        (EntryKind::File, EntryKind::Directory) => std::cmp::Ordering::Greater,
        _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
    });

    if let Some(parent) = parent_entry {
        entries.insert(0, parent);
    }

    Ok(entries)
}
