//! Shared logic for the `script-tools` binary.
//!
//! The binary provides subcommands that replace the bulk logic of the
//! bash scripts in `scripts/`.  Most of the work is done by shelling out
//! to `curl` for HTTP and by parsing the (small, predictable) JSON
//! responses with tiny string helpers instead of pulling in a JSON
//! dependency.  Pure functions are unit tested in each module.

pub mod audio;
pub mod file;
pub mod git_helpers;
pub mod hypothetical;
pub mod opencode;
pub mod openrouter;
pub mod pretty_json;
pub mod slack;
pub mod time;
