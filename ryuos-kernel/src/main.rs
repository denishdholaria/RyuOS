#![no_std]
#![no_main]

use core::panic::PanicInfo;

// Multiboot2 header
#[repr(C, align(8))]
struct Multiboot2Header {
    magic: u32,
    architecture: u32,
    header_length: u32,
    checksum: u32,
    end_tag_type: u16,
    end_tag_flags: u16,
    end_tag_size: u32,
}

#[used]
#[link_section = ".multiboot2"]
static MULTIBOOT2_HEADER: Multiboot2Header = Multiboot2Header {
    magic: 0xE85250D6,
    architecture: 0,
    header_length: core::mem::size_of::<Multiboot2Header>() as u32,
    checksum: 0x100000000u64.wrapping_sub(
        0xE85250D6u64 + 0 + core::mem::size_of::<Multiboot2Header>() as u64
    ) as u32,
    end_tag_type: 0,
    end_tag_flags: 0,
    end_tag_size: 8,
};

// VGA Colors
#[allow(dead_code)]
#[repr(u8)]
enum Color {
    Black = 0,
    Blue = 1,
    Green = 2,
    Cyan = 3,
    Red = 4,
    Magenta = 5,
    Brown = 6,
    LightGray = 7,
    DarkGray = 8,
    LightBlue = 9,
    LightGreen = 10,
    LightCyan = 11,
    LightRed = 12,
    Pink = 13,
    Yellow = 14,
    White = 15,
}

const VGA_WIDTH: usize = 80;
const VGA_HEIGHT: usize = 25;
const VGA_BUFFER: *mut u8 = 0xb8000 as *mut u8;

struct Writer {
    column: usize,
    row: usize,
    color: u8,
}

impl Writer {
    fn new() -> Self {
        Writer {
            column: 0,
            row: 0,
            color: Self::color_code(Color::White, Color::Black),
        }
    }

    fn color_code(fg: Color, bg: Color) -> u8 {
        (bg as u8) << 4 | (fg as u8)
    }

    fn clear_screen(&mut self) {
        for y in 0..VGA_HEIGHT {
            for x in 0..VGA_WIDTH {
                self.write_char_at(x, y, b' ', Self::color_code(Color::White, Color::Black));
            }
        }
    }

    fn write_char_at(&mut self, x: usize, y: usize, c: u8, color: u8) {
        if x < VGA_WIDTH && y < VGA_HEIGHT {
            let offset = (y * VGA_WIDTH + x) * 2;
            unsafe {
                *VGA_BUFFER.offset(offset as isize) = c;
                *VGA_BUFFER.offset(offset as isize + 1) = color;
            }
        }
    }

    fn write_string_at(&mut self, x: usize, y: usize, s: &[u8], color: u8) {
        for (i, &byte) in s.iter().enumerate() {
            self.write_char_at(x + i, y, byte, color);
        }
    }

    fn draw_box(&mut self, x: usize, y: usize, w: usize, h: usize, color: u8) {
        // Corners and edges
        self.write_char_at(x, y, 0xC9, color); // ╔
        self.write_char_at(x + w - 1, y, 0xBB, color); // ╗
        self.write_char_at(x, y + h - 1, 0xC8, color); // ╚
        self.write_char_at(x + w - 1, y + h - 1, 0xBC, color); // ╝

        for i in 1..w - 1 {
            self.write_char_at(x + i, y, 0xCD, color); // ═
            self.write_char_at(x + i, y + h - 1, 0xCD, color); // ═
        }

        for i in 1..h - 1 {
            self.write_char_at(x, y + i, 0xBA, color); // ║
            self.write_char_at(x + w - 1, y + i, 0xBA, color); // ║
        }
    }

    fn draw_progress_bar(&mut self, x: usize, y: usize, width: usize, percent: usize, color: u8) {
        self.write_char_at(x, y, b'[', color);
        self.write_char_at(x + width + 1, y, b']', color);

        let filled = (width * percent) / 100;
        for i in 0..width {
            let ch = if i < filled { 0xDB } else { 0xB0 }; // █ or ░
            self.write_char_at(x + 1 + i, y, ch, color);
        }
    }
}

fn delay(count: u32) {
    for _ in 0..count {
        unsafe { core::arch::asm!("nop") }
    }
}

/// Entry point for the RyuOS kernel
#[no_mangle]
pub extern "C" fn _start() -> ! {
    let mut writer = Writer::new();
    
    // Clear screen
    writer.clear_screen();

    let cyan = Writer::color_code(Color::LightCyan, Color::Black);
    let yellow = Writer::color_code(Color::Yellow, Color::Black);
    let green = Writer::color_code(Color::LightGreen, Color::Black);
    let white = Writer::color_code(Color::White, Color::Black);
    let gray = Writer::color_code(Color::LightGray, Color::Black);

    // Draw outer box
    writer.draw_box(0, 0, VGA_WIDTH, VGA_HEIGHT, cyan);

    // ASCII Art Logo
    let logo: [&[u8]; 6] = [
        b"    ____              ____  _____",
        b"   / __ \\__  ____  __/ __ \\/ ___/",
        b"  / /_/ / / / / / / / / / /\\__ \\ ",
        b" / _, _/ /_/ / /_/ / /_/ /___/ / ",
        b"/_/ |_|\\__, /\\__,_/\\____//____/  ",
        b"      /____/                     ",
    ];

    let logo_start_y = 2;
    let logo_start_x = (VGA_WIDTH - logo[0].len()) / 2;

    for (i, line) in logo.iter().enumerate() {
        writer.write_string_at(logo_start_x, logo_start_y + i, *line, cyan);
    }

    // Tagline
    let tagline: &[u8] = b"Rust-First OS for AI-Native Computing";
    writer.write_string_at((VGA_WIDTH - tagline.len()) / 2, logo_start_y + 7, tagline, yellow);

    // Version and Architecture
    let version: &[u8] = b"Version 0.1.0-alpha | 64-bit x86_64";
    writer.write_string_at((VGA_WIDTH - version.len()) / 2, logo_start_y + 8, version, gray);

    // System Information Section
    writer.write_string_at(3, 12, b"SYSTEM INFORMATION" as &[u8], green);
    writer.write_string_at(3, 13, b"=============================================" as &[u8], green);
    
    writer.write_string_at(5, 14, b"CPU Architecture:" as &[u8], white);
    writer.write_string_at(25, 14, b"x86_64 (64-bit)" as &[u8], cyan);

    writer.write_string_at(5, 15, b"Bootloader:" as &[u8], white);
    writer.write_string_at(25, 15, b"GRUB Multiboot2" as &[u8], cyan);

    writer.write_string_at(5, 16, b"Memory Model:" as &[u8], white);
    writer.write_string_at(25, 16, b"Flat, Identity Mapped" as &[u8], cyan);

    writer.write_string_at(5, 17, b"Build Date:" as &[u8], white);
    writer.write_string_at(25, 17, b"2025-11-23" as &[u8], cyan);

    // Boot Progress
    writer.write_string_at(3, 19, b"BOOT PROGRESS" as &[u8], green);
    writer.write_string_at(3, 20, b"=============================================" as &[u8], green);

    // Simulate boot stages
    let stages: [(&[u8], usize); 5] = [
        (b"Initializing VGA Display" as &[u8], 20),
        (b"Loading Kernel Modules" as &[u8], 40),
        (b"Setting up Memory" as &[u8], 60),
        (b"Configuring Interrupts" as &[u8], 80),
        (b"System Ready" as &[u8], 100),
    ];

    for (stage_name, percent) in stages.iter() {
        writer.write_string_at(5, 21, stage_name, white);
        writer.draw_progress_bar(5, 22, 50, *percent, green);
        
        // Delay to show progress
        delay(50_000_000);
    }

    // Success message
    writer.write_string_at(5, 21, b"Boot Complete!                    " as &[u8], green);
    
    // Footer
    let footer: &[u8] = b"Press Ctrl+A then X to exit QEMU | Jay Shri Ganeshay Namo Namah!";
    writer.write_string_at((VGA_WIDTH - footer.len()) / 2, VGA_HEIGHT - 2, footer, yellow);

    // Halt loop
    loop {
        unsafe { core::arch::asm!("hlt") }
    }
}

/// Panic handler
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    // Write PANIC in red
    let vga = 0xb8000 as *mut u8;
    let msg: &[u8] = b"KERNEL PANIC!";
    let color = (Color::Red as u8) << 4 | (Color::White as u8);
    
    unsafe {
        for (i, &byte) in msg.iter().enumerate() {
            *vga.offset(i as isize * 2) = byte;
            *vga.offset(i as isize * 2 + 1) = color;
        }
    }

    loop {
        unsafe { core::arch::asm!("hlt") }
    }
}
