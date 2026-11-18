//! Static build info for Vray 6 Maya.

pub const BUILD_VERSION: &str  = "v1.7.22";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "d0a734925fe4";
pub const BUILD_TIMESTAMP: u64 = 1716394185;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Vray 6 Maya", BUILD_VERSION, BUILD_CHANNEL)
}
