#![no_std]
#![no_main]

use core::panic::PanicInfo;

// UART address for QEMU virt machine
const UART_BASE: usize = 0x10000000;

fn uart_put(c: u8) {
    let uart = UART_BASE as *mut u8;
    unsafe {
        uart.write_volatile(c);
    }
}

fn uart_print(s: &str) {
    for b in s.bytes() {
        uart_put(b);
    }
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    uart_print("Hi\n");
    loop {}
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}
