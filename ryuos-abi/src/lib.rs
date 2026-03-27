//! RyuOS Application Binary Interface (ABI)
//!
//! This crate defines the core types and syscall interface between
//! the kernel and userspace applications/services.

#![cfg_attr(not(test), no_std)]

extern crate alloc;

pub mod capability;
pub mod improvement;
pub mod ipc;
pub mod syscall;

// Re-export commonly used types
pub use capability::{Capability, CapabilityID};
pub use improvement::{
    BaselineSnapshot, ImprovementArea, ImprovementFinding, ImprovementPlan, ImprovementPriority,
    ImprovementTask,
};
pub use ipc::{IPCError, IPCMessage};
pub use syscall::{Syscall, SyscallError};
