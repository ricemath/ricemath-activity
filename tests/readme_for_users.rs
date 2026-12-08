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
    let paragraph = README.lines().skip(1).find(|line| !line.trim().is_empty());
    assert!(paragraph.is_some_and(|line| line.contains("activity coefficients")));
    let install = heading("## Install");
    let first_heading = README.lines().skip(1).position(|line| line.starts_with('#'));
    assert!(install.is_some() && first_heading.is_some());
}

// Given the README, when read, then Install, Example and Citations come in this order.
#[test]
fn main_headings_are_in_order() {
    let positions = ["## Install", "## Example", "## Citations and licence"].map(heading);
    assert!(
        positions.iter().all(Option::is_some),
        "missing heading: {positions:?}"
    );
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]));
}

// Given the README, when read, then the install command comes before the example.
#[test]
fn install_command_comes_before_example() {
    let command = README.find("cargo add ricemath-activity");
    assert!(command.is_some());
    assert!(heading("## Install") < command && command < heading("## Example"));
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
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(banned), "README contains {banned:?}");
    }
}

// Given the README, when Other languages exists, then it follows Example and lists each language.
#[test]
fn other_languages_follow_example() {
    let Some(other) = heading("## Other languages") else {
        return;
    };
    assert!(heading("## Example").is_some_and(|example| example < other));
    let mut previous = other;
    for (language, document) in [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ] {
        let position = heading(language);
        assert!(
            position.is_some_and(|position| position > previous),
            "missing or out of order: {language}"
        );
        if let Some(position) = position {
            previous = position;
            let section = README[position..].split("\n\n").nth(1).unwrap_or("");
            let link = format!("]({document})");
            assert!(section.contains(&link), "no link to {document}");
            assert!(
                section.contains("Status: complete, not yet published.")
                    || section.contains("Status: partial."),
                "no status for {language}"
            );
        }
    }
}
