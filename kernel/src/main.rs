#![no_std]
#![no_main]

mod arch;
mod limine;

use core::panic::PanicInfo;

#[unsafe(no_mangle)]
extern "C" fn kmain() -> ! {
    if !limine::base_revision_supported() {
        arch::halt();
    }
    arch::halt();
}

#[panic_handler]
fn kpanic(_info: &PanicInfo) -> ! {
    arch::halt();
}
