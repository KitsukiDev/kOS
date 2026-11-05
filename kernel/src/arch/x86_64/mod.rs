//! x86_64 support.

use core::arch::asm;

/// Stops the current CPU for good.
pub fn halt() -> ! {
    loop {
        // SAFETY: `cli` and `hlt` only disable interrupts and pause the
        // current CPU; they touch neither memory nor the stack.
        unsafe { asm!("cli", "hlt", options(nomem, nostack)) };
    }
}
