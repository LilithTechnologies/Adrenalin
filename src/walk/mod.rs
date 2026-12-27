mod glob;
mod rules;
#[cfg(test)]
mod tests;

use rules::{ignored, Rules};
use std::path::{Path, PathBuf};

struct Walk<'a> {
    git: bool,
    skip: &'a dyn Fn(&str) -> bool,
    want: &'a dyn Fn(&Path) -> bool,
    stack: Vec<Rules>,
    out: Vec<PathBuf>,
}

impl Walk<'_> {
    fn enter(&mut self, dir: &Path, depth: usize) {
        let kept = self.stack.len();
        if self.git {
            self.stack.extend(Rules::read(dir, ".gitignore"));
        }
        self.stack.extend(Rules::read(dir, ".ignore"));
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let (Ok(t), path) = (e.file_type(), e.path()) else { continue };
            let name = e.file_name();
            let name = name.to_string_lossy();
            if name.starts_with('.') || !(t.is_dir() || t.is_file()) {
                continue;
            }
            if t.is_dir() {
                if depth < 256 && !(self.skip)(&name) && !ignored(&self.stack, &path, &name, true) {
                    self.enter(&path, depth + 1);
                }
            } else if (self.want)(&path) && !ignored(&self.stack, &path, &name, false) {
                self.out.push(path);
            }
        }
        self.stack.truncate(kept);
    }
}

pub fn files(root: &Path, skip: &dyn Fn(&str) -> bool, want: &dyn Fn(&Path) -> bool) -> Vec<PathBuf> {
    let full = std::path::absolute(root).unwrap_or_else(|_| root.to_path_buf());
    let top = full.ancestors().find(|d| d.join(".git").exists());
    let mut stack = Vec::new();
    if let Some(top) = top {
        stack.extend(Rules::read(top, ".git/info/exclude"));
        let mut above: Vec<_> = full.ancestors().skip(1).take_while(|d| d.starts_with(top)).collect();
        above.reverse();
        for d in above {
            stack.extend(Rules::read(d, ".gitignore"));
        }
    }
    let mut walk = Walk { git: top.is_some(), skip, want, stack, out: Vec::new() };
    walk.enter(&full, 0);
    walk.out.sort();
    walk.out.into_iter().map(|p| p.strip_prefix(&full).map(|r| root.join(r)).unwrap_or(p)).collect()
}
