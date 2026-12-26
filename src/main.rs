// use arrayvec::ArrayVec;
use image::{Rgb, RgbImage};
use std::{f64::consts::PI}; // 0.5.1

#[derive(Debug, Copy, Clone, PartialEq)]
struct Complex {
    real: f64,
    imag: f64,
}

impl Complex {
    fn abs2(&self) -> f64 {
        self.real * self.real + self.imag * self.imag
    }

    fn abs_value(&self) -> f64 {
        (self.real * self.real + self.imag * self.imag).sqrt()
    }

    fn conjugate(&self) -> Complex {
        let conj = Complex {
            real: self.real,
            imag: -self.imag,
        };
        conj
    }

    fn minus(&self) -> Complex {
        let conj = Complex {
            real: -self.real,
            imag: -self.imag,
        };
        conj
    }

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
}

fn main() {
    //Complex Number Arithmetic
    fn add(z: Complex, w: Complex) -> Complex {
        // Complex is created, and implicitly returned
        // instead of assigning to a variable
        // and implicitly returning the variable
        Complex {
            real: z.real + w.real,
            imag: z.imag + w.imag,
        }
    }

    fn subtract(z: Complex, w: Complex) -> Complex {
        let difference = Complex {
            real: z.real - w.real,
            imag: z.imag - w.imag,
        };
        difference
    }

    fn product(z: Complex, w: Complex) -> Complex {
        let prod = Complex {
            real: z.real * w.real - z.imag * w.imag,
            imag: z.real * w.imag + z.imag * w.real,
        };
        prod
    }

    fn quotient(z: Complex, w: Complex) -> Complex {
        let abs2 = w.real * w.real + w.imag * w.imag;
        if abs2 == 0.0 {
            let quot = Complex {
                real: 0.0,
                imag: 0.0,
            };
            quot
        } else {
            let quot = Complex {
                real: (z.real * w.real + z.imag * w.imag) / abs2,
                imag: (-z.real * w.imag + z.imag * w.real) / abs2,
            };
            quot
        }
    }
/*
    fn scalarmultiplication(c: f64, z: Complex) -> Complex {
        let w = Complex {
            real: c * z.real,
            imag: c * z.imag,
        };
        w
    }
*/
    fn converttocomplex(x: i32, y: i32, width: i32) -> Complex {
        //let r2 = ((width * width / 4) as f64).sqrt();
        let r2 = (width as f64) / 2.048;
        let result = Complex {
            real: ((x - width / 2) as f64) / r2,
            imag: -((y - width / 2) as f64) / r2,
        };
        result
    }

    fn initalflagforunitdisc(z: Complex) -> i8 {
        let r2 = Complex::abs2(&z);
        if r2 > 1.0 {
            0
        } else {
            let angle = (z.argument() / (2.0 * PI) * 6.0) as u8;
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

    fn convertflagtocolour(flag: i8) -> [u8; 3] {
        if flag == 0 {
            [200, 200, 200]
        } else if flag == 1 {
            [255, 255, 255]
        } else {
            [0, 190, 0]
        }
    }

    //Constants for elliptic rotations

    static COMPLEX_UNITY: Complex = Complex {
        real: 1.0,
        imag: 0.0,
    }; //Complex Unity

    static COMPLEX_TWO: Complex = Complex {
        real: 2.0,
        imag: 0.0,
    }; //Complex Two

    static COMPLEX_CENTRE: Complex = Complex {
        real: 1.22474487139159,
        imag: 0.707106781186548,
    };

    //real: 0.61401440738235433,
    // 0.5176380902050418,
    static ALPHA: Complex = Complex {
        real: 0.5176380902050418,
        imag: 0.0,
    }; //Centre of elliptc rotation by Pi/4

    //static HexagonRotationAngle: Complex = Complex {

    static HEXAGON_ROTATION_ANGLE: Complex = Complex {
        real: 0.5,
        imag: 0.86602540378443865,
    };

    static DOUBLE_HEXAGON_ROTATION_ANGLE: Complex = Complex {
        real: -0.5,
        imag: 0.86602540378443865,
    };

    static BACKWARDS_DOUBLE_HEXAGON_ROTATION_ANGLE: Complex = Complex {
        real: -0.5,
        imag: -0.86602540378443865,
    };

    static OCTAGON_ROTATION_ANGLE: Complex = Complex {
        real: 0.70710678118654752,
        imag: 0.70710678118654752,
    };

    static BACKWARDS_OCTAGON_ROTATION_ANGLE: Complex = Complex {
        real: 0.70710678118654752,
        imag: -0.70710678118654752,
    };

    //Transformations for elliptic rotations

    fn elliptic_rotation_about_zero(z: Complex) -> Complex {
        let w = product(z, HEXAGON_ROTATION_ANGLE);
        w
    }

    fn double_elliptic_rotation_about_zero(z: Complex) -> Complex {
        let w = product(z, DOUBLE_HEXAGON_ROTATION_ANGLE);
        w
    }

    fn backwards_double_elliptic_rotation_about_zero(z: Complex) -> Complex {
        let w = product(z, BACKWARDS_DOUBLE_HEXAGON_ROTATION_ANGLE);
        w
    }

    fn elliptic_rotation_about_alpha(z: Complex) -> Complex {
        let w1 = subtract(z, ALPHA);
        let w2 = product(z, ALPHA);
        let w3 = subtract(COMPLEX_UNITY, w2);
        let w4 = quotient(w1, w3);
        let w5 = product(w4, OCTAGON_ROTATION_ANGLE);
        let w6 = add(w5, ALPHA);
        let w7 = product(w5, ALPHA);
        let w8 = add(COMPLEX_UNITY, w7);
        let w9 = quotient(w6, w8);
        w9
    }

    fn backwards_elliptic_rotation_about_alpha(z: Complex) -> Complex {
        let w1 = subtract(z, ALPHA);
        let w2 = product(z, ALPHA);
        let w3 = subtract(COMPLEX_UNITY, w2);
        let w4 = quotient(w1, w3);
        let w5 = product(w4, BACKWARDS_OCTAGON_ROTATION_ANGLE);
        let w6 = add(w5, ALPHA);
        let w7 = product(w5, ALPHA);
        let w8 = add(COMPLEX_UNITY, w7);
        let w9 = quotient(w6, w8);
        w9
    }

    fn left_turn_about_alpha(z: Complex) -> Complex {
        let w1 = subtract(z, ALPHA);
        let w2 = product(z, ALPHA);
        let w3 = subtract(COMPLEX_UNITY, w2);
        let w4 = quotient(w1, w3);
        let w5 = Complex {
            real: w4.imag,
            imag: -w4.real,
        };
        let w6 = add(w5, ALPHA);
        let w7 = product(w5, ALPHA);
        let w8 = add(COMPLEX_UNITY, w7);
        let w9 = quotient(w6, w8);
        w9
    }
/*
    fn right_turn_about_alpha(z: Complex) -> Complex {
        let w1 = subtract(z, ALPHA);
        let w2 = product(z, ALPHA);
        let w3 = subtract(COMPLEX_UNITY, w2);
        let w4 = quotient(w1, w3);
        let w5 = Complex {
            real: -w4.imag,
            imag: w4.real,
        };
        let w6 = add(w5, ALPHA);
        let w7 = product(w5, ALPHA);
        let w8 = add(COMPLEX_UNITY, w7);
        let w9 = quotient(w6, w8);
        w9
    }
*/
    fn flip_about_alpha(z: Complex) -> Complex {
        let w1 = subtract(z, ALPHA);
        let w2 = product(z, ALPHA);
        let w3 = subtract(COMPLEX_UNITY, w2);
        let w4 = quotient(w1, w3);
        let w5 = w4.minus();
        let w6 = add(w5, ALPHA);
        let w7 = product(w5, ALPHA);
        let w8 = add(COMPLEX_UNITY, w7);
        let w9 = quotient(w6, w8);
        w9
    }

    //Inversion in Circle for Center of Elliptic Rotation

    fn inversion_in_circle_for_alpha(z: Complex) -> Complex {
        let w1 = subtract(z, COMPLEX_CENTRE);
        let w2 = w1.conjugate();
        let w3 = quotient(COMPLEX_UNITY, w2);
        let w4 = add(w3, COMPLEX_CENTRE);
        w4
    }

    //Versions for Arguments
/*
    fn add_to_argument(a: f64, b: f64) -> f64 {
        let c = a + b;
        if c < 1.0 { a + b } else { c - 1.0 }
    }
*/
    fn test_whether_in_circle(z1: Complex, z2: Complex, z3: Complex) -> i8 {
        let aperture = (z2.argument() - z3.argument()) / 2.0;

        let z4 = add(z2, z3);
        let r = z4.abs_value();
        let magnitude = 1.0 / (aperture.cos()).abs();
        let radius = aperture.tan();
        let centre = Complex {
            real: (z4.real / r) * magnitude,
            imag: (z4.imag / r) * magnitude,
        };
        let offset = subtract(z1, centre);
        let distance2 = offset.abs2();
        if distance2 < radius * radius { -1 } else { 1 }
    }
/*
    fn initial_angle_transformation_for_angle(a: f64) -> f64 {
        let b1 = a * 2.0 * PI;
        let z1 = Complex {
            real: b1.cos(),
            imag: b1.sin(),
        };
        let w1 = add(z1.clone(), ALPHA.clone());
        let w2 = product(z1.clone(), ALPHA.clone());
        let w3 = add(COMPLEX_UNITY.clone(), w2.clone());
        let w4 = quotient(w1.clone(), w3.clone());
        let b5 = w4.argument();
        let a5 = b5 / (2.0 * PI);
        a5
    }
*/
    let f1 = test_whether_in_circle(
        Complex {
            real: -0.0,
            imag: -0.0,
        },
        Complex {
            real: 1.0,
            imag: 0.0,
        },
        Complex {
            real: 0.0,
            imag: 1.0,
        },
    );
    println!("Flag, {}", f1);

    let z0 = Complex {
        real: 0.5,
        imag: -0.866,
    };
    println!("Radius: {}", z0.abs_value());

    let z1 = Complex {
        real: 1.0,
        imag: 0.0,
    };

    let z2 = inversion_in_circle_for_alpha(z0);
    println!("Inverted: z2.real, z2.imag: {}, {}", z2.real, z2.imag);

    let z3 = elliptic_rotation_about_alpha(z1);
    println!("Rotated: z3.real, z3.imag: {}, {}", z3.real, z3.imag);

    let w2 = converttocomplex(140, 150, 512);
    let f2 = initalflagforunitdisc(w2);
    let c2 = convertflagtocolour(f2);
    println!("Colours: {}, {}, {}", c2[0], c2[1], c2[2]);

    let mut list_of_boundary_points: [Option<Complex>; 10000] = [None; 10000];

    let mut z3 = Complex {
        real: 1.0,
        imag: 0.0,
    };

    let mut z4 = Complex {
        real: -1.0,
        imag: 0.0,
    };

    let mut w3 = backwards_elliptic_rotation_about_alpha(z3);
    let mut w4 = backwards_elliptic_rotation_about_alpha(w3);
    let mut w5 = backwards_elliptic_rotation_about_alpha(z4);
    let mut w6 = backwards_elliptic_rotation_about_alpha(w5);
    list_of_boundary_points[0] = Some(w3);
    list_of_boundary_points[1] = Some(w5);
    list_of_boundary_points[2] = Some(w4);
    list_of_boundary_points[3] = Some(w6);

    let mut w3 = Complex {
        real: 0.5,
        imag: -0.86602540378443865,
    };
    let mut w4 = inversion_in_circle_for_alpha(w3);

    let mut w5 = Complex {
        real: -0.5,
        imag: 0.86602540378443865,
    };
    let mut w6 = inversion_in_circle_for_alpha(w5);

    list_of_boundary_points[4] = Some(w4);
    list_of_boundary_points[5] = Some(w6);

    for i in 1..6 {
        for j in 0..6 {
            let mut w3 = list_of_boundary_points[6 * (i - 1) + j].expect("REASON");
            let mut w4 = elliptic_rotation_about_zero(w3);
            list_of_boundary_points[6 * i + j] = Some(w4);
        }
    }

    println!(
        "Elliptic Circle real, imag: {}, {}",
        list_of_boundary_points[0].expect("REASON").real,
        list_of_boundary_points[0].expect("REASON").imag
    );

    fn move_to_first_hyperbolic_quadrant(z: Complex) -> Complex {
        let mut z1 = Complex {
            real: 0.9659258262890685,
            imag: -0.2588190451025206,
        };
        let mut z2 = Complex {
            real: 0.25881904510252146,
            imag: 0.965925826289068,
        };
        let mut z3 = Complex {
            real: 0.25881904510252085,
            imag: -0.9659258262890682,
        };
        let mut z4 = Complex {
            real: 0.965925826289068,
            imag: 0.2588190451025199,
        };
        if test_whether_in_circle(z, z1, z2) == -1 && test_whether_in_circle(z, z3, z4) == -1 {
            z
        } else {
            let mut w1 = left_turn_about_alpha(z);
            if test_whether_in_circle(w1, z1, z2) == -1 && test_whether_in_circle(w1, z3, z4) == -1 {
                w1
            } else {
                let mut w2 = left_turn_about_alpha(w1);
                if test_whether_in_circle(w2, z1, z2) == -1 && test_whether_in_circle(w2, z3, z4) == -1 {
                    w2
                } else {
                    let mut w3 = left_turn_about_alpha(w2);
                    { w3 }
                }
            }
        }
    }

    fn move_to_right_third_plane(z: Complex) -> Complex {
        let mut theta = z.argument();
        if theta <= PI / 6.0 || theta > 0.833333333333 * 2.0 * PI {
            z
        } else if theta > PI / 6.0 && theta <= PI {
            backwards_double_elliptic_rotation_about_zero(z)
        } else {
            double_elliptic_rotation_about_zero(z)
        }
    }

    fn move_closer_to_zero(z: Complex) -> Complex {
        let mut w1 = move_to_first_hyperbolic_quadrant(z);
        let mut w2 = flip_about_alpha(w1);
        let mut w3 = move_to_right_third_plane(w2);
        w3
    }

    let mut w1 = Complex {
        real: 0.99,
        imag: 0.01,
    };

    let mut w6 = move_closer_to_zero(w1);
    println!("Right Third Plane real, imag: {}, {}", w6.real, w6.imag);

    let mut w7 = move_closer_to_zero(w6);
    println!("Right Third Plane real, imag: {}, {}", w7.real, w7.imag);

    let mut w8 = move_closer_to_zero(w7);
    println!("Right Third Plane real, imag: {}, {}", w8.real, w8.imag);

    //for i in 1..6 {
    //  for j in 0..6 {
    //    let mut w3 = list_of_boundary_points[6 * (i - 1) + j].expect("REASON");
    //  let mut w4 = elliptic_rotation_about_zero(w3);
    //list_of_boundary_points[6 * i + j] = Some(w4);
    //println!("Real, Imag: {}, {}", w4.real, w4.imag);
    //  }
    //}

    let width = 20480;
    let height = 20480;
    let mut img = RgbImage::new(width, height);

    for x in 0..width {
        for y in 0..height {
            let mut z = converttocomplex(x as i32, y as i32, width as i32);
            let mut r = z.abs2();

            let mut i = 1;
            if r < 1.0 {
                if r > 0.5 {
                    while r > 0.5 && i < 10 {
                        let mut w = move_closer_to_zero(z);
                        z = w;
                        r = z.abs2();
                        i += 1;
                    }
                }
            }

            let mut f1 = initalflagforunitdisc(z);
            if r > 0.15 {
                for i in 0..18 {
                    f1 = f1
                        * test_whether_in_circle(
                            z,
                            list_of_boundary_points[2 * i].expect("REASON"),
                            list_of_boundary_points[2 * i + 1].expect("REASON"),
                        );
                }
            }

            let c = convertflagtocolour(f1);

            img.put_pixel(x, y, Rgb(c));
        }
    }
    img.save("output.png").expect("Failed to save image");
    println!("Image saved as output.png");
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;

    const TESTER: Complex = Complex {
        real: 2.0,
        imag: 2.0
    };

    #[test]
    fn test_abs2() {
        assert_eq!(
            TESTER.abs2(), 8.0
        );
    }

    #[test]
    fn test_abs_value() {
        assert_relative_eq!(
          TESTER.abs_value(),
          2.8284271247461903
        );
    }

    #[test]
    fn test_conjugate() {
        assert_eq!(
          TESTER.conjugate(),
          Complex {
              real: 2.0,
              imag: -2.0
          }
        );
    }

    #[test]
    fn test_minus() {
        assert_eq!(
          TESTER.minus(),
          Complex {
              real: -2.0,
              imag: -2.0
          }
        );
    }

    #[test]
    fn test_argument() {
        let argument_tester: [Complex; 6] = [
            Complex {
                real: 0.0,
                imag: 0.0
            },
            Complex {
                real: 0.0,
                imag: -1.0
            },
            Complex {
                real: 1.0,
                imag: 1.0
            },
            Complex {
                real: -1.0,
                imag: 1.0
            },
            Complex {
                real: -1.0,
                imag: -1.0
            },
            Complex {
                real: 1.0,
                imag: -1.0
            }
        ];

        let argument_results: [f64; 6] = [
            0.5 * PI,
            1.5 * PI,
            ((1.0 / 1.0) as f64).atan(),
            ((-1.0 / 1.0) as f64).atan() + PI,
            ((-1.0 / -1.0) as f64).atan() + PI,
            ((1.0 / -1.0) as f64).atan() + 2.0 * PI
        ];
        for (input, output) in argument_tester.into_iter().zip(argument_results.into_iter()) {
            assert_eq!(input.argument(), output);
        }
    }
}
