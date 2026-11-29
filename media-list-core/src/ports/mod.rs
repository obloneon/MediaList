//! Boundary traits implemented by frontends.

/// Confirmation boundary.
pub mod confirmer;
/// Persistence boundary.
pub mod list_store;

pub use confirmer::Confirmer;
pub use list_store::ListStore;
