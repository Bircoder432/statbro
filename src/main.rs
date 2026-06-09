mod browser;
mod fetch;
mod model;
mod parser;
use url::Url;

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() != 2 {
        eprintln!("Usage: static-browse <url>");
        eprintln!("Example: static-browse https://example.com/files/");
        std::process::exit(1);
    }

    let mut url = match Url::parse(&args[1]) {
        Ok(u) => u,
        Err(_) => {
            eprintln!("Invalid URL: {}", args[1]);
            std::process::exit(1);
        }
    };

    if !url.path().ends_with('/') {
        let new_path = format!("{}/", url.path());
        url.set_path(&new_path);
    }

    let mut browser = browser::Browser::new(url);

    match browser.run().await {
        Ok(Some(selected_url)) => {
            println!("{}", selected_url);
            std::process::exit(0);
        }
        Ok(None) => {
            std::process::exit(1);
        }
        Err(e) => {
            eprintln!("Error: {:#}", e);
            std::process::exit(1);
        }
    }
}
