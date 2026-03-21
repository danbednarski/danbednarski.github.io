use chrono::DateTime;
use maud::{html, Markup, PreEscaped, DOCTYPE};

use crate::Post;

fn fmt_date(ts: u64) -> String {
    DateTime::from_timestamp_millis(ts as i64)
        .map(|d| d.format("%m/%d/%y %H:%M").to_string())
        .unwrap_or_default()
}

pub fn typewriter(raw: &str) -> Markup {
    let lines: Vec<&str> = raw.split("<br />").collect();
    if lines.len() > 5 {
        return html! { div.output { (PreEscaped(raw)) } };
    }
    let mut delay = 0u32;
    html! {
        div.output.typewriter {
            @for line in &lines {
                @let chars = {
                    let mut in_tag = false;
                    line.chars().filter(|&c| {
                        if c == '<' { in_tag = true; return false; }
                        if c == '>' { in_tag = false; return false; }
                        !in_tag
                    }).count().max(1)
                };
                span style=(format!("--c:{chars};--d:{delay}ms")) { (PreEscaped(line)) }
                ({ delay += chars as u32 * 28 + 100; "" })
            }
        }
    }
}

fn render_post(p: &Post) -> Markup {
    html! {
        div.post {
            div {
                span.post-name { (p.name) }
                span.post-date { (fmt_date(p.timestamp)) }
                span.post-id { "No." (p.id) }
            }
            div.post-body { (p.message) }
        }
    }
}

pub fn render(output: Markup, posts: &[Post], close_url: &str, show_gb: bool) -> String {
    let page = html! {
        (DOCTYPE)
        html class=@if show_gb { "gb-open" } {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                link rel="preconnect" href="https://fonts.googleapis.com";
                link rel="preconnect" href="https://fonts.gstatic.com" crossorigin="";
                link href="https://fonts.googleapis.com/css2?family=Inter:wght@400;700&family=JetBrains+Mono:wght@400;700&family=Playfair:ital@1&display=swap" rel="stylesheet";
                link rel="stylesheet" href="/style.css";
            }
            body {
                div.page {
                    header.header {
                        a #sigil href="/guestbook" {
                            video width="270" muted autoplay loop playsinline {
                                source src="/sigil.webm" type="video/webm";
                            }
                        }
                        p #quote {
                            i { "One day, you will be old enough to start reading fairytales again." }
                            br;
                            span style="display:inline-block;padding-top:8px" { "- C.S. Lewis" }
                        }
                    }
                    hr;
                    div #terminal {
                        div.welcome {
                            "Welcome to "
                            span style="font-variant:small-caps" { "P-WOS" }
                            " (Pears' Web OS)"
                            br;
                            "Commands: " b { "ls" } ", " b { "cat" } ", " b { "who" }
                        }
                        form.prompt method="GET" action="/" {
                            label { (PreEscaped("guest@pears:~ $&nbsp;")) }
                            input type="text" name="cmd" autocomplete="off"
                                  autofocus[!show_gb] spellcheck="false";
                        }
                        (output)
                    }
                }
                div #gb {
                    div.gb {
                        a.gb-x href=(close_url) { "[x]" }
                        h1 { "guest/b/ook" }
                        div.gb-body {
                            div.gb-form {
                                form method="POST" action="/guestbook" {
                                    table {
                                        tr {
                                            td { "Name" }
                                            td { input type="text" name="name" placeholder="Anonymous" maxlength="50"; }
                                        }
                                        tr {
                                            td { "Message" }
                                            td { textarea name="message" maxlength="2000" required placeholder="Your message..." {} }
                                        }
                                        tr {
                                            td {}
                                            td { input type="submit" value="Post"; }
                                        }
                                    }
                                }
                            }
                            div.gb-pin {
                                span.admin { "Anonymous" }
                                " "
                                span.trip { "## Admin" }
                                div.post-body { "Welcome to the guestbook. Say hi, leave a message, or just lurk." }
                            }
                            @if posts.is_empty() {
                                div.gb-empty { "No posts yet. Be the first!" }
                            } @else {
                                @for p in posts { (render_post(p)) }
                            }
                        }
                    }
                }
            }
        }
    };
    page.into_string()
}
