// =============================================================================
// TRAITS: DEFINING SHARED BEHAVIOR
// -----------------------------------------------------------------------------
// A trait defines shared functionality (a set of method signatures) that
// different types can implement—similar to interfaces in other languages.
//
// Key benefits:
// - Compile-time safety: Errors for missing methods happen at compile time,
//   not at runtime like in dynamically typed languages.
// - Zero runtime overhead: Trait bounds are checked statically at compile time.
// - Opt-in by design: A struct ONLY gains a trait's methods if you explicitly
//   write `impl TraitName for StructName`.
// =============================================================================

use std::fmt::{self, Debug, Display};


// =============================================================================
// SECTION 1: DEFINING A TRAIT & DEFAULT IMPLEMENTATIONS
// =============================================================================

pub trait Summary {
    // Required method (ends with `;`): every implementing type MUST define this.
    fn summarize_author(&self) -> String;

    // Default implementation: implementing types get this for free,
    // OR they can override it with their own custom implementation.
    // Notice that a default method can call OTHER methods in the same trait,
    // even ones that have no default implementation!
    fn summarize(&self) -> String {
        format!("(Read more from {}...)", self.summarize_author())
    }
}

// Note: It is NOT possible to call the default implementation from inside
// an overriding implementation of that same method.

// Simple trait where ALL methods have defaults (allows empty `impl Trait for Type {}`)
trait MakeNoise {
    fn make_noise(&self) {
        println!("(silence)");
    }
}

struct Dog;
struct Cat;

impl MakeNoise for Dog {
    fn make_noise(&self) {
        println!("Dog says: bark"); // Overrides default
    }
}

// Empty impl block: opts `Cat` into `MakeNoise` using the default implementation!
// Without this line, `cat.make_noise()` would NOT exist and would fail to compile.
impl MakeNoise for Cat {}


// =============================================================================
// SECTION 2: IMPLEMENTING TRAITS ON TYPES & THE ORPHAN RULE
// =============================================================================

#[allow(dead_code)]
pub struct NewsArticle {
    pub headline: String,
    pub location: String,
    pub author: String,
    pub content: String,
}

impl Summary for NewsArticle {
    fn summarize_author(&self) -> String {
        self.author.clone()
    }

    // Overriding the default `summarize` method with custom behavior
    fn summarize(&self) -> String {
        format!("{}, by {} ({})", self.headline, self.author, self.location)
    }
}

#[allow(dead_code)]
pub struct SocialPost {
    pub username: String,
    pub content: String,
    pub reply: bool,
    pub repost: bool,
}

// `SocialPost` only implements `summarize_author` and inherits the default `summarize()`!
impl Summary for SocialPost {
    fn summarize_author(&self) -> String {
        format!("@{}", self.username)
    }
}

// Implementing an EXTERNAL trait (`std::fmt::Display`) on a LOCAL type (`SocialPost`)
// is ALLOWED by the Orphan Rule!
impl Display for SocialPost {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.username, self.content)
    }
}

// -----------------------------------------------------------------------------
// COHERENCE & THE ORPHAN RULE (Important Rust Rule!)
// You can implement a trait on a type ONLY if AT LEAST ONE of them is local
// to your crate:
//   [OK] Local trait (`Summary`)  on local type (`SocialPost`)
//   [OK] Local trait (`Summary`)  on external type (`Vec<T>`)
//   [OK] External trait (`Display`) on local type (`SocialPost`)
//   [NO] External trait (`Display`) on external type (`Vec<T>`) -> COMPILER ERROR!
//
// Why? Prevents two different crates from implementing the same trait for the
// same type, which would leave Rust unable to know which implementation to use.
// -----------------------------------------------------------------------------
// Note on scope: To call a trait's methods (e.g., `post.summarize()`), BOTH
// the type AND the trait must be brought into scope (`use crate::Summary;`).


// =============================================================================
// SECTION 3: TRAITS AS PARAMETERS (`impl Trait`, TRAIT BOUNDS, `+`, `where`)
// =============================================================================

// 1. `impl Trait` syntax (concise syntax sugar for simple cases)
pub fn notify(item: &impl Summary) {
    println!("Breaking news! {}", item.summarize());
}

// 2. Full Trait Bound syntax (equivalent to `notify` above, but more flexible)
pub fn notify_bound<T: Summary>(item: &T) {
    println!("Breaking news (bound)! {}", item.summarize());
}

// 3. Difference with MULTIPLE parameters:
//    - `impl Trait` allows `item1` and `item2` to be DIFFERENT concrete types
//      (e.g., one `NewsArticle` and one `SocialPost`).
pub fn notify_different(item1: &impl Summary, item2: &impl Summary) {
    println!("Diff 1: {} | Diff 2: {}", item1.summarize(), item2.summarize());
}

//    - Generic `<T: Summary>` FORCES `item1` and `item2` to be the EXACT SAME type!
pub fn notify_same<T: Summary>(item1: &T, item2: &T) {
    println!("Same 1: {} | Same 2: {}", item1.summarize(), item2.summarize());
}

// 4. Multiple Trait Bounds with `+`
//    `+` means AND: `item` MUST implement BOTH `Summary` AND `Display`.
pub fn notify_and_display<T: Summary + Display>(item: &T) {
    println!("Summary: {} | Full Display: {}", item.summarize(), item);
}

// 5. Cleaner signatures with `where` clauses
//    Avoids cluttered function headers when multiple generics have multiple bounds.
//    - `T` must support `{}` formatting (`Display`) AND `.clone()` (`Clone`).
//    - `U` must support `.clone()` (`Clone`) AND `{:?}` formatting (`Debug`).
fn clone_and_format<T, U>(t: &T, u: &U) -> String
where
    T: Display + Clone,
    U: Clone + Debug,
{
    let t_copy = t.clone();
    let u_copy = u.clone();
    format!("t = {t_copy}, u = {u_copy:?}")
}


// =============================================================================
// SECTION 4: RETURNING TYPES THAT IMPLEMENT TRAITS (`-> impl Trait`)
// =============================================================================

// Inside, this function simply constructs and returns a concrete `SocialPost`.
// The trick of `-> impl Summary` is that it HIDES the exact concrete struct type
// from the caller! It only promises: "You will get back *something* that
// implements `Summary`—just call `.summarize()` on it, you don't need to care
// what the actual struct name is."
// (This becomes super useful in Ch. 13 for Closures & Iterators, whose real
// compiler-generated types are huge or unnameable.)
fn returns_summarizable() -> impl Summary {
    SocialPost {
        username: String::from("horse_ebooks"),
        content: String::from("of course, as you probably already know, people"),
        reply: false,
        repost: false,
    }
}

// TWO IMPORTANT LIMITATIONS OF `-> impl Trait`:
//
// Limitation 1 (Single Concrete Type Only):
//   You CANNOT return a `NewsArticle` in an `if` branch and a `SocialPost` in an
//   `else` branch with `-> impl Summary` (needs `Box<dyn Summary>`, Chapter 18).
//
// Limitation 2 (Opaque Return Type — Quiz Trap!):
//   fn displayable<T: Display>(t: T) -> impl Display { t }
//   let mut s2 = displayable(String::from("hello"));
//   // s2.push_str(" world"); // ERROR! Caller ONLY knows `s2` implements `Display`,
//                             // NOT that it is a `String`! (Use `-> T` to keep the type.)


// =============================================================================
// SECTION 5: CONDITIONAL METHOD IMPLEMENTATIONS & BLANKET IMPLEMENTATIONS
// =============================================================================

struct Pair<T> {
    x: T,
    y: T,
}

// Available for ALL `Pair<T>` regardless of what `T` is
impl<T> Pair<T> {
    fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}

// Conditionally implemented ONLY when `T` implements BOTH `Display` AND `PartialOrd`!
impl<T: Display + PartialOrd> Pair<T> {
    fn cmp_display(&self) {
        if self.x >= self.y {
            println!("The largest member is x = {}", self.x);
        } else {
            println!("The largest member is y = {}", self.y);
        }
    }
}

// BLANKET IMPLEMENTATIONS:
// Implementing a trait for ANY type that already implements another trait.
// Famous standard library example:
//   impl<T: Display> ToString for T { ... }
// Because of this blanket impl, ANY type implementing `Display` (like `i32`
// or our `SocialPost` above!) automatically gets `.to_string()` for free!


// =============================================================================
// SECTION 6: COMMON BUILT-IN STANDARD LIBRARY TRAITS (`#[derive(...)]`)
// -----------------------------------------------------------------------------
// You will see these built-in "capability certificates" everywhere in Rust.
// Most of them can be auto-generated with `#[derive(...)]` (except `Display`):
//
// - `Debug`      : Enables developer formatting `{:?}` and `{:#?}`
// - `Display`    : Enables user-facing formatting `{}` (must be implemented manually)
// - `PartialEq`  : Enables equality comparisons (`==`, `!=`)
// - `PartialOrd` : Enables ordering comparisons (`<`, `>`, `<=`, `>=`)
// - `Clone`      : Enables explicit deep copies via `.clone()`
// - `Copy`       : Enables implicit cheap stack copies (no move on assignment;
//                  only allowed if all fields are `Copy`, e.g., numbers, bool, char)
// - `Default`    : Provides a default "empty/zero" value via `Type::default()`
// =============================================================================

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
struct Score(i32);

// `Display` cannot be derived—implement it manually when you want clean user output.
impl Display for Score {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} pts", self.0)
    }
}

fn demo_builtin_traits() {
    println!("=== 5. COMMON BUILT-IN TRAITS (`#[derive]`) ===");
    let default_score = Score::default(); // Default -> Score(0)
    let a = Score(10);
    let b = a;                            // Copy -> `a` is NOT moved, still usable!
    let c = Score(25).clone();            // Clone -> explicit copy

    println!("Debug:   {a:?} | Display: {a} | Default: {default_score}");
    println!("PartialEq  (a == b): {}", a == b);
    println!("PartialOrd (c > a):  {}", c > a);
}


// =============================================================================
// MAIN ENTRY POINT
// =============================================================================

fn main() {
    println!("=== 1. TRAITS & DEFAULT IMPLEMENTATIONS ===");
    let article = NewsArticle {
        headline: String::from("Penguins win the Stanley Cup Championship!"),
        location: String::from("Pittsburgh, PA, USA"),
        author: String::from("Iceburgh"),
        content: String::from("The Pittsburgh Penguins are the best hockey team."),
    };

    let post = SocialPost {
        username: String::from("horse_ebooks"),
        content: String::from("of course, as you probably already know, people"),
        reply: false,
        repost: false,
    };

    println!("Article (overridden): {}", article.summarize());
    println!("Post (default impl):  {}", post.summarize());

    let dog = Dog;
    let cat = Cat;
    dog.make_noise();
    cat.make_noise(); // Uses default "(silence)"
    println!();

    println!("=== 2. TRAITS AS PARAMETERS, `+` & `where` ===");
    notify(&article);
    notify_bound(&post);
    notify_different(&article, &post); // Different types allowed via `impl Summary`
    notify_same(&post, &post);         // Same concrete type enforced via `<T: Summary>`
    notify_and_display(&post);         // Works because `SocialPost` implements `Summary + Display`
    // notify_and_display(&article);   // ERROR: `NewsArticle` does not implement `Display`

    let formatted = clone_and_format(&"Rust", &vec![1, 2, 3]);
    println!("where clause demo: {formatted}\n");

    println!("=== 3. RETURNING `impl Trait` ===");
    let generated = returns_summarizable();
    println!("Returned summarizable: {}\n", generated.summarize());

    println!("=== 4. CONDITIONAL METHODS & BLANKET IMPLS ===");
    let number_pair = Pair::new(10, 25);
    number_pair.cmp_display(); // Works: `i32` implements `Display + PartialOrd`

    let _dog_pair = Pair::new(Dog, Dog);
    // _dog_pair.cmp_display(); // ERROR: `Dog` does not implement `Display` or `PartialOrd`

    // Blanket implementation demo (`impl<T: Display> ToString for T`):
    let num_str = 3.to_string();
    let post_str = post.to_string(); // Works automatically because we implemented `Display`!
    println!("Blanket .to_string() on i32:        {num_str}");
    println!("Blanket .to_string() on SocialPost: {post_str}\n");

    demo_builtin_traits();
}

/*
================================================================================
                   SUMMARY & BEST PRACTICES (CHAPTER 10.2)
================================================================================

1. TRAITS & DEFAULT IMPLEMENTATIONS
-----------------------------------
- Define shared behavior with `trait Name { ... }` and opt in explicitly with
  `impl Trait for Type { ... }` (types never inherit traits automatically).
- Use default implementations when most types share common logic; default
  methods can call other (required) methods of the same trait.
- Use an empty `impl Trait for Type {}` to adopt all default methods as-is.


2. ORPHAN RULE (COHERENCE)
--------------------------
- You may implement a trait on a type ONLY if the trait, the type, or both
  are local to your crate.
- External trait + external type (e.g., `impl Display for Vec<T>`) is forbidden
  to prevent conflicting implementations across crates.


3. `impl Trait` vs. TRAIT BOUNDS vs. `where`
--------------------------------------------
- `fn f(x: &impl Summary)`: Best for short, simple signatures or when multiple
  parameters may have DIFFERENT concrete types.
- `fn f<T: Summary>(x: &T, y: &T)`: Required when multiple parameters MUST
  have the EXACT SAME concrete type.
- `+` means AND (`T: Display + Clone` requires BOTH traits).
- `where` clauses: Always prefer `where` once you have 2+ generics or multiple
  `+` bounds—keeps function signatures clean and readable.


4. RETURNING `-> impl Trait`
----------------------------
- Great for hiding complex concrete return types (like iterators/closures).
- Limitation 1: Every branch in the function must return the SAME concrete type.
- Limitation 2: Callers can ONLY use methods from the trait—concrete type
  methods (like `String::push_str`) are hidden behind `impl Trait`.


5. CONDITIONAL & BLANKET IMPLEMENTATIONS
----------------------------------------
- Put trait bounds on an `impl<T: Bound> MyStruct<T>` block to expose extra
  methods only when `T` supports those capabilities.
- Blanket impls (`impl<T: Display> ToString for T`) automatically provide one
  trait for every type that already implements another.


6. COMMON BUILT-IN TRAITS CHEAT SHEET
-------------------------------------
- `Debug` (`{:?}`), `Clone` (`.clone()`), `Copy` (stack copy), `PartialEq` (`==`),
  `PartialOrd` (`<`/`>`), `Default` (`::default()`) -> usually use `#[derive(...)]`!
- `Display` (`{}`) -> implement manually for clean user-facing output.
- Best practice: Almost always put `#[derive(Debug)]` on your structs/enums,
  and add `Clone`, `PartialEq`, etc. as needed.
================================================================================
*/