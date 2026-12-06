//! statementkit core: parsing brokerage statement content into numbers.
//!
//! Pure functions only — no I/O, no FFI types. All parsing and derivation
//! logic lives in this crate; bindings are thin shells over it. Streaming
//! entry points take caller-fed byte chunks; the crate opens no files.
//!
//! Independent tool. Not affiliated with or endorsed by Interactive
//! Brokers LLC.

pub mod csv;
pub mod dates;
pub mod dec;
pub mod flexmap;
pub mod json;
pub mod session;
pub mod target;
mod targets;
pub mod tickers;
pub mod xml;

pub use dec::{Dec, DecError};
pub use json::Value;
pub use session::{FileSummary, SectionSummary, Session, SessionError};
pub use target::{RowRef, Target, target_names};
pub use tickers::{root_up, ticker_prefix};
