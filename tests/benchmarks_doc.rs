//! Checks the table format of docs/benchmarks.md and the SIMD lines of README.md.

const DOC: &str = include_str!("../docs/benchmarks.md");
const README: &str = include_str!("../README.md");

const FUNCTIONS: [&str; 4] = [
    "margules_ln_gamma",
    "margules_gibbs_excess",
    "van_laar_ln_gamma",
    "van_laar_gibbs_excess",
];

// Given docs/benchmarks.md, when read, then each function has 3 sizes with 3 positive timings.
#[test]
fn table_has_three_measurements_per_function() {
    let rows: Vec<Vec<&str>> = DOC
        .lines()
        .filter(|l| l.starts_with("| ") && !l.starts_with("| Function"))
        .map(|l| l.trim_matches('|').split('|').map(str::trim).collect())
        .collect();
    for name in FUNCTIONS {
        for size in ["64", "1000", "100000"] {
            let hits: Vec<_> = rows
                .iter()
                .filter(|c| c.first() == Some(&name) && c.get(1) == Some(&size))
                .collect();
            assert_eq!(hits.len(), 1, "{name} {size}");
            for cell in hits.iter().flat_map(|c| c.iter().skip(2)) {
                let v: f64 = cell.parse().unwrap();
                assert!(v > 0.0);
            }
            assert_eq!(hits.first().map(|c| c.len()), Some(5));
        }
    }
    assert_eq!(rows.len(), 12);
}

// Given docs/benchmarks.md, when read, then it has the header, the command and the compiler.
#[test]
fn doc_has_header_command_and_compiler() {
    assert!(DOC.contains(
        "| Function | Elements | Scalar loop (ns/element) | Batch, scalar kernel (ns/element) | Batch, SIMD kernel (ns/element) |"
    ));
    assert!(DOC.contains("|---|---|---|---|---|"));
    assert!(DOC.contains("cargo bench --features simd --bench batch"));
    assert!(DOC.contains("Compiler: rustc"));
    assert!(DOC.contains("Processor family:"));
}

// Given README.md, when read, then it shows the feature and says that the bits are the same.
#[test]
fn readme_shows_feature_and_same_bits() {
    assert!(README.contains("features = [\"simd\"]"));
    assert!(README.contains("same bits as the scalar functions"));
}
