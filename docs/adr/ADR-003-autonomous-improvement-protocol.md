# ADR-003: Autonomous Improvement Protocol

**Status**: Accepted  
**Date**: 2026-03-26  
**Authors**: Denish Dholaria, RyuOS Team

## Context

RyuOS aims to improve continuously without sacrificing system integrity. The project already emphasizes auditability, capability-based security, and incremental delivery, but it does not yet have a shared protocol for:

- Capturing a baseline before changes
- Recording findings across code quality, architecture, performance, security, developer experience, and user experience
- Prioritizing work with a consistent P0-P3 model
- Planning atomic tasks with validation, observability, and documentation requirements
- Enforcing safety checks for compatibility, security, and data integrity

Without a shared protocol, autonomous or semi-autonomous improvements risk becoming inconsistent, hard to review, or unsafe to apply.

## Decision

**RyuOS will model autonomous improvement work as a validated ABI-level protocol in `ryuos-abi`.**

The protocol includes:

1. **Baseline capture** via `BaselineSnapshot`
2. **Issue analysis** via `ImprovementFinding`
3. **Priority assignment** via `ImprovementPriority`
4. **Atomic implementation planning** via `ImprovementTask`
5. **Safety and governance checks** via `ImprovementPlan::validate`

An improvement plan is only considered valid when it includes:

- Architecture, functionality, performance, security, and user-flow baseline data
- At least one finding and one executable task
- Explicit validation steps
- Observability checks for post-change monitoring
- Documentation updates for traceability
- Confirmation that security and data-integrity review occurred
- A mitigation whenever backward compatibility is not preserved

## Rationale

### Why an ABI-level model?

1. **Shared contract**: Future userspace services, developer tools, and automation can exchange the same structured protocol.
2. **Low risk**: The initial implementation lives outside the kernel and does not change syscall behavior.
3. **Testable**: The protocol can be validated with focused unit tests and serialization round-trips.
4. **Extensible**: Later phases can add storage, policy enforcement, or service-level automation without breaking the contract.

### Why validate plans?

The problem we are solving is not just describing improvements; it is executing them safely. Validation ensures that every plan addresses:

- What exists today
- Why a change is needed
- How it will be implemented
- How it will be tested
- How regressions will be detected
- How the change will be documented and governed

### Why use the existing P0-P3 model?

The protocol follows a simple, review-friendly priority model:

- **P0**: Critical risk such as security failure, data loss, or system failure
- **P1**: High-impact improvement
- **P2**: Medium improvement
- **P3**: Nice-to-have enhancement

Impact determines the primary bucket, while effort and risk are used as tie-breakers when sequencing work inside the same bucket.

## Consequences

### Positive

- Creates a consistent improvement workflow across the project
- Makes autonomous changes easier to audit and review
- Encourages smaller, testable, better-documented changes
- Aligns with RyuOS goals around zero-trust and auditability

### Negative

- Adds a small amount of modeling overhead for contributors and automation
- Does not by itself execute or persist improvements yet

### Mitigations

- Keep the protocol small and ergonomic
- Limit the first implementation to shared data structures and validation helpers
- Expand only when concrete consumers exist

## Reversal Plan

If the protocol proves too rigid, we can:

1. Keep the validation rules but simplify the serialized shape
2. Move some checks into higher-level tooling instead of the ABI crate
3. Deprecate unused fields in favor of a smaller contract

Because the first version is additive and isolated to `ryuos-abi`, reversal risk is low.

## References

- `blueprint.md`
- `README.md`
- `ryuos-abi/src/improvement.rs`

## Updates

- 2026-03-26: Initial ADR creation
