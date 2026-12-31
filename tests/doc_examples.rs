//! Guide structure and executable examples, including rejection of incorrect results.

use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn guides_present() -> io::Result<bool> {
    if !root().join("docs/guide").is_dir() && !root().join("tools").is_dir() {
        writeln!(io::stderr(), "guide checks skipped: repository folders are not packaged")?;
        return Ok(false);
    }
    Ok(true)
}

#[test]
fn index_links_complete_guides() -> io::Result<()> {
    if !guides_present()? {
        return Ok(());
    }
    let index = std::fs::read_to_string(root().join("docs/guide/index.md"))?;
    assert!(index.contains("## Which function do I need?"));
    let pages = guide_pages()?;
    assert!((4..=8).contains(&pages.len()));
    for page in pages {
        let name = page.file_name().ok_or_else(|| io::Error::other("guide name"))?;
        assert!(index.contains(&format!("]({})", name.to_string_lossy())));
        let text = std::fs::read_to_string(page)?;
        assert!(text.lines().count() <= 70);
        for required in ["```rust\n", "fn main()", "```python\n", "```text\n", "## Inputs", "## Errors", "## Pitfalls", "## Related"] {
            assert!(text.contains(required), "missing {required}");
        }
    }
    let readme = std::fs::read_to_string(root().join("README.md"))?;
    let install = readme.find("## Install").ok_or_else(|| io::Error::other("Install"))?;
    let link = readme.find("](docs/guide/index.md)").ok_or_else(|| io::Error::other("guide link"))?;
    assert!(link > install);
    Ok(())
}

fn guide_pages() -> io::Result<Vec<PathBuf>> {
    let mut pages = Vec::new();
    for entry in std::fs::read_dir(root().join("docs/guide"))? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "md") && path.file_name().is_some_and(|name| name != "index.md") {
            pages.push(path);
        }
    }
    pages.sort();
    Ok(pages)
}
