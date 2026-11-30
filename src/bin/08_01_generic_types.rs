
// GENERIC DATA TYPES
// -----------------------------------------------------------------------------
// Generics allow you to write functions, structs, enums, and methods that work
// with many different concrete types using placeholders like `<T>` (UpperCamelCase,
// short by convention—`T` stands for "type").

// SECTION 1: GENERICS IN FUNCTION DEFINITIONS

// Without generics: duplicated logic for every concrete type (`i32` vs `char`).
fn largest_i32(list: &[i32]) -> &i32 {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

fn largest_char(list: &[char]) -> &char {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

// With generics: ONE function for any comparable type `T`.
//
// WHY `<T: PartialOrd>` IS REQUIRED:
// - Unlike C++ templates (which only check errors when called), Rust requires
//   you to declare the capabilities of `T` UP FRONT in the signature.
// - Unlike Java (where every object has `.toString()`), an unconstrained `T` in
//   Rust has NO capabilities: you cannot compare (`>`), print (`{x}`), clone,
//   or mutate it—only move or drop it!
// - `PartialOrd` restricts `T` to types that support ordering comparisons (`>`, `<`).
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

// Quiz Insight ("Theorems for Free"):
// Without `unsafe` or trait bounds, a function with signature `fn(T) -> T`
// knows NOTHING about `T`, so the ONLY value it can return is the input `x` itself!
fn identity<T>(x: T) -> T {
    x
}


// =============================================================================
// SECTION 2: GENERICS IN STRUCT DEFINITIONS
// =============================================================================

// Single generic parameter `<T>`: BOTH `x` and `y` MUST have the EXACT same type.
#[derive(Debug)]
struct Point<T> {
    x: T,
    y: T,
}

// Multiple generic parameters `<T, U>`: `x` and `y` CAN have different types
// (or the same type). Tip: If a struct needs too many generic parameters,
// consider refactoring it into smaller pieces.
#[derive(Debug)]
struct MixedPoint<T, U> {
    x: T,
    y: U,
}


// =============================================================================
// SECTION 3: GENERICS IN ENUM DEFINITIONS
// =============================================================================
// The standard library's most famous enums are generic:
//
//   enum Option<T> {
//       Some(T),
//       None,
//   }
//
//   enum Result<T, E> {
//       Ok(T),
//       Err(E),
//   }
//
// This avoids duplicating enum definitions for every possible success/error type.


// =============================================================================
// SECTION 4: GENERICS IN METHOD DEFINITIONS (`impl`)
// =============================================================================

// 1. Generic `impl<T>` block: available on `Point<T>` for ANY type `T`.
//    Note: `<T>` must be declared right after `impl` so Rust knows `T` in `Point<T>`
//    is a generic type parameter and not a concrete type named `T`.
impl<T> Point<T> {
    fn x(&self) -> &T {
        &self.x
    }
}

// 2. Concrete `impl` block: available ONLY on `Point<f32>` (no `<T>` after `impl`).
//    Other types like `Point<i32>` do NOT have this method.
impl Point<f32> {
    fn distance_from_origin(&self) -> f32 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

// IMPORTANT RULE (Quiz Trap):
// You CANNOT implement both a generic method and a concrete method with the SAME name:
//
//   impl Point<i32> { fn f(&self) -> &i32 { &self.y } }
//   impl<T> Point<T> { fn f(&self) -> &T { &self.x } }
//   // ERROR: duplicate definitions with name `f` (Rust has no method specialization).

// 3. Method-level generics (`X2, Y2`) different from struct-level generics (`X1, Y1`):
//    `X1, Y1` belong to the struct; `X2, Y2` belong only to the `mixup` method.
impl<X1, Y1> MixedPoint<X1, Y1> {
    fn mixup<X2, Y2>(self, other: MixedPoint<X2, Y2>) -> MixedPoint<X1, Y2> {
        MixedPoint {
            x: self.x,
            y: other.y,
        }
    }
}


// =============================================================================
// SECTION 5: PERFORMANCE & MONOMORPHIZATION (ZERO-COST ABSTRACTION)
// =============================================================================
// Generics in Rust have ZERO runtime performance cost!
// At compile time, Rust performs **monomorphization**: it inspects every concrete
// type used with a generic and generates specialized copies under the hood.
//
// Example:
//   let integer = Some(5);   // Compiler generates `Option_i32`
//   let float = Some(5.0);   // Compiler generates `Option_f64`
//
// Result: Generic code runs just as fast as hand-written, type-specific code.


// =============================================================================
// MAIN ENTRY POINT
// =============================================================================

fn main() {
    println!("=== 1. GENERIC FUNCTIONS ===");
    let number_list = vec![34, 50, 25, 100, 65];
    let char_list = vec!['y', 'm', 'a', 'q'];

    // Non-generic versions
    println!("largest_i32:  {}", largest_i32(&number_list));
    println!("largest_char: {}", largest_char(&char_list));

    // Generic version works for BOTH slices (and any other `PartialOrd` type)
    println!("largest<T> (numbers): {}", largest(&number_list));
    println!("largest<T> (chars):   {}", largest(&char_list));
    println!("identity(42):         {}\n", identity(42));

    println!("=== 2. GENERIC STRUCTS ===");
    let int_point = Point { x: 5, y: 10 };
    let float_point: Point<f32> = Point { x: 3.0, y: 4.0 };
    // let wont_work = Point { x: 5, y: 4.0 }; // ERROR: `x` is integer, `y` is float

    println!("Point<i32>: {int_point:?}, x = {}", int_point.x());
    println!(
        "Point<f32>: {float_point:?}, distance from origin = {}",
        float_point.distance_from_origin()
    );
    // int_point.distance_from_origin(); // ERROR: method only exists for `Point<f32>`

    let p1 = MixedPoint { x: 5, y: 10.4 };
    let p2 = MixedPoint { x: "Hello", y: 'c' };
    let p3 = p1.mixup(p2); // p3 is MixedPoint<i32, char>
    println!("MixedPoint after mixup: p3.x = {}, p3.y = {}\n", p3.x, p3.y);

    println!("=== 3. GENERIC ENUMS & MONOMORPHIZATION ===");
    let some_int: Option<i32> = Some(5);
    let some_float: Option<f64> = Some(5.0);
    println!("Option<i32>: {some_int:?} | Option<f64>: {some_float:?}");
}

/*
================================================================================
                   SUMMARY & BEST PRACTICES (CHAPTER 10.1)
================================================================================

1. WHEN TO USE GENERICS
-----------------------
- Whenever you see duplicated functions, structs, or enums whose logic is
  identical and only the data types differ.
- Keep generic parameter lists small (1–3 parameters). Too many generics usually
  mean a type should be split into smaller abstractions.


2. UNCONSTRAINED `<T>` HAS NO CAPABILITIES
------------------------------------------
- Without trait bounds (like `T: PartialOrd` or `T: Display`), Rust assumes
  NOTHING about `T`—you cannot compare (`>`), print (`println!("{x}")`), or
  clone it.
- Always declare required capabilities up front in the signature.


3. `impl<T>` vs. CONCRETE `impl`
--------------------------------
- `impl<T> Point<T>`: Methods available for ALL types `T`.
- `impl Point<f32>`:  Methods available ONLY for `Point<f32>`.
- Never define a generic and a concrete method with the same name—Rust rejects
  overlapping implementations.


4. PERFORMANCE (MONOMORPHIZATION)
---------------------------------
- Generics are a **zero-cost abstraction** at runtime. The compiler generates
  concrete, type-specific machine code at compile time (slightly larger binary /
  compile time, but maximum runtime speed).
================================================================================
*/