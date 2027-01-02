//! The blog: a list of posts, and each post at its own address.
//!
//! A post is a Markdown file in `posts/`, compiled in like the art and the
//! fonts, so publishing one is committing it. It starts with a few `name: value`
//! lines and a `---`, and everything after that is the post. HTML in it is
//! passed through, which is how a post carries a drawing: these files are
//! written by whoever writes the code, and nothing a visitor types gets here.
//!
//! Open to everybody, and no script, like every page this server renders.

use std::fmt::Write as _;
use std::sync::OnceLock;

use pulldown_cmark::{Options, Parser, html};

use crate::home::Who;
use crate::report::{CSS, ICON};

/// Every post, as its address and its file. A new one is a line here.
const POSTS: &[(&str, &str)] = &[
    (
        "stronger-than-people",
        include_str!("../posts/stronger-than-people.md"),
    ),
    (
        "a-bot-that-remembers-your-cards",
        include_str!("../posts/a-bot-that-remembers-your-cards.md"),
    ),
    (
        "a-leaner-claude",
        include_str!("../posts/a-leaner-claude.md"),
    ),
    (
        "claude-at-the-table",
        include_str!("../posts/claude-at-the-table.md"),
    ),
    (
        "what-a-game-costs",
        include_str!("../posts/what-a-game-costs.md"),
    ),
    (
        "how-lucky-were-you",
        include_str!("../posts/how-lucky-were-you.md"),
    ),
    (
        "taking-the-luck-out",
        include_str!("../posts/taking-the-luck-out.md"),
    ),
    (
        "people-and-bots",
        include_str!("../posts/people-and-bots.md"),
    ),
    (
        "a-bot-that-tries-its-plans",
        include_str!("../posts/a-bot-that-tries-its-plans.md"),
    ),
    (
        "a-bot-that-plans-its-turn",
        include_str!("../posts/a-bot-that-plans-its-turn.md"),
    ),
    (
        "proving-the-rules",
        include_str!("../posts/proving-the-rules.md"),
    ),
    (
        "how-we-rank-players",
        include_str!("../posts/how-we-rank-players.md"),
    ),
    ("the-rules", include_str!("../posts/the-rules.md")),
    ("jev-race", include_str!("../posts/jev-race.md")),
    ("jev-roads", include_str!("../posts/jev-roads.md")),
    (
        "looking-further-ahead",
        include_str!("../posts/looking-further-ahead.md"),
    ),
    (
        "how-we-trained-the-bots",
        include_str!("../posts/how-we-trained-the-bots.md"),
    ),
    ("jev-and-luna", include_str!("../posts/jev-and-luna.md")),
];

pub(crate) struct Post {
    pub(crate) slug: &'static str,
    pub(crate) title: &'static str,
    /// `YYYY-MM-DD`, so that sorting the text sorts the days.
    pub(crate) date: &'static str,
    pub(crate) by: &'static str,
    pub(crate) summary: &'static str,
    /// The post as it was written, without the lines at its head.
    body: &'static str,
    html: String,
}

/// Every post, newest first. Rendered once, since a post cannot change while
/// the process holding it runs.
pub(crate) fn posts() -> &'static [Post] {
    static ALL: OnceLock<Vec<Post>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut all: Vec<Post> = POSTS.iter().map(|(slug, text)| read(slug, text)).collect();
        all.sort_by(|a, b| b.date.cmp(a.date));
        all
    })
}

fn read(slug: &'static str, text: &'static str) -> Post {
    let (head, body) = text.split_once("\n---\n").unwrap_or(("", text));
    let field = |name: &str| {
        head.lines()
            .filter_map(|l| l.split_once(':'))
            .find(|(k, _)| k.trim() == name)
            .map_or("", |(_, v)| v.trim())
    };
    let mut out = String::new();
    html::push_html(&mut out, Parser::new_ext(body, Options::ENABLE_TABLES));
    Post {
        slug,
        title: field("title"),
        date: field("date"),
        by: field("by"),
        summary: field("summary"),
        body,
        // In the box every other table here sits in.
        html: out
            .replace("<table>", "<div class=\"tw\"><table>")
            .replace("</table>", "</table></div>"),
    }
}

/// `/blog`: what has been written.
pub fn index(who: &Who) -> String {
    let mut b = open(
        "Blog · Carranta",
        "Notes on building and testing Carranta.",
        "",
        who,
    );
    b.push_str(
        "<h1 class=\"head\">Blog</h1><div class=\"tw\"><table class=\"posts\">\
         <thead><tr><th>post</th><th>published</th><th></th></tr></thead><tbody>",
    );
    for p in posts() {
        let _ = write!(
            b,
            "<tr><td><b>{}</b><span>{}</span></td><td>{}</td>\
             <td><a class=\"go small\" href=\"/blog/{}\">Read</a></td></tr>",
            esc(p.title),
            esc(p.summary),
            day(p.date),
            p.slug
        );
    }
    b.push_str("</tbody></table></div></div></main></body></html>");
    b
}

/// `/blog/<slug>`, or nothing when there is no such post.
pub fn post(slug: &str, who: &Who) -> Option<String> {
    let p = posts().iter().find(|p| p.slug == slug)?;
    let more = format!(
        "<meta property=\"og:type\" content=\"article\">\
         <meta property=\"article:published_time\" content=\"{}\">\
         <meta name=\"author\" content=\"{}\">\
         <link rel=\"alternate\" type=\"text/markdown\" href=\"/blog/{}.md\">",
        p.date,
        esc(p.by),
        p.slug
    );
    let mut b = open(&format!("{} · Carranta", p.title), p.summary, &more, who);
    let _ = write!(
        b,
        "<article itemscope itemtype=\"https://schema.org/BlogPosting\">\
         <h1 itemprop=\"headline\">{}</h1>\
         <p class=\"lede\" itemprop=\"description\">{}</p>{}{}\
         <p class=\"back\"><a class=\"go small quiet\" href=\"/blog\">All posts</a></p>\
         </article></div></main></body></html>",
        esc(p.title),
        esc(p.summary),
        signed(p),
        p.html
    );
    Some(b)
}

/// `/blog/<slug>.md`: the post as Markdown, for a program to read.
///
/// Drawings are replaced by the words that already describe them, and links
/// get the origin, since this text is read away from the site.
pub fn markdown(slug: &str, origin: &str) -> Option<String> {
    let p = posts().iter().find(|p| p.slug == slug)?;
    Some(format!(
        "# {}\n\n{}\n\n{} · {}  \n{origin}/blog/{slug}\n\n{}\n",
        p.title,
        p.summary,
        day(p.date),
        p.by,
        in_words(p.body)
            .replace("](/", &format!("]({origin}/"))
            .trim()
    ))
}

/// A post's text with each `<figure>` as its description, rows and caption.
fn in_words(body: &str) -> String {
    let mut out = String::new();
    let mut rest = body;
    while let Some((before, after)) = rest.split_once("<figure") {
        out.push_str(before);
        let (figure, after) = after.split_once("</figure>").unwrap_or((after, ""));
        out.push_str(&figure_in_words(figure));
        rest = after;
    }
    out.push_str(rest);
    out
}

fn figure_in_words(figure: &str) -> String {
    let mut parts = Vec::new();
    // What a drawing says to somebody who cannot see it.
    for label in figure.split("aria-label=\"").skip(1) {
        let label = label.split('"').next().unwrap_or("");
        parts.push(format!("Figure: {label}"));
    }
    // A bar chart is a row of text and a number for each bar.
    let rows: Vec<String> = figure
        .lines()
        .filter(|l| l.starts_with("<div class=\"span\""))
        .map(|l| {
            let l = l.replace("<small>", " (").replace("</small>", ")");
            format!("- {}", untagged(&l.replace("<b>", ": ")))
        })
        .collect();
    if !rows.is_empty() {
        parts.push(rows.join("\n"));
    }
    if let Some((_, caption)) = figure.split_once("<figcaption>") {
        let caption = caption.split("</figcaption>").next().unwrap_or("");
        parts.push(format!("Caption: {}", untagged(caption)));
    }
    parts.join("\n\n")
}

/// The text between the tags.
fn untagged(html: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for c in html.chars() {
        match c {
            '<' => inside = true,
            '>' if inside => inside = false,
            _ if !inside => out.push(c),
            _ => {}
        }
    }
    out.trim().to_string()
}

/// `more` is anything else for the head, already safe to print.
fn open(title: &str, about: &str, more: &str, who: &Who) -> String {
    let (title, about) = (esc(title), esc(about));
    format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
         <title>{title}</title>\
         <meta name=\"description\" content=\"{about}\">\
         <meta property=\"og:title\" content=\"{title}\">\
         <meta property=\"og:description\" content=\"{about}\">{more}\
         <link rel=\"alternate\" type=\"application/atom+xml\" title=\"Carranta blog\" \
         href=\"/feed.xml\">{ICON}\
         <style>{CSS}{EXTRA}</style></head><body>{}<main class=\"blog\"><div class=\"deck\">",
        crate::report::masthead_as("blog", &[], "blog", who)
    )
}

fn signed(p: &Post) -> String {
    format!(
        "<p class=\"by\"><time itemprop=\"datePublished\" datetime=\"{}\">{}</time> · \
         <span itemprop=\"author\" itemscope itemtype=\"https://schema.org/Organization\">\
         <span itemprop=\"name\">{}</span></span></p>",
        p.date,
        day(p.date),
        esc(p.by)
    )
}

/// `2026-12-31` as `31 December 2026`.
fn day(date: &str) -> String {
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let mut parts = date.split('-').map(|p| p.parse::<usize>().unwrap_or(0));
    let (y, m, d) = (parts.next(), parts.next(), parts.next());
    match (y, m.and_then(|m| MONTHS.get(m.wrapping_sub(1))), d) {
        (Some(y), Some(m), Some(d)) => format!("{d} {m} {y}"),
        _ => date.to_string(),
    }
}

pub(crate) fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The history page's card, headings and tables, around a column to read, and
/// the few drawings posts use.
const EXTRA: &str = "
/* The console's card at the console's width, but as tall as what is in it: a
   post is read by scrolling the page, not a pane inside it. */
.blog .deck { max-height: none; }
/* The list fills the window and no more, and only its rows scroll: the page's
   header, however many lines it wraps to, the title and the column names hold
   still. The rule under the names is a shadow because a collapsed border does
   not travel with a sticky cell. */
body:has(.posts) { height: 100vh; height: 100dvh; min-height: 0; }
.blog:has(.posts), .blog .deck:has(.posts) { min-height: 0; }
.blog .tw:has(.posts) { overflow-y: auto; min-height: 0; }
.posts thead th { position: sticky; top: 0; z-index: 1; background: var(--card);
                  border-bottom: 0; box-shadow: inset 0 -1px var(--border); }
.blog .head { font: 600 17px/1.3 Figtree, system-ui, sans-serif; text-transform: uppercase;
              letter-spacing: -.01em; margin: .4rem 0 1.25rem; }
.posts td { vertical-align: middle; white-space: nowrap; }
.posts td:first-child { white-space: normal; }
.posts td span { display: block; color: var(--muted-foreground); max-width: 44rem;
                 margin-top: .2rem; }
.blog article { width: 100%; max-width: 44rem; margin: 0 auto; padding: 1rem 0; }
.blog article h1 { font: 600 clamp(24px, 3vw, 30px)/1.2 Figtree, system-ui, sans-serif;
                   letter-spacing: -.02em; margin: 0 0 .7rem; text-wrap: balance; }
.blog .lede { font-size: 17px; margin: 0 0 .7rem; text-wrap: pretty; }
.blog .by { font-size: 14px; color: var(--muted-foreground); margin: 0 0 2rem; }
.blog article h2 { font: 600 17px/1.3 Figtree, system-ui, sans-serif;
                   text-transform: uppercase; letter-spacing: -.01em;
                   margin: 2.6rem 0 .8rem; }
.blog article h3 { font: 600 16px/1.3 Figtree, system-ui, sans-serif; margin: 1.5rem 0 .3rem; }
.blog article p, .blog article ul, .blog article ol { margin: 0 0 1rem; }
.blog article ul, .blog article ol { padding-left: 1.3rem; }
.blog article li { margin-bottom: .5rem; }
.blog article a:not(.go) { color: var(--primary); text-underline-offset: .15em; }
.blog article .tw { margin: 1.2rem 0; }
.blog article td { vertical-align: top; }
.blog td code { white-space: nowrap; font-size: 13px; }
.blog blockquote { margin: 1.2rem 0; padding: .1rem 0 .1rem 1rem; border-left: 3px solid var(--border); }
.blog article blockquote p { margin: 0; }
.blog blockquote code { font-size: .88em; overflow-wrap: anywhere; }
.blog pre { margin: 1.2rem 0; padding: clamp(12px, 2vw, 18px);
            border: 1px solid var(--border); border-radius: var(--radius-md);
            background: rgba(107, 91, 76, .07); }
.blog pre code { font: 13px/1.55 ui-monospace, Menlo, Consolas, monospace; white-space: pre-wrap;
                 overflow-wrap: anywhere; }
.blog figure { margin: 1.4rem 0; padding: clamp(14px, 2.4vw, 22px);
               border: 1px solid var(--border); border-radius: var(--radius-md); }
.blog figure svg { display: block; width: 100%; height: auto; }
.blog figcaption { font-size: 14px; line-height: 1.45; color: var(--muted-foreground);
                   margin-top: .9rem; }
.blog .back { margin: 2.6rem 0 0; }
/* A drawn network: pointing at a sense names it and leaves only its lines. */
.net .tip { display: none; pointer-events: none; }
.net .sense:hover .tip { display: inline; }
.net:has(.sense:hover) .all { opacity: .22; }
.hexkey { display: flex; flex-wrap: wrap; gap: .2em 1.2em; font-size: 14px; margin-top: .9rem; }
.hexkey span::before { content: ''; display: inline-block; width: .75em; height: .75em;
                       margin-right: .45em; border-radius: 3px; background: var(--c);
                       border: 1px solid rgba(51, 38, 27, .35); }
.span { display: grid; grid-template-columns: minmax(0, 11.5rem) minmax(0, 1fr) 2.8rem;
        gap: .7rem; align-items: center; padding: .45rem 0; line-height: 1.25; }
.span small { display: block; font-size: 13px; color: var(--muted-foreground); }
.span b { text-align: right; }
.span .on { position: relative; height: 26px; }
.span .on * { position: absolute; }
.span .even { top: -7px; bottom: -7px; border-left: 2px dashed var(--muted-foreground); }
.span .from { height: 6px; top: 10px; border-radius: 3px; background: var(--c); opacity: .45; }
.span .at { width: 14px; height: 14px; top: 6px; margin-left: -7px; border-radius: 50%;
            background: var(--c); }
@media (max-width: 520px) {
  .span { grid-template-columns: minmax(0, 7.2rem) minmax(0, 1fr) 3rem; }
  .blog th, .blog td { padding: .6em .55em; }
  .blog article th:first-child, .blog article td:first-child { white-space: normal; }
  .posts thead, .posts td:nth-child(2) { display: none; }
}
";

#[cfg(test)]
mod tests {
    use super::*;

    fn nobody() -> Who {
        Who {
            offered: true,
            signed_in: false,
            name: String::new(),
        }
    }

    #[test]
    fn every_post_says_what_the_pages_print() {
        for p in posts() {
            assert!(!p.title.is_empty(), "{} has no title", p.slug);
            assert!(!p.by.is_empty(), "{} has no author", p.slug);
            assert!(!p.summary.is_empty(), "{} has no summary", p.slug);
            assert_ne!(day(p.date), p.date, "{} has no usable date", p.slug);
            assert!(
                p.slug
                    .bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-'),
                "{} is not an address",
                p.slug
            );
        }
        let mut slugs: Vec<_> = POSTS.iter().map(|(s, _)| s).collect();
        slugs.sort();
        slugs.dedup();
        assert_eq!(slugs.len(), POSTS.len(), "one address each");
    }

    #[test]
    fn the_list_leads_to_every_post_and_a_wrong_address_to_none() {
        let list = index(&nobody());
        for p in posts() {
            assert!(list.contains(&format!("href=\"/blog/{}\"", p.slug)));
            let page = post(p.slug, &nobody()).expect("a listed post opens");
            assert!(page.contains(&esc(p.title)));
            assert!(!page.contains("<script"), "no script on a post");
        }
        assert!(!list.contains("<script"));
        assert!(post("nothing-here", &nobody()).is_none());
    }

    #[test]
    fn markdown_becomes_the_page() {
        let p = read(
            "x",
            "title: A: B\ndate: 2026-01-02\n---\n## Head\n\n|a|b|\n|-|-:|\n|1|2|\n\n<figure>x</figure>\n",
        );
        assert_eq!((p.title, day(p.date).as_str()), ("A: B", "2 January 2026"));
        for part in ["<h2>Head</h2>", "<table>", "<figure>x</figure>"] {
            assert!(p.html.contains(part), "{part}");
        }
    }

    #[test]
    fn every_post_reads_as_markdown_without_its_drawings() {
        for p in posts() {
            let md = markdown(p.slug, "https://x.example").expect("a listed post");
            assert!(md.starts_with(&format!("# {}\n", p.title)));
            assert!(md.contains(&format!("https://x.example/blog/{}\n", p.slug)));
            assert!(!md.contains("](/"), "{} has a link to nowhere", p.slug);
            let figures = p.body.matches("<figcaption>").count();
            assert_eq!(md.matches("\nCaption: ").count(), figures, "{}", p.slug);
            for tag in ["<figure", "<svg", "<div", "<span", "<path", "</"] {
                assert!(!md.contains(tag), "{} still has {tag}", p.slug);
            }
        }
        assert!(markdown("nothing-here", "").is_none());
    }

    #[test]
    fn a_bar_chart_becomes_a_list() {
        let md = in_words(
            "A\n\n<figure>\n<div class=\"span\"><span>Bot 1<small>9 games</small></span>\
             <span class=\"on\"><i></i></span><b>50%</b></div>\n\
             <figcaption>Wins.</figcaption>\n</figure>\n\nB",
        );
        assert_eq!(md, "A\n\n- Bot 1 (9 games): 50%\n\nCaption: Wins.\n\nB");
    }
}
