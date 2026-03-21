use maud::{html, Markup, PreEscaped};
use serde::{Deserialize, Serialize};
use worker::*;

mod template;

#[derive(Serialize, Deserialize, Clone)]
pub struct Post {
    id: u64,
    name: String,
    message: String,
    timestamp: u64,
    ip: String,
    ua: String,
}

fn link(url: &str, text: &str) -> Markup {
    html! { a target="_blank" href=(url) { (text) } }
}

const FILES: &[(&str, &str)] = &[
    ("README.md", "This site is pure HTML+CSS, no JavaScript.<br />Click the sigil above or visit /guestbook to sign the guestbook.<br />Run 'who' to learn more about me."),
    (".somefile.txt", "TODO: implement CTF in my own page here!"),
];

fn handle_command(raw: &str) -> (Markup, bool) {
    let parts: Vec<&str> = raw.trim().split_whitespace().collect();
    let cmd = parts.first().map(|s| s.to_lowercase());
    let arg = parts.get(1).copied();

    match cmd.as_deref() {
        None | Some("") => (html! {}, false),
        Some("ls") => (html! {
            @for (i, (n, _)) in FILES.iter().filter(|(n, _)| !n.starts_with('.')).enumerate() {
                @if i > 0 { br; }
                "-rw-rw-r-- " (n)
            }
        }, false),
        Some("who") => {
            let profiles = [
                ("https://lichess.org/@/pricklypears", "Lichess"),
                ("https://forums.pokemmo.com/index.php?/profile/568070-pears/", "PokeMMO"),
                ("https://bookwyrm.social/user/pricklypears", "BookWyrm"),
                ("https://news.ycombinator.com/user?id=sdsd", "Hacker News"),
                ("https://narski.neocities.org/", "Neocities"),
            ];
            (html! {
                "I'm pears, aka pricklypears."
                p { "Sabreur, " (link("https://seisvelas.github.io/portfolio/", "ex-dev")) ", Walmart Plus subscriber." }
                p { b { "web profiles" } }
                ul { @for (u, t) in &profiles { li { (link(u, t)) } } }
            }, false)
        }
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

async fn get_posts(kv: &kv::KvStore) -> Result<Vec<Post>> {
    match kv.get("posts").text().await? {
        Some(raw) => Ok(serde_json::from_str(&raw).unwrap_or_default()),
        None => Ok(vec![]),
    }
}

fn html_response(body: String) -> Result<Response> {
    let mut resp = Response::from_html(body)?;
    resp.headers_mut().set("Content-Security-Policy", "script-src 'none'")?;
    Ok(resp)
}

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let url = req.url()?;
    let path = url.path();

    if path == "/guestbook" && req.method() == Method::Post {
        let mut req = req;
        let form = req.form_data().await?;

        let name = match form.get("name") {
            Some(FormEntry::Field(s)) => {
                let t = s.trim().to_string();
                let t = if t.len() > 50 { t[..50].to_string() } else { t };
                if t.is_empty() { "Anonymous".into() } else { t }
            }
            _ => "Anonymous".into(),
        };

        let message = match form.get("message") {
            Some(FormEntry::Field(s)) => {
                let t = s.trim().to_string();
                if t.len() > 2000 { t[..2000].to_string() } else { t }
            }
            _ => String::new(),
        };

        if !message.is_empty() {
            let kv = env.kv("GUESTBOOK")?;
            let mut posts = get_posts(&kv).await?;
            let next_id = posts.first().map_or(1, |p| p.id + 1);
            posts.insert(0, Post {
                id: next_id,
                name,
                message,
                timestamp: Date::now().as_millis(),
                ip: req.headers().get("cf-connecting-ip")?.unwrap_or_default(),
                ua: req.headers().get("user-agent")?.unwrap_or_default(),
            });
            posts.truncate(200);
            kv.put("posts", serde_json::to_string(&posts)?)?.execute().await?;
        }

        let redirect_url = format!("{}/guestbook", url.origin().ascii_serialization());
        return Response::redirect(Url::parse(&redirect_url)?);
    }

    if path == "/guestbook" {
        let kv = env.kv("GUESTBOOK")?;
        let posts = get_posts(&kv).await?;
        let close_url = req.headers().get("referer")?
            .and_then(|r| Url::parse(&r).ok())
            .filter(|r| r.path() != "/guestbook")
            .map(|r| {
                let q = r.query().map_or(String::new(), |q| format!("?{q}"));
                format!("{}{q}", r.path())
            })
            .unwrap_or_else(|| "/".into());
        return html_response(template::render(html! {}, &posts, &close_url, true));
    }

    if path == "/" {
        let cmd = url.query_pairs().find(|(k, _)| k == "cmd");
        return match cmd {
            None => html_response(template::render(html! {}, &[], "/", false)),
            Some((_, cmd)) => {
                let (output, instant) = handle_command(&cmd);
                let output_html = if output.0.is_empty() {
                    html! {}
                } else if instant {
                    html! { div.output { (output) } }
                } else {
                    template::typewriter(&output.into_string())
                };
                html_response(template::render(output_html, &[], "/", false))
            }
        };
    }

    Response::error("Not Found", 404)
}
