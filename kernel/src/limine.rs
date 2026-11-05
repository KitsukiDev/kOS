//! Requests sent to the Limine bootloader.
//! Reference: limine-protocol, PROTOCOL.md and include/limine.h.

/// Start marker: Limine only looks for requests after it.
#[used]
#[unsafe(link_section = ".limine_requests_start")]
static REQUESTS_START_MARKER: [u64; 4] = [
    0xf6b8f4b39de7d1ae,
    0xfab91a6940fcb9cf,
    0x785c6ed015d3e316,
    0x181e920a7852b9d9
];

/// Requested base revision: 6. Limine sets the third element to 0
/// if it supports it.
#[used]
#[unsafe(link_section = ".limine_requests")]
static mut BASE_REVISION: [u64; 3] = [0xf9562b2d5c95a6c8, 0x6a7b384944536bdc, 6];

/// End marker: Limine stops looking for requests after it.
#[used]
#[unsafe(link_section = ".limine_requests_end")]
static REQUESTS_END_MARKER: [u64; 2] = [
    0xadc0e0531bb10d03,
    0x9572709f31764c62
];

/// Returns whether Limine accepted the requested base revision.
pub fn base_revision_supported() -> bool {
    let third = (&raw const BASE_REVISION).cast::<u64>().wrapping_add(2);
    // SAFETY: `third` points to the third element of `BASE_REVISION`,
    // a static that is valid for the whole execution and 8-byte aligned.
    let value = unsafe { third.read_volatile() };
    value == 0
}