# ADR-001: Rust Nightly Toolchain Selection

**Status**: Accepted  
**Date**: 2025-11-23  
**Authors**: Dennis Dholaria, RyuOS Team


## Context

RyuOS is a bare-metal operating system requiring low-level hardware access, custom memory management, and no_std development. We need to choose between:
- Rust stable toolchain
- Rust nightly toolchain

Key requirements:
1. Bare-metal `no_std` support
2. Custom allocator implementation
3. Inline assembly for hardware control
4. Advanced type system features for zero-cost abstractions
5. Bootloader integration

## Decision

**We will use Rust nightly toolchain (pinned to specific versions).**

Specifically: `nightly-2024-11-01` with the following components:
- `rust-src` - For building core libraries
- `rustfmt` - Code formatting
- `clippy` - Linting
- `llvm-tools` - LLVM utilities for bootimage

Configuration in `rust-toolchain.toml`:
```toml
[toolchain]
channel = "nightly-2024-11-01"
components = ["rust-src", "rustfmt", "clippy", "llvm-tools"]
targets = ["x86_64-unknown-none"]
profile = "minimal"
```

## Rationale

### Why Nightly?

1. **Required Unstable Features**:
   - `custom_test_frameworks` - Testing in no_std environment
   - `abi_x86_interrupt` - Interrupt handlers with correct calling convention
   - `const_mut_refs` - Compile-time initialization
   - `alloc_error_handler` - Custom OOM handling

2. **Build-std Support**:
   - Must compile `core` and `alloc` crates from source for bare-metal target
   - Stable doesn't support `-Zbuild-std` flag

3. **Inline Assembly**:
   - While `asm!` is stable, some advanced features still require nightly
   - Boot sequence and low-level hardware interaction need advanced asm

4. **Future-Proofing**:
   - Access to latest Rust features improves developer productivity
   - Early adoption helps identify issues before stabilization

### Why Pinned Version?

1. **Reproducibility**: Exact same toolchain across all developers and CI
2. **Stability**: Avoid breaking changes from nightly updates
3. **Testing**: Known-good version verified to work

### Alternatives Considered

**Option A: Rust Stable**
- ❌ Cannot compile for `no_std` bare-metal target without `build-std`
- ❌ Missing critical features like `custom_test_frameworks`
- ❌ Would require extensive workarounds or vendoring

**Option B: Latest Nightly (unpinned)**
- ❌ Breaking changes could halt development
- ❌ Non-reproducible builds across different times
- ❌ CI failures on toolchain updates

**Option C: Mix of Stable + Nightly**
- ❌ Complexity managing multiple toolchains
- ❌ Still need nightly for kernel anyway
- ❌ No practical benefit

## Consequences

### Positive

- **Full access to Rust features**: No artificial limitations
- **Better ergonomics**: Modern syntax and abstractions
- **Testable**: Custom test framework works in no_std
- **Reproducible**: Pinned version ensures consistency
- **Community alignment**: Most OS development projects use nightly

### Negative

- **Stability risk**: Nightly features may change (mitigated by pinning)
- **Documentation gaps**: Some features poorly documented
- **Upgrade burden**: Must periodically update pinned version
- **Barrier to entry**: Contributors must use nightly toolchain

### Mitigation Strategies

1. **Pin to specific nightly**: Avoid unexpected breakage
2. **Quarterly reviews**: Evaluate new nightly versions every 3 months
3. **Feature tracking**: Document which unstable features we use and why
4. **Upstream engagement**: Report issues to Rust project

## Reversal Plan

If nightly becomes untenable:

1. **Short-term**: Roll back to last known-good nightly version
2. **Medium-term**: Factor out nightly-dependent code into separate crates
3. **Long-term**: 
   - Contribute to stabilization of required features
   - Consider alternative languages (C, Zig) for kernel core
   - Fork Rust compiler (extreme measure)

Probability of reversal: **Low** (Rust nightly is well-maintained and improving)

## Monitoring

Track these metrics to inform future decisions:
- **Breakage frequency**: How often nightly updates break builds
- **Feature stabilization**: Which unstable features become stable
- **Developer feedback**: Pain points with nightly toolchain

## References

- [Rust Embedded Book](https://rust-embedded.github.io/book/)
- [Writing an OS in Rust](https://os.phil-opp.com/)
- [Rust Unstable Features](https://doc.rust-lang.org/unstable-book/)
- [bootloader crate documentation](https://docs.rs/bootloader/)

## Updates

- 2025-11-23: Initial ADR creation
