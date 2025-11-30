#![no_std]
#![no_main]
#![feature(abi_x86_interrupt)]

use core::panic::PanicInfo;
use core::fmt::Write;
use spin::Mutex;
use lazy_static::lazy_static;

// Include interrupt and keyboard modules
mod interrupts;
mod keyboard;

// Global input buffer for keyboard characters
lazy_static! {
    static ref INPUT_BUFFER: Mutex<InputBuffer> = Mutex::new(InputBuffer::new());
}

struct InputBuffer {
    buffer: [char; 256],
    read_pos: usize,
    write_pos: usize,
}

impl InputBuffer {
    const fn new() -> Self {
        InputBuffer {
            buffer: ['\0'; 256],
            read_pos: 0,
            write_pos: 0,
        }
    }
    
    fn push(&mut self, ch: char) {
        let next_pos = (self.write_pos + 1) % self.buffer.len();
        if next_pos != self.read_pos {
            self.buffer[self.write_pos] = ch;
            self.write_pos = next_pos;
        }
    }
    
    fn pop(&mut self) -> Option<char> {
        if self.read_pos == self.write_pos {
            None
        } else {
            let ch = self.buffer[self.read_pos];
            self.read_pos = (self.read_pos + 1) % self.buffer.len();
            Some(ch)
        }
    }
}

/// Push a character to the input buffer (called from interrupt handler)
pub fn push_input_char(ch: char) {
    INPUT_BUFFER.lock().push(ch);
}

/// Pop a character from the input buffer (called from main loop)
fn pop_input_char() -> Option<char> {
    INPUT_BUFFER.lock().pop()
}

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
        self.column = 0;
        self.row = 0;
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
            if x + i < VGA_WIDTH {
                self.write_char_at(x + i, y, byte, color);
            }
        }
    }

    fn write_byte(&mut self, byte: u8) {
        match byte {
            b'\n' => self.new_line(),
            b'\x08' => self.backspace(),  // Backspace
            byte => {
                if self.column >= VGA_WIDTH {
                    self.new_line();
                }
                
                self.write_char_at(self.column, self.row, byte, self.color);
                self.column += 1;
            }
        }
    }

    fn write_str(&mut self, s: &str) {
        for byte in s.bytes() {
            self.write_byte(byte);
        }
    }

    fn backspace(&mut self) {
        if self.column > 0 {
            self.column -= 1;
            self.write_char_at(self.column, self.row, b' ', self.color);
        }
    }

    fn new_line(&mut self) {
        self.column = 0;
        if self.row < VGA_HEIGHT - 1 {
            self.row += 1;
        } else {
            self.scroll();
        }
    }

    fn scroll(&mut self) {
        // Move all lines up by one
        for y in 1..VGA_HEIGHT {
            for x in 0..VGA_WIDTH {
                let offset_src = (y * VGA_WIDTH + x) * 2;
                let offset_dst = ((y - 1) * VGA_WIDTH + x) * 2;
                unsafe {
                    let ch = *VGA_BUFFER.offset(offset_src as isize);
                    let color = *VGA_BUFFER.offset(offset_src as isize + 1);
                    *VGA_BUFFER.offset(offset_dst as isize) = ch;
                    *VGA_BUFFER.offset(offset_dst as isize + 1) = color;
                }
            }
        }
        
        // Clear last line
        for x in 0..VGA_WIDTH {
            self.write_char_at(x, VGA_HEIGHT - 1, b' ', self.color);
        }
    }

    fn set_color(&mut self, fg: Color, bg: Color) {
        self.color = Self::color_code(fg, bg);
    }
}

impl Write for Writer {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        Writer::write_str(self, s);
        Ok(())
    }
}

static mut WRITER: Writer = Writer {
    column: 0,
    row: 0,
    color: 0x0F,
};

// Simple shell
struct Shell {
    input_buffer: [u8; 256],
    cursor: usize,
}

impl Shell {
    fn new() -> Self {
        Shell {
            input_buffer: [0; 256],
            cursor: 0,
        }
    }

    fn print_prompt(&self) {
        unsafe {
            WRITER.set_color(Color::LightGreen, Color::Black);
            write!(WRITER, "RyuOS> ").ok();
            WRITER.set_color(Color::White, Color::Black);
        }
    }

    fn handle_char(&mut self, ch: char) {
        unsafe {
            match ch {
                '\n' => {
                    WRITER.write_byte(b'\n');
                    self.execute_command();
                    self.cursor = 0;
                    self.print_prompt();
                }
                '\x08' => {  // Backspace
                    if self.cursor > 0 {
                        self.cursor -= 1;
                        WRITER.backspace();
                    }
                }
                '\t' => {  // Tab - ignore for now
                }
                '\x1B' => {  // Escape - ignore
                }
                ch if ch.is_ascii() && !ch.is_control() => {
                    if self.cursor < self.input_buffer.len() - 1 {
                        self.input_buffer[self.cursor] = ch as u8;
                        self.cursor += 1;
                        WRITER.write_byte(ch as u8);
                    }
                }
                _ => {}
            }
        }
    }

    fn execute_command(&mut self) {
        let cmd = core::str::from_utf8(&self.input_buffer[..self.cursor])
            .unwrap_or("")
            .trim();

        unsafe {
            match cmd {
                "" => {},  // Empty command
                "help" => self.cmd_help(),
                "clear" => self.cmd_clear(),
                "info" => self.cmd_info(),
                "reboot" => self.cmd_reboot(),
                _ if cmd.starts_with("echo ") => self.cmd_echo(&cmd[5..]),
                _ => {
                    WRITER.set_color(Color::LightRed, Color::Black);
                    write!(WRITER, "Unknown command: '{}'\n", cmd).ok();
                    write!(WRITER, "Type 'help' for available commands.\n").ok();
                    WRITER.set_color(Color::White, Color::Black);
                }
            }
        }

        // Clear input buffer
        self.input_buffer = [0; 256];
    }

    fn cmd_help(&self) {
        unsafe {
            WRITER.set_color(Color::LightCyan, Color::Black);
            write!(WRITER, "\nAvailable Commands:\n").ok();
            WRITER.set_color(Color::White, Color::Black);
            write!(WRITER, "  help       - Show this help message\n").ok();
            write!(WRITER, "  clear      - Clear the screen\n").ok();
            write!(WRITER, "  info       - Display system information\n").ok();
            write!(WRITER, "  echo <msg> - Echo a message\n").ok();
            write!(WRITER, "  reboot     - Reboot the system\n\n").ok();
        }
    }

    fn cmd_clear(&self) {
        unsafe {
            WRITER.clear_screen();
        }
    }

    fn cmd_info(&self) {
        unsafe {
            WRITER.set_color(Color::LightCyan, Color::Black);
            write!(WRITER, "\nRyuOS System Information\n").ok();
            write!(WRITER, "========================\n").ok();
            WRITER.set_color(Color::White, Color::Black);
            write!(WRITER, "Version:      0.1.0-alpha\n").ok();
            write!(WRITER, "Architecture: x86_64 (64-bit)\n").ok();
            write!(WRITER, "Bootloader:   GRUB Multiboot2\n").ok();
            write!(WRITER, "Language:     Rust (no_std)\n").ok();
            write!(WRITER, "Features:     Keyboard input, VGA text mode\n\n").ok();
        }
    }

    fn cmd_echo(&self, msg: &str) {
        unsafe {
            write!(WRITER, "{}\n", msg).ok();
        }
    }

    fn cmd_reboot(&self) {
        unsafe {
            WRITER.set_color(Color::Yellow, Color::Black);
            write!(WRITER, "Rebooting system...\n").ok();
            
            // Reboot via keyboard controller
            use x86_64::instructions::port::Port;
            let mut port: Port<u8> = Port::new(0x64);
            port.write(0xFE);
        }
    }
}

/// Entry point for the RyuOS kernel
#[no_mangle]
pub extern "C" fn _start() -> ! {
    unsafe {
        WRITER.clear_screen();
    }

    // Initialize interrupt system
    interrupts::init_idt();
    interrupts::init_pics();
    interrupts::enable();

    // Show boot banner
    show_banner();

    // Create shell
    let mut shell = Shell::new();
    shell.print_prompt();

    // Main loop - process keyboard input
    loop {
        // Check for input from keyboard
        if let Some(ch) = pop_input_char() {
            shell.handle_char(ch);
        }
        
        // Halt CPU until next interrupt
        x86_64::instructions::hlt();
    }
}

fn show_banner() {
    unsafe {
        WRITER.set_color(Color::LightCyan, Color::Black);
        write!(WRITER, "    ____              ____  _____\n").ok();
        write!(WRITER, "   / __ \\__  ____  __/ __ \\/ ___/\n").ok();
        write!(WRITER, "  / /_/ / / / / / / / / / /\\__ \\ \n").ok();
        write!(WRITER, " / _, _/ /_/ / /_/ / /_/ /___/ / \n").ok();
        write!(WRITER, "/_/ |_|\\__, /\\__,_/\\____//____/  \n").ok();
        write!(WRITER, "      /____/                     \n\n").ok();
        
        WRITER.set_color(Color::Yellow, Color::Black);
        write!(WRITER, "RyuOS v0.1.0 - Interactive Shell Ready\n").ok();
        WRITER.set_color(Color::LightGray, Color::Black);
        write!(WRITER, "Type 'help' for available commands\n\n").ok();
        WRITER.set_color(Color::White, Color::Black);
    }
}

/// Panic handler
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    unsafe {
        WRITER.set_color(Color::White, Color::Red);
        write!(WRITER, "\n\nKERNEL PANIC!\n").ok();
        WRITER.set_color(Color::LightRed, Color::Black);
        write!(WRITER, "{}\n", info).ok();
    }

    loop {
        unsafe { core::arch::asm!("hlt") }
    }
}
