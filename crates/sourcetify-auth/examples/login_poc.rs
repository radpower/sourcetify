//! Standalone CLI BYOA OAuth2 PKCE (`S256`) login tester for `sourcetify-auth`.
//!
//! Usage (PowerShell):
//! ```powershell
//! $env:SPOTIFY_CLIENT_ID = "your_32_char_spotify_client_id"
//! cargo run -p sourcetify-auth --example login_poc
//! ```
//! or:
//! ```powershell
//! cargo run -p sourcetify-auth --example login_poc -- --client-id <your_client_id>
//! ```

use std::path::PathBuf;
use std::sync::Arc;

use sourcetify_auth::{AuthConfig, SpotifyAuthProvider};
use sourcetify_core::AuthProvider;

struct CliOptions {
    client_id: Option<String>,
    redirect_uri: Option<String>,
    token_path: Option<PathBuf>,
}

fn parse_args() -> Result<CliOptions, String> {
    let mut client_id = std::env::var("SPOTIFY_CLIENT_ID")
        .ok()
        .filter(|s| !s.trim().is_empty());
    let mut redirect_uri = None;
    let mut token_path = None;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                print_usage();
                std::process::exit(0);
            }
            "--client-id" => {
                let value = args
                    .next()
                    .ok_or_else(|| String::from("--client-id requires a value"))?;
                client_id = Some(value);
            }
            "--redirect-uri" => {
                let value = args
                    .next()
                    .ok_or_else(|| String::from("--redirect-uri requires a value"))?;
                redirect_uri = Some(value);
            }
            "--token-path" => {
                let value = args
                    .next()
                    .ok_or_else(|| String::from("--token-path requires a value"))?;
                token_path = Some(PathBuf::from(value));
            }
            other if !other.starts_with('-') && client_id.is_none() => {
                client_id = Some(other.to_owned());
            }
            other => {
                return Err(format!("Unknown argument: {other}"));
            }
        }
    }

    Ok(CliOptions {
        client_id,
        redirect_uri,
        token_path,
    })
}

fn print_usage() {
    println!(
        "Sourcetify Auth PKCE PoC\n\
         \n\
         USAGE:\n\
         \tcargo run -p sourcetify-auth --example login_poc -- --client-id <ID>\n\
         \n\
         OPTIONS:\n\
         \t--client-id <ID>        Spotify Developer Client ID (or set SPOTIFY_CLIENT_ID)\n\
         \t--redirect-uri <URI>    Loopback callback URI (default: http://127.0.0.1:8888/callback)\n\
         \t--token-path <PATH>     Override persisted token JSON path\n\
         \t-h, --help              Show this help"
    );
}

#[tokio::main]
async fn main() {
    let opts = match parse_args() {
        Ok(opts) => opts,
        Err(err) => {
            eprintln!("Error: {err}");
            print_usage();
            std::process::exit(2);
        }
    };

    let Some(client_id) = opts.client_id else {
        eprintln!(
            "Missing Spotify Client ID. Pass --client-id <ID> or set $env:SPOTIFY_CLIENT_ID."
        );
        print_usage();
        std::process::exit(2);
    };

    let mut cfg = match AuthConfig::with_client_id(client_id) {
        Ok(cfg) => cfg,
        Err(err) => {
            eprintln!("Invalid Client ID: {err}");
            std::process::exit(1);
        }
    };

    if let Some(uri) = opts.redirect_uri {
        cfg.redirect_uri = uri;
    }
    if let Some(path) = opts.token_path {
        cfg.token_store_path = Some(path);
    }

    let store_path = cfg.resolved_token_store_path();
    let redirect_uri = cfg.redirect_uri.clone();

    let provider = match SpotifyAuthProvider::new(cfg) {
        Ok(provider) => Arc::new(provider),
        Err(err) => {
            eprintln!("Configuration error: {err}");
            std::process::exit(1);
        }
    };

    let challenge = match provider.begin_pkce_login().await {
        Ok(challenge) => challenge,
        Err(err) => {
            eprintln!("Failed to generate PKCE challenge: {err}");
            std::process::exit(1);
        }
    };

    println!("1. Ensure your Spotify Developer App allows Redirect URI: {redirect_uri}");
    println!("2. Open this URL in your browser to authorize Sourcetify:\n");
    println!("   {}\n", challenge.authorize_url);
    println!("Waiting for callback on {redirect_uri} (press Ctrl+C to cancel)...");

    let cancel_provider = Arc::clone(&provider);
    let ctrl_c_task = tokio::spawn(async move {
        if tokio::signal::ctrl_c().await.is_ok() {
            eprintln!("\nCancelling OAuth login...");
            cancel_provider.cancel_login();
        }
    });

    let result = provider.complete_pkce_login(&challenge).await;
    ctrl_c_task.abort();

    match result {
        Ok(tokens) => {
            println!("\nAuthentication succeeded!");
            println!("  Token type : {}", tokens.token_type);
            println!("  Expires at : {}", tokens.expires_at);
            println!("  Refresh tok: {}", tokens.refresh_token.is_some());
            println!("  Scopes     : {}", tokens.scope.join(" "));
            println!("  Stored at  : {}", store_path.display());

            match provider.get_valid_access_token().await {
                Ok(token) => println!("  Valid access token length: {} chars", token.len()),
                Err(err) => eprintln!("Warning: token check failed: {err}"),
            }
        }
        Err(err) => {
            eprintln!("\nAuthentication failed: {err}");
            std::process::exit(1);
        }
    }
}
