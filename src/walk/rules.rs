use super::glob::glob;
use std::path::{Path, PathBuf};

const FUEL: u32 = 20_000;

struct Rule {
    glob: Vec<u8>,
    keep: bool,
    dirs_only: bool,
    anchored: bool,
}

pub struct Rules {
    pub dir: PathBuf,
    rules: Vec<Rule>,
}

fn parse(text: &str) -> Vec<Rule> {
    text.strip_prefix('\u{feff}').unwrap_or(text).lines().filter_map(|l| {
        let mut l = l;
        while l.ends_with(' ') && !l.ends_with("\\ ") {
            l = &l[..l.len() - 1];
        }
        if l.starts_with('#') {
            return None;
        }
        let keep = l.starts_with('!');
        let l = if keep { &l[1..] } else { l };
        let dirs_only = l.ends_with('/');
        let l = l.strip_suffix('/').unwrap_or(l);
        let anchored = l.contains('/');
        let l = l.strip_prefix('/').unwrap_or(l);
        (!l.is_empty()).then(|| Rule { glob: l.as_bytes().to_vec(), keep, dirs_only, anchored })
    }).collect()
}

pub fn ignored(stack: &[Rules], path: &Path, name: &str, is_dir: bool) -> bool {
    for set in stack.iter().rev() {
        let Ok(rel) = path.strip_prefix(&set.dir) else { continue };
        let rel = rel.to_string_lossy().replace('\\', "/");
        for r in set.rules.iter().rev() {
            let s = if r.anchored { &rel } else { name };
            if (is_dir || !r.dirs_only) && glob(&r.glob, s.as_bytes(), true, &mut { FUEL }) {
                return !r.keep;
            }
        }
    }
    false
}

impl Rules {
    pub fn read(dir: &Path, file: &str) -> Option<Rules> {
        let rules = parse(&String::from_utf8_lossy(&std::fs::read(dir.join(file)).ok()?));
        (!rules.is_empty()).then(|| Rules { dir: dir.to_path_buf(), rules })
    }
}
