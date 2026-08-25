use maud::{html, Markup, PreEscaped, DOCTYPE};

fn head(title: &str) -> Markup {
    html! {
        head {
            meta charset="utf-8";
            meta name="viewport" content="width=device-width, initial-scale=1";
            title { (title) }
            meta name="description" content="pears' terminal. HTML+CSS, and one small script for the room.";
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

/// The office scene. Every sprite frame is its own <img>, so all frames load
/// with the page and switching frames is a class flip - no network requests
/// while walking. room.js reads the element rects for collision, so this DOM
/// stays the single source of truth for the layout.
fn scene() -> Markup {
    const DIRS: [&str; 4] = ["down", "up", "left", "right"];
    html! {
        div.room {
            div.wall { div.window { div.cloud {} div.volcano { div.lava {} } div.sparks {} } }
            div.floor {}
            div.shelf {}
            div.chess {}
            img.desk src="/room/desk.png" alt="desk with a computer";
            div.mimikyu role="img" aria-label="Mimikyu" {
                @for d in DIRS {
                    img data-f=(d) class=@if d == "down" { "on" } src=(format!("/room/companion_{d}.png")) alt="";
                }
            }
            div.player role="img" aria-label="pears" {
                @for d in DIRS { @for f in ["still", "step"] {
                    @let n = format!("{d}_{f}");
                    img data-f=(n) class=@if n == "down_still" { "on" } src=(format!("/room/{n}.png")) alt="";
                } }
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
                // CSS-only modal switch: the sigil is the label, so the room
                // opens with zero script involvement. room.js only runs the game.
                input #room-toggle type="checkbox";
                div.page {
                    header.header {
                        label #sigil for="room-toggle" aria-label="pears' sigil: open the room" {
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
                div #roomframe {
                    label.backdrop for="room-toggle" aria-label="close the room" {}
                    div.roommodal {
                        label.room-x for="room-toggle" { "[x]" }
                        (scene())
                        p.roomnote { "arrow keys to walk. mimikyu follows. esc closes." }
                    }
                }
                script src="/room/room.js" defer {}
            }
        }
    };
    page.into_string()
}

/// Standalone /room, for `cd room` in the terminal. Same scene, same script;
/// the game starts immediately here since there is no modal to open.
pub fn room() -> String {
    let page = html! {
        (DOCTYPE)
        html lang="en" {
            (head("pears' room"))
            body {
                div.page {
                    (scene())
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
