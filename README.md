# Tidying the Code

## Renaming Functions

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

## Confirming Test Quality

I went through each function within the unit tests, and confirmed that they were
testing functions that were actually used within the code!

After this confirmation, the program was run once again, to confirm proper outputs
still occurred. This output has been renamed to `correct_output.png`, and will be
used within later testing to ensure algorithmic correctness.

## Renaming Variables

Similar to function renaming, variables should be `snake_case`.

```rust
let Aperture = (z2.argument() - z3.argument()) / 2.0;
// renamed to
let aperture = (z2.argument() - z3.argument()) / 2.0;
```

## Commenting out Unused Code

I wasn't sure which particular sections you might make use of in the future. For
the time being, I commented out all currently unused functions/lines (the Zed editor
showcases which lines are unused).

## Removing Excess Mutability

Many variables are declared mutably, when they don't need to be. Most of the cases
occur when variables are named mutable, but are only ever used for copying data
into a future variable.

Currently, I'm removing the mutability, to ensure more safe use of these variables
within future iteration. There's potential for reworking these sections to make
use of a singular mutable variable, which reintroduces mutability within an allowed
scope.

```rust
let mut z3 = Complex {
    real: 1.0,
    imag: 0.0,
};
// changed to
let z3 = Complex {
    real: 1.0,
    imag: 0.0,
};
```

## Removed Unnecessary Variable Declarations

There are many sections which declare a variable, in order to return it. Rust allows
fully implicit returns, which means we don't need to define an intermediary variable.
We can instead directly return a created struct!

```rust
fn conjugate(&self) -> Complex {
    let conj = Complex {
        real: self.real,
        imag: -self.imag,
    };
    conj
}
// changed to
fn conjugate(&self) -> Complex {
    Complex {
        real: self.real,
        imag: -self.imag,
    }
}
```

## Converting Declared Functions into Existing Implementations

There are several functions which define known `impl`ementations for the Rust language.
Several of these occur as simple mathematical operations such as addition. By defining
these with language-known `impl`'s, we hold the potential to easily perform more
derived operations with them in the future.

```rust
fn add(z: Complex, w: Complex) -> Complex {
    Complex {
        real: z.real + w.real,
        imag: z.imag + w.imag,
    }
}
// changed to
impl Add for Complex {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Complex {
            real: self.real + other.real,
            imag: self.imag + other.imag,
        }
    }
}
```

This section also included updating the layout for multiple sections
of code which relied on these methods.

```rust
let w1 = subtract(z, COMPLEX_CENTRE);
// update to
let w1 = z.sub(COMPLEX_CENTRE);
```

In the future, this section will be updated to use symbolic notation for
such operations.

```rust
let w1 = z.sub(COMPLEX_CENTRE);
// will update to
let w1 = z - COMPLEX_CENTRE;
```

## Isolating Static Components

Many static values redundantly define information. In order to reduce
the amount of places particular variables are defined (which increases
difficulty in the case of change), we can define component variables which
more complex static variables make use of!

```rust
static HEXAGON_ROTATION_ANGLE: Complex = Complex {
    real: 0.5,
    imag: 0.86602540378443865,
};

static DOUBLE_HEXAGON_ROTATION_ANGLE: Complex = Complex {
    real: -0.5,
    imag: 0.86602540378443865,
};

// converted to
static HEX_REAL: f64 = 0.5;
static HEX_IMAG: f64 = 0.86602540378443865;

static HEXAGON_ROTATION_ANGLE: Complex = Complex {
    real: HEX_REAL,
    imag: HEX_IMAG,
};

static DOUBLE_HEXAGON_ROTATION_ANGLE: Complex = Complex {
    real: -HEX_REAL,
    imag: HEX_IMAG,
};
```

## Moving Functions and Static Variable Outside `main()`

Functions are rarely defined within other functions! To maintain this principle,
all functions have been moved outside of the `main()` function.

Similarly, static variable tend to be defined outside the scope of a function
(to signify that the entire program has access to its use).

## Redefine Functions as Methods

Many functions take a `Complex` struct as input, and produce a `Complex` as output.
Any time we define a function which takes a struct among its arguments, we have
the option to instead define this function as a method (by attaching it _to_ the
struct in question). This can assist in clarity and potential code reusability,
as structs which build upon `Complex` could trivially implement these functions.

```rust
fn elliptic_rotation_about_zero(z: Complex) -> Complex {
    z.mul(HEXAGON_ROTATION_ANGLE)
}
// transformed to
impl Complex {
    fn elliptic_rotation_about_zero(&self) -> Self {
        self.mul(HEXAGON_ROTATION_ANGLE)
    }
}
```

An additional reason to define these functions in terms of `self` is to assist with
data encapsulation. Ideally, any function that directly modifies values of a given
struct should be attached to that struct itself. This prevents some potential of
data leakage, since functions outside of the struct don't have direct access to
the innards of a struct; they have to go through the struct's predefined means
of access.

## Minimizing Logic Branches

This required more involvement. Effectively, I'm trying to streamline and condense
sections to be more readable while maintaining or improving factors of speed.
This may involve adding or removing explicit comparisons in places.

Consider the below example:

```rust
fn argument(&self) -> f64 {
    if self.real == 0.0 {
        if self.imag >= 0.0 { 0.5 * PI } else { 1.5 * PI }
    } else {
        if self.imag >= 0.0 {
            if self.real > 0.0 {
                (self.imag / self.real).atan()
            } else {
                (self.imag / self.real).atan() + PI
            }
        } else {
            if self.real < 0.0 {
                (self.imag / self.real).atan() + PI
            } else {
                (self.imag / self.real).atan() + 2.0 * PI
            }
        }
    }
}
// rewritten to
fn argument(&self) -> f64 {
    match (self.real.partial_cmp(&0.0).unwrap(), self.imag >= 0.0) {
        (Ordering::Equal, true) => 0.5 * PI,
        (Ordering::Equal, false) => 1.5 * PI,
        (Ordering::Greater, true) => (self.imag / self.real).atan(),
        (Ordering::Greater, false) => (self.imag / self.real).atan() + 2.0 * PI,
        (Ordering::Less, _) => (self.imag / self.real).atan() + PI,
    }
}
```

Here, I first identified two features of comparison. The `real` field was compared
against `0.0`, and required its comparative ordering to be known. The `imag` field
only ever compares to if it's `>= 0.0`, so it's able to be rewritten as a boolean
comparison.

These comparisons are able to be combined into one match statement, which can then
comprehensively match against the options. This allows for easier interpretation
for future developers, while maintaining comparative speed.

An `unwrap()` is used here because the ordering comparison should never return `None`.

An additional example of this is below:

```rust
fn inital_flag_for_unit_disc(&self) -> i8 {
    let r2 = self.abs2();
    if r2 > 1.0 {
        0
    } else {
        let angle = (self.argument() / (2.0 * PI) * 6.0) as u8;
        if angle == 0 {
            1
        } else if angle == 1 {
            -1
        } else if angle == 2 {
            1
        } else if angle == 3 {
            -1
        } else if angle == 4 {
            1
        } else {
            -1
        }
    }
}
// changed to
fn inital_flag_for_unit_disc(&self) -> i8 {
    match self.abs2() > 1.0 {
        true => 0,
        false => match (self.argument() / (2.0 * PI) * 6.0) as u8 {
            0 | 2 | 4 => 1,
            _ => -1,
        },
    }
}
```

## Reducing Variable Declarations

Many operations within this code call a function, store its result in some variable,
then call another function using that variable, only to store the result in an additional
variable.

Since functions were redefined as methods which tend to return `Self`, we can chain
the method calls to streamline the process, and remove any explicit declaration/assignments
of "one time use" variables.

```rust
fn move_closer_to_zero(&self) -> Self {
    let w1 = self.move_to_first_hyperbolic_quadrant();
    let w2 = w1.flip_about_alpha();
    let w3 = w2.move_to_right_third_plane();
    w3
}
// changed to
fn move_closer_to_zero(&self) -> Self {
    self.move_to_first_hyperbolic_quadrant()
        .flip_about_alpha()
        .move_to_right_third_plane()
}
```

## Consolidating Redundancy

This occurs mostly within the elliptic rotation algorithms. Each of `elliptic_rotation_about_zero`
and `elliptic_rotation_about_alpha` share significant amounts of code between
their iterations. It makes more sense to consolidate this code to a singular function,
which minimizes the potential for simple mistakes. For the sections that diverge,
we can define a simple `enum` to signify which of the particular functions we want
to use!

```rust
fn elliptic_rotation_about_zero(&self) -> Self {
    self.mul(HEXAGON_ROTATION_ANGLE)
}

fn double_elliptic_rotation_about_zero(&self) -> Self {
    self.mul(DOUBLE_HEXAGON_ROTATION_ANGLE)
}

fn backwards_double_elliptic_rotation_about_zero(&self) -> Self {
    self.mul(BACKWARDS_DOUBLE_HEXAGON_ROTATION_ANGLE)
}
// changed to
enum ZeroOp {
    EllRot,
    DubEllRot,
    BackEllRot,
}

fn zero_rot_ops(&self, op: ZeroOp) -> Self {
    self.mul(
        match op {
            ZeroOp::EllRot => HEXAGON_ROTATION_ANGLE,
            ZeroOp::DubEllRot => DOUBLE_HEXAGON_ROTATION_ANGLE,
            ZeroOp::BackEllRot => BACKWARDS_DOUBLE_HEXAGON_ROTATION_ANGLE,
        }
    )
}
```

## Converting Continuously Redefined Variables into Statics

Instead of redefining known variables on each call to this function,
we can define them as static values outside the scope of the function.
Although the Rust compiler likely optimizes the initial inefficiency away,
it's still best practice to define static definitions as such!

```rust
fn move_to_first_hyperbolic_quadrant(&self) -> Self {
    let z1: Complex = Complex {
        real: 0.9659258262890685,
        imag: -0.2588190451025206,
    };
    let z2: Complex = Complex {
        real: 0.25881904510252146,
        imag: 0.965925826289068,
    };
    let z3: Complex = Complex {
        real: 0.25881904510252085,
        imag: -0.9659258262890682,
    };
    let z4: Complex = Complex {
        real: 0.965925826289068,
        imag: 0.2588190451025199,
    };
    // the rest of the code
}
// changed to
static QZ1: Complex = Complex {
    real: 0.9659258262890685,
    imag: -0.2588190451025206,
};
static QZ2: Complex = Complex {
    real: 0.25881904510252146,
    imag: 0.965925826289068,
};
static QZ3: Complex = Complex {
    real: 0.25881904510252085,
    imag: -0.9659258262890682,
};
static QZ4: Complex = Complex {
    real: 0.965925826289068,
    imag: 0.2588190451025199,
};
```

## Consolidating Repeated Logic into Loops

There are a few cases of repeated sequences occurring, which can be consolidated
into loops! One example follows; instead of nested variable declarations, we can
make use of a singular mutable variable, and mutate its value on each loop.
The `_` character in our loop occurs because we don't actually require the incremented
value, but we _do_ need the loop to occur 4 times.

```rust
fn move_to_first_hyperbolic_quadrant(&self) -> Self {
    if self.test_whether_in_circle(QZ1, QZ2) == -1 && self.test_whether_in_circle( QZ3, QZ4) == -1 {
        self.clone()
    } else {
        let w1 = self.alpha_rot_ops(AlphaOp::LeftTurn);
        if w1.test_whether_in_circle(QZ1, QZ2) == -1 && w1.test_whether_in_circle(QZ3, QZ4) == -1 {
            w1
        } else {
            let w2 = w1.alpha_rot_ops(AlphaOp::LeftTurn);
            if w2.test_whether_in_circle(QZ1, QZ2) == -1 && w2.test_whether_in_circle(QZ3, QZ4) == -1 {
                w2
            } else {
                let w3 = w2.alpha_rot_ops(AlphaOp::LeftTurn);
                w3
            }
        }
    }
}
// changed to
fn move_to_first_hyperbolic_quadrant(&self) -> Self {
        let mut temp = self.clone();
        for _ in 0..4 {
            if temp.test_whether_in_circle(QZ1, QZ2) == -1 && temp.test_whether_in_circle( QZ3, QZ4) == -1 {
                return temp;
            } else {
                temp = temp.alpha_rot_ops(AlphaOp::LeftTurn);
            }
        }
        temp
    }
```
