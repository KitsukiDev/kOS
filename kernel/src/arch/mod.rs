//! Architecture-specific code. Only this module may contain inline assembly.

#[cfg(target_arch = "x86_64")]
mod x86_64;

#[cfg(target_arch = "x86_64")]
pub use x86_64::halt;
