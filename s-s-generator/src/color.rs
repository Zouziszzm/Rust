/// Minimal ANSI colour helpers — no external crates needed.
/// Falls back gracefully when stdout/stderr is not a TTY (CI, pipes, etc.)

use std::sync::OnceLock;

fn use_color() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| {
        // Disable if NO_COLOR env var is set, or if the terminal doesn't support it
        std::env::var("NO_COLOR").is_err() && is_tty()
    })
}

#[cfg(unix)]
fn is_tty() -> bool {
    libc_isatty(2) != 0
}

#[cfg(unix)]
extern "C" {
    fn isatty(fd: i32) -> i32;
}

#[cfg(unix)]
fn libc_isatty(fd: i32) -> i32 {
    // Using a thin wrapper so the extern block is clean
    unsafe { isatty(fd) }
}

#[cfg(not(unix))]
fn is_tty() -> bool { false }

pub trait Paint: Sized + std::fmt::Display {
    fn colored(&self, code: &str) -> String {
        if use_color() {
            format!("\x1b[{}m{}\x1b[0m", code, self)
        } else {
            self.to_string()
        }
    }

    fn green(self) -> Painted<Self>   { Painted(self, "32") }
    fn cyan(self) -> Painted<Self>    { Painted(self, "36") }
    fn yellow(self) -> Painted<Self>  { Painted(self, "33") }
    fn red(self) -> Painted<Self>     { Painted(self, "31") }
    fn dimmed(self) -> Painted<Self>  { Painted(self, "2")  }
    fn bold(self) -> Painted<Self>    { Painted(self, "1")  }
}

pub struct Painted<T>(T, &'static str);

impl<T: std::fmt::Display> std::fmt::Display for Painted<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if use_color() {
            write!(f, "\x1b[{}m{}\x1b[0m", self.1, self.0)
        } else {
            write!(f, "{}", self.0)
        }
    }
}

impl<T: std::fmt::Display> Paint for Painted<T> {}

// Blanket impl for string slices and String
impl Paint for &str {}
impl Paint for String {}
