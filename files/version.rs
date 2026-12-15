//! Static build info for 8Dio Agitato Legato.

pub const BUILD_VERSION: &str  = "v1.1.1";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "14e7f12157a2";
pub const BUILD_TIMESTAMP: u64 = 1765497143;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "8Dio Agitato Legato", BUILD_VERSION, BUILD_CHANNEL)
}
