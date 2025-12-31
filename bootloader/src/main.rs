#![no_main]
#![no_std]
#![feature(cfg_select)]

use core::{
    fmt::{self, Write},
    panic::PanicInfo,
    time::Duration,
};

use uefi::{boot, prelude::*, print};

// Centralized configuration.
struct Config;

impl Config {
    // Automatically set level to 'Trace' in debug mode
    // and 'Info' in release mode
    #[cfg(debug_assertions)]
    pub const LOG_LEVEL: log::LevelFilter = log::LevelFilter::Trace;

    #[cfg(not(debug_assertions))]
    pub const LOG_LEVEL: log::LevelFilter = log::LevelFilter::Info;
}

// Implement writing bytes to Serial
struct SerialWriter;

// TODO: Look into concurrency regarding (where priting could become shuffled)
// not really sure how applicable in bootloader
impl fmt::Write for SerialWriter {
    cfg_select! {
      target_arch = "x86_64" => {
        fn write_str(&mut self, s: &str) -> fmt::Result {
          use x86_64::instructions::port::{PortReadOnly, PortWriteOnly};

          // Constants for Ports
          const COM1_PORT: u16 = 0x3F8;
          const QEMU_PORT: u16 = 0xE9;
          const LSR_OFFSET: u16 = 5;        // Line Status Register
          const LSR_THRE: u8 = 1 << 5;      // Bit 5: THRE Empty

          let send_byte = |byte: u8| {
            if cfg!(feature = "qemu") {
              // QEMU DebugCon
              // Simple fire-and-forget write
              unsafe { PortWriteOnly::<u8>::new(QEMU_PORT).write(byte); }
            } else {
              // Real COM1 Serial
              // Must wait for the hardware buffer to be empty
              // TODO: Find out if making a new port for each byte is ok
              let mut data_port = PortWriteOnly::<u8>::new(COM1_PORT);
              let mut status_port = PortReadOnly::<u8>::new(COM1_PORT + LSR_OFFSET);

              unsafe {
                while (status_port.read() & LSR_THRE) == 0 {
                  core::hint::spin_loop();
                }
                data_port.write(byte);
              }
            }
          };

          for byte in s.bytes() {
            send_byte(byte);
          }

          Ok(())
        }
      }

      // Explicit compiler error for any other architecture
      _ => {
        fn write_str(&mut self, _s: &str) -> fmt::Result {
          compile_error!(concat!(
            "Serial output is not implemented for the current target architecture",
            "\nFix: Add a new case to the cfg_select! block which implements it."
          ));
          Ok(())
        }
      }
    }
}

// Helper to get CPU cycle count
fn get_timestamp() -> u64 {
    cfg_select! {
      target_arch = "x86_64" => {
        // Read the Time Stamp Counter (TSC)
        unsafe { core::arch::x86_64::_rdtsc() }
      }
      _ => {
        compile_error!(concat!(
          "Retrieving timestamp from CPU has not been implemented for current architecture",
          "\nFix: figure out and implement the equivalent of getting cycle/time counter"
        ));
        0
      }
    }
}

// Implement logging to allow for log::info! and log::error!
struct Logger;
impl log::Log for Logger {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        metadata.level() <= Config::LOG_LEVEL
    }

    fn log(&self, record: &log::Record) {
        if self.enabled(record.metadata()) {
            let _ = writeln!(
                SerialWriter,
                "[{:>16}] [{:<5}] [{:<14}] ({:>16}:{:<3}) {}",
                get_timestamp(),
                record.level(),
                record.target(),
                record.file().unwrap_or("<unknown file>"),
                record.line().unwrap_or_default(),
                record.args()
            );
        }
    }

    fn flush(&self) {
        // NOTE: Serial ports do not have software-managed buffers that require flushing.
        // intentionally left empty.
    }
}

// The static logger instance
static LOGGER: Logger = Logger;

// Implement panic handler
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    let _ = writeln!(SerialWriter, "\n!!! PANIC !!!\n{}", info);

    // WARN: Might not be ideal to use print! to write to stdout while panicking
    print!("\n!!!PANIC!!!\n{}", info);

    loop {
        cfg_select! {
          target_arch = "x86_64" => {
            x86_64::instructions::hlt();
          }
          _ => {
            compile_error!(concat!(
              "Halting the CPU for when a panic happens has not been implemented for current target architecture",
              "\nFix: Find and add the instruction to achieve the equivalent"
            ));
          }
        }
    }
}

#[entry]
fn main() -> Status {
    log::set_logger(&LOGGER).expect("Failed to set logger");
    log::set_max_level(Config::LOG_LEVEL);

    system::with_stdout(|stdout| {
        stdout.clear().expect("Failed to clear screen");
    });

    log::info!("Hello from the Serial Port!");

    print!("Hello, World");
    boot::stall(Duration::from_secs(10));
    Status::SUCCESS
}
