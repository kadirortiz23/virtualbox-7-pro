//! Static build info for Virtualbox 7 Pro.

pub const BUILD_VERSION: &str  = "v4.8.23";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "a36ce9ca110c";
pub const BUILD_TIMESTAMP: u64 = 1753382011;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Virtualbox 7 Pro", BUILD_VERSION, BUILD_CHANNEL)
}
