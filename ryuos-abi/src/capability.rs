//! Capability types and definitions

/// Unique identifier for capabilities
pub type CapabilityID = u64;

/// Capability types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum CapabilityType {
    /// File system access
    FileSystem = 0,
    /// Network access
    Network = 1,
    /// IPC channel
    IPC = 2,
    /// GPU/graphics device
    GPU = 3,
    /// AI model access
    AIModel = 4,
    /// Process spawn
    ProcessSpawn = 5,
    /// Memory mapping
    MemoryMap = 6,
    /// System administration
    Admin = 7,
}

/// Capability structure
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Capability {
    /// Unique capability ID
    pub id: CapabilityID,
    
    /// Type of capability
    pub cap_type: CapabilityType,
    
    /// Resource identifier (e.g., file path, network port, model name)
    pub resource: [u8; 256],
    
    /// Permissions bitflags (read, write, execute, etc.)
    pub permissions: u32,
}

impl Capability {
    /// Create a new capability
    pub fn new(cap_type: CapabilityType, resource: &str, permissions: u32) -> Self {
        let mut res_bytes = [0u8; 256];
        let bytes = resource.as_bytes();
        let len = bytes.len().min(256);
        res_bytes[..len].copy_from_slice(&bytes[..len]);
        
        Self {
            id: 0, // Will be assigned by kernel
            cap_type,
            resource: res_bytes,
            permissions,
        }
    }

    /// Get resource as string
    pub fn resource_str(&self) -> &str {
        let null_pos = self.resource.iter().position(|&b| b == 0).unwrap_or(256);
        core::str::from_utf8(&self.resource[..null_pos]).unwrap_or("")
    }
}

// Permission flags
pub mod permissions {
    /// Read permission
    pub const READ: u32 = 1 << 0;
    /// Write permission
    pub const WRITE: u32 = 1 << 1;
    /// Execute permission
    pub const EXECUTE: u32 = 1 << 2;
    /// Delete permission
    pub const DELETE: u32 = 1 << 3;
    /// Grant permission (can grant this capability to others)
    pub const GRANT: u32 = 1 << 4;
}

// ==================== Tests ====================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_capability_creation() {
        let cap = Capability::new(
            CapabilityType::FileSystem,
            "/var/log/app.log",
            permissions::READ | permissions::WRITE
        );
        
        assert_eq!(cap.cap_type, CapabilityType::FileSystem);
        assert_eq!(cap.resource_str(), "/var/log/app.log");
        assert_eq!(cap.permissions, permissions::READ | permissions::WRITE);
    }

    #[test]
    fn test_resource_str_truncation() {
        let long_path = "a".repeat(300);
        let cap = Capability::new(
            CapabilityType::FileSystem,
            &long_path,
            permissions::READ
        );
        
        assert!(cap.resource_str().len() <= 256);
    }
}
