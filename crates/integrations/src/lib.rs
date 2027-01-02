#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]
#![doc = include_str!("../README.md")]

#[cfg(feature = "bashkit")]
pub mod bashkit;
#[cfg(feature = "boxd")]
pub mod boxd;
#[cfg(feature = "brave-search")]
pub mod brave_search;
#[cfg(feature = "browserless")]
pub mod browserless;
#[cfg(any(feature = "slack-channel", feature = "discord-channel"))]
pub mod channelkit_bridge;
#[cfg(feature = "slack-channel")]
pub mod channelkit_ui;
#[cfg(feature = "cursor")]
pub mod cursor;
#[cfg(feature = "daytona")]
pub mod daytona;
#[cfg(feature = "discord-channel")]
pub mod discord_channel;
#[cfg(feature = "duckduckgo")]
pub mod duckduckgo;
#[cfg(feature = "e2b")]
pub mod e2b;
#[cfg(feature = "filesystem")]
pub mod filesystem;
#[cfg(feature = "github")]
pub mod github;
#[cfg(feature = "image-generation")]
pub mod image_generation;
#[cfg(feature = "kubernetes-sandbox")]
pub mod kubernetes_sandbox;
#[cfg(feature = "modal")]
pub mod modal;
#[cfg(feature = "openai-decisions")]
pub mod openai_decisions;
#[cfg(feature = "openrouter")]
pub mod openrouter;
#[cfg(feature = "parallel")]
pub mod parallel;
#[cfg(feature = "sandbox-guest")]
pub mod sandbox_guest;
#[cfg(feature = "slack-channel")]
pub mod slack_channel;
#[cfg(feature = "typesafe")]
pub mod typesafe;
#[cfg(feature = "video-generation")]
pub mod video_generation;
#[cfg(feature = "web-fetch")]
pub mod web_fetch;
#[cfg(feature = "web-search")]
pub mod web_search;
#[cfg(feature = "webhook-channel")]
pub mod webhook_channel;
#[cfg(any(feature = "e2b", feature = "kubernetes-sandbox"))]
pub mod x11_desktop;

#[cfg(any(feature = "modal", feature = "boxd"))]
mod grpc_transport;

#[cfg(all(test, any(feature = "bashkit", feature = "web-fetch")))]
mod credential_test_support;

/// Standard Webhooks signing and verification.
#[cfg(feature = "event-webhooks")]
pub mod standard_webhooks;

#[cfg(feature = "monty")]
pub mod monty;

#[cfg(any(feature = "bashkit", feature = "monty"))]
mod code_mode_timeline;

/// Validate a normalized absolute sandbox path (leading `/`, not root, no trailing `/` or dot segments).
#[cfg(any(feature = "boxd", feature = "modal", feature = "kubernetes-sandbox"))]
pub(crate) fn is_normalized_absolute_path(path: &str) -> bool {
    path.starts_with('/')
        && path != "/"
        && !path.ends_with('/')
        && !path.contains("//")
        && !path.split('/').any(|part| matches!(part, "." | ".."))
}

/// Percent-encode a string for URL query parameters (RFC 3986 unreserved chars pass through).
#[cfg(any(feature = "brave-search", feature = "daytona", feature = "duckduckgo"))]
pub(crate) fn percent_encode(input: &str) -> String {
    let mut result = String::with_capacity(input.len() * 2);
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                result.push(byte as char);
            }
            _ => {
                result.push('%');
                result.push_str(&format!("{byte:02X}"));
            }
        }
    }
    result
}

#[cfg(all(
    test,
    any(feature = "brave-search", feature = "daytona", feature = "duckduckgo")
))]
#[test]
fn query_values_preserve_unreserved_bytes_and_escape_utf8_and_delimiters() {
    assert_eq!(
        percent_encode("AZaz09-._~ /+&?=%é"),
        "AZaz09-._~%20%2F%2B%26%3F%3D%25%C3%A9"
    );
}
