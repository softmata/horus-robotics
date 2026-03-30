//! # HORUS Robotics Messages
//!
//! Standard robotics message types for the HORUS middleware.
//! Sensor, control, navigation, perception, vision, force, and input types.
//!
//! ```rust,ignore
//! use horus_robotics::prelude::*;
//! ```

pub mod messages;
pub mod convention;
pub mod sim_services;

#[cfg(feature = "softmata-compat")]
pub mod compat;

pub mod prelude;

// Re-export all message types at crate root
pub use messages::*;

/// Get current timestamp in nanoseconds since UNIX epoch.
pub fn timestamp_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64
}
