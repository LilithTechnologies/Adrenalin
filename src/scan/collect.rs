use crate::walk;
use std::path::{Path, PathBuf};

const CODE: &[&str] = &[
    "py", "pyi", "js", "jsx", "mjs", "cjs", "ts", "tsx", "rs", "go", "java", "kt", "kts", "c", "h", "cc", "cpp", "cxx", "hpp", "hh",
    "cs", "rb", "php", "swift", "sh", "bash", "lua", "scala", "dart", "zig", "ex", "exs", "vue", "svelte", "sql", "m", "mm", "jl", "r", "pl",
];
const SKIP_DIRS: &[&str] = &["node_modules", "vendor", "third_party", "dist", "build", "target", "venv", "__pycache__", "site-packages"];

pub fn collect(root: &Path) -> Vec<PathBuf> {
    if root.is_file() {
        return vec![root.to_path_buf()];
    }
    walk::files(root, &|dir| SKIP_DIRS.contains(&dir), &|p| {
        p.extension().and_then(|e| e.to_str()).is_some_and(|e| CODE.contains(&e.to_ascii_lowercase().as_str()))
    })
}
