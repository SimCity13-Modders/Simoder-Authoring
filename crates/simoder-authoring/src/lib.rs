#![forbid(unsafe_code)]
#![deny(missing_docs)]

//! Offline source-mod compiler (`simoder-build`), TypeScript-to-JavaScript (`TS -> JS`) pipeline
//! coordinator, starter mod template verifier, and vendored SDK integrity guard for
//! `Simoder-Authoring`.

pub mod compiler;
pub mod project;
pub mod sdk_guard;

pub use {compiler::*, project::*, sdk_guard::*};
