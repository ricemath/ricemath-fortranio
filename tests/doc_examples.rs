//! Guide structure and executable examples, including rejection of incorrect results.

use std::collections::BTreeSet;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn guides_present() -> io::Result<bool> {
    if !root().join("docs/guide").is_dir() && !root().join("tools").is_dir() {
        writeln!(
            io::stderr(),
            "guide checks skipped: repository folders are not packaged"
        )?;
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
        let name = page
            .file_name()
            .ok_or_else(|| io::Error::other("guide name"))?;
        assert!(index.contains(&format!("]({})", name.to_string_lossy())));
        let text = std::fs::read_to_string(page)?;
        assert!(text.lines().count() <= 70);
        for required in [
            "```rust\n",
            "fn main()",
            "```python\n",
            "```text\n",
            "## Inputs",
            "## Errors",
            "## Pitfalls",
            "## Related",
        ] {
            assert!(text.contains(required), "missing {required}");
        }
    }
    let readme = std::fs::read_to_string(root().join("README.md"))?;
    let install = readme
        .find("## Install")
        .ok_or_else(|| io::Error::other("Install"))?;
    let link = readme
        .find("](docs/guide/index.md)")
        .ok_or_else(|| io::Error::other("guide link"))?;
    assert!(link > install);
    Ok(())
}

fn guide_pages() -> io::Result<Vec<PathBuf>> {
    let mut pages = Vec::new();
    for entry in std::fs::read_dir(root().join("docs/guide"))? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "md")
            && path.file_name().is_some_and(|name| name != "index.md")
        {
            pages.push(path);
        }
    }
    pages.sort();
    Ok(pages)
}

fn blocks(text: &str) -> Vec<(String, String)> {
    let mut blocks = Vec::new();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        if let Some(language) = line.strip_prefix("```") {
            let mut body = String::new();
            let mut closed = false;
            for line in lines.by_ref() {
                if line == "```" {
                    closed = true;
                    break;
                }
                body.push_str(line);
                body.push('\n');
            }
            assert!(closed, "unclosed code block");
            assert!(
                ["rust", "python", "text"].contains(&language),
                "unchecked code block: {language}"
            );
            blocks.push((language.to_string(), body));
        }
    }
    blocks
}

fn output_matches(actual: &[u8], expected: &str) -> bool {
    actual == expected.as_bytes()
}

fn run_example(language: &str, code: &str, tag: &str) -> io::Result<Vec<u8>> {
    let output = if language == "python" {
        Command::new("python3")
            .args(["-c", code])
            .env("PYTHONPATH", root().join("python"))
            .output()?
    } else {
        run_rust_example(&std::env::current_exe()?, code, tag)?
    };
    assert!(
        output.status.success(),
        "{tag}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(output.stdout)
}

fn run_rust_example(exe: &Path, code: &str, tag: &str) -> io::Result<Output> {
    let deps = exe
        .parent()
        .ok_or_else(|| io::Error::other("test executable folder"))?;
    let profile = exe
        .ancestors()
        .find(|dir| dir.join("build").is_dir())
        .ok_or_else(|| io::Error::other("Cargo artifact folder"))?;
    let mut folders = vec![profile.to_path_buf()];
    let mut libraries = Vec::new();
    let mut dependency_folders = BTreeSet::new();
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder)? {
            let entry = entry?;
            let path = entry.path();
            if entry.file_type()?.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|ext| ext == "rlib") {
                if let Some(parent) = path.parent() {
                    dependency_folders.insert(parent.to_path_buf());
                }
                if path.file_name().is_some_and(|name| {
                    name.to_string_lossy().starts_with("libricemath_fortranio-")
                }) {
                    libraries.push((std::fs::metadata(&path)?.modified()?, path));
                }
            }
        }
    }
    libraries.sort();
    let (_, library) = libraries
        .last()
        .ok_or_else(|| io::Error::other("crate rlib"))?;
    let work = deps.join(format!("guide-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&work)?;
    let source = work.join("main.rs");
    let program = work.join("example");
    std::fs::write(&source, code)?;
    let mut compiler = Command::new("rustc");
    compiler
        .args(["--edition=2024", "--crate-name", "guide_example"])
        .arg(&source)
        .arg("--extern")
        .arg(format!("ricemath_fortranio={}", library.display()))
        .arg("-o")
        .arg(&program);
    // Some Cargo runners put each crate in a separate build/.../out folder.
    // Include the rlib folders so rustc can resolve transitive dependencies.
    for folder in dependency_folders {
        compiler
            .arg("-L")
            .arg(format!("dependency={}", folder.display()));
    }
    let built = compiler.output()?;
    assert!(
        built.status.success(),
        "{tag}: {}",
        String::from_utf8_lossy(&built.stderr)
    );
    Command::new(program).output()
}

fn check_examples(language: &str) -> io::Result<()> {
    for page in guide_pages()? {
        let text = std::fs::read_to_string(&page)?;
        let blocks = blocks(&text);
        let expected = blocks
            .iter()
            .find(|(lang, _)| lang == "text")
            .map(|(_, body)| body)
            .ok_or_else(|| io::Error::other("expected output"))?;
        assert_eq!(
            blocks.len(),
            3,
            "one Rust, Python, and output block per guide"
        );
        let code = blocks
            .iter()
            .find(|(lang, _)| lang == language)
            .map(|(_, body)| body)
            .ok_or_else(|| io::Error::other("example code"))?;
        let tag = page
            .file_stem()
            .ok_or_else(|| io::Error::other("guide name"))?
            .to_string_lossy();
        let actual = run_example(language, code, &tag)?;
        assert!(
            output_matches(&actual, expected),
            "{} ({language}): expected {expected:?}, got {:?}",
            page.display(),
            String::from_utf8_lossy(&actual)
        );
    }
    Ok(())
}

#[test]
fn guide_rust_examples_match_page_results() -> io::Result<()> {
    if guides_present()? {
        check_examples("rust")?;
    }
    Ok(())
}

#[test]
fn guide_python_examples_match_page_results() -> io::Result<()> {
    if guides_present()? {
        if std::env::var_os("RICEMATH_FORTRANIO_LIB").is_some() {
            check_examples("python")?;
        } else {
            writeln!(
                io::stderr(),
                "Python guide examples run in the guide gate step with the C library"
            )?;
        }
    }
    Ok(())
}

#[test]
fn wrong_guide_number_is_rejected() -> io::Result<()> {
    if !guides_present()? {
        return Ok(());
    }
    let page = std::fs::read_to_string(root().join("docs/guide/read-fortran-numbers.md"))?;
    let blocks = blocks(&page);
    let code = blocks
        .iter()
        .find(|(lang, _)| lang == "rust")
        .map(|(_, body)| body)
        .ok_or_else(|| io::Error::other("Rust example"))?;
    let expected = blocks
        .iter()
        .find(|(lang, _)| lang == "text")
        .map(|(_, body)| body)
        .ok_or_else(|| io::Error::other("expected output"))?;
    let actual = run_example("rust", code, "wrong-number")?;
    assert!(output_matches(&actual, expected));
    let wrong: String = expected
        .chars()
        .map(|ch| if ch == '0' { '9' } else { ch })
        .collect();
    assert!(!output_matches(&actual, &wrong));
    let wrong_code = code.replace("1.5-3", "1.5+3");
    assert_ne!(&wrong_code, code);
    let wrong_actual = run_example("rust", &wrong_code, "wrong-input")?;
    assert!(!output_matches(&wrong_actual, expected));
    Ok(())
}

#[test]
fn rust_example_finds_dependencies_from_build_output_folder() -> io::Result<()> {
    if !guides_present()? {
        return Ok(());
    }
    let exe = std::env::current_exe()?;
    let profile = exe
        .ancestors()
        .find(|dir| dir.join("build").is_dir())
        .ok_or_else(|| io::Error::other("Cargo artifact folder"))?;
    let relocated = profile
        .join("build")
        .join(format!("guide-harness-{}", std::process::id()))
        .join("out")
        .join("doc_examples");
    let page = std::fs::read_to_string(root().join("docs/guide/read-fortran-numbers.md"))?;
    let blocks = blocks(&page);
    let code = blocks
        .iter()
        .find(|(lang, _)| lang == "rust")
        .map(|(_, body)| body)
        .ok_or_else(|| io::Error::other("Rust example"))?;
    let expected = blocks
        .iter()
        .find(|(lang, _)| lang == "text")
        .map(|(_, body)| body)
        .ok_or_else(|| io::Error::other("expected output"))?;
    let output = run_rust_example(&relocated, code, "relocated")?;
    assert!(output.status.success());
    assert!(output_matches(&output.stdout, expected));
    Ok(())
}
