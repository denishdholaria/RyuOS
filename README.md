# RyuOS

**A Rust-first operating system for the era of local-first AI, zero-trust security, and distributed cloudless computing.**

> *Jay Shri Ganeshay Namo Namah!* 🙏

## Overview

RyuOS is a microkernel-based operating system built from the ground up with three core principles:

- **🤖 AI-Native**: AI as a first-class system service with agent orchestration, model catalog, and local-first privacy
- **🔒 Zero-Trust**: Capability-based security, sandbox by default, signed bundles, and comprehensive audit trails
- **🌐 Distributed-by-Default**: Multi-node service fabric for self-hosted clusters without cloud dependencies

## Project Status

**Current Phase**: Phase 0 - Foundation (Week 1 of 6)

- ✅ Blueprint documented
- 🚧 Repository scaffolding
- ⏳ Bootable kernel
- ⏳ IPC primitives
- ⏳ AI core prototype

## Quick Start

### Prerequisites

```bash
# Install Rust toolchain (nightly)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup default nightly

# Install QEMU
# Ubuntu/Debian:
sudo apt install qemu-system-x86

# macOS:
brew install qemu

# Install bootimage tool
cargo install bootimage
```

### Build & Run

```bash
# Clone repository
git clone https://github.com/ryuos/ryuos.git
cd ryuos

# Build kernel
cargo kbuild

# Run in QEMU
cargo krun
```

## Architecture

```
┌─────────────────────────────────────────────────────────┐
│                    Applications                          │
├─────────────────────────────────────────────────────────┤
│  ryuctl │ Web UI │ Developer Tools │ Demo Apps          │
├─────────────────────────────────────────────────────────┤
│              Ryu Runtime (Orchestrator)                  │
├──────────┬──────────┬──────────┬──────────┬─────────────┤
│  initd   │  logd    │   fsd    │  netd    │  clusterd   │
│          │          │          │          │             │
│ sandboxd │ devd     │  aicore (AI Orchestration)        │
├─────────────────────────────────────────────────────────┤
│           ryuos-std (Standard Library)                   │
├─────────────────────────────────────────────────────────┤
│           ryuos-abi (IPC & Syscall Interface)            │
├─────────────────────────────────────────────────────────┤
│    ryuos-kernel (Microkernel: IPC, Caps, Scheduler)     │
├─────────────────────────────────────────────────────────┤
│                   Hardware (x86_64)                      │
└─────────────────────────────────────────────────────────┘
```

## Repository Structure

```
ryuos/
├── ryuos-kernel/          # Microkernel implementation
├── ryuos-abi/             # ABI types and syscall wrappers
├── ryuos-std/             # Standard library for userspace
├── ryuos-userspace/       # System services
│   ├── initd/             # Init system and service manager
│   ├── logd/              # Structured logging service
│   ├── fsd/               # File system daemon
│   ├── netd/              # Network stack
│   ├── clusterd/          # Distributed service discovery
│   ├── sandboxd/          # Sandbox policy enforcement
│   └── aicore/            # AI orchestration service
├── ryu-runtime/           # Service orchestrator
├── ryuctl/                # CLI management tool
├── docs/                  # Documentation and ADRs
│   ├── adr/               # Architecture Decision Records
│   ├── architecture/      # Design documents
│   └── tutorials/         # User guides
└── tooling/               # Build scripts and dev tools
```

## Key Features

### AI-Native Architecture

- **Local-first inference**: Run AI models on-device with privacy guarantees
- **Agent orchestration**: Lightweight agent processes with tool capabilities
- **Model routing**: Intelligent routing between local, cluster, and cloud endpoints
- **Vector memory**: Built-in embedding storage for RAG and semantic search

### Zero-Trust Security

- **Capability-based access**: Fine-grained, unforgeable permission handles
- **Mandatory sandboxing**: All processes run with minimal privileges
- **Signed bundles**: Cryptographic verification of all code
- **Comprehensive auditing**: Every capability use logged and traceable

### Distributed Computing

- **Service fabric**: Declarative service deployment across nodes
- **Automatic discovery**: mDNS and gossip-based cluster membership
- **Resource pooling**: Share compute across your infrastructure
- **Cloudless by design**: No dependency on external cloud providers

## Development

See [DEVELOPMENT.md](./DEVELOPMENT.md) for detailed setup instructions.

### Testing

```bash
# Run all tests
cargo test --workspace

# Test kernel in QEMU
cargo ktest

# Run linter
cargo clippy --workspace

# Format code
cargo fmt --workspace
```

### Contributing

We welcome contributions! Please read [CONTRIBUTING.md](./CONTRIBUTING.md) for guidelines.

Before submitting a PR:
1. Ensure all tests pass
2. Add tests for new functionality
3. Update documentation
4. Follow Rust style guidelines (`cargo fmt`)
5. Create/update ADRs for significant design changes

## Documentation

- **[Blueprint](./blueprint.md)**: High-level vision and architecture
- **[Development Guide](./DEVELOPMENT.md)**: Getting started for contributors
- **[ADRs](./docs/adr/)**: Architecture decision records
- **[ADR-003](./docs/adr/ADR-003-autonomous-improvement-protocol.md)**: Autonomous improvement protocol
- **[API Docs](./docs/api/)**: API reference documentation

## Roadmap

### Phase 0: Foundation (0-6 weeks) — *Current*
- Repository structure and tooling
- Bootable kernel with serial output
- CI/CD pipeline

### Phase 1: Core Kernel (6-16 weeks)
- Memory management and paging
- IPC primitives
- Basic scheduler

### Phase 2: Userspace Services (16-28 weeks)
- System services (initd, logd, fsd, netd)
- Sandbox enforcement
- CLI tooling

### Phase 3: AI & Distribution (28-48 weeks)
- AI core with agent lifecycle
- Cluster discovery and coordination
- Model registry and routing

### Phase 4: Production Polish (48+ weeks)
- Security hardening
- Performance optimization
- Developer documentation and demos

## License

RyuOS is dual-licensed under:

- **Apache License 2.0** ([LICENSE-APACHE](LICENSE-APACHE))
- **MIT License** ([LICENSE-MIT](LICENSE-MIT))

You may choose either license for your use.

## Community

- **Documentation**: [docs.ryuos.org](https://docs.ryuos.org)
- **Discussions**: [GitHub Discussions](https://github.com/ryuos/ryuos/discussions)
- **Security**: Report vulnerabilities to security@ryuos.org

## Acknowledgments

Built with ❤️ using:
- [Rust](https://www.rust-lang.org/) - Systems programming language
- [bootloader](https://github.com/rust-osdev/bootloader) - Boot infrastructure
- [QEMU](https://www.qemu.org/) - Hardware emulation

---

**Status**: Active Development | **Version**: 0.1.0-alpha | **Stability**: Experimental

*"Building the future of computing, one commit at a time."*
# RyuOS
