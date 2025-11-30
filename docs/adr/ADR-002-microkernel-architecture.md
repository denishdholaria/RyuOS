# ADR-002: Microkernel Architecture

**Status**: Accepted  
**Date**: 2025-11-23  
**Authors**: Denish Dholaria, RyuOS Team

## Context

Operating system design requires choosing between monolithic and microkernel architectures. For RyuOS, we need:
- **Security**: Zero-trust model with isolation
- **Flexibility**: Ability to update system services without kernel reboots
- **AI Integration**: Sandboxed AI agent execution
- **Distributed Computing**: Service-oriented architecture

## Decision

**RyuOS will use a microkernel-leaning architecture with essential services in userspace.**

### Kernel (Privileged)
- Memory management (paging, frame allocation)
- CPU scheduling and context switching
- IPC (message passing primitive)
- Capability management
- Hardware interrupt handling
- Boot sequence

### Userspace (Unprivileged)
- File system (`fsd`)
- Network stack (`netd`)
- Device drivers (`devd`)
- AI orchestration (`aicore`)
- Service discovery (`clusterd`)
- Sandbox enforcement (`sandboxd`)
- Init system (`initd`)

**Communication**: All userspace services communicate via IPC message passing.

## Rationale

### Advantages of Microkernel

1. **Fault Isolation**: Service crashes don't crash kernel
2. **Security**: Smaller Trusted Computing Base (TCB)
3. **Modularity**: Services can be updated independently
4. **Flexibility**: Easy to add/remove system services
5. **Debugging**: Userspace services easier to debug than kernel
6. **AI-Native**: Natural fit for sandboxed agents

### Why Not Pure Microkernel?

We deviate from pure microkernel (like seL4) by:
- Keeping memory management in kernel (performance)
- Kernel-managed capability tables (security + performance)
- Direct hardware interrupt handling in kernel (latency)

This pragmatic approach balances:
- **Purity**: Microkernel principles
- **Performance**: Acceptable overhead
- **Practicality**: Development velocity

## Alternatives Considered

### Option A: Monolithic Kernel (Linux-style)

**Pros**:
- Mature design patterns
- Better performance (fewer context switches)
- Larger developer talent pool

**Cons**:
- ❌ Large TCB (security concern)
- ❌ Service failures crash entire system
- ❌ Harder to sandbox AI agents
- ❌ Difficult to update services independently
- ❌ Not aligned with zero-trust architecture

**Verdict**: Rejected due to security and architecture goals

### Option B: Exokernel

**Pros**:
- Maximum flexibility
- Application-specific optimizations

**Cons**:
- ❌ Too experimental for production use
- ❌ Requires rewriting all system abstractions
- ❌ Steeper learning curve for developers
- ❌ Limited ecosystem

**Verdict**: Rejected as too radical

### Option C: Hybrid (macOS/Windows-style)

**Pros**:
- Balance of performance and modularity
- Proven in production

**Cons**:
- ❌ Still large kernel (drivers in kernel space)
- ❌ Complex privilege model
- ❌ Doesn't align with capability-based security

**Verdict**: Rejected, too similar to existing systems

### Option D: Pure Microkernel (seL4-style)

**Pros**:
- Formally verified security
- Smallest possible TCB
- Maximum isolation

**Cons**:
- ❌ Significant performance overhead
- ❌ Development complexity
- ❌ Formal verification out of scope
- ❌ Longer time to MVP

**Verdict**: Aspirational, but impractical for Phase 0-2

## Consequences

### Positive

- **Security**: Small kernel TCB (~10K lines of code target)
- **Reliability**: Service failures contained
- **Flexibility**: Hot-swappable system services
- **Development**: Userspace services easier to develop
- **Alignment**: Natural fit for capability-based security

### Negative

- **Performance**: IPC overhead for cross-service calls
- **Complexity**: More moving parts than monolithic
- **Debugging**: Distributed debugging harder than monolithic
- **Learning Curve**: Fewer developers familiar with microkernels

### Mitigation Strategies

1. **IPC Performance**:
   - Implement zero-copy IPC for large transfers
   - Use shared memory for high-throughput services
   - Async IPC to reduce blocking

2. **Complexity**:
   - Well-defined IPC protocol (see ADR-004)
   - Comprehensive testing at service boundaries
   - Clear documentation of service contracts

3. **Debugging**:
   - Centralized logging via `logd`
   - Distributed tracing infrastructure
   - QEMU/GDB integration for development

4. **Developer Onboarding**:
   - Comprehensive documentation
   - Example services as templates
   - Developer guide with microkernel patterns

## Implementation Phases

### Phase 1 (Weeks 6-16): Core Kernel
- Memory management (paging, frame allocator)
- IPC primitives (send/recv)
- Basic scheduler (cooperative)
- Capability table management

### Phase 2 (Weeks 16-28): System Services
- `initd` - Process spawning
- `logd` - Logging aggregation
- `fsd` - File system
- `netd` - Networking stub

### Phase 3 (Weeks 28-48): AI & Distribution
- `aicore` - AI orchestration
- `clusterd` - Service discovery
- `sandboxd` - Sandbox enforcement

## Performance Targets

- **IPC latency**: <100μs for 1KB message
- **Context switch**: <10μs
- **System call overhead**: <1μs
- **Kernel memory**: <512KB

## Reversal Plan

If microkernel proves untenable:

1. **Immediate**: Move critical services into kernel
   - Likely candidates: `fsd`, `netd` (performance)
   
2. **Short-term**: Hybrid model
   - Keep capability management in userspace
   - Move drivers to kernel space

3. **Long-term**: Full monolithic if necessary
   - Maintain capability-based security model
   - Keep service isolation where possible

**Trigger**: If IPC overhead exceeds 30% of system time in realistic workloads

Probability of reversal: **Low** (microkernel overhead manageable with modern hardware)

## References

- [MINIX 3 Design](https://www.minix3.org/docs/)
- [seL4 Microkernel](https://sel4.systems/)
- [The Rise and Fall of Microkernel Operating Systems](https://www.usenix.org/legacy/publications/library/proceedings/vhll/full_papers/engler/engler.pdf)
- [Improving IPC by Kernel Design](https://os.inf.tu-dresden.de/papers_ps/sosp93.pdf)

## Updates

- 2025-11-23: Initial ADR creation
