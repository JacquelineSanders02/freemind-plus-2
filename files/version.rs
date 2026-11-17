//! Static build info for Freemind Plus 2.

pub const BUILD_VERSION: &str  = "v2.2.23";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "792a71fb7219";
pub const BUILD_TIMESTAMP: u64 = 1788868439;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Freemind Plus 2", BUILD_VERSION, BUILD_CHANNEL)
}
