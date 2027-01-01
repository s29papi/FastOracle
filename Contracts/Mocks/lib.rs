#![no_std]

mod execute;
pub use execute::{require_fastoracle, Execute, ExecuteClient, ExecutionResult};

#[path = "condiDex.rs"]
mod condi_dex;

pub use condi_dex::*;
