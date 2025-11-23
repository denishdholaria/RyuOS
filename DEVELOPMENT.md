# RyuOS Development Guide

This guide provides step-by-step instructions for setting up a RyuOS development environment and building the operating system.

## Prerequisites

### System Requirements

- **OS**: Ubuntu 22.04/24.04, Debian 12/13, Fedora 38+, macOS 13+, or Windows 11 with WSL2
- **RAM**: 8GB minimum, 16GB recommended
- **Disk**: 10GB free space minimum
- **CPU**: x86_64 processor with virtualization support (VT-x/AMD-V)

### Required Tools

1. **Rust Toolchain** (nightly)
2. **QEMU** (x86_64 system emulation)
3. **Git** (version control)
4. **bootimage** or **bootloader** crate

---

## Installation Instructions

### Ubuntu / Debian

```bash
# Update package lists
sudo apt update

# Install build essentials
sudo apt install -y build-essential curl git

# Install QEMU
sudo apt install -y qemu-system-x86 qemu-utils

# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# Install nightly toolchain
rustup toolchain install nightly
rustup default nightly

# Add required components
rustup component add rust-src rustfmt clippy llvm-tools

# Install bootimage
cargo install bootimage

# Verify installations
rustc --version
qemu-system-x86_64 --version
```

### Fedora

```bash
# Install dependencies
sudo dnf install -y gcc git curl qemu-system-x86

# Install Rust (same as Ubuntu)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

rustup toolchain install nightly
rustup default nightly
rustup component add rust-src rustfmt clippy llvm-tools

cargo install bootimage
```

### macOS

```bash
# Install Homebrew (if not already installed)
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"

# Install dependencies
brew install qemu git

# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

rustup toolchain install nightly
rustup default nightly
rustup component add rust-src rustfmt clippy llvm-tools

cargo install bootimage
```

### Windows (WSL2)

```powershell
# Install WSL2 with Ubuntu
wsl --install -d Ubuntu-22.04

# Then follow Ubuntu instructions inside WSL2
```

---

## Project Setup

### Clone Repository

```bash
# Clone the repository
git clone https://github.com/ryuos/ryuos.git
cd ryuos

# Verify toolchain
rustup show
# Should show: nightly-2024-11-01 (or configured version)
```

### Verify Build Environment

```bash
# Check all workspace crates compile
cargo check --workspace

# Run formatter (should show no changes if already formatted)
cargo fmt --workspace -- --check

# Run linter
cargo clippy --workspace
```

---

## Building RyuOS

### Build Kernel

```bash
# Build kernel (debug mode)
cargo build --package ryuos-kernel

# Build kernel (release mode, optimized)
cargo build --package ryuos-kernel --release

# Or use alias
cargo kbuild
```

**Output**: Bootable image at `target/x86_64-unknown-none/release/bootimage-ryuos-kernel.bin`

### Build Userspace Services

```bash
# Build all userspace services
cargo build --package initd
cargo build --package logd
cargo build --package aicore

# Build entire workspace
cargo build --workspace --release
```

---

## Running RyuOS

### Run in QEMU

```bash
# Run kernel with default settings
cargo krun

# Or manually with QEMU
qemu-system-x86_64 \
  -drive format=raw,file=target/x86_64-unknown-none/release/bootimage-ryuos-kernel.bin \
  -serial mon:stdio \
  -display none
```

**Expected Output**:
```
Hello from RyuOS!
[INFO] RyuOS v0.1.0 initializing...
[INFO] Kernel loaded at 0x...
```

Press `Ctrl+C` to exit QEMU.

### QEMU Options

```bash
# Enable graphics output (VGA text mode)
qemu-system-x86_64 \
  -drive format=raw,file=target/.../bootimage-ryuos-kernel.bin \
  -serial stdio

# Allocate more memory
qemu-system-x86_64 \
  -drive format=raw,file=target/.../bootimage-ryuos-kernel.bin \
  -m 512M \
  -serial stdio

# Enable SMP (multi-core)
qemu-system-x86_64 \
  -drive format=raw,file=target/.../bootimage-ryuos-kernel.bin \
  -smp 4 \
  -serial stdio
```

---

## Testing

### Unit Tests

```bash
# Run all tests
cargo test --workspace

# Test specific crate
cargo test --package ryuos-kernel
cargo test --package ryuos-abi

# Run tests with output
cargo test --workspace -- --nocapture
```

### Integration Tests

```bash
# Kernel integration tests (run in QEMU)
cargo ktest

# This will:
# 1. Build kernel with test harness
# 2. Boot in QEMU
# 3. Run tests and capture output
# 4. Exit QEMU with status code
```

### Kernel Tests in QEMU

The kernel includes a test framework that runs tests in QEMU and reports results:

```rust
// In kernel test
#[test_case]
fn test_basic_arithmetic() {
    assert_eq!(1 + 1, 2);
}
```

---

## Development Workflows

### Iterative Development Loop

```bash
# 1. Make code changes
vim ryuos-kernel/src/main.rs

# 2. Format code
cargo fmt

# 3. Check for errors
cargo check --package ryuos-kernel

# 4. Run linter
cargo clippy --package ryuos-kernel

# 5. Build and test
cargo kbuild && cargo krun
```

### Using Dev Container (Docker)

```bash
# Build dev container
docker build -t ryuos-dev ./tooling/docker/

# Run container with volume mount
docker run -it \
  -v $(pwd):/workspace \
  -w /workspace \
  ryuos-dev \
  bash

# Inside container
cargo kbuild
cargo krun
```

**Dockerfile** (`tooling/docker/Dockerfile`):
```dockerfile
FROM ubuntu:24.04

RUN apt-get update && apt-get install -y \
    build-essential \
    curl \
    git \
    qemu-system-x86 \
    && rm -rf /var/lib/apt/lists/*

RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
ENV PATH="/root/.cargo/bin:${PATH}"

RUN rustup toolchain install nightly && \
    rustup default nightly && \
    rustup component add rust-src rustfmt clippy llvm-tools

RUN cargo install bootimage

WORKDIR /workspace
```

---

## Debugging

### Serial Output

The kernel outputs debug information to the serial port (COM1):

```rust
// In kernel code
use ryuos_kernel::serial_println;

serial_println!("[DEBUG] Variable x = {}", x);
```

QEMU redirects serial to stdio with `-serial stdio`.

### GDB Debugging

```bash
# Terminal 1: Run QEMU with GDB server
qemu-system-x86_64 \
  -drive format=raw,file=target/.../bootimage-ryuos-kernel.bin \
  -s -S \
  -serial stdio

# Terminal 2: Connect GDB
rust-gdb target/x86_64-unknown-none/debug/ryuos-kernel
(gdb) target remote :1234
(gdb) break _start
(gdb) continue
```

### Kernel Panics

When the kernel panics, it prints a stack trace:

```
PANIC in ryuos-kernel at 'index out of bounds', src/main.rs:42:5
Stack trace:
  0x... - ryuos_kernel::main::h...
  0x... - _start
```

---

## Troubleshooting

### Issue: `error: toolchain 'nightly-x86_64-unknown-linux-gnu' is not installed`

**Solution**:
```bash
rustup toolchain install nightly
rustup default nightly
```

### Issue: `error: could not execute process 'qemu-system-x86_64'`

**Solution**: Ensure QEMU is installed and in PATH:
```bash
which qemu-system-x86_64
sudo apt install qemu-system-x86  # Ubuntu/Debian
```

### Issue: `error: no default toolchain configured`

**Solution**:
```bash
rustup default nightly
```

### Issue: Build fails with `error: XYZ not found for 'x86_64-unknown-none'`

**Solution**: Ensure `rust-src` component is installed:
```bash
rustup component add rust-src
```

### Issue: QEMU freezes or no output

**Solution**:
- Ensure `-serial stdio` or `-serial mon:stdio` is set
- Check that kernel actually prints to serial port
- Try increasing timeout or disable KVM: `-enable-kvm` → remove flag

---

## Code Organization

### Kernel (`ryuos-kernel/`)

```
ryuos-kernel/
├── Cargo.toml
├── src/
│   ├── main.rs           # Kernel entry point
│   ├── vga_buffer.rs     # VGA text mode driver
│   ├── serial.rs         # Serial port driver
│   ├── interrupts.rs     # Interrupt handling
│   ├── memory.rs         # Memory management
│   ├── allocator.rs      # Heap allocator
│   └── lib.rs            # Kernel library
└── tests/                # Integration tests
```

### ABI (`ryuos-abi/`)

```
ryuos-abi/
├── Cargo.toml
├── src/
│   ├── lib.rs            # Crate root
│   ├── syscall.rs        # Syscall numbers and wrappers
│   ├── ipc.rs            # IPC message types
│   └── capability.rs     # Capability definitions
└── examples/             # Usage examples
    ├── echo_client.rs
    └── echo_server.rs
```

---

## Performance Profiling

### Boot Time Measurement

```bash
# Measure kernel boot time
time cargo krun
```

### Memory Profiling

```rust
// In kernel
use ryuos_kernel::allocator::ALLOCATOR;

serial_println!("Heap used: {} KB", ALLOCATOR.used() / 1024);
```

---

## Next Steps

- Read [blueprint.md](./blueprint.md) for architecture details
- Check [CONTRIBUTING.md](./CONTRIBUTING.md) for contribution guidelines
- Review [docs/adr/](./docs/adr/) for design decisions
- Join [GitHub Discussions](https://github.com/ryuos/ryuos/discussions)

---

## Resources

- **Rust OS Development**: https://os.phil-opp.com/
- **OSDev Wiki**: https://wiki.osdev.org/
- **Rust Embedded Book**: https://rust-embedded.github.io/book/
- **bootloader crate**: https://docs.rs/bootloader/

---

**Happy Hacking!** 🚀

*If you encounter issues not covered here, please open a GitHub issue.*
