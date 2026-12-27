use crate::scan::collect::{is_code, SKIP_DIRS};
use std::path::Path;

pub fn wanted(path: &str) -> bool {
    let mut dirs: Vec<&str> = path.split('/').collect();
    let name = dirs.pop().unwrap_or("");
    !name.starts_with('.') && !dirs.iter().any(|d| d.starts_with('.') || SKIP_DIRS.contains(d)) && is_code(Path::new(name))
}

#[cfg(test)]
mod tests {
    use super::wanted;

    #[test]
    fn keeps_code_people_write() {
        assert!(["a.py", "src/deep/B.TS", "builder/x.rs"].iter().all(|p| wanted(p)));
        assert!(["README.md", ".a.py", ".github/x.js", "web/node_modules/a/b.js", "dist/a.js", "py"].iter().all(|p| !wanted(p)));
    }
}
