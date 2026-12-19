// SPDX-License-Identifier: GPL-3.0-only

//! Adding imported bookmarks to Elaris without disturbing what is there.

use elaris_core::bookmarks::{BookmarkId, Bookmarks, Error};

use crate::{Import, Node};

/// Folders nest no deeper than this; anything below is flattened into its parent.
const MAX_DEPTH: usize = 32;
/// Where bookmarks from other browsers go when a file has no bar of its own.
const OTHER_TITLE: &str = "Other bookmarks";

/// What an import changed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Summary {
    pub added: usize,
    /// Links already in Elaris, which are not added twice.
    pub skipped: usize,
}

/// Adds `import` in a folder named "Imported from `source`" in Other Bookmarks. Importing again
/// fills the same folder and skips links it already holds, so it can be repeated safely.
pub fn merge(
    bookmarks: &mut Bookmarks,
    import: Import,
    source: &str,
    now: u64,
) -> Result<Summary, Error> {
    let mut summary = Summary::default();
    let folder = child_folder(
        bookmarks,
        BookmarkId::OTHER,
        &format!("Imported from {source}"),
        now,
    )?;
    let others = if import.bar.is_empty() {
        folder
    } else {
        add_all(bookmarks, folder, import.bar, now, 0, &mut summary)?;
        child_folder(bookmarks, folder, OTHER_TITLE, now)?
    };
    add_all(bookmarks, others, import.other, now, 0, &mut summary)?;
    Ok(summary)
}

fn add_all(
    bookmarks: &mut Bookmarks,
    folder: BookmarkId,
    nodes: Vec<Node>,
    now: u64,
    depth: usize,
    summary: &mut Summary,
) -> Result<(), Error> {
    for node in nodes {
        let added = if node.added == 0 { now } else { node.added };
        match &node.url {
            Some(url) => {
                let url = url.trim();
                // A link with no address can't be kept in bookmarks.toml, and carries nothing.
                if url.is_empty() {
                    continue;
                }
                if has_link(bookmarks, folder, url) {
                    summary.skipped += 1;
                } else {
                    bookmarks.add_link(folder, &node.title, url, added)?;
                    summary.added += 1;
                }
            }
            None => {
                let target = if depth >= MAX_DEPTH {
                    folder
                } else {
                    child_folder(bookmarks, folder, &node.title, added)?
                };
                add_all(bookmarks, target, node.children, now, depth + 1, summary)?;
            }
        }
    }
    Ok(())
}

fn has_link(bookmarks: &Bookmarks, folder: BookmarkId, url: &str) -> bool {
    bookmarks.get(folder).is_some_and(|folder| {
        folder
            .children()
            .iter()
            .any(|child| child.url() == Some(url))
    })
}

/// The folder titled `title` inside `parent`, made if there isn't one.
fn child_folder(
    bookmarks: &mut Bookmarks,
    parent: BookmarkId,
    title: &str,
    added: u64,
) -> Result<BookmarkId, Error> {
    let existing = bookmarks.get(parent).and_then(|parent| {
        parent
            .children()
            .iter()
            .find(|child| child.is_folder() && child.title == title.trim())
    });
    match existing {
        Some(folder) => Ok(folder.id),
        None => bookmarks.add_folder(parent, title, added),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Import, Node};

    #[test]
    fn links_without_an_address_are_skipped_not_imported() {
        let import = Import {
            bar: vec![
                Node::link("Empty", "", 0),
                Node::link("Blank", "  ", 0),
                Node::link("Real", " https://example.com/ ", 0),
            ],
            other: Vec::new(),
        };
        let mut bookmarks = Bookmarks::default();
        let summary = merge(&mut bookmarks, import, "Test", 1).unwrap();
        assert_eq!((summary.added, summary.skipped), (1, 0));
        assert_eq!(bookmarks.links().count(), 1);
        assert!(bookmarks.find_url("https://example.com/").is_some());
        // Whatever was imported still reads back from the file.
        assert!(Bookmarks::decode_toml(&bookmarks.encode_toml(), None).is_ok());
    }
}
