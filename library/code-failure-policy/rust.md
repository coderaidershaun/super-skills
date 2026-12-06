# Failure Policy: Rust

Rust form of rules of `code-failure-policy/SKILL.md`, under same heading.

## Class lives on error type

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailureClass { Halt, Reset, Retry, Reject }

impl SyncError {
    pub fn failure_class(&self) -> FailureClass {
        match self {
            SyncError::ChecksumMismatch { .. } => FailureClass::Halt,
            SyncError::SequenceGap { .. } => FailureClass::Reset,
            SyncError::Timeout { .. } => FailureClass::Retry,
            SyncError::Malformed { .. } => FailureClass::Reject,
        }
    }
}
```

- [ ] One `FailureClass` enum for whole crate. It lives in shared data module.
- [ ] `match` has no `_ =>` arm. New variant must not get class by accident.
- [ ] `anyhow` in `main` only prints. Supervisor acts on typed error before that.

## One supervisor

- [ ] Lower code returns error with `?`.
- [ ] No `std::process::exit` and no panic for HALT in lower code.
- [ ] No `let _ =` on `Result`.

## RETRY

- [ ] No bare `loop` around call.
