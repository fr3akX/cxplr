//! Live terminal progress shared by indexing and the web server: a head line with one
//! spinner per running job below it. Without a terminal the bars stay hidden and
//! lines are printed as they happen.

use crate::engine::Usage;
use indicatif::{MultiProgress, ProgressBar, ProgressStyle};
use std::time::Duration;

pub fn fmt_duration(d: Duration) -> String {
    let s = d.as_secs();
    if s < 60 { format!("{s}s") } else { format!("{}m{:02}s", s / 60, s % 60) }
}

pub fn fmt_tokens(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1e6)
    } else if n >= 1_000 {
        format!("{}k", n / 1000)
    } else {
        n.to_string()
    }
}

/// `269k in (73% cached) / 13k out`
pub fn fmt_usage(input: u64, cached: u64, output: u64) -> String {
    let share = if input > 0 { format!(" ({}% cached)", cached * 100 / input) } else { String::new() };
    format!("{} in{share} / {} out", fmt_tokens(input), fmt_tokens(output))
}

/// `ctx 85k/475k (18%)`, or `ctx 85k` when the window is unknown.
fn fmt_context(u: &Usage) -> String {
    match u.context_window.filter(|w| *w > 0) {
        Some(w) => format!("ctx {}/{} ({}%)", fmt_tokens(u.context_tokens), fmt_tokens(w), u.context_tokens * 100 / w),
        None => format!("ctx {}", fmt_tokens(u.context_tokens)),
    }
}

pub struct Display {
    multi: MultiProgress,
    /// The top line; its template decides whether it is a bar or a status line.
    pub head: ProgressBar,
}

impl Display {
    pub fn new(head_template: &str) -> Display {
        let multi = MultiProgress::new();
        let head = multi.add(ProgressBar::new(1));
        head.set_style(ProgressStyle::with_template(head_template).expect("valid template").progress_chars("█▉▊▋▌▍▎▏ "));
        head.enable_steady_tick(Duration::from_millis(250));
        Display { multi, head }
    }

    /// A line above the bars (or plain output without a terminal).
    pub fn say(&self, line: String) {
        if self.multi.is_hidden() {
            println!("{line}");
        } else {
            let _ = self.multi.println(line);
        }
    }

    /// A spinner line named `name` for a job that starts now; without a terminal,
    /// `label` is printed instead.
    pub fn start(&self, name: &str, label: &str) -> ProgressBar {
        if self.multi.is_hidden() {
            println!("  → {label}");
        }
        let bar = self.multi.add(ProgressBar::new_spinner());
        bar.set_style(ProgressStyle::with_template("  {spinner:.green} {prefix:.bold} {elapsed} · {wide_msg}").expect("valid template"));
        bar.set_prefix(name.to_owned());
        bar.set_message("starting");
        bar.enable_steady_tick(Duration::from_millis(120));
        bar
    }

    pub fn clear(&self) {
        self.head.finish_and_clear();
        let _ = self.multi.clear();
    }
}

/// One running job's line: tool calls, context, tokens and the latest step.
#[derive(Default)]
pub struct JobLine {
    /// The engine turn running now (or last).
    pub usage: Usage,
    /// Tokens of the job's earlier turns: (input, cached input, output).
    earlier: (u64, u64, u64),
    calls: u32,
    last: String,
}

impl JobLine {
    /// Note a progress line from the engine.
    pub fn step(&mut self, text: &str) {
        if text.starts_with("$ ") {
            self.calls += 1;
        }
        if text.starts_with("$ ") || text.starts_with("› ") || text.starts_with("… ") {
            self.last = text.to_owned();
        }
    }

    /// Usage counts per turn; fewer requests than before means a new turn started.
    pub fn set_usage(&mut self, usage: Usage) {
        if usage.requests < self.usage.requests {
            self.earlier.0 += self.usage.input_tokens;
            self.earlier.1 += self.usage.cached_input_tokens;
            self.earlier.2 += self.usage.output_tokens;
        }
        self.usage = usage;
    }

    /// Tokens over all of the job's turns: (input, cached input, output).
    pub fn total(&self) -> (u64, u64, u64) {
        (
            self.earlier.0 + self.usage.input_tokens,
            self.earlier.1 + self.usage.cached_input_tokens,
            self.earlier.2 + self.usage.output_tokens,
        )
    }

    pub fn render(&self) -> String {
        let mut parts = vec![format!("{} calls", self.calls)];
        if self.usage.requests > 0 {
            parts.push(fmt_context(&self.usage));
            parts.push(fmt_usage(self.usage.input_tokens, self.usage.cached_input_tokens, self.usage.output_tokens));
        }
        if !self.last.is_empty() {
            parts.push(self.last.clone());
        }
        parts.join(" · ")
    }
}
