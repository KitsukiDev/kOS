#![no_std]
#![no_main]

mod limine;

use core::panic::PanicInfo;

#[unsafe(no_mangle)]
extern "C" fn kmain() -> ! {
    if !limine::base_revision_supported() {
        loop {}
    }
    loop {}
}

#[panic_handler]
fn kpanic(_info: &PanicInfo) -> ! {
    loop {}
}
