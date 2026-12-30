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
    if self.test_whether_in_circle(QZ1, QZ2) == -1
        && self.test_whether_in_circle( QZ3, QZ4) == -1 {
        self.clone()
    } else {
        let w1 = self.alpha_rot_ops(AlphaOp::LeftTurn);
        if w1.test_whether_in_circle(QZ1, QZ2) == -1
            && w1.test_whether_in_circle(QZ3, QZ4) == -1 {
            w1
        } else {
            let w2 = w1.alpha_rot_ops(AlphaOp::LeftTurn);
            if w2.test_whether_in_circle(QZ1, QZ2) == -1
                && w2.test_whether_in_circle(QZ3, QZ4) == -1 {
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
            if temp.test_whether_in_circle(QZ1, QZ2) == -1
                && temp.test_whether_in_circle( QZ3, QZ4) == -1 {
                return temp;
            } else {
                temp = temp.alpha_rot_ops(AlphaOp::LeftTurn);
            }
        }
        temp
    }
```

## Precomputing `list_of_boundary_points`

The `list_of_boundary_points` is a consistent list between runs. Because of this,
we can precompute it and use it as a locally assigned variable, which helps reduce
unnecessary computation!

```rust
let mut list_of_boundary_points: [Option<Complex>; 36] = [None; 36];

let z3 = Complex {
    real: 1.0,
    imag: 0.0,
};

let z4 = Complex {
    real: -1.0,
    imag: 0.0,
};

let w3 = z3.alpha_rot_ops(AlphaOp::BEllRot);
let w4 = w3.alpha_rot_ops(AlphaOp::BEllRot);
let w5 = z4.alpha_rot_ops(AlphaOp::BEllRot);
let w6 = w5.alpha_rot_ops(AlphaOp::BEllRot);
list_of_boundary_points[0] = Some(w3);
list_of_boundary_points[1] = Some(w5);
list_of_boundary_points[2] = Some(w4);
list_of_boundary_points[3] = Some(w6);

let w3 = Complex {
    real: HEX_REAL,
    imag: -HEX_IMAG, // 0.86602540378443865
};

let w4 = w3.inversion_in_circle_for_alpha();
let w5 = Complex {
    real: -HEX_REAL,
    imag: HEX_IMAG,
};
let w6 = w5.inversion_in_circle_for_alpha();

list_of_boundary_points[4] = Some(w4);
list_of_boundary_points[5] = Some(w6);

for i in 1..6 {
    for j in 0..6 {
        list_of_boundary_points[6 * i + j] =
            Some(list_of_boundary_points[6 * (i - 1) + j]
            .expect("Boundary Point Not Found")
            .zero_rot_ops(ZeroOp::EllRot));
    }
}

let list_of_boundary_points: [Complex; 36] = list_of_boundary_points.into_iter()
    .map(|x| x.unwrap())
    .collect::<Vec<Complex>>()
    .try_into()
    .unwrap();

// changed to
let list_of_boundary_points: [Complex; 36] = [
    Complex { real: 0.9659258262890685, imag: -0.2588190451025206 },
    Complex { real: 0.25881904510252146, imag: 0.965925826289068 },
    Complex { real: 0.8164965809277267, imag: -0.5773502691896254 },
    Complex { real: 0.8164965809277263, imag: 0.5773502691896254 },
    Complex { real: 0.9831632475943934, imag: 0.18272938619621915 },
    Complex { real: 0.6498299142610607, imag: 0.7600796553858445 },
    Complex { real: 0.7071067811865475, imag: 0.7071067811865478 },
    Complex { real: -0.7071067811865469, imag: 0.7071067811865479 },
    Complex { real: 0.908248290463863, imag: 0.4184316465917353 },
    Complex { real: -0.09175170953613654, imag: 0.9957819157813603 },
    Complex { real: 0.3333333333333334, imag: 0.9428090415820641 },
    Complex { real: -0.33333333333333254, imag: 0.9428090415820645 },
    Complex { real: -0.25881904510252096, imag: 0.9659258262890684 },
    Complex { real: -0.9659258262890682, imag: -0.25881904510251996 },
    Complex { real: 0.09175170953613643, imag: 0.9957819157813607 },
    Complex { real: -0.9082482904638627, imag: 0.418431646591735 },
    Complex { real: -0.64982991426106, imag: 0.760079655385845 },
    Complex { real: -0.9831632475943932, imag: 0.18272938619622003 },
    Complex { real: -0.9659258262890684, imag: 0.2588190451025207 },
    Complex { real: -0.2588190451025214, imag: -0.9659258262890678 },
    Complex { real: -0.8164965809277265, imag: 0.5773502691896254 },
    Complex { real: -0.8164965809277261, imag: -0.5773502691896253 },
    Complex { real: -0.9831632475943933, imag: -0.1827293861962191 },
    Complex { real: -0.6498299142610606, imag: -0.7600796553858443 },
    Complex { real: -0.7071067811865475, imag: -0.7071067811865476 },
    Complex { real: 0.7071067811865467, imag: -0.7071067811865478 },
    Complex { real: -0.9082482904638629, imag: -0.4184316465917352 },
    Complex { real: 0.09175170953613648, imag: -0.9957819157813602 },
    Complex { real: -0.33333333333333337, imag: -0.942809041582064 },
    Complex { real: 0.3333333333333325, imag: -0.9428090415820642 },
    Complex { real: 0.25881904510252085, imag: -0.9659258262890682 },
    Complex { real: 0.965925826289068, imag: 0.2588190451025199 },
    Complex { real: -0.09175170953613648, imag: -0.9957819157813605 },
    Complex { real: 0.9082482904638626, imag: -0.418431646591735 },
    Complex { real: 0.64982991426106, imag: -0.7600796553858449 },
    Complex { real: 0.983163247594393, imag: -0.18272938619621998 }
];
```

## Parallel Iterators

This is an optimization which I believe will net the biggest speedup.
Many forms of loops within the program build off of previous results, which
means they're invalid candidates for parallelization! Parallelized operations
want to have all of their data known to them, without relying on other iterations
of a loop.

The largest candidate for this iterator speedup is in the largest of them; the nested
loop over `width` and `height` solely makes used of our consistent `boundary_points`
list, which is immutable. Therefore, instead of nested operations over `height`
inside `width`, we can combine each `height` against each `width`, and compute their
results in parallel!

### First Attempt

The first attempt is the simplest form. Steps 1-5 are each computed in parallel!
We follow these steps:

1. Iterate over the indices from `0..width`
2. Within each of these, iterate over `0..height`
3. Group each of these indices as tuples `(x, y)`
4. Use existing code to pair these tuples with their computed outputs
5. Collect our results
6. Finally, (not in parallel), place the `Rgb` pixel into its corresponding
   index pair.

Performing these steps reduced the computation time from `62.16s` to `9.97s`!!

I will have to make use of alternative timing means; I believe the program I had
used for timing tracks the complete runtime across all cores, which computed `91.96s`.
This seemed wrong to me (since it completed quickly), so via manual stopwatch recording,
I recorded `9.97s`.

```rust
for x in 0..width {
    for y in 0..height {
        let mut z = convert_to_complex(x as i32, y as i32, width as i32);
        let mut r = z.abs2();

        if r < 1.0 {
            if r > 0.5 {
                for _ in 1..10 {
                    if r > 0.5 {
                        z = z.move_closer_to_zero();
                        r = z.abs2();
                    } else {
                        break
                    }
                }
            }
        }

        let mut f1 = z.inital_flag_for_unit_disc();
        if r > 0.15 {
            for i in 0..18 {
                f1 = f1
                    * z.test_whether_in_circle(
                        list_of_boundary_points[2 * i],
                        list_of_boundary_points[2 * i + 1],
                    );
            }
        }
        let c = convert_flag_to_colour(f1);
        img.put_pixel(x, y, Rgb(c));
    }
}

// changed to
let results = (0..width).into_par_iter()
    .flat_map(|x| (0..height).into_par_iter()
        .map(|y| (x, y))
        .collect::<Vec<(u32, u32)>>())
    .map(|(x, y)| {
        let mut z = convert_to_complex(x as i32, y as i32, width as i32);
        let mut r = z.abs2();

        if r < 1.0 {
            if r > 0.5 {
                for _ in 1..10 {
                    if r > 0.5 {
                        z = z.move_closer_to_zero();
                        r = z.abs2();
                    } else {
                        break
                    }
                }
            }
        }

        let mut f1 = z.inital_flag_for_unit_disc();
        if r > 0.15 {
            for i in 0..18 {
                f1 = f1
                    * z.test_whether_in_circle(
                        list_of_boundary_points[2 * i],
                        list_of_boundary_points[2 * i + 1],
                    );
            }
        }
        (x, y, Rgb(convert_flag_to_colour(f1)))
    })
    .collect::<Vec<(u32, u32, Rgb<u8>)>>();

// this section still runs iteratively, and can likely be improved!!
for (x, y, pix) in results {
    img.put_pixel(x, y, pix);
}
```

### Second Attempt

This method might just take the cake!

I made use of a function available to `ImageBuffer` within the `image` crate.
An `ImageBuffer` can be created with the method `from_par_fn()`. The documentation
for `from_par_fn()` is limited, but can be intuited with some trial and error.

Effectively, `from_par_fn()` takes arguments for a `width`, `height`, and a function
to apply to each pixel! The per-pixel function definition was what caused me some
initial trouble.

Suggesting we call `from_par_fn()` as such:

```rust
let img = ImageBuffer::from_par_fn(width, height, <function call>);
```

We want `<function call>` to be the name of a function, which takes arguments
`x` and `y`, and returns some pixel value (in our case, `Rgb<u8>`). It turns out,
this isn't too far removed from what we were already doing inside the double
parallel iterators, so most of that information can be copy/pasted!

Since `width` and `height` are constants, I changed their definition to be static
values. I also changed the precomputed `list_of_boundary_points` to be static, to
allow for easier reference by our parallelized function (this reduces the amount
of data which needs to be passed to that lower function).

All of these steps result in the following:

```rust
// outside of main()
static WIDTH: u32 = 20480;
static HEIGHT: u32 = 20480;

static LIST_OF_BOUNDARY_POINTS: [Complex; 36] = [..];// all our definitions

fn compute_color(x: u32, y: u32) -> Rgb<u8> {
    let mut z = convert_to_complex(x as i32, y as i32, WIDTH as i32);
    let mut r = z.abs2();

    if r < 1.0 {
        if r > 0.5 {
            for _ in 1..10 {
                if r > 0.5 {
                    z = z.move_closer_to_zero();
                    r = z.abs2();
                } else {
                    break
                }
            }
        }
    }

    let mut f1 = z.inital_flag_for_unit_disc();
    if r > 0.15 {
        for i in 0..18 {
            f1 *= z.test_whether_in_circle(
                    LIST_OF_BOUNDARY_POINTS[2 * i],
                    LIST_OF_BOUNDARY_POINTS[2 * i + 1],
                );
        }
    }
    Rgb(convert_flag_to_colour(f1))
}

// inside of main()
let width = WIDTH;
let height = HEIGHT;
let img = ImageBuffer::from_par_fn(width, height, compute_color);
img.save("output.png").expect("Failed to save image");
println!("Image saved as output.png");
```

This step took the runtime from ~10s down to ~2s!!

## More Commutative Edits

These changes don't generate observable runtime differences, but occur
to align with more Rust-like principles of data structuring!

We can convert the loop

```rust
for i in 0..18 {
    f1 *= z.test_whether_in_circle(
            LIST_OF_BOUNDARY_POINTS[2 * i],
            LIST_OF_BOUNDARY_POINTS[2 * i + 1],
        );
}
```

into the iterator

```rust
f1 *= (0..18).into_iter()
    .map(|i| z.test_whether_in_circle(
            LIST_OF_BOUNDARY_POINTS[2 * i],
            LIST_OF_BOUNDARY_POINTS[2 * i + 1],
        ))
    .product::<i8>();
```

Although this doesn't net observable speedups, it aligns better with the
commutative property of the operation. Each of the tests generate either
`-1` or `1`, and their multiplication is commutative. Therefore, but converting
this operation into an iterator which makes use of `product()`, we gain a potential
speedup from unordered product computations, while still resulting in the desired
product.

## Tidying Up

Most of the current functionality should be complete!

There were some functions which were currently unused; I added the `#[allow(dead_code)]`
tag above them so they didn't generate warnings.

Although I precomputed the boundary points for ease of use, I retained functionality
for computing different ones in the future! Using the function `compute_boundary_points()`
and tweaking the settings to your desired results should generate outputs appropriately!
