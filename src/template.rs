use maud::{html, Markup, PreEscaped, DOCTYPE};

fn head(title: &str) -> Markup {
    html! {
        head {
            meta charset="utf-8";
            meta name="viewport" content="width=device-width, initial-scale=1";
            title { (title) }
            meta name="description" content="pears' terminal. Pure HTML+CSS, no JavaScript.";
            // inline so there is no /favicon.ico asset (and no route) to serve
            link rel="icon" href="data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16'><text y='14'>🌵</text></svg>";
            link rel="preconnect" href="https://fonts.googleapis.com";
            link rel="preconnect" href="https://fonts.gstatic.com" crossorigin="";
            link href="https://fonts.googleapis.com/css2?family=JetBrains+Mono:wght@400;700&family=Playfair:ital@1&display=swap" rel="stylesheet";
            link rel="stylesheet" href="/style.css";
        }
    }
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

pub fn render(output: Markup, focus_cmd: bool) -> String {
    let page = html! {
        (DOCTYPE)
        html lang="en" {
            (head("pricklypears"))
            body {
                div.page {
                    header.header {
                        a #sigil href="/room" aria-label="pears' sigil: open the room" {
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
                            "Commands: " b { "ls" } ", " b { "cat" } ", " b { "who" } ", " b { "gpg" } ", " b { "help" }
                        }
                        form.prompt method="GET" action="/run" {
                            label for="cmd" { (PreEscaped("guest@pears:~ $&nbsp;")) }
                            input #cmd type="text" name="cmd" autocomplete="off"
                                  autofocus[focus_cmd] spellcheck="false";
                        }
                        (output)
                    }
                }
            }
        }
    };
    page.into_string()
}

/// Pears' office, top-down. The furniture is laid out in CSS; room.js reads the
/// element rects for collision, so the DOM stays the single source of truth for
/// the layout. This is the one page served with `script-src 'self'` - every
/// other page keeps `script-src 'none'`.
pub fn room() -> String {
    let page = html! {
        (DOCTYPE)
        html lang="en" {
            (head("pears' room"))
            body {
                div.page {
                    div.room {
                        div.wall {
                            div.window { div.volcano {} }
                        }
                        div.floor {}
                        div.shelf {}
                        div.chess {}
                        img.desk src="/room/desk.png" alt="desk with a computer";
                        img.mimikyu src="/room/companion_down.png" alt="Mimikyu";
                        img.player src="/room/down_still.png" alt="pears";
                    }
                    p.roomnote {
                        "arrow keys to walk. mimikyu follows."
                        br;
                        a href="/" { "cd .." }
                    }
                }
                script src="/room/room.js" defer {}
            }
        }
    };
    page.into_string()
}
