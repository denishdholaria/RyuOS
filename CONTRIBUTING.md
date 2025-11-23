# Contributing to RyuOS

*Jay Shri Ganeshay Namo Namah!* 🙏

Thank you for your interest in contributing to RyuOS! This document provides guidelines and workflows for contributing to the project.

## Getting Started

1. **Read the documentation**:
   - [blueprint.md](./blueprint.md) - Understand the vision and architecture
   - [DEVELOPMENT.md](./DEVELOPMENT.md) - Set up your development environment
   - [docs/adr/](./docs/adr/) - Review architecture decisions

2. **Set up your environment**:
   ```bash
   # Fork and clone the repository
   git clone https://github.com/YOUR_USERNAME/ryuos.git
   cd ryuos
   
   # Install dependencies (see DEVELOPMENT.md)
   rustup default nightly
   cargo install bootimage
   
   # Verify build
   cargo test --workspace
   ```

3. **Find an issue or propose a change**:
   - Check [existing issues](https://github.com/ryuos/ryuos/issues)
   - Look for issues labeled `good-first-issue` or `help-wanted`
   - For significant changes, open a discussion first

## Development Workflow

### 1. Create a Branch

```bash
git checkout -b feature/your-feature-name
# or
git checkout -b fix/issue-number-description
```

Branch naming conventions:
- `feature/` - New features
- `fix/` - Bug fixes
- `docs/` - Documentation updates
- `refactor/` - Code refactoring
- `test/` - Test additions or improvements

### 2. Make Your Changes

**Code Quality Standards**:

- **Formatting**: Run `cargo fmt --workspace` before committing
- **Linting**: Fix all `cargo clippy --workspace` warnings
- **Testing**: Add tests for new functionality
- **Documentation**: Update docs and code comments
- **Safety**: Minimize `unsafe` code; document safety invariants

**Commit Messages**:

Follow the conventional commits format:

```
<type>(<scope>): <description>

[optional body]

[optional footer]
```

Types: `feat`, `fix`, `docs`, `refactor`, `test`, `chore`, `perf`

Examples:
```
feat(kernel): add IPC channel creation syscall

Implements ipc_create_channel() syscall for bidirectional
communication between processes.

Refs: #42
```

```
fix(aicore): prevent memory leak in agent cleanup

Ensures all resources are freed when agent terminates.

Closes: #127
```

### 3. Test Your Changes

```bash
# Run all tests
cargo test --workspace

# Test specific crate
cargo test --package ryuos-kernel

# Run kernel in QEMU
cargo krun

# Integration tests (if applicable)
./tooling/run-integration-tests.sh
```

### 4. Create Architecture Decision Record (ADR)

For significant design changes, create an ADR in `docs/adr/`:

```bash
# Copy template
cp docs/adr/ADR-000-template.md docs/adr/ADR-XXX-your-decision.md

# Fill in:
# - Context
# - Decision
# - Consequences
# - Alternatives considered
# - Reversal plan
```

See existing ADRs for examples.

### 5. Submit a Pull Request

1. Push your branch:
   ```bash
   git push origin feature/your-feature-name
   ```

2. Open a PR on GitHub with:
   - **Clear title**: Describe what the PR does
   - **Description**: 
     - What problem does it solve?
     - What changes were made?
     - How was it tested?
   - **Link issues**: Use `Closes #123` or `Refs #456`
   - **Checklist**: Confirm all requirements met

3. Wait for review:
   - Address feedback from maintainers
   - Keep PR scope focused (one feature/fix per PR)
   - Squash fixup commits before merge

## Code Style Guidelines

### Rust Code

- **Follow official Rust style**: Use `rustfmt` defaults
- **Idiomatic Rust**: Prefer iterators, pattern matching, and type safety
- **Error handling**: Use `Result<T, E>` with descriptive error types
- **Comments**: Explain *why*, not *what* (code should be self-documenting)
- **Module docs**: Every public module needs `//!` documentation

Example:
```rust
/// Sends a message over an IPC channel.
///
/// # Arguments
/// * `dest` - Capability handle for the destination channel
/// * `msg` - Message payload as byte slice
///
/// # Returns
/// `Ok(())` on success, or `Err(IPCError)` if send fails.
///
/// # Safety
/// Caller must ensure `dest` is a valid capability ID.
pub fn ipc_send(dest: CapabilityID, msg: &[u8]) -> Result<(), IPCError> {
    // Implementation
}
```

### Unsafe Code

Minimize `unsafe` usage. When necessary:

1. **Document safety invariants**:
   ```rust
   // SAFETY: ptr points to valid VGA buffer at 0xb8000
   unsafe {
       ptr.write_volatile(value);
   }
   ```

2. **Encapsulate in safe abstractions**:
   ```rust
   pub struct VgaBuffer { /* ... */ }
   
   impl VgaBuffer {
       pub fn write(&mut self, s: &str) {
           // Internal unsafe, but safe public API
       }
   }
   ```

3. **Add safety comments before `unsafe` blocks**
4. **Justify in code review**

## Testing Guidelines

### Unit Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ipc_message_serialization() {
        let msg = IPCMessage::new(/* ... */);
        let bytes = msg.serialize();
        assert_eq!(IPCMessage::deserialize(&bytes).unwrap(), msg);
    }
}
```

### Integration Tests

Place in `tests/` directory:

```rust
// tests/kernel_boot.rs
#![no_std]
#![no_main]

#[test_case]
fn test_serial_output() {
    serial_println!("Testing serial output");
    assert_eq!(1 + 1, 2);
}
```

### Test Coverage

- **Aim for >80% coverage** on critical paths
- **Test edge cases**: empty inputs, max values, error conditions
- **Document test intent**: Use descriptive test names

## Documentation

### Code Documentation

- **Public APIs**: Must have Rustdoc comments
- **Examples**: Include usage examples for complex APIs
- **Links**: Reference related types with `[Type]`

### Project Documentation

- **ADRs**: Document all architectural decisions
- **Tutorials**: Step-by-step guides for common tasks
- **API Reference**: Auto-generated from Rustdoc

## Security

### Reporting Vulnerabilities

**DO NOT** open public issues for security vulnerabilities.

Instead:
1. Email: **security@ryuos.org**
2. Include:
   - Description of the vulnerability
   - Steps to reproduce
   - Potential impact
   - Suggested fix (if any)

We aim to respond within 48 hours.

### Security Best Practices

- **Input validation**: Always validate untrusted input
- **Capability checks**: Enforce permissions before privileged operations
- **Audit logging**: Log security-relevant events
- **Constant-time comparisons**: Use for cryptographic operations

## Review Process

### What Reviewers Look For

1. **Correctness**: Does it solve the problem?
2. **Design**: Is it the right approach?
3. **Code quality**: Is it readable and maintainable?
4. **Testing**: Are tests adequate?
5. **Documentation**: Are changes documented?
6. **Performance**: Any performance implications?
7. **Security**: Any security concerns?

### Approval Requirements

- **2 approvals** from maintainers
- **All CI checks passing**
- **No unresolved discussions**
- **ADR approved** (for significant changes)

## Community Guidelines

### Code of Conduct

- **Be respectful**: Treat everyone with respect and kindness
- **Be constructive**: Provide helpful feedback
- **Be inclusive**: Welcome diverse perspectives
- **Be patient**: We're all learning

### Communication Channels

- **GitHub Issues**: Bug reports and feature requests
- **GitHub Discussions**: General questions and ideas
- **Pull Requests**: Code review and technical discussions

## Recognition

Contributors are acknowledged in:
- Release notes
- CONTRIBUTORS.md file
- Project README

## Questions?

- Check [DEVELOPMENT.md](./DEVELOPMENT.md) for technical setup
- Read [docs/](./docs/) for architecture details
- Ask in [GitHub Discussions](https://github.com/ryuos/ryuos/discussions)

---

Thank you for contributing to RyuOS! Together we're building the future of computing. 🚀
