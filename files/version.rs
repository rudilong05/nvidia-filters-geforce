//! Static build info for Nvidia Filters Geforce.

pub const BUILD_VERSION: &str  = "v1.6.25";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "f0a637a67dd1";
pub const BUILD_TIMESTAMP: u64 = 1780990868;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Nvidia Filters Geforce", BUILD_VERSION, BUILD_CHANNEL)
}
