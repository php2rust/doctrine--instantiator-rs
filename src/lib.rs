//! Port of doctrine/instantiator 2.2.0: blank instances of a class without
//! running its constructor, on persistence's class registry
//! (`php2rs_doctrine_persistence::php_reflection`). See README.md for
//! the contract.
//!
//! Doctrine source copyright (c) Doctrine Project; distributed under MIT.
//!
//! Upstream: none

#![forbid(unsafe_code)]

#[cfg(doctest)]
#[doc = include_str!("../docs/port.md")]
struct ReadmeExample;

pub mod exception;
mod instantiator;
mod instantiator_interface;
mod poison;

pub use instantiator::{Instantiator, declare_classes};
pub use instantiator_interface::InstantiatorInterface;
