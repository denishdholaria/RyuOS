#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(ryuos_kernel::test_runner)]
#![reexport_test_harness_main = "test_main"]

use core::panic::PanicInfo;
use ryuos_kernel::{println, serial_println};

/// Entry point for the RyuOS kernel.
/// 
/// This is called by the bootloader after basic hardware initialization.
/// The bootloader has already:
/// - Set up identity mapping for the kernel
/// - Enabled paging
/// - Loaded the kernel into memory
#[no_mangle]
pub extern "C" fn _start(boot_info: &'static mut bootloader_api::BootInfo) -> ! {
    use ryuos_kernel::memory;
    
    // Initialize kernel subsystems
    ryuos_kernel::init();
    
    // Display boot banner
    println!("╔══════════════════════════════════════╗");
    println!("║      Welcome to RyuOS v0.1.0         ║");
    println!("║  Rust-first OS for AI-Native Era    ║");
    println!("╚══════════════════════════════════════╝");
    println!();
    
    serial_println!("[INFO] RyuOS kernel initializing...");
    serial_println!("[INFO] Boot info address: {:p}", boot_info);
    
    // Initialize memory subsystem
    let phys_mem_offset = boot_info.physical_memory_offset.into_option()
        .expect("Physical memory offset not provided");
    let mut mapper = unsafe { memory::init(phys_mem_offset) };
    let mut frame_allocator = unsafe {
        memory::BootInfoFrameAllocator::init(&boot_info.memory_regions)
    };
    
    serial_println!("[INFO] Memory subsystem initialized");
    
    // Initialize heap allocator
    ryuos_kernel::allocator::init_heap(&mut mapper, &mut frame_allocator)
        .expect("Heap initialization failed");
    
    serial_println!("[INFO] Heap allocator initialized");
    
    // Print system information
    print_system_info(boot_info);
    
    #[cfg(test)]
    test_main();
    
    // Main kernel loop
    println!("\n[INFO] RyuOS kernel ready. Entering idle loop...");
    serial_println!("[INFO] Kernel initialization complete");
    
    // TODO: Start init process (initd) when userspace is implemented
    
    ryuos_kernel::hlt_loop();
}

/// Prints system information from boot info
fn print_system_info(boot_info: &bootloader_api::BootInfo) {
    println!("\n=== System Information ===");
    
    // Memory regions
    let total_memory: u64 = boot_info.memory_regions
        .iter()
        .map(|r| r.end - r.start)
        .sum();
    
    println!("Total Memory: {} KB", total_memory / 1024);
    println!("Memory Regions: {}", boot_info.memory_regions.len());
    
    // Framebuffer info (if present)
    if let Some(framebuffer) = boot_info.framebuffer.as_ref() {
        println!("Framebuffer: {}x{} @ {:?}", 
            framebuffer.info().width,
            framebuffer.info().height,
            framebuffer.info().pixel_format
        );
    }
    
    println!("==========================\n");
}

/// Panic handler for non-test builds
#[cfg(not(test))]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("\n{}", info);
    serial_println!("\n[PANIC] {}", info);
    ryuos_kernel::hlt_loop();
}

/// Panic handler for test builds
#[cfg(test)]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    ryuos_kernel::test_panic_handler(info)
}
