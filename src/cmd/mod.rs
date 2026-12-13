pub mod check;
pub mod completion;
pub mod hello;
pub mod resolve;
pub mod run;
pub mod show;

/// Answered.
pub const EXIT_OK: u8 = 0;
/// Hard error.
pub const EXIT_ERROR: u8 = 1;
