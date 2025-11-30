//! PS/2 Keyboard Driver for RyuOS
//! 
//! Handles scan code translation and keyboard state management

use spin::Mutex;
use lazy_static::lazy_static;

/// Keyboard state tracking modifiers
pub struct KeyboardState {
    shift_pressed: bool,
    ctrl_pressed: bool,
    alt_pressed: bool,
    caps_lock: bool,
}

impl KeyboardState {
    const fn new() -> Self {
        KeyboardState {
            shift_pressed: false,
            ctrl_pressed: false,
            alt_pressed: false,
            caps_lock: false,
        }
    }
}

lazy_static! {
    static ref KEYBOARD_STATE: Mutex<KeyboardState> = Mutex::new(KeyboardState::new());
}

/// Process a scan code from the keyboard
pub fn process_scancode(scancode: u8) {
    let mut state = KEYBOARD_STATE.lock();
    
    // Check if this is a key release (bit 7 set)
    let key_released = scancode & 0x80 != 0;
    let key_code = scancode & 0x7F;
    
    // Handle modifier keys
    match key_code {
        0x2A | 0x36 => {  // Left Shift (0x2A) or Right Shift (0x36)
            state.shift_pressed = !key_released;
            return;
        }
        0x1D => {  // Ctrl
            state.ctrl_pressed = !key_released;
            return;
        }
        0x38 => {  // Alt
            state.alt_pressed = !key_released;
            return;
        }
        0x3A => {  // Caps Lock
            if !key_released {
                state.caps_lock = !state.caps_lock;
            }
            return;
        }
        _ => {}
    }
    
    // Only process key presses, not releases
    if key_released {
        return;
    }
    
    // Translate scan code to character
    if let Some(ch) = scancode_to_char(key_code, state.shift_pressed, state.caps_lock) {
        // Push character to input buffer
        crate::push_input_char(ch);
    }
}

/// Translate scan code to ASCII character
fn scancode_to_char(scancode: u8, shift: bool, caps_lock: bool) -> Option<char> {
    // Scan Code Set 1 (US QWERTY layout)
    let ch = match scancode {
        // Number row
        0x02 => if shift { '!' } else { '1' },
        0x03 => if shift { '@' } else { '2' },
        0x04 => if shift { '#' } else { '3' },
        0x05 => if shift { '$' } else { '4' },
        0x06 => if shift { '%' } else { '5' },
        0x07 => if shift { '^' } else { '6' },
        0x08 => if shift { '&' } else { '7' },
        0x09 => if shift { '*' } else { '8' },
        0x0A => if shift { '(' } else { '9' },
        0x0B => if shift { ')' } else { '0' },
        0x0C => if shift { '_' } else { '-' },
        0x0D => if shift { '+' } else { '=' },
        
        // Top letter row (QWERTY)
        0x10 => letter('q', shift, caps_lock),
        0x11 => letter('w', shift, caps_lock),
        0x12 => letter('e', shift, caps_lock),
        0x13 => letter('r', shift, caps_lock),
        0x14 => letter('t', shift, caps_lock),
        0x15 => letter('y', shift, caps_lock),
        0x16 => letter('u', shift, caps_lock),
        0x17 => letter('i', shift, caps_lock),
        0x18 => letter('o', shift, caps_lock),
        0x19 => letter('p', shift, caps_lock),
        0x1A => if shift { '{' } else { '[' },
        0x1B => if shift { '}' } else { ']' },
        
        // Middle letter row (ASDF)
        0x1E => letter('a', shift, caps_lock),
        0x1F => letter('s', shift, caps_lock),
        0x20 => letter('d', shift, caps_lock),
        0x21 => letter('f', shift, caps_lock),
        0x22 => letter('g', shift, caps_lock),
        0x23 => letter('h', shift, caps_lock),
        0x24 => letter('j', shift, caps_lock),
        0x25 => letter('k', shift, caps_lock),
        0x26 => letter('l', shift, caps_lock),
        0x27 => if shift { ':' } else { ';' },
        0x28 => if shift { '"' } else { '\'' },
        0x29 => if shift { '~' } else { '`' },
        
        // Bottom letter row (ZXCV)
        0x2C => letter('z', shift, caps_lock),
        0x2D => letter('x', shift, caps_lock),
        0x2E => letter('c', shift, caps_lock),
        0x2F => letter('v', shift, caps_lock),
        0x30 => letter('b', shift, caps_lock),
        0x31 => letter('n', shift, caps_lock),
        0x32 => letter('m', shift, caps_lock),
        0x33 => if shift { '<' } else { ',' },
        0x34 => if shift { '>' } else { '.' },
        0x35 => if shift { '?' } else { '/' },
        0x2B => if shift { '|' } else { '\\' },
        
        // Special keys
        0x39 => ' ',   // Space
        0x1C => '\n',  // Enter
        0x0E => '\x08', // Backspace
        0x0F => '\t',  // Tab
        0x01 => '\x1B', // Escape
        
        _ => return None,
    };
    
    Some(ch)
}

/// Helper function to handle letter case
fn letter(ch: char, shift: bool, caps_lock: bool) -> char {
    let should_be_uppercase = shift ^ caps_lock;  // XOR: uppercase if one but not both
    if should_be_uppercase {
        ch.to_ascii_uppercase()
    } else {
        ch
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_letter_case() {
        assert_eq!(letter('a', false, false), 'a');
        assert_eq!(letter('a', true, false), 'A');
        assert_eq!(letter('a', false, true), 'A');
        assert_eq!(letter('a', true, true), 'a');
    }
    
    #[test]
    fn test_scancode_translation() {
        assert_eq!(scancode_to_char(0x1E, false, false), Some('a'));
        assert_eq!(scancode_to_char(0x1E, true, false), Some('A'));
        assert_eq!(scancode_to_char(0x39, false, false), Some(' '));
        assert_eq!(scancode_to_char(0x1C, false, false), Some('\n'));
    }
}
