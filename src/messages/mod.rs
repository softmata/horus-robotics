// Robotics message types for the HORUS middleware
//
// Sensor, control, navigation, perception, vision, force, input,
// and simulation message types for robotic systems.

/// Implement Pod, Zeroable, and PodMessage for a `#[repr(C)]` message type.
macro_rules! impl_pod_message {
    ($($ty:ty),+ $(,)?) => {
        $(
            unsafe impl horus_core::bytemuck::Pod for $ty {}
            unsafe impl horus_core::bytemuck::Zeroable for $ty {}
            unsafe impl horus_core::communication::PodMessage for $ty {}
        )+
    };
}
pub(crate) use impl_pod_message;

/// Generate `with_frame_id` builder method for types with a `frame_id: [u8; 32]` field.
macro_rules! impl_with_frame_id {
    () => {
        pub fn with_frame_id(mut self, frame_id: &str) -> Self {
            let bytes = frame_id.as_bytes();
            let len = bytes.len().min(31);
            self.frame_id[..len].copy_from_slice(&bytes[..len]);
            self.frame_id[len..].fill(0);
            self
        }
    };
}
pub(crate) use impl_with_frame_id;

/// Generate class_name() and set_class_name() methods.
macro_rules! impl_class_name_field {
    () => {
        pub fn class_name(&self) -> &str {
            let len = self.class_name.iter().position(|&b| b == 0).unwrap_or(32);
            std::str::from_utf8(&self.class_name[..len]).unwrap_or("")
        }

        pub fn set_class_name(&mut self, name: &str) {
            let bytes = name.as_bytes();
            let len = bytes.len().min(31);
            self.class_name = [0u8; 32];
            self.class_name[..len].copy_from_slice(&bytes[..len]);
        }
    };
}
pub(crate) use impl_class_name_field;

// Message modules
pub mod sensor;
pub mod control;
pub mod cmd_vel;
pub mod navigation;
pub mod detection;
pub mod landmark;
pub mod segmentation;
pub mod tracking;
pub mod perception;
pub mod vision;
pub mod force;
pub mod joystick_msg;
pub mod keyboard_input_msg;
pub mod audio;
pub mod simulation;

// Re-export all types
pub use sensor::*;
pub use control::*;
pub use cmd_vel::CmdVel;
pub use navigation::*;
pub use detection::*;
pub use landmark::*;
pub use segmentation::*;
pub use tracking::*;
pub use perception::*;
pub use vision::*;
pub use force::*;
pub use joystick_msg::JoystickInput;
pub use keyboard_input_msg::KeyboardInput;
pub use audio::*;
