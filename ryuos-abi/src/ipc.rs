//! Inter-Process Communication (IPC) types and message formats

use serde::{Deserialize, Serialize};

/// Unique identifier for IPC capabilities
pub type CapabilityID = u64;

/// Process identifier
pub type ProcessID = u32;

/// IPC Message envelope
///
/// All IPC communication uses this binary envelope format for
/// consistency and version compatibility.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[repr(C)]
pub struct IPCMessage {
    /// Protocol version for forward compatibility
    pub version: u8,
    
    /// Message type/kind
    pub kind: MessageKind,
    
    /// Source process ID
    pub from: ProcessID,
    
    /// Destination process ID or service ID
    pub to: ProcessID,
    
    /// Control flags
    pub flags: IPCFlags,
    
    /// Payload data
    pub payload: [u8; MAX_PAYLOAD_SIZE],
    
    /// Actual payload length in bytes
    pub payload_len: u32,
}

/// Maximum payload size in bytes (64 KB)
pub const MAX_PAYLOAD_SIZE: usize = 65536;

/// Current IPC protocol version
pub const IPC_VERSION: u8 = 1;

impl IPCMessage {
    /// Create a new IPC message
    pub fn new(kind: MessageKind, from: ProcessID, to: ProcessID) -> Self {
        Self {
            version: IPC_VERSION,
            kind,
            from,
            to,
            flags: IPCFlags::empty(),
            payload: [0; MAX_PAYLOAD_SIZE],
            payload_len: 0,
        }
    }

    /// Set the payload data
    pub fn set_payload(&mut self, data: &[u8]) -> Result<(), IPCError> {
        if data.len() > MAX_PAYLOAD_SIZE {
            return Err(IPCError::PayloadTooLarge);
        }
        
        self.payload[..data.len()].copy_from_slice(data);
        self.payload_len = data.len() as u32;
        Ok(())
    }

    /// Get payload as slice
    pub fn payload(&self) -> &[u8] {
        &self.payload[..self.payload_len as usize]
    }

    /// Serialize to bytes
    pub fn serialize(&self) -> [u8; core::mem::size_of::<Self>()] {
        unsafe { core::mem::transmute(*self) }
    }

    /// Deserialize from bytes
    pub fn deserialize(bytes: &[u8]) -> Result<Self, IPCError> {
        if bytes.len() != core::mem::size_of::<Self>() {
            return Err(IPCError::InvalidMessageSize);
        }
        
        unsafe {
            let msg: Self = core::ptr::read(bytes.as_ptr() as *const _);
            if msg.version != IPC_VERSION {
                return Err(IPCError::VersionMismatch);
            }
            Ok(msg)
        }
    }
}

/// Message type/kind enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum MessageKind {
    /// Request message
    Request = 0,
    /// Response message
    Response = 1,
    /// Error response
    Error = 2,
    /// Notification (no response expected)
    Notification = 3,
    /// Capability transfer
    CapabilityGrant = 4,
}

bitflags::bitflags! {
    /// IPC control flags
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    pub struct IPCFlags: u16 {
        /// Request acknowledgment
        const ACK = 1 << 0;
        /// Asynchronous (no blocking)
        const ASYNC = 1 << 1;
        /// High priority message
        const PRIORITY = 1 << 2;
        /// Broadcast to all subscribers
        const BROADCAST = 1 << 3;
    }
}

/// IPC error types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IPCError {
    /// Payload exceeds maximum size
    PayloadTooLarge,
    /// Invalid message size
    InvalidMessageSize,
    /// Protocol version mismatch
    VersionMismatch,
    /// Invalid capability
    InvalidCapability,
    /// Permission denied
    PermissionDenied,
    /// Destination not found
    DestinationNotFound,
    /// Channel full
    ChannelFull,
    /// Timeout occurred
    Timeout,
}

// ==================== Tests ====================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_message_creation() {
        let msg = IPCMessage::new(MessageKind::Request, 1, 2);
        assert_eq!(msg.version, IPC_VERSION);
        assert_eq!(msg.kind, MessageKind::Request);
        assert_eq!(msg.from, 1);
        assert_eq!(msg.to, 2);
    }

    #[test]
    fn test_payload_set_get() {
        let mut msg = IPCMessage::new(MessageKind::Request, 1, 2);
        let data = b"Hello, RyuOS!";
        
        msg.set_payload(data).unwrap();
        assert_eq!(msg.payload(), data);
        assert_eq!(msg.payload_len, data.len() as u32);
    }

    #[test]
    fn test_serialization_roundtrip() {
        let mut msg = IPCMessage::new(MessageKind::Response, 42, 137);
        msg.set_payload(b"Test data").unwrap();
        
        let bytes = msg.serialize();
        let deserialized = IPCMessage::deserialize(&bytes).unwrap();
        
        assert_eq!(msg, deserialized);
    }
}
