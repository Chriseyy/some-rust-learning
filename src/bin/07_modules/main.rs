// =============================================================================
// PACKAGES, CRATES, MODULES & PATHS (Chapter 7.1 – 7.3)
// =============================================================================
// - Packages: A Cargo feature that lets you build, test, and share crates.
// - Crates: A tree of modules that produces a library (`lib.rs`) or binary (`main.rs`).
// - Modules & `use`: Control the organization, scope, and privacy of paths.
// - Paths: Name an item (struct, enum, function, module) in the module tree.
//
// BEST PRACTICE (Binary + Library in one Package):
//   - Define the module tree in `src/lib.rs` (public API).
//   - Keep `src/main.rs` minimal: it calls `lib.rs` using the package name,
//     acting like an external client that can only use the public API.
// =============================================================================

// 1. Register external files as modules in the crate tree
mod math;
mod models;

// 2. Inline module demonstrating NESTED PRIVACY & SIBLING RULES (Chapter 7.3)
//    - Privacy by default: All items are private to PARENT modules.
//    - Child modules CAN see private items in their parent/ancestor modules.
//    - Siblings (items in the same module) CAN see each other even without `pub`.
//    - Making a module `pub` does NOT make its inner items `pub`!
mod greetings {
    // `inner` must be `pub` AND `say_hi` must be `pub` for `main()` to call it.
    pub mod inner {
        pub fn say_hi(name: &str) {
            // Child module calling a private function in its parent via `super::`
            println!("Hi, {name}! {}", super::secret_suffix());
        }
    }

    // `greetings::welcome` and `greetings::inner` are siblings -> relative path works!
    pub fn welcome(name: &str) {
        inner::say_hi(name);
    }

    // Private to `main()`, but visible to child module `inner` via `super::`
    fn secret_suffix() -> &'static str {
        "(from inline module)"
    }
}

// 3. `super::` NAVIGATION EXAMPLE (like `..` in a filesystem)
//    `super::` always jumps UP to the parent module.
mod alpha {
    pub fn call_root_helper() {
        // Parent of `alpha` is `crate` (the root), so `super::root_helper()`
        // calls the function at the crate root.
        super::root_helper();
    }
}

fn root_helper() {
    println!("Called root_helper() via `super::` from inside `alpha`!");
}

// 4. Bring items into scope with `use` & aliasing with `as`
use crate::models::user::{AccountStatus, Coordinates, User};
use crate::math::add_with_bonus as add_bonus;




// - `use` creates a shortcut (like a symlink) to reduce verbosity.
//   IMPORTANT: `use` does NOT copy code from one module to another!
// - Privacy still applies: `use` can only import items you are allowed to see.
// --- 1. SCOPE TRAP: `use` ONLY APPLIES TO ITS OWN SCOPE ---
// A `use` statement at the crate root is NOT automatically visible inside child modules!
mod scope_trap_demo {
    // If `main.rs` has `use crate::math;`, this child module CANNOT just write `math::...`
    // unless it either:
    //   a) writes its own `use crate::math;`, OR
    //   b) references the parent's shortcut via `super::...`.
    use crate::math; // Idiomatic for functions: import the parent module, not the function

    pub fn run() {
        // Calling `math::add_with_bonus` makes it obvious the function isn't defined locally.
        let total = math::add_with_bonus(2, 3);
        println!("Scope-safe call via parent module: {total}");
    }
}

// --- 2. IDIOMATIC `use` CONVENTIONS & NAME CONFLICTS ---
// - Functions:      Import the PARENT module (`use crate::math;` -> `math::add_with_bonus()`)
// - Structs/Enums:  Import the FULL path (`use std::collections::HashMap;` -> `HashMap::new()`)
// - External crates: Add to `Cargo.toml` (e.g. `rand = "0.8.5"`), then `use rand::Rng;`.
//   Note: `std` is also an external crate, but shipped with Rust (no `Cargo.toml` entry needed).
//
// EXCEPTION (Name Conflicts): Two types with the same name (`Result`) cannot both be
// imported directly. Solve it in one of two idiomatic ways:
//   Option A (parent modules): `use std::fmt; use std::io;` -> `fmt::Result` vs `io::Result<()>`
//   Option B (`as` alias):     `use std::fmt::Result; use std::io::Result as IoResult;`
use std::collections::HashMap;
use std::fmt::Result as FmtResult;
use std::io::{self, Write}; // Nested path + `self`: imports BOTH `std::io` AND `std::io::Write`

// --- 3. GLOB OPERATOR (`*`) & QUIZ TRAP ---
// `use path::*;` imports ALL *public* items in `path` into the current scope.
// CAUTION: Avoid in normal code! It makes it hard to tell where names come from,
// and dependency updates can cause unexpected name collisions.
// Common valid uses: unit test modules (`use super::*;`) and preludes.
mod glob_demo {
    pub fn a() -> &'static str { "a" }
    #[allow(dead_code)]
    fn b() -> &'static str { "private b" } // NEVER imported by `*` because it's private!
    pub mod child {
        pub fn c() -> &'static str { "c" }
    }
}

fn demo_use_keyword() {
    println!("\n=== CHAPTER 7.4: `use`, `pub use`, NESTED PATHS & GLOB ===");

    // 1. Scope demo
    scope_trap_demo::run();

    // 2. Re-export demo (`pub use user::User;` in `models.rs`):
    //    We can now access `User` directly via `models::User` (shorter than `models::user::User`)
    let reexported_user = models::User::new("Bob", "secret");
    println!("Re-exported user: {}", reexported_user.name);

    // 3. Idiomatic struct import (`HashMap`)
    let mut scores = HashMap::new();
    scores.insert("Alice", 10);
    println!("HashMap scores: {scores:?}");

    // 4. Nested path with `self` (`std::io` + `std::io::Write`) & `as` alias (`FmtResult`)
    let mut buf: Vec<u8> = Vec::new();
    let _: io::Result<()> = writeln!(&mut buf, "Written using std::io::Write!");
    let _: FmtResult = Ok(());
    println!("{}", String::from_utf8_lossy(&buf).trim());

    // 5. Glob (`*`) + alias inside a local scope:
    //    Imports `a` and `child` (all public items), plus `child` aliased as `alias`.
    //    Note: `b` is still inaccessible (private).
    //    All valid paths here (without crate/self/super):
    //      - to `a`: `glob_demo::a()`, `a()`
    //      - to `c`: `glob_demo::child::c()`, `child::c()`, `alias::c()`
    use glob_demo::{*, child as alias};
    println!("Glob & alias: {}, {}, {}", a(), child::c(), alias::c());
}



fn main() {
    // --- ABSOLUTE vs. RELATIVE PATHS (Chapter 7.3) ---
    // Absolute path: starts with `crate::` (like `/` in a filesystem).
    // Generally preferred, because item definitions and callers often move independently.
    let sum_abs = crate::math::add_with_bonus(5, 7);

    // Relative path: starts from the current module (`math` is a sibling of `main`).
    let sum_rel = math::add_with_bonus(5, 7);

    // Shortcut via `use ... as`
    let sum_alias = add_bonus(5, 7);
    println!("Sums (abs / rel / alias): {sum_abs} / {sum_rel} / {sum_alias}");

    // --- PUBLIC vs. PRIVATE STRUCT FIELDS ---
    let mut user = User::new("Alice", "rust123");
    user.name = String::from("Alicia"); // Allowed: `name` is `pub`
    // user.password = String::from("hack"); // ERROR: `password` is private

    // --- PUBLIC TUPLE STRUCT FIELDS ---
    let mut pos = Coordinates::origin();
    pos.0 += 10; // Allowed: field `.0` is `pub i32`
    // pos.1 += 5; // ERROR: field `.1` is private `i32`
    println!("Position: ({}, {})", pos.0, pos.y());

    // --- PUBLIC ENUM (all variants are public automatically) ---
    user.status = AccountStatus::Suspended;

    println!("User: {} | Role: {} | Status: {:?}", user.name, user.role, user.status);
    println!("Password valid? {}", user.check_password("rust123"));

    // --- INLINE NESTED MODULE & `super::` ---
    greetings::inner::say_hi(&user.name);
    greetings::welcome(&user.name);
    alpha::call_root_helper();

    demo_use_keyword();
}


/*
================================================================================
                  SUMMARY & BEST PRACTICES (CHAPTER 7)
================================================================================

1. IDIOMATIC `use` CONVENTIONS
------------------------------
- Functions: Import the PARENT module (`use crate::math;` -> `math::add_with_bonus()`).
  Why: Makes it immediately clear at the call site that the function is NOT defined
  locally, while still avoiding repetitive full paths.
- Structs, Enums & Traits: Import the FULL path (`use std::collections::HashMap;`).
  Why: Standard Rust convention; reads cleanly (`HashMap::new()`).
- Name Conflicts (e.g., `std::fmt::Result` vs. `std::io::Result`):
  Either import their parent modules (`fmt::Result`, `io::Result`) OR rename one
  with `as` (`use std::io::Result as IoResult;`).
- Scope Rule: A `use` statement only applies to the exact scope/module it is in—
  child modules do NOT automatically inherit parent `use` shortcuts.


2. ABSOLUTE (`crate::`) vs. RELATIVE (`super::`) PATHS
------------------------------------------------------
- Prefer ABSOLUTE paths (`crate::...`) in general: definitions and callers are
  often moved independently during refactoring.
- Use RELATIVE paths (`super::...`) when a child module and its parent are tightly
  coupled and would likely be moved together (e.g., `models/user.rs` -> `models.rs`).


3. PRIVACY & `pub` RULES
------------------------
- Everything is private to PARENT modules by default.
- Child modules CAN access private items in their parent/ancestor modules.
- Siblings (items in the same module) CAN access each other without `pub`.
- `pub mod` only opens the container; inner items (`fn`, `struct`, etc.) still
  need their own `pub` keyword.
- `pub struct` (including tuple structs): fields remain PRIVATE by default.
  If any field is private, provide a public constructor (e.g., `User::new()`).
- `pub enum`: ALL variants become PUBLIC automatically.


4. RE-EXPORTING (`pub use`), NESTED PATHS & GLOB (`*`)
------------------------------------------------------
- `pub use`: Separates your internal module layout from your clean public API
  (e.g., exposing `models::User` instead of `models::user::User`).
- Nested paths: Group shared prefixes (`use std::io::{self, Write};`).
- Glob (`use path::*;`): Imports all *public* items. Avoid in regular code
  (causes unclear origins and hidden name collisions on dependency updates).
  Mainly used in unit tests (`use super::*;`) and preludes.


5. PACKAGE ARCHITECTURE (BINARY + LIBRARY)
------------------------------------------
- If a package has both `src/lib.rs` and `src/main.rs`, define the module tree
  in `src/lib.rs` and keep `src/main.rs` minimal—calling `lib.rs` via the package
  name. This forces `main.rs` to act as an external client of your public API.
================================================================================

6. SEPARATING MODULES INTO FILES 
----------------------------------------------
- `mod` is NOT `#include`: You only declare `mod name;` ONCE in the entire
  module tree (in its parent). Other files refer to it via paths (`crate::...`)
  or `use`—never declare `mod` a second time for the same file.
- `use` does NOT compile files: Only `mod` tells the compiler to load a file.
- File mapping (Modern / Idiomatic style):
    - Root module `mod models;`       -> `models.rs`
    - Submodule   `pub mod user;`     -> `models/user.rs`
- Older style (still supported, avoid in new code):
    - `models/mod.rs` and `models/user/mod.rs`
    - Downside: Having many tabs named `mod.rs` open in an editor is confusing.
    - ERROR: Never use BOTH styles for the same module (e.g., `models.rs` AND `models/mod.rs`).
- Hidden submodules + Re-exporting (Quiz pattern):
    - If `engine.rs` has `mod analysis; pub use analysis::*;`, external crates
      call `foobar::engine::run()` directly (they never see `analysis`).


*/