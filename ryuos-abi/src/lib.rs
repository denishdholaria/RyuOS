//! RyuOS Application Binary Interface (ABI)
//!
//! This crate defines the core types and syscall interface between
//! the kernel and userspace applications/services.

#![no_std]

pub mod ipc;
pub mod syscall;
pub mod capability;

// Re-export commonly used types
pub use ipc::{IPCMessage, IPCError};
pub use syscall::{Syscall, SyscallError};
pub use capability::{Capability, CapabilityID};
