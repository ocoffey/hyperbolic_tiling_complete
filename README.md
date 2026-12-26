# Tidying The Code

## Step One: Renaming

Rust casing convention for functions is `snake_case`! In `snake_case`, each letter
of each word is lowercase, and there's an underscore (`_`) between each word.
If you don't follow this convention, the editor might not correctly highlight
your code!

An example of this follows:

```rust
fn InversioninCircleforAlpha(z: Complex) -> Complex {}
// renamed to
fn inversion_in_circle_for_alpha(z: Complex) -> Complex {}
```

> The type of case that you were using is called `PascalCase`! It's the case which
> Rust uses for defining `struct`s
