//! Syscall definitions and wrappers

/// Syscall numbers
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum Syscall {
    // Process & Scheduling
    YieldCPU = 0,
    Exit = 1,
    Spawn = 2,

    // IPC
    IPCSend = 3,
    IPCRecv = 4,
    IPCCreateChannel = 10,

    // Memory Management
    MapMemory = 5,
    UnmapMemory = 6,

    // Capability Management
    CapGrant = 11,
    CapRevoke = 12,
    CapList = 13,

    // Node Identity
    GetNodeID = 14,
    GetProcessID = 15,

    // Time & Synchronization
    GetTimestamp = 16,
    Sleep = 17,
}

impl Syscall {
    /// Convert to syscall number
    pub fn as_usize(self) -> usize {
        self as usize
    }

    /// Convert from syscall number
    pub fn from_usize(num: usize) -> Option<Self> {
        match num {
            0 => Some(Syscall::YieldCPU),
            1 => Some(Syscall::Exit),
            2 => Some(Syscall::Spawn),
            3 => Some(Syscall::IPCSend),
            4 => Some(Syscall::IPCRecv),
            5 => Some(Syscall::MapMemory),
            6 => Some(Syscall::UnmapMemory),
            10 => Some(Syscall::IPCCreateChannel),
            11 => Some(Syscall::CapGrant),
            12 => Some(Syscall::CapRevoke),
            13 => Some(Syscall::CapList),
            14 => Some(Syscall::GetNodeID),
            15 => Some(Syscall::GetProcessID),
            16 => Some(Syscall::GetTimestamp),
            17 => Some(Syscall::Sleep),
            _ => None,
        }
    }
}

/// Syscall error types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyscallError {
    /// Invalid syscall number
    InvalidSyscall,
    /// Invalid argument
    InvalidArgument,
    /// Permission denied
    PermissionDenied,
    /// Resource not found
    NotFound,
    /// Resource busy
    Busy,
    /// Out of memory
    OutOfMemory,
    /// Timeout
    Timeout,
}

/// Result type for syscalls
pub type SyscallResult<T> = Result<T, SyscallError>;

// ==================== Syscall Wrappers ====================
// These will be implemented in ryuos-std for userspace

// TODO: Implement actual syscall wrappers when kernel syscall interface is ready
// For now, these are stubs

/// Cooperative yield to scheduler
pub fn yield_cpu() {
    // TODO: Invoke actual syscall
}

/// Exit current process
pub fn exit(_code: i32) -> ! {
    // TODO: Invoke actual syscall
    loop {
        core::hint::spin_loop();
    }
}

/// Spawn a new process
pub fn spawn(_image: &[u8], _args: &[&str], _caps: &[super::CapabilityID]) -> SyscallResult<u32> {
    // TODO: Invoke actual syscall
    Err(SyscallError::InvalidSyscall)
}

/// Send IPC message
pub fn ipc_send(_dest: super::CapabilityID, _msg: &[u8]) -> SyscallResult<()> {
    // TODO: Invoke actual syscall
    Err(SyscallError::InvalidSyscall)
}

/// Receive IPC message
pub fn ipc_recv(_src: super::CapabilityID, _buf: &mut [u8]) -> SyscallResult<usize> {
    // TODO: Invoke actual syscall
    Err(SyscallError::InvalidSyscall)
}

/// Create IPC channel pair
pub fn ipc_create_channel() -> SyscallResult<(super::CapabilityID, super::CapabilityID)> {
    // TODO: Invoke actual syscall
    Err(SyscallError::InvalidSyscall)
}

/// Get current node ID
pub fn get_node_id() -> u64 {
    // TODO: Invoke actual syscall
    0
}

/// Get current process ID
pub fn get_process_id() -> u32 {
    // TODO: Invoke actual syscall
    0
}

/// Get monotonic timestamp in nanoseconds
pub fn get_timestamp() -> u64 {
    // TODO: Invoke actual syscall
    0
}
