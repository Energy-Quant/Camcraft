//! Operation commands: create, edit, delete, generate, and clear the generated path.
//!
//! `GenerateOperation` is where this layer's central design choice lives:
//! generation runs in the constructor, while the world is being read
//! anyway and errors can still refuse the command (validate early). The
//! resulting path, warnings and stamp become plain fields, so `apply` and
//! `invert` are pure component writes - an undo of an unrelated edit and
//! a redo of the generation replay the identical bytes, no re-run.
//!
//! Provenance: our own domain model, following the same command pattern
//! as the import/stock siblings.

mod clear;
mod create;
mod do_not_touch;
mod edit;
mod field_refusal;
mod gates;
mod generate;
mod geometry;
mod meta;
mod recipe;
mod record_failure;
mod regenerate;

pub(in crate::commands) use create::append_position;
pub(in crate::commands) use gates::sketch_gate;
pub use clear::ClearToolpath;
pub use create::{CreateOperation, DeleteOperation, PasteOperation};
pub use do_not_touch::SetOperationDoNotTouch;
pub use edit::{ChangeOperationKind, EditOperationLinks, EditOperationParams};
pub use generate::{GenerateOperation, StagedGeneration};
pub use regenerate::{FinishedRound, RegenerateAll, RegenerateBatch, RegenerateRound};
pub use geometry::SetOperationGeometry;
pub(crate) use geometry::valid_pick;
pub use record_failure::RecordGenerationFailure;
pub use meta::{MarkOperationReviewed, RenameOperation, ReorderOperation};
pub use recipe::ApplyCutRecipe;
