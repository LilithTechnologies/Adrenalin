use super::files;
use super::glob::glob;

#[test]
fn agrees_with_git() {
    let d = std::env::temp_dir().join(format!("adrenalin-walk-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let git = |a: &[&str]| std::process::Command::new("git").args(a).current_dir(&d).output();
    std::fs::create_dir_all(&d).unwrap();
    if !git(&["init", "-q"]).is_ok_and(|o| o.status.success()) {
        return;
    }
    let names = ["a.py", "b.py", "ab.py", "x1.py", "keep.py", "a b.py", "out", "c[1].py", "z-z.py"];
    let dirs = ["", "src", "src/deep/er", "out", "logs/out", "doc/src"];
    dirs.iter().for_each(|dir| std::fs::create_dir_all(d.join(dir)).unwrap());
    for dir in dirs {
        for n in names {
            let _ = std::fs::write(d.join(dir).join(n), "x");
        }
    }
    std::fs::write(d.join("doc/.gitignore"), "*.py\n!keep.py\n").unwrap();
    for rules in ["a.py", "/a.py", "src/", "out/", "/out", "src/*.py", "src/**/a.py", "**/er", "src/**", "**/src/a.py", "[ab].py", "[!a].py", "x[0-9].py",
                  "*.py\n!keep.py", "/*\n!/src", "a?.py", "a b.py", "a.py  ", "\\a.py", "c\\[1\\].py", "deep", "src/deep", "deep/", "*", "*b*.py", "#a.py\nb.py",
                  "src/deep/\n!src/deep/er/a.py", "[a.py", "**", "**/a.py", "src/**/er/**", "z[-a]z.py", "/doc/*/a.py", "***.py", "b.p[y]"] {
        std::fs::write(d.join(".gitignore"), rules).unwrap();
        let o = git(&["-c", "core.quotepath=off", "ls-files", "-co", "--exclude-standard"]).unwrap();
        let mut want: Vec<String> = String::from_utf8(o.stdout).unwrap().lines().map(String::from).filter(|l| !l.contains(".gitignore")).collect();
        want.sort();
        let mut got: Vec<String> = files(&d, &|_| false, &|_| true).iter().map(|p| p.strip_prefix(&d).unwrap().to_string_lossy().replace('\\', "/")).collect();
        got.sort();
        assert_eq!(got, want, "rules {rules:?}");
    }
    std::fs::remove_dir_all(&d).unwrap();
}

#[test]
fn hostile_patterns_end() {
    let t = std::time::Instant::now();
    glob("*a".repeat(60).as_bytes(), format!("{}b", "a".repeat(200)).as_bytes(), true, &mut 20_000);
    assert!(t.elapsed().as_millis() < 500);
}
