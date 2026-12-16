#![no_std]
#![no_main]
#![feature(c_variadic_experimental_arch)]

use core::fmt::Write;
use core::sync::atomic::{AtomicU32, Ordering};

static ATOMIC_CHECK: AtomicU32 = AtomicU32::new(100);

extern "C" {
    fn putchar(ch: i32);
    fn _exit(code: i32) -> !;
}

#[derive(Copy, Clone, PartialEq, Debug)]
#[repr(C)]
pub struct TwoU8s {
    one: u8,
    two: u8,
}

unsafe extern "C" {
    safe fn rust_dbg_extern_identity_TwoU8s(v: TwoU8s) -> TwoU8s;
    safe fn rust_dbg_extern_return_TwoU8s() -> TwoU8s;
    safe fn rust_dbg_varg_test(count: core::ffi::c_uint, ...) -> core::ffi::c_uint;
    safe fn rust_dbg_use_vargs(f: VargFn) -> core::ffi::c_uint;
}

type VargFn = unsafe extern "C" fn(count: core::ffi::c_uint, ...) -> core::ffi::c_uint;

/// Represents the standard-output available in tsim.
///
/// Uses the `putchar` C function to print text.
struct Console;

impl core::fmt::Write for Console {
    fn write_str(&mut self, message: &str) -> core::fmt::Result {
        for b in message.bytes() {
            unsafe {
                putchar(b as i32);
            }
        }
        Ok(())
    }
}

/// A C-shim which libc knows how to call on start-up.
///
/// Just jumps to [`rust_main`].
#[no_mangle]
pub extern "C" fn main() -> i32 {
    if let Err(e) = rust_main() {
        panic!("Main returned {:?}", e);
    } else {
        0
    }
}

/// The main function for our Rust program
fn rust_main() -> Result<(), core::fmt::Error> {
    let mut console = Console;
    writeln!(console, "Hello, this is Rust!")?;
    writeln!(console, "Atomic was {}", ATOMIC_CHECK.fetch_add(1, Ordering::Relaxed))?;
    writeln!(console, "Atomic was {}", ATOMIC_CHECK.fetch_add(1, Ordering::Relaxed))?;
    writeln!(console, "Atomic was {}", ATOMIC_CHECK.fetch_add(1, Ordering::Relaxed))?;

    write!(console, "    ")?;
    for y in 0..10 {
        write!(console, "{:2} ", y)?;
    }
    writeln!(console)?;
    for x in 0..10 {
        write!(console, "{:2}: ", x)?;
        for y in 0..10 {
            write!(console, "{:2} ", x * y)?;
        }
        writeln!(console)?;
    }

    let x = TwoU8s { one: 22, two: 23 };
    let y = rust_dbg_extern_identity_TwoU8s(x);
    assert_eq!(x, y);
    let x = TwoU8s { one: 10, two: 20 };
    let y = rust_dbg_extern_return_TwoU8s();
    assert_eq!(x, y);

    let total = rust_dbg_varg_test(3, 100, 200, 300);
    writeln!(console, "Sum of 100, 200 and 300 is {total}")?;
    assert_eq!(total, 600);

    let total = rust_dbg_use_vargs(rust_dbg_varg_test);
    writeln!(console, "Sum of 1000, 2000 and 3000 is {total}")?;
    assert_eq!(total, 6000);

    let total = rust_dbg_use_vargs(vargs_sample);
    writeln!(console, "Sum of 1000, 2000 and 3000 is {total}")?;
    assert_eq!(total, 6000);

    panic!("I am a panic");
}

unsafe extern "C" fn vargs_sample(count: core::ffi::c_uint, args: ...) -> core::ffi::c_uint {
    unsafe { vvargs_sample(count, args) }
}

unsafe extern "C" fn vvargs_sample(
    count: core::ffi::c_uint,
    mut args: core::ffi::VaList<'_>,
) -> core::ffi::c_uint {
    let mut sum = 0;
    for _ in 0..count {
        sum += unsafe { args.next_arg::<core::ffi::c_uint>() };
    }
    sum
}

/// Called when a panic occurs.
#[panic_handler]
fn panic(panic: &core::panic::PanicInfo) -> ! {
    let mut console = Console;
    let _ = writeln!(console, "PANIC: {:?}", panic);
    unsafe {
        _exit(1);
    }
}

// End of file
