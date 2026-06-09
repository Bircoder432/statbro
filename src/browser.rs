use crate::fetch::fetch_directory;
use crate::model::EntryKind;
use crate::parser::parse_directory;
use anyhow::{Context, Result};
use skim::prelude::*;
use url::Url;

pub struct Browser {
    client: reqwest::Client,
    current_url: Url,
    history: Vec<Url>,
}

impl Browser {
    pub fn new(start_url: Url) -> Self {
        Self {
            client: reqwest::Client::new(),
            current_url: start_url,
            history: Vec::new(),
        }
    }

    pub async fn run(&mut self) -> Result<Option<Url>> {
        loop {
            let html = fetch_directory(&self.client, &self.current_url)
                .await
                .context("Failed to fetch directory")?;

            let entries = parse_directory(&html, &self.current_url)
                .context("Failed to parse directory listing")?;

            if entries.is_empty() {
                eprintln!("Directory is empty or could not be listed.");
                std::process::exit(1);
            }

            let options = SkimOptionsBuilder::default()
                .height("50%".to_string())
                .prompt("static-browse> ".to_string())
                .bind(vec![
                    "ctrl-c:abort".to_string(),
                    "esc:abort".to_string(),
                    "enter:accept".to_string(),
                ])
                .build()
                .context("Failed to build skim options")?;

            let (tx, rx): (SkimItemSender, SkimItemReceiver) = unbounded();

            for entry in &entries {
                tx.send(Arc::new(entry.clone()) as Arc<dyn SkimItem>)?;
            }
            drop(tx);

            let selected = Skim::run_with(&options, Some(rx));

            match selected {
                None => return Ok(None),
                Some(output) => {
                    if output.is_abort {
                        std::process::exit(1);
                    }

                    if output.selected_items.is_empty() {
                        continue;
                    }

                    let selected_text = output.selected_items[0].text();

                    let selected_entry = entries.iter().find(|e| e.name == selected_text);

                    if let Some(entry) = selected_entry {
                        match entry.kind {
                            EntryKind::Directory => {
                                self.history.push(self.current_url.clone());
                                self.current_url = entry.url.clone();
                            }
                            EntryKind::File => {
                                return Ok(Some(entry.url.clone()));
                            }
                        }
                    } else {
                        eprintln!("Error: Could not find selected entry internally.");
                        continue;
                    }
                }
            }
        }
    }
}
