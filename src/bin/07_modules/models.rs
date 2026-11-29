// =============================================================================
// WHY DOES `models.rs` + THE `models/` FOLDER EXIST?
// -----------------------------------------------------------------------------
// Rust does not automatically scan subfolders. `models.rs` acts as the entry
// point ("table of contents") for the `models/` directory.
//
// ADVANTAGE (Organization in larger projects):
//   - Groups related files cleanly (e.g., `models/user.rs`, `models/product.rs`).
//   - Keeps `main.rs` clean: `main.rs` only needs one line (`mod models;`)
//     instead of listing every single file.
//
// WITHOUT A SUBFOLDER (for very small projects):
//   - You could skip `models.rs` completely, place `user.rs` directly next to
//     `main.rs`, and just write `mod user;` inside `main.rs`.
// =============================================================================

// NOTE ON FILE PATHS
// - Modern style (used here): `models.rs` + `models/user.rs`
// - Older style (still valid): `models/mod.rs` + `models/user/mod.rs`
//   (Using BOTH `models.rs` and `models/mod.rs` causes a compiler error!)
// - Remember: Declare `mod user;` ONLY ONCE here. Other files access it via
//   `crate::models::user`—`mod` is not an `#include` statement.

// Loads `models/user.rs` and makes it public so `main.rs` can access it.
// Without `pub`, only `models.rs` itself could use `user`.
pub mod user;

// Private helper function: hidden from `main.rs`, but child modules
// (like `models/user.rs`) can still access it via `super::default_role()`.
fn default_role() -> String {
    String::from("Member")
}


// pub mod user;

// RE-EXPORTING WITH `pub use` (Chapter 7.4)
// Makes `User` directly accessible as `models::User` instead of `models::user::User`.
// Great when your internal folder structure (`models/user.rs`) is deeper than
// the clean public API you want callers to use.
pub use user::User;