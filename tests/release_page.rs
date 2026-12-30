//! The release page docs/release-0.1.0.md: no private mail address or home folder path,
//! and the parts that a release needs are still there.

const PAGE: &str = include_str!("../docs/release-0.1.0.md");

/// Mail providers that a private address would use; the page must not name a mailbox at one.
const PUBLIC_MAIL_PROVIDERS: [&str; 6] = [
    "gmail.com",
    "outlook.com",
    "hotmail.com",
    "yahoo.com",
    "proton.me",
    "icloud.com",
];

#[test]
fn release_page_has_no_mail_address_at_a_public_provider() {
    for provider in PUBLIC_MAIL_PROVIDERS {
        assert!(
            !PAGE.contains(&format!("@{provider}")),
            "mail address at {provider} found in the release page"
        );
    }
}

#[test]
fn release_page_has_no_home_folder_path() {
    assert!(
        !PAGE.contains("/home/"),
        "home folder path found in the release page"
    );
}

#[test]
fn release_page_keeps_registries_unpublished_languages_and_pack_list() {
    assert!(PAGE.contains("## Registries"));
    assert!(PAGE.contains("| crates.io (first) |"));
    assert!(PAGE.contains("| npm |"));
    assert!(PAGE.contains("## Languages that are not published in 0.1.0"));
    assert!(PAGE.contains("| Kotlin, PHP, Swift, Visual Basic |"));
    assert!(PAGE.contains("## Pack list of the crate"));
    assert!(PAGE.contains("examples/replay/main.rs"));
    assert!(PAGE.contains("src/lib.rs"));
}

#[test]
fn release_page_status_says_public_and_no_registry() {
    let status = PAGE.lines().nth(2).unwrap_or_default();
    assert!(status.starts_with("Status:"));
    assert!(status.contains("repository is public"));
    assert!(status.contains("no package registry has the library yet"));
}
