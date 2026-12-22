//! Opt-in startup tracing.
//!
//! No files, threads, timers, or background tasks are created by default.
//! Set SAIFCORD_STARTUP_TRACE=1 to print startup milestones to stderr.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use std::time::Instant;

static ENABLED: OnceLock<bool> = OnceLock::new();
static STARTED_AT: OnceLock<Instant> = OnceLock::new();
static FIRST_RENDER_RECORDED: AtomicBool = AtomicBool::new(false);

pub fn begin() {
    let enabled = *ENABLED.get_or_init(|| {
        std::env::var_os("SAIFCORD_STARTUP_TRACE")
            .is_some_and(|value| value == "1")
    });

    if enabled {
        let _ = STARTED_AT.set(Instant::now());
        mark("process_start");
    }
}

pub fn mark_first_render() {
    if FIRST_RENDER_RECORDED.swap(true, Ordering::Relaxed) {
        return;
    }

    mark("first_render");
}

pub fn mark(stage: &'static str) {
    if !*ENABLED.get_or_init(|| false) {
        return;
    }

    let Some(started_at) = STARTED_AT.get() else {
        return;
    };

    eprintln!(
        "[SaifCord startup] {stage}: {:.3} ms",
        started_at.elapsed().as_secs_f64() * 1_000.0
    );
}
