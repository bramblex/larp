//! Shared plumbing for every larp crate and tool.
//!
//! * [`agility`]: Direct3D 12 runtimes, the Agility SDK's and Windows' own,
//!   and the one a test program that makes devices runs on.
//! * [`commit`]: Windows' commit limit: refusals recorded for the crash
//!   report, and the messages that say them.
//! * [`config`]: where the user's files live (never inside the repository).
//! * [`policy`]: the runtime half of rule #1, refusing to write
//!   game-derived data into the source tree.
//! * [`logging`]: one tracing setup for all binaries.
//! * [`out`]: console lines that do not panic when they cannot be written.
//! * [`runinfo`]: facts about the run that the log's summaries repeat.
//! * [`upscale`]: the render size while an upscaler answers, on the title's grid.
//! * [`wine`]: whether the process runs under Wine.

pub mod agility;
pub mod commit;
pub mod config;
pub mod i18n;
pub mod logging;
pub mod out;
pub mod pad;
#[cfg(test)]
mod placeholders;
pub mod policy;
pub mod runinfo;
pub mod switch;
pub mod upscale;
pub mod wine;

pub use config::Config;
pub use policy::{PolicyError, ensure_outside_repo};

/// Native ultrawide output selected and verified by the runner before GPU startup.
pub static NATIVE_OUTPUT: std::sync::OnceLock<(u32, u32)> = std::sync::OnceLock::new();

static PHONE_HIJACK_START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
static PHONE_HIJACK_UNTIL_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static PHONE_ENTER_PREEMPT_UNTIL_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static PHONE_RT_ACTIVE_UNTIL_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static PHONE_HUB_READY_UNTIL_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn phone_hijack_now_ms() -> u64 {
    PHONE_HIJACK_START.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64
}

/// Extends or clears the in-game phone input hijack lease (auto-expires after `lease_ms`
/// if the phone Render Target stops rendering, preventing stuck controls).
pub fn set_phone_input_hijack(active: bool, lease_ms: u64) {
    let until = if active { phone_hijack_now_ms().saturating_add(lease_ms) } else { 0 };
    PHONE_HIJACK_UNTIL_MS.store(until, std::sync::atomic::Ordering::Relaxed);
    if active {
        PHONE_ENTER_PREEMPT_UNTIL_MS.store(0, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Grants a short pre-emptive hijack lease on the 0th frame of the Phone Hub enter key
/// (`R3` / `H`) so that pressing enter never leaks into the game before the first SHM frame arrives.
pub fn set_phone_enter_preempt(lease_ms: u64) {
    let until = if lease_ms > 0 { phone_hijack_now_ms().saturating_add(lease_ms) } else { 0 };
    PHONE_ENTER_PREEMPT_UNTIL_MS.store(until, std::sync::atomic::Ordering::Relaxed);
}

/// Marks the in-game phone Render Target as actively rendering for `lease_ms`.
pub fn set_phone_rt_active(lease_ms: u64) {
    let until = if lease_ms > 0 { phone_hijack_now_ms().saturating_add(lease_ms) } else { 0 };
    PHONE_RT_ACTIVE_UNTIL_MS.store(until, std::sync::atomic::Ordering::Relaxed);
}

/// Marks an external Phone Hub host as alive and ready to accept the enter key.
pub fn set_phone_hub_ready(ready: bool, lease_ms: u64) {
    let until = if ready { phone_hijack_now_ms().saturating_add(lease_ms) } else { 0 };
    PHONE_HUB_READY_UNTIL_MS.store(until, std::sync::atomic::Ordering::Relaxed);
}

/// Returns true while the in-game phone Render Target is actively rendering.
pub fn phone_rt_active() -> bool {
    let until = PHONE_RT_ACTIVE_UNTIL_MS.load(std::sync::atomic::Ordering::Relaxed);
    until != 0 && phone_hijack_now_ms() < until
}

/// Returns true while an external Phone Hub host is alive and waiting for entry.
pub fn phone_hub_ready() -> bool {
    let until = PHONE_HUB_READY_UNTIL_MS.load(std::sync::atomic::Ordering::Relaxed);
    until != 0 && phone_hijack_now_ms() < until
}

/// Returns true while the in-game phone app requests exclusive phone key/button input.
pub fn phone_input_hijacked() -> bool {
    let now = phone_hijack_now_ms();
    let until = PHONE_HIJACK_UNTIL_MS.load(std::sync::atomic::Ordering::Relaxed);
    if until != 0 && now < until {
        return true;
    }
    let preempt = PHONE_ENTER_PREEMPT_UNTIL_MS.load(std::sync::atomic::Ordering::Relaxed);
    preempt != 0 && now < preempt
}
