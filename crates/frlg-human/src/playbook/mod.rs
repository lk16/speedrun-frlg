//! The observable-rule playbook (`human-run/playbook/DESIGN.md`).
//!
//! - [`schema`]: the serde types of `human-run/playbook/playbook.json` (data, mutable by the optimiser).
//! - [`obs`]: the observation struct, the honesty boundary. Both executors build it.
//! - [`engine`]: the one rule evaluator both executors call.
pub mod engine;
pub mod obs;
pub mod schema;

pub use engine::{BattleMem, EncDecision, Engine};
pub use obs::Obs;
pub use schema::Playbook;

/// The committed playbook, relative to the repository root.
pub const PLAYBOOK_JSON: &str = "human-run/playbook/playbook.json";
/// Its generated rendering.
pub const PLAYBOOK_MD: &str = "human-run/playbook/playbook.md";

/// Parse a playbook.
pub fn parse(text: &str) -> Result<Playbook, String> {
    serde_json::from_str(text).map_err(|e| e.to_string())
}
