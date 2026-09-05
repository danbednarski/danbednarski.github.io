use base64::{engine::general_purpose::STANDARD, Engine as _};
use maud::{html, Markup, PreEscaped};
use worker::*;

mod template;

/// KV key under which the latest encrypted journal entry is stored (base64).
const JOURNAL_KEY: &str = "journal.enc";
/// Filename the CLI exposes for that blob.
const JOURNAL_FILE: &str = "journal.enc";

fn link(url: &str, text: &str) -> Markup {
    html! { a target="_blank" href=(url) { (text) } }
}

/// Canonical hostname. The workers.dev hostname redirects here.
const CANONICAL_HOST: &str = "112358132134.xyz";

const FILES: &[(&str, &str)] = &[
    ("README.md", "This site works with JavaScript off: every command is a plain GET.<br />With it on, the prompt stops reloading the page and the room walks.<br />Click the sigil above or run 'cd room' to look around my office.<br />Run 'who' to learn more about me.<br />Run 'ls' to see what else lives here."),
    (".somefile.txt", "TODO: implement CTF in my own page here!"),
];

/// Sibling sites on the same zone, served by a different worker. Listed as
/// directories so `ls` and `cd` keep them reachable now that the terminal
/// owns `/`.
const DIRS: &[(&str, &str)] = &[("books", "/books/"), ("stream", "/stream/"), ("room", "/room")];

fn handle_command(raw: &str) -> (Markup, bool) {
    let parts: Vec<&str> = raw.trim().split_whitespace().collect();
    let cmd = parts.first().map(|s| s.to_lowercase());
    let arg = parts.get(1).copied();

    match cmd.as_deref() {
        None | Some("") | Some("clear") => (html! {}, false),
        // instant=true -> renders in a plain .output div that wraps. (The
        // typewriter path splits on the literal "<br />", which maud's `br;`
        // does not emit, so it would collapse to one un-wrapping nowrap line.)
        Some("help") => (
            html! {
                b { "ls" } " - list files" br;
                b { "cat <file>" } " - print a file" br;
                b { "who" } " - about pears" br;
                b { "cd <dir>" } " - enter a directory" br;
                b { "gpg --decrypt <file>" } " - decrypt a file" br;
                b { "clear" } " - clear the screen" br;
                b { "help" } " - this message"
            },
            true,
        ),
        Some("ls") => (
            html! {
                @for (n, _) in FILES.iter().filter(|(n, _)| !n.starts_with('.')) {
                    "-rw-rw-r-- " (n) br;
                }
                "-rw-r--r-- " (JOURNAL_FILE)
                @for (n, href) in DIRS {
                    br;
                    "drwxr-xr-x " a href=(href) { (n) "/" }
                }
            },
            false,
        ),
        Some("who") => {
            let profiles = [
                ("https://lichess.org/@/pricklypears", "Lichess"),
                ("https://forums.pokemmo.com/index.php?/profile/568070-pears/", "PokeMMO"),
                ("https://bookwyrm.social/user/pricklypears", "BookWyrm"),
                ("https://news.ycombinator.com/user?id=sdsd", "Hacker News"),
                ("https://infosec.exchange/@pricklypear", "Fediverse"),
                ("https://narski.neocities.org/", "Neocities"),
            ];
            (
                html! {
                    "I'm pears, aka pricklypears."
                    p { "Sabreur, " (link("https://seisvelas.github.io/portfolio/", "ex-dev")) ", Walmart Plus subscriber." }
                    p { b { "web profiles" } }
                    ul { @for (u, t) in &profiles { li { (link(u, t)) } } }
                },
                // instant: the typewriter types <br>-separated lines inside one
                // nowrap span, and this output is <p>/<ul> blocks instead.
                true,
            )
        }
        Some("gpg") => {
            let sub = arg.unwrap_or("");
            let file = parts.get(2).copied().unwrap_or(JOURNAL_FILE);
            if sub == "--decrypt" || sub == "-d" {
                // No JS: render a server-side password form. It POSTs to /decrypt,
                // where the worker derives the key and decrypts in Rust.
                (
                    html! {
                        form.prompt method="POST" action="/decrypt" {
                            input type="hidden" name="file" value=(file);
                            label { "passphrase:\u{00a0}" }
                            input type="password" name="password" autocomplete="off" autofocus spellcheck="false";
                        }
                    },
                    true,
                )
            } else {
                (html! { "Usage: gpg --decrypt <file>" }, false)
            }
        }
        // NOTE: a valid `cd <dir>` is handled in `fetch` so it can issue a real
        // redirect. Only the usage/error paths reach here.
        Some("cd") => match arg {
            None => (html! { "Usage: cd <dir>" }, false),
            Some(name) => (html! { "cd: " (name) ": no such directory" }, false),
        },
        // NOTE: `cat journal.enc` is handled async in `fetch` (needs KV) so it
        // can print the real ciphertext. It never reaches here.
        Some("cat") => match arg {
            None => (html! { "Usage: cat <filename>" }, false),
            Some(name) => match FILES.iter().find(|(n, _)| *n == name) {
                Some((_, contents)) => (html! { (PreEscaped(contents)) }, true),
                None => (html! { "The file you entered does not exist" }, false),
            },
        },
        _ => (html! { "Unknown command." }, false),
    }
}

/// script-src 'self' admits exactly two scripts, /room/room.js (the room game)
/// and /term.js (the prompt); inline script stays blocked. 'unsafe-inline' for
/// styles is required by the inline `style=` attributes in the typewriter
/// markup. Now that the fonts are self-hosted there is no third-party origin
/// left in here at all - style-src and font-src are both plain 'self'.
/// frame-ancestors keeps the passphrase form out of an iframe.
const CSP: &str = "default-src 'self'; script-src 'self'; object-src 'none'; base-uri 'none'; \
                   frame-ancestors 'none'; form-action 'self'; img-src 'self' data:; \
                   style-src 'self' 'unsafe-inline'; font-src 'self'";

fn html_response(body: String) -> Result<Response> {
    let mut resp = Response::from_html(body)?;
    let headers = resp.headers_mut();
    headers.set("Content-Security-Policy", CSP)?;
    headers.set("Referrer-Policy", "no-referrer")?;
    // Without this the pages carry no Cache-Control at all, so browsers apply
    // heuristic freshness and can pair a stale page with the fresh /style.css
    // and /room.js it is supposed to go with. no-cache still stores the page,
    // it just always revalidates - and the worker is cheap to re-run.
    // (handle_decrypt overwrites this with no-store, which is stricter.)
    headers.set("Cache-Control", "no-cache")?;
    Ok(resp)
}

/// POST /decrypt - read the passphrase from the form, fetch the ciphertext from
/// KV, and decrypt it in Rust (Argon2id + AES-256-GCM). Wrong passphrase => the
/// GCM tag check fails and we report it instead of printing garbage.
async fn handle_decrypt(mut req: Request, env: &Env) -> Result<Response> {
    let form = req.form_data().await?;
    let password = match form.get("password") {
        Some(FormEntry::Field(s)) => s,
        _ => String::new(),
    };

    let kv = env.kv("JOURNAL")?;
    let output = match kv.get(JOURNAL_KEY).text().await? {
        None => html! { "gpg: " (JOURNAL_FILE) ": no such file" },
        Some(b64) => match STANDARD.decode(b64.trim()) {
            Err(_) => html! { "gpg: corrupt ciphertext" },
            Ok(blob) => match journalcrypto::decrypt(&blob, password.as_bytes()) {
                Err(_) => html! { "gpg: decryption failed: bad passphrase" },
                Ok(pt) => {
                    let text = String::from_utf8_lossy(&pt).into_owned();
                    html! { pre.journal { (text) } }
                }
            },
        },
    };

    // The decrypted journal must not linger in bfcache or the back button on a
    // shared machine.
    let mut resp = html_response(template::render(html! { div.output { (output) } }, true))?;
    resp.headers_mut().set("Cache-Control", "no-store")?;
    Ok(resp)
}

/// PUT/POST /journal - the macOS watcher uploads new ciphertext here, replacing
/// whatever was stored. Guarded by a bearer token (wrangler secret UPLOAD_TOKEN).
async fn handle_upload(mut req: Request, env: &Env) -> Result<Response> {
    let token = match env.secret("UPLOAD_TOKEN") {
        Ok(s) => s.to_string(),
        Err(_) => String::new(),
    };
    let auth = req.headers().get("authorization")?.unwrap_or_default();
    if token.is_empty() || auth != format!("Bearer {token}") {
        return Response::error("Unauthorized", 401);
    }

    let body = req.text().await?;
    let body = body.trim();
    if body.is_empty() {
        return Response::error("Empty body", 400);
    }
    if body.len() > 1_000_000 {
        return Response::error("Too large", 413);
    }
    if STANDARD.decode(body).is_err() {
        return Response::error("Body must be base64", 400);
    }

    let kv = env.kv("JOURNAL")?;
    kv.put(JOURNAL_KEY, body)?.execute().await?;
    Response::ok("stored")
}

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let url = req.url()?;
    let path = url.path();

    // The terminal now lives at the apex of CANONICAL_HOST; the old workers.dev
    // hostname redirects there. Only safe methods redirect: the journal uploader
    // PUTs to /journal and forms POST to /guestbook and /decrypt, and a 301
    // would drop those bodies.
    if url.host_str().map_or(false, |h| h.ends_with(".workers.dev"))
        && matches!(req.method(), Method::Get | Method::Head)
    {
        let query = url.query().map_or(String::new(), |q| format!("?{q}"));
        let target = format!("https://{CANONICAL_HOST}{path}{query}");
        return Response::redirect_with_status(Url::parse(&target)?, 301);
    }

    if path == "/journal" && matches!(req.method(), Method::Put | Method::Post) {
        return handle_upload(req, &env).await;
    }

    if path == "/decrypt" && req.method() == Method::Post {
        return handle_decrypt(req, &env).await;
    }

    // Standalone room page, for `cd room`; the sigil opens the same scene as
    // a modal on the homepage.
    if path == "/room" {
        return html_response(template::room());
    }

    // The prompt submits to /run (see template::render). Cloudflare matches route
    // patterns against the entire URL INCLUDING the query string and rejects "?"
    // in a pattern, so "112358132134.xyz/" never matches "/?cmd=ls" -- it would
    // fall through to the tunnel origin. "/run*" does match, and unlike a bare
    // "/*" it does not swallow /stream/*.m3u8 or the root assets (/manifest.json,
    // /beard-180.png) that the origin serves. "/" still accepts ?cmd= so `wrangler
    // dev` and the workers.dev preview behave the same.
    if path == "/" || path == "/run" {
        let cmd = url.query_pairs().find(|(k, _)| k == "cmd");
        return match cmd {
            None => html_response(template::render(html! {}, true)),
            Some((_, cmd)) => {
                // `cat journal.enc` prints the real stored ciphertext (base64 of
                // salt + nonce + AES-256-GCM ciphertext). Needs async KV access.
                let p: Vec<&str> = cmd.split_whitespace().collect();
                if p.len() == 2 && p[0].eq_ignore_ascii_case("cd") {
                    let name = p[1].trim_end_matches('/');
                    if let Some((_, href)) = DIRS.iter().find(|(n, _)| *n == name) {
                        let target = format!("{}{href}", url.origin().ascii_serialization());
                        return Response::redirect(Url::parse(&target)?);
                    }
                }
                if p.len() == 2 && p[0].eq_ignore_ascii_case("cat") && p[1] == JOURNAL_FILE {
                    let kv = env.kv("JOURNAL")?;
                    let blob = kv.get(JOURNAL_KEY).text().await?.unwrap_or_default();
                    let out = if blob.trim().is_empty() {
                        html! { "cat: " (JOURNAL_FILE) ": no such file" }
                    } else {
                        html! { div.cipher { (blob.trim()) } }
                    };
                    return html_response(template::render(html! { div.output { (out) } }, true));
                }
                // `gpg --decrypt` renders a password field; don't autofocus the
                // command input or it steals focus from the password field.
                let is_decrypt_form = p.first().map_or(false, |c| c.eq_ignore_ascii_case("gpg"))
                    && matches!(p.get(1), Some(&"--decrypt") | Some(&"-d"));
                let (output, instant) = handle_command(&cmd);
                let output_html = if output.0.is_empty() {
                    html! {}
                } else if instant {
                    html! { div.output { (output) } }
                } else {
                    template::typewriter(&output.into_string())
                };
                html_response(template::render(output_html, !is_decrypt_form))
            }
        };
    }

    Response::error("Not Found", 404)
}
