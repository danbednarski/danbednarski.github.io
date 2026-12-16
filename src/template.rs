use maud::{html, Markup, PreEscaped, DOCTYPE};

fn head(title: &str) -> Markup {
    html! {
        head {
            meta charset="utf-8";
            meta name="viewport" content="width=device-width, initial-scale=1";
            title { (title) }
            meta name="description" content="pears: sabreur, ex-dev, and maker of an interactive Kaqchikel Maya textbook. A small terminal with a room behind it.";
            // A frame of the sigil video. Not /favicon.ico: this path already
            // matches the /sigil* route and its immutable rule in _headers, so
            // it costs no new route and no new cache entry.
            link rel="icon" href="/sigil-64-v2.png";
            // Both faces are self-hosted (see the @font-face block in style.css),
            // so there is no preconnect to a font CDN and no request chain
            // through it. Preloading skips the HTML -> style.css -> woff2 hop;
            // font fetches are CORS-mode, so crossorigin is required for the
            // preload to match even though these are same-origin.
            link rel="preload" as="font" type="font/woff2" crossorigin=""
                 href="/fonts/jetbrains-mono-var-latin-v1.woff2";
            link rel="preload" as="font" type="font/woff2" crossorigin=""
                 href="/fonts/playfair-italic-ascii-v1.woff2";
            link rel="stylesheet" href="/style.css";
        }
    }
}

/// Command names in the welcome line, and what clicking each one runs.
const COMMANDS: [(&str, &str); 7] = [
    ("who", "who"), ("ls", "ls"), ("cat", "cat README.md"), ("cd room", "cd room"),
    ("gpg", "gpg --decrypt journal.enc"), ("clear", "clear"), ("help", "help"),
];

/// Milliseconds per character. Must match the `12ms` in style.css's
/// `.typewriter span` rule: this side only computes each line's start delay.
const CHAR_MS: u32 = 12;

pub fn typewriter(raw: &str) -> Markup {
    // Both spellings, because both occur: maud's `br;` emits "<br>", while the
    // FILES strings carry the literal "<br />". Splitting on only the latter
    // collapsed every maud-built output into one nowrap span, which then wiped
    // open as a single block instead of typing.
    let lines: Vec<&str> = raw
        .split("<br />")
        .flat_map(|s| s.split("<br>"))
        .collect();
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
                ({ delay += chars as u32 * CHAR_MS + 40; "" })
            }
        }
    }
}

/// The office scene. Every sprite frame is its own <img>, so all frames load
/// with the page and switching frames is a class flip - no network requests
/// while walking. room.js reads the element rects for collision, so this DOM
/// stays the single source of truth for the layout.
///
/// The lava is inline SVG rather than CSS strips because the streams need real
/// curves. Each stream is one path drawn by `stroke-dashoffset` (normalised by
/// `pathLength="100"` so the timing is length-independent) plus two circles
/// riding the same curve via `offset-path`: the bright widening toe and a
/// twinkle. The `d` attributes here are variant 1; style.css holds variants 2
/// and 3, which room.js picks between per load.
fn scene() -> Markup {
    const DIRS: [&str; 4] = ["down", "up", "left", "right"];
    const SHELF: [&[(u8, u8, &str, i8)]; 3] = [
        &[(9, 27, "#a83a3a", 0), (6, 29, "#d9a441", 0), (11, 24, "#3f7d5a", 0), (7, 28, "#4a6ea8", 0),
          (10, 26, "#8a5ba8", 0), (8, 29, "#b2703b", 0), (12, 23, "#6d4a7a", 0), (8, 28, "#37607f", 11)],
        &[(7, 25, "#c25a3a", 0), (13, 28, "#2f6b53", 0), (6, 22, "#d9c47a", 0), (9, 27, "#7a3b52", 0),
          (11, 25, "#4a6ea8", 0), (8, 29, "#a83a3a", 0), (10, 24, "#b2703b", 0), (9, 26, "#46527f", 9)],
        &[(10, 26, "#3f7d5a", 0), (7, 28, "#d9a441", 0), (12, 24, "#8a5ba8", 0), (8, 27, "#a83a3a", 0),
          (9, 27, "#37607f", 13)],
    ];
    const FLOWS: [(&str, &str); 3] = [
        ("f1", "M59 8C62 17 56 23 60 32 65 43 62 51 66 58 67 60 66 61 67 62"),
        ("f2", "M56 8C51 15 54 22 48 29 43 37 42 45 38 52 36 57 35 60 34 62"),
        ("f3", "M63 8C68 14 65 21 71 28 75 34 74 39 75 45"),
    ];
    html! {
        div.room {
            div.wall {
                div.window {
                    div.cloud {}
                    div.volcano {
                        svg.lavaflow viewBox="0 0 122 70" preserveAspectRatio="none" aria-hidden="true" {
                            @for (cls, d) in FLOWS {
                                g class=(cls) {
                                    path.trail pathLength="100" d=(d) {}
                                    circle.toe cx="0" cy="0" r="2" {}
                                    circle.twinkle cx="0" cy="0" r="1" {}
                                }
                            }
                        }
                    }
                    div.hills {}
                    div.sparks {}
                    div.steam {}
                }
            }
            div.floor {}
            // Books, per shelf row: (width, height, colour, lean in degrees).
            // Hand-authored because irregularity is the whole point - a loop
            // over uniform spines is what the old gradient already did. The
            // last book of each row leans into the empty space to its right,
            // so leave a gap at the end of a row when you edit these.
            // The shelf and the desk are plain links, so they work by click, by
            // tap and without JS; room.js adds "walk up and press enter".
            a.shelf href="/books/" data-hint="the bookshelf: enter to read" aria-label="bookshelf: my books" {
                @for (i, row) in SHELF.iter().enumerate() {
                    div.row {
                        @if i == 2 { div.flat {} }
                        @for (w, h, c, lean) in *row {
                            div style=(format!("--w:{w}px;--h:{h}px;--c:{c};--lean:{lean}deg")) {}
                        }
                    }
                }
            }
            a.desk href="/blog/" data-hint="the computer: enter for the blog" {
                img src="/room/desk.png" alt="desk with a computer: my blog";
            }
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
            // the way out: a notch in the bottom frame, walkable in room.js
            div.door {}
            div.framebottom {}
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
                            // 540x540 @30fps: twice the 270px display size for
                            // retina, and nothing beyond that. The 1024x1024
                            // 120fps original was 2.9 MB for a 1.9s loop.
                            video width="270" height="270" muted autoplay loop playsinline {
                                source src="/sigil-540-v2.webm" type="video/webm";
                            }
                        }
                        label.enter for="room-toggle" aria-hidden="true" { "[enter the room]" }
                        // NOTE: Playfair is subset to ASCII letters, digits and
                        // the punctuation below. A quote needing anything else
                        // (an accent, a real em dash) needs the woff2 re-cut.
                        // The italic is explicit: only the italic cut is
                        // hosted, so an upright run would silently fall through
                        // to Georgia.
                        p #quote {
                            i { "One day, you will be old enough to start reading fairytales again." }
                            br;
                            i style="display:inline-block;padding-top:8px" { "- C.S. Lewis" }
                        }
                    }
                    hr;
                    div #terminal {
                        div.welcome {
                            "Welcome to "
                            span style="font-variant:small-caps" { "P-WOS" }
                            " (Pears' Web OS)"
                            br;
                            // links, so nobody has to type to look around;
                            // term.js runs them in place
                            "Commands: "
                            @for (i, (name, cmd)) in COMMANDS.iter().enumerate() {
                                @if i > 0 { ", " }
                                a.cmd href=(format!("/run?cmd={}", cmd.replace(' ', "+"))) data-cmd=(cmd) { (name) }
                            }
                        }
                        (output)
                        // The prompt sits BELOW the history, the way a terminal
                        // scrolls. term.js submits it with fetch and appends the
                        // reply here; without JS it is still a plain GET form.
                        form.prompt method="GET" action="/run" {
                            label for="cmd" { (PreEscaped("guest@pears:~ $&nbsp;")) }
                            input #cmd type="text" name="cmd" autocomplete="off"
                                  autofocus[focus_cmd] spellcheck="false";
                            span.caret {}
                        }
                    }
                }
                div #roomframe {
                    label.backdrop for="room-toggle" aria-label="close the room" {}
                    div.roommodal {
                        label.room-x for="room-toggle" { "[x]" }
                        (scene())
                        p.roomnote { span.hint { "arrow keys or tap to walk. door or esc to leave." } }
                    }
                }
                script src="/room.js" defer {}
                script src="/term.js" defer {}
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
                        span.hint { "arrow keys or tap to walk. the door leads out." }
                        br;
                        a href="/" { "cd .." }
                    }
                }
                script src="/room.js" defer {}
            }
        }
    };
    page.into_string()
}

#[cfg(test)]
mod tests {
    #[test]
    fn types_line_by_line_for_both_br_spellings() {
        // The regression this guards: maud emits "<br>", the FILES strings use
        // "<br />". Splitting on one spelling only put the whole output in a
        // single span, which wiped open as a block instead of typing.
        let out = super::typewriter("aa<br>bbb<br />c").into_string();
        assert_eq!(out.matches("<span").count(), 3, "{out}");
        assert!(out.contains("--c:2;--d:0ms"), "{out}");
        assert!(out.contains("--c:3;--d:64ms"), "{out}");   // 2*12 + 40
        assert!(out.contains("--c:1;--d:140ms"), "{out}");  // + 3*12 + 40
        // tags are not typed, only the text inside them
        assert!(super::typewriter("<b>hi</b>").into_string().contains("--c:2"));
    }
}
