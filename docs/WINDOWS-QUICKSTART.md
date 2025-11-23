# RyuOS Quick Start - Windows Setup

## Installing QEMU on Windows

### Method 1: Windows Package Manager (winget) - RECOMMENDED

```powershell
# Install QEMU using winget
winget install -e --id SoftwareFreedomConservancy.QEMU

# After installation, restart PowerShell and verify:
qemu-system-x86_64 --version
```

### Method 2: Chocolatey

```powershell
# Install Chocolatey (if not already installed)
Set-ExecutionPolicy Bypass -Scope Process -Force
[System.Net.ServicePointManager]::SecurityProtocol = [System.Net.ServicePointManager]::SecurityProtocol -bor 3072
iex ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))

# Install QEMU
choco install qemu
```

### Method 3: Manual Download

1. Download from: https://www.qemu.org/download/#windows
2. Run the installer
3. Add to PATH: `C:\Program Files\qemu`

### Method 4: WSL2 (For Full Linux Experience)

```powershell
# Install WSL2 with Ubuntu
wsl --install -d Ubuntu-22.04

# Then inside WSL:
sudo apt update
sudo apt install qemu-system-x86 build-essential
```

---

## Testing RyuOS Kernel

### Step 1: Install Rust Nightly

```powershell
# Install Rustup (if not installed)
winget install -e --id Rustlang.Rustup

# Restart PowerShell, then:
rustup toolchain install nightly
rustup default nightly
rustup component add rust-src rustfmt clippy llvm-tools
```

### Step 2: Install bootimage

```powershell
cargo install bootimage
```

### Step 3: Build Kernel

```powershell
cd C:\Users\Jobs\Documents\RyuOS\ryuos-kernel
cargo build --release
```

### Step 4: Run in QEMU

```powershell
# Using cargo (recommended)
cargo run --release

# Or manually with QEMU
qemu-system-x86_64 `
  -drive format=raw,file=target/x86_64-unknown-none/release/bootimage-ryuos-kernel.bin `
  -serial stdio `
  -display none
```

**Expected Output:**
```
╔══════════════════════════════════════╗
║      Welcome to RyuOS v0.1.0         ║
║  Rust-first OS for AI-Native Era    ║
╚══════════════════════════════════════╝

[INFO] RyuOS kernel initializing...
[INFO] Memory subsystem initialized
[INFO] Heap allocator initialized

=== System Information ===
Total Memory: XXXX KB
Memory Regions: X
==========================

[INFO] RyuOS kernel ready. Entering idle loop...
```

Press **Ctrl+C** to exit.

### Step 5: Run Tests

```powershell
cd C:\Users\Jobs\Documents\RyuOS

# Test ABI crate
cargo test --package ryuos-abi

# Test kernel (requires QEMU)
cargo test --package ryuos-kernel

# Test entire workspace
cargo test --workspace
```

---

## Troubleshooting

### Issue: `qemu-system-x86_64` not found

**Solution**: Restart PowerShell after QEMU installation to refresh PATH.

### Issue: `bootimage` not found

**Solution**: 
```powershell
cargo install bootimage --force
# Make sure ~/.cargo/bin is in PATH
```

### Issue: `error: toolchain 'nightly' is not installed`

**Solution**:
```powershell
rustup toolchain install nightly
rustup default nightly
```

### Issue: Build fails with linker errors

**Solution**: Install Visual Studio Build Tools or use WSL2.

---

## Next Steps After Testing

Once the kernel boots successfully:

1. **Verify smoke tests pass**: `cargo test --workspace`
2. **Read the ADRs**: Review architectural decisions in `docs/adr/`
3. **Check task.md**: See what's next in Phase 1
4. **Start Phase 1**: Implement syscall dispatch and userspace loader

---

## Resources

- **Main README**: [README.md](../README.md)
- **Development Guide**: [DEVELOPMENT.md](../DEVELOPMENT.md)
- **Blueprint**: [blueprint.md](../blueprint.md)
- **Walkthrough**: See artifacts for Phase 0 walkthrough

---

*Jay Shri Ganeshay Namo Namah!* 🙏
