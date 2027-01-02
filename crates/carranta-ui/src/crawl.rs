//! What this site says to the programs that read it: crawlers, feed readers
//! and assistants fetching a page for somebody.
//!
//! Everything here is made from the list of posts, so publishing a post is
//! still one line in `blog.rs`. Each function takes the origin the server is
//! known by, `https://carranta.xyz`, because these files have to hold whole
//! addresses. A checkout has none, and there they come out as bare paths.

use std::fmt::Write as _;

use crate::blog::{esc, posts};

/// One sentence on what this is, for a search result or a shared link.
pub const ABOUT: &str = "Carranta is a trading and settlement game for three or four players. \
                         Play in your browser, with friends or against bots.";

/// Paths that do something when they are asked for, or that are about whoever
/// is asking. Opening the lobby deals a table, and nobody needs a crawler's.
const KEEP_OUT: &[&str] = &[
    "/account", "/api/", "/history", "/join", "/lobby", "/moved", "/signin",
];

/// The file at this path, as its type and its text, if it is one of these.
pub fn file(path: &str, origin: &str) -> Option<(&'static str, String)> {
    Some(match path {
        "/robots.txt" => ("text/plain; charset=utf-8", robots(origin)),
        "/sitemap.xml" => ("application/xml; charset=utf-8", sitemap(origin)),
        "/feed.xml" => ("application/atom+xml; charset=utf-8", feed(origin)),
        "/llms.txt" => ("text/plain; charset=utf-8", llms(origin)),
        _ => return None,
    })
}

fn robots(origin: &str) -> String {
    let mut b = String::from("User-agent: *\n");
    for path in KEEP_OUT {
        let _ = writeln!(b, "Disallow: {path}");
    }
    let _ = write!(b, "\nSitemap: {origin}/sitemap.xml\n");
    b
}

fn sitemap(origin: &str) -> String {
    let mut b = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for path in ["/", "/blog", "/corpus"] {
        let _ = writeln!(b, "<url><loc>{origin}{path}</loc></url>");
    }
    for p in posts() {
        let _ = writeln!(
            b,
            "<url><loc>{origin}/blog/{}</loc><lastmod>{}</lastmod></url>",
            p.slug, p.date
        );
    }
    b.push_str("</urlset>\n");
    b
}

fn feed(origin: &str) -> String {
    let newest = posts().first().map_or("", |p| p.date);
    let mut b = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <feed xmlns=\"http://www.w3.org/2005/Atom\">\n\
         <title>Carranta blog</title>\n<id>{origin}/blog</id>\n\
         <link href=\"{origin}/blog\"/>\n\
         <link rel=\"self\" href=\"{origin}/feed.xml\"/>\n\
         <updated>{newest}T00:00:00Z</updated>\n"
    );
    for p in posts() {
        let _ = writeln!(
            b,
            "<entry><title>{}</title><id>{origin}/blog/{slug}</id>\
             <link href=\"{origin}/blog/{slug}\"/><updated>{}T00:00:00Z</updated>\
             <author><name>{}</name></author><summary>{}</summary></entry>",
            esc(p.title),
            p.date,
            esc(p.by),
            esc(p.summary),
            slug = p.slug,
        );
    }
    b.push_str("</feed>\n");
    b
}

/// The layout proposed at llmstxt.org: a title, a summary, then lists of links.
fn llms(origin: &str) -> String {
    let mut b = format!(
        "# Carranta\n\n> {ABOUT}\n\n\
         Every post is here as Markdown. Drop the `.md` for the page people read.\n\n\
         ## Posts\n\n"
    );
    for p in posts() {
        let _ = writeln!(
            b,
            "- [{}]({origin}/blog/{}.md): {}",
            p.title, p.slug, p.summary
        );
    }
    let _ = write!(
        b,
        "\n## Pages\n\n\
         - [Play]({origin}/): open tables, and a button to start one\n\
         - [Stats]({origin}/corpus): standings and figures from every finished game\n"
    );
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_file_knows_every_post_by_its_whole_address() {
        for path in ["/sitemap.xml", "/feed.xml", "/llms.txt"] {
            let (_, text) = file(path, "https://x.example").expect("served");
            for p in posts() {
                let at = format!("https://x.example/blog/{}", p.slug);
                assert!(text.contains(&at), "{path} leaves out {}", p.slug);
            }
        }
        let (_, robots) = file("/robots.txt", "https://x.example").expect("served");
        assert!(robots.contains("Sitemap: https://x.example/sitemap.xml"));
        assert!(robots.contains("Disallow: /lobby\n"));
        assert!(file("/other.txt", "").is_none());
    }
}
