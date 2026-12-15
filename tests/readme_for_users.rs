//! Checks that README.md, the crate page on crates.io, is written for Rust users.

const README: &str = include_str!("../README.md");

/// Byte position of a heading line, or `None` when the line is absent.
fn heading(name: &str) -> Option<usize> {
    let mut offset = 0;
    for line in README.split_inclusive('\n') {
        if line.trim_end() == name {
            return Some(offset);
        }
        offset += line.len();
    }
    None
}

// Given the README, when read, then the first line is the crate name.
#[test]
fn first_line_is_crate_name() {
    assert_eq!(README.lines().next(), Some("# ricemath-activity"));
}

// Given the README, when read, then a description paragraph follows the title.
#[test]
fn description_follows_title() {
    let paragraph = README
        .lines()
        .skip(1)
        .filter(|line| !line.trim().is_empty())
        .nth(1);
    assert!(paragraph.is_some_and(|line| line.contains("activity coefficients")));
}

// Given the README, when read, then the Languages line and the description come before Install.
#[test]
fn languages_and_description_come_before_install() {
    let languages = README.find("\n**Languages:** ");
    let description = README.find("activity coefficients");
    assert!(languages.is_some() && description.is_some());
    assert!(languages < description);
    assert!(description < heading("## Install"));
}

// Given the README, when read, then the main headings come in the planned order.
#[test]
fn main_headings_are_in_order() {
    let positions = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ]
    .map(heading);
    assert!(
        positions.iter().all(Option::is_some),
        "missing heading: {positions:?}"
    );
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]));
}

// Given the README, when read, then the install command comes before the quick start.
#[test]
fn install_command_comes_before_quick_start() {
    let command = README.find("cargo add ricemath-activity");
    assert!(command.is_some());
    assert!(heading("## Install") < command && command < heading("## Quick start"));
}

// Given the README, when searched, then it has release notes with dates and the footer.
#[test]
fn has_release_dates_and_footer() {
    assert!(README.contains("**0.1.2** (2026-12-14)"));
    assert!(README.contains("**0.1.1** (2026-12-08)"));
    assert!(README.contains("**0.1.0** (2026-12-07)"));
    assert!(README.contains("[justanyone.com](https://justanyone.com)"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice"));
    assert!(README.contains("MIT licence") && README.contains("Apache Licence 2.0"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
}

// Given the README, when searched, then the old status text and the old section are gone.
#[test]
fn no_old_status_or_other_languages_section() {
    assert!(heading("## Other languages").is_none());
    assert!(!README.contains("not yet published"));
}

// Given the README, when searched, then no repository-process text remains.
#[test]
fn no_repository_process_text() {
    for banned in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "PLAN.md",
        "fixture",
        "mutants",
        "lint standard",
        "route O",
        "route X",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(banned), "README contains {banned:?}");
    }
}
