// The README is the crate documentation, so its usage example runs as a doc test.
#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

mod analysis;
mod cli;
mod error;
pub mod json;
mod report;

pub use analysis::{Budget, Finding, check, propose};
pub use cli::{Outcome, run};
pub use error::Error;
pub use report::{render_json, render_md};
