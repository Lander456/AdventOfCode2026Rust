use std::fs;
use std::path::Path;

pub fn read_input(relative_path: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative_path);
    fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("Failed to read '{}': {}", path.display(), err))
}