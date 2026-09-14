// The shared file-size gate from CODE_STANDARDS §2.2 — the 800-line hard
// limit on total physical Rust lines, including tests. The exception list is
// intentionally empty so new files cannot quietly bypass the standard.

#[test]
fn source_files_stay_under_the_limit() {
    macroquad_toolkit::source_gate::assert_source_files_within_limit(
        env!("CARGO_MANIFEST_DIR"),
        &[],
    );
}

#[test]
fn production_modules_have_module_docs() {
    let src_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut stack = vec![src_root];
    while let Some(path) = stack.pop() {
        let metadata = std::fs::metadata(&path).expect("source path metadata should be readable");
        if metadata.is_dir() {
            for entry in std::fs::read_dir(&path).expect("source directory should be readable") {
                stack.push(entry.expect("source entry should be readable").path());
            }
            continue;
        }
        if path.extension().and_then(|extension| extension.to_str()) != Some("rs") {
            continue;
        }
        let contents = std::fs::read_to_string(&path).expect("Rust source should be UTF-8");
        let first_non_empty = contents
            .lines()
            .find(|line| !line.trim().is_empty())
            .unwrap_or_default();
        assert!(
            first_non_empty.trim_start().starts_with("//!"),
            "{} needs a concise module-level //! doc comment",
            path.display()
        );
    }
}
