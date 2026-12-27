use super::style::{duration, number, Style};
use std::io::Write;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

const FRAME: Duration = Duration::from_millis(80);
const SPINNER: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
const BAR: usize = 32;

struct Shared {
    done: AtomicUsize,
    stop: AtomicBool,
}

pub struct Progress {
    shared: Arc<Shared>,
    drawer: Option<JoinHandle<()>>,
}

pub fn bar(style: &Style, done: usize, total: usize, width: usize) -> String {
    let filled = (done * width).checked_div(total).unwrap_or(0).min(width);
    format!("{}{}", style.accent("━".repeat(filled)), style.dim("─".repeat(width - filled)))
}

fn frame(style: &Style, label: &str, done: usize, total: usize, spent: Duration) -> String {
    let spinner = SPINNER[(spent.as_millis() / FRAME.as_millis()) as usize % SPINNER.len()];
    let head = format!("  {} {label}", style.accent(spinner));
    if total == 0 {
        return head;
    }
    let left = if done > 0 && spent.as_secs() >= 1 {
        let rest = spent.as_secs_f32() / done as f32 * (total - done.min(total)) as f32;
        format!("  {} left", duration(rest.ceil()))
    } else {
        String::new()
    };
    let width = BAR.min(style.width.saturating_sub(label.len() + 48));
    let count = format!("{}/{} files", number(done), number(total));
    format!("{head}  {}  {:>3}%  {}", bar(style, done, total, width), 100 * done / total, style.dim(count + &left))
}

impl Progress {
    pub fn new(label: &'static str, total: usize) -> Progress {
        let shared = Arc::new(Shared { done: AtomicUsize::new(0), stop: AtomicBool::new(false) });
        let style = Style::stderr();
        let drawer = style.live.then(|| {
            let shared = shared.clone();
            std::thread::spawn(move || {
                let start = Instant::now();
                while !shared.stop.load(Ordering::Relaxed) {
                    let text = frame(&style, label, shared.done.load(Ordering::Relaxed), total, start.elapsed());
                    let mut err = std::io::stderr().lock();
                    let _ = write!(err, "\r\x1b[2K{text}").and_then(|()| err.flush());
                    drop(err);
                    std::thread::park_timeout(FRAME);
                }
                eprint!("\r\x1b[2K");
            })
        });
        Progress { shared, drawer }
    }

    pub fn tick(&self) {
        self.shared.done.fetch_add(1, Ordering::Relaxed);
    }
}

impl Drop for Progress {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Relaxed);
        if let Some(drawer) = self.drawer.take() {
            drawer.thread().unpark();
            let _ = drawer.join();
        }
    }
}
