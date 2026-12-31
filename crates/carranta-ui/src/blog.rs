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
const POSTS: &[(&str, &str)] = &[("jev-and-luna", include_str!("../posts/jev-and-luna.md"))];

struct Post {
    slug: &'static str,
    title: &'static str,
    /// `YYYY-MM-DD`, so that sorting the text sorts the days.
    date: &'static str,
    by: &'static str,
    summary: &'static str,
    html: String,
}

/// Every post, newest first. Rendered once, since a post cannot change while
/// the process holding it runs.
fn posts() -> &'static [Post] {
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
        html: out,
    }
}

/// `/blog`: what has been written.
pub fn index(who: &Who) -> String {
    let mut b = open(
        "Blog · Carranta",
        "Notes on building and testing Carranta.",
        who,
    );
    b.push_str("<h1>Blog</h1><ul class=\"posts\">");
    for p in posts() {
        let _ = write!(
            b,
            "<li><a href=\"/blog/{}\"><h2>{}</h2><p>{}</p>{}</a></li>",
            p.slug,
            esc(p.title),
            esc(p.summary),
            signed(p)
        );
    }
    b.push_str("</ul></main></body></html>");
    b
}

/// `/blog/<slug>`, or nothing when there is no such post.
pub fn post(slug: &str, who: &Who) -> Option<String> {
    let p = posts().iter().find(|p| p.slug == slug)?;
    let mut b = open(&format!("{} · Carranta", p.title), p.summary, who);
    let _ = write!(
        b,
        "<article><h1>{}</h1><p class=\"lede\">{}</p>{}{}</article>\
         <p class=\"back\"><a href=\"/blog\">All posts</a></p></main></body></html>",
        esc(p.title),
        esc(p.summary),
        signed(p),
        p.html
    );
    Some(b)
}

fn open(title: &str, about: &str, who: &Who) -> String {
    let (title, about) = (esc(title), esc(about));
    format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
         <title>{title}</title>\
         <meta name=\"description\" content=\"{about}\">\
         <meta property=\"og:title\" content=\"{title}\">\
         <meta property=\"og:description\" content=\"{about}\">{ICON}\
         <style>{CSS}{EXTRA}</style></head><body>{}<main class=\"blog\">",
        crate::report::masthead_as("", &[], "blog", who)
    )
}

fn signed(p: &Post) -> String {
    format!(
        "<p class=\"by\"><time datetime=\"{}\">{}</time> · {}</p>",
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

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// A reading column, and the few drawings posts use.
const EXTRA: &str = "
main.blog { display: block; max-width: calc(44rem + 2 * var(--gutter)); font-size: 17px;
            line-height: 1.62; }
.blog h1 { text-wrap: balance; margin: .5em 0 .4em; }
.blog .lede { font-size: 19px; line-height: 1.5; margin: 0 0 .8rem; }
.blog .by { font-size: 14px; color: var(--muted-foreground); margin: 0; }
.blog article > .by { margin-bottom: 2rem; }
.blog article h2 { font: 600 26px/1.2 Fraunces, Georgia, serif; letter-spacing: -.01em;
                   margin: 2.8rem 0 .7rem; text-wrap: balance; }
.blog article h3 { font: 600 18px/1.3 Figtree, system-ui, sans-serif; margin: 1.6rem 0 .3rem; }
.blog article p, .blog article ul, .blog article ol { margin: 0 0 1rem; }
.blog article ul, .blog article ol { padding-left: 1.3rem; }
.blog article li { margin-bottom: .5rem; }
.blog a { color: #B53A1B; }
.blog code { font-size: .92em; overflow-wrap: anywhere; }
.blog td code { white-space: nowrap; }
.blog table { width: 100%; border-collapse: collapse; margin: 1.2rem 0; font-size: 16px;
              font-variant-numeric: tabular-nums; }
.blog th, .blog td { padding: .55em .6em; border-bottom: 1px solid var(--border);
                     vertical-align: top; white-space: normal; font-size: inherit;
                     text-transform: none; letter-spacing: 0; color: inherit; }
.blog th { font-weight: 600; border-bottom: 2px solid var(--foreground); }
.blog th:first-child, .blog td:first-child { padding-left: 0; }
.blog figure { margin: 1.6rem 0; padding: clamp(14px, 3vw, 24px); background: var(--card);
               border: 1px solid var(--border); border-radius: var(--radius-xl); }
.blog figure svg { display: block; width: 100%; height: auto; }
.blog figcaption { font-size: 15px; line-height: 1.45; color: var(--muted-foreground);
                   margin-top: .9rem; }
.posts { list-style: none; margin: 1.2rem 0 0; padding: 0; display: grid; gap: 1rem; }
.posts a { display: block; color: inherit; text-decoration: none; background: var(--card);
           border: 1px solid var(--border); border-radius: var(--radius-xl); padding: 1.4rem; }
.posts a:hover { border-color: var(--primary); }
.posts h2 { font: 600 24px/1.2 Fraunces, Georgia, serif; margin: 0 0 .5rem;
            text-wrap: balance; }
.posts p { margin: 0 0 .7rem; }
.back { margin: 3rem 0 0; }
.hexkey { display: flex; flex-wrap: wrap; gap: .2em 1.2em; font-size: 15px; margin-top: .9rem; }
.hexkey span::before { content: ''; display: inline-block; width: .75em; height: .75em;
                       margin-right: .45em; border-radius: 3px; background: var(--c);
                       border: 1px solid rgba(51, 38, 27, .35); }
.span { display: grid; grid-template-columns: minmax(0, 11.5rem) minmax(0, 1fr) 2.8rem;
        gap: .7rem; align-items: center; padding: .45rem 0; line-height: 1.25; font-size: 16px; }
.span small { display: block; font-size: 14px; color: var(--muted-foreground); }
.span b { text-align: right; }
.span .on { position: relative; height: 26px; }
.span .on * { position: absolute; }
.span .even { top: -7px; bottom: -7px; border-left: 2px dashed var(--muted-foreground); }
.span .from { height: 6px; top: 10px; border-radius: 3px; background: var(--c); opacity: .45; }
.span .at { width: 14px; height: 14px; top: 6px; margin-left: -7px; border-radius: 50%;
            background: var(--c); }
@media (max-width: 520px) {
  .span { grid-template-columns: minmax(0, 7.2rem) minmax(0, 1fr) 2.5rem; }
  .blog table { font-size: 14px; }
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
}
