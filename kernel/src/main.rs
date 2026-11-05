#![no_std]
#![no_main]

use core::panic::PanicInfo;

#[unsafe(no_mangle)]
extern "C" fn kmain() -> ! {
    loop {}
}

#[panic_handler]
fn kpanic(_info: &PanicInfo) -> ! {
    loop {}
}
