// use arrayvec::ArrayVec;
use image::{Rgb, RgbImage};
use std::{f64::consts::PI}; // 0.5.1
use std::ops::{Add, Div, Mul, Neg, Sub};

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
        self.abs2().sqrt()
    }

    fn conjugate(&self) -> Complex {
        Complex {
            real: self.real,
            imag: -self.imag,
        }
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

impl Add for Complex {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Complex {
            real: self.real + other.real,
            imag: self.imag + other.imag,
        }
    }
}

// formerly subtract
impl Sub for Complex {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Complex {
            real: self.real - other.real,
            imag: self.imag - other.imag,
        }
    }
}

// formerly product
impl Mul for Complex {
    type Output = Self;

    fn mul(self, other: Self) -> Self {
        Complex {
            real: self.real * other.real - self.imag * other.imag,
            imag: self.real * other.imag + self.imag * other.real,
        }
    }
}

// formerly quotient
impl Div for Complex {
    type Output = Self;

    fn div(self, other: Self) -> Self {
        let abs2other = other.abs2();
        if abs2other == 0.0 {
            Complex {
                real: 0.0,
                imag: 0.0,
            }
        } else {
            Complex {
                real: (self.real * other.real + self.imag * other.imag) / abs2other,
                imag: (-self.real * other.imag + self.imag * other.real) / abs2other,
            }
        }
    }
}

// formerly minus
impl Neg for Complex {
    type Output = Self;

    fn neg(self) -> Self {
        Complex {
            real: -self.real,
            imag: -self.imag,
        }
    }
}

fn main() {
/*
    fn scalarmultiplication(c: f64, z: Complex) -> Complex {
        let w = Complex {
            real: c * z.real,
            imag: c * z.imag,
        };
        w
    }
*/
    fn convert_to_complex(x: i32, y: i32, width: i32) -> Complex {
        //let r2 = ((width * width / 4) as f64).sqrt();
        let r2 = (width as f64) / 2.048;
        Complex {
            real: ((x - width / 2) as f64) / r2,
            imag: -((y - width / 2) as f64) / r2,
        }
    }

    fn inital_flag_for_unit_disc(z: Complex) -> i8 {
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

    fn convert_flag_to_colour(flag: i8) -> [u8; 3] {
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
/*
    static COMPLEX_TWO: Complex = Complex {
        real: 2.0,
        imag: 0.0,
    }; //Complex Two
*/
    static COMPLEX_CENTRE: Complex = Complex {
        real: 1.22474487139159,
        imag: 0.70710678118654752, // previous 0.707106781186548, updated from OCT_VAL
    };

    //real: 0.61401440738235433,
    // 0.5176380902050418,
    static ALPHA: Complex = Complex {
        real: 0.5176380902050418,
        imag: 0.0,
    }; //Centre of elliptc rotation by Pi/4

    //static HexagonRotationAngle: Complex = Complex {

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

    static BACKWARDS_DOUBLE_HEXAGON_ROTATION_ANGLE: Complex = Complex {
        real: -HEX_REAL,
        imag: -HEX_IMAG,
    };

    static OCT_VAL: f64 = 0.70710678118654752;

    static OCTAGON_ROTATION_ANGLE: Complex = Complex {
        real: OCT_VAL,
        imag: OCT_VAL,
    };

    static BACKWARDS_OCTAGON_ROTATION_ANGLE: Complex = Complex {
        real: OCT_VAL,
        imag: -OCT_VAL,
    };

    //Transformations for elliptic rotations

    fn elliptic_rotation_about_zero(z: Complex) -> Complex {
        z.mul(HEXAGON_ROTATION_ANGLE)
    }

    fn double_elliptic_rotation_about_zero(z: Complex) -> Complex {
        z.mul(DOUBLE_HEXAGON_ROTATION_ANGLE)
    }

    fn backwards_double_elliptic_rotation_about_zero(z: Complex) -> Complex {
        z.mul(BACKWARDS_DOUBLE_HEXAGON_ROTATION_ANGLE)
    }

    fn elliptic_rotation_about_alpha(z: Complex) -> Complex {
        let w1 = z.sub(ALPHA);
        let w2 = z.mul(ALPHA);
        let w3 = COMPLEX_UNITY.sub(w2);
        let w4 = w1.div(w3);
        let w5 = w4.mul(OCTAGON_ROTATION_ANGLE);
        let w6 = w5.add(ALPHA);
        let w7 = w5.mul(ALPHA);
        let w8 = COMPLEX_UNITY.add(w7);
        let w9 = w6.div(w8);
        w9
    }

    fn backwards_elliptic_rotation_about_alpha(z: Complex) -> Complex {
        let w1 = z.sub(ALPHA);
        let w2 = z.mul(ALPHA);
        let w3 = COMPLEX_UNITY.sub(w2);
        let w4 = w1.div(w3);
        let w5 = w4.mul(BACKWARDS_OCTAGON_ROTATION_ANGLE);
        let w6 = w5.add(ALPHA);
        let w7 = w5.mul(ALPHA);
        let w8 = COMPLEX_UNITY.add(w7);
        let w9 = w6.div(w8);
        w9
    }

    fn left_turn_about_alpha(z: Complex) -> Complex {
        let w1 = z.sub(ALPHA);
        let w2 = z.mul(ALPHA);
        let w3 = COMPLEX_UNITY.sub(w2);
        let w4 = w1.div(w3);
        let w5 = Complex {
            real: w4.imag,
            imag: -w4.real,
        };
        let w6 = w5.add(ALPHA);
        let w7 = w5.mul(ALPHA);
        let w8 = COMPLEX_UNITY.add(w7);
        let w9 = w6.div(w8);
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
        let w1 = z.sub(ALPHA);
        let w2 = z.mul(ALPHA);
        let w3 = COMPLEX_UNITY.sub(w2);
        let w4 = w1.div(w3);
        let w5 = w4.neg();
        let w6 = w5.add(ALPHA);
        let w7 = w5.mul(ALPHA);
        let w8 = COMPLEX_UNITY.add(w7);
        let w9 = w6.div(w8);
        w9
    }

    //Inversion in Circle for Center of Elliptic Rotation

    fn inversion_in_circle_for_alpha(z: Complex) -> Complex {
        let w1 = z.sub(COMPLEX_CENTRE);
        let w2 = w1.conjugate();
        let w3 = COMPLEX_UNITY.div(w2);
        let w4 = w3.add(COMPLEX_CENTRE);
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

        let z4 = z2.add(z3);
        let r = z4.abs_value();
        let magnitude = 1.0 / (aperture.cos()).abs();
        let radius = aperture.tan();
        let centre = Complex {
            real: (z4.real / r) * magnitude,
            imag: (z4.imag / r) * magnitude,
        };
        let offset = z1.sub(centre);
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

    let w2 = convert_to_complex(140, 150, 512);
    let f2 = inital_flag_for_unit_disc(w2);
    let c2 = convert_flag_to_colour(f2);
    println!("Colours: {}, {}, {}", c2[0], c2[1], c2[2]);

    let mut list_of_boundary_points: [Option<Complex>; 10000] = [None; 10000];

    let z3 = Complex {
        real: 1.0,
        imag: 0.0,
    };

    let z4 = Complex {
        real: -1.0,
        imag: 0.0,
    };

    let w3 = backwards_elliptic_rotation_about_alpha(z3);
    let w4 = backwards_elliptic_rotation_about_alpha(w3);
    let w5 = backwards_elliptic_rotation_about_alpha(z4);
    let w6 = backwards_elliptic_rotation_about_alpha(w5);
    list_of_boundary_points[0] = Some(w3);
    list_of_boundary_points[1] = Some(w5);
    list_of_boundary_points[2] = Some(w4);
    list_of_boundary_points[3] = Some(w6);

    let w3 = Complex {
        real: 0.5,
        imag: -0.86602540378443865,
    };
    let w4 = inversion_in_circle_for_alpha(w3);

    let w5 = Complex {
        real: -0.5,
        imag: 0.86602540378443865,
    };
    let w6 = inversion_in_circle_for_alpha(w5);

    list_of_boundary_points[4] = Some(w4);
    list_of_boundary_points[5] = Some(w6);

    for i in 1..6 {
        for j in 0..6 {
            let w3 = list_of_boundary_points[6 * (i - 1) + j].expect("REASON");
            let w4 = elliptic_rotation_about_zero(w3);
            list_of_boundary_points[6 * i + j] = Some(w4);
        }
    }

    println!(
        "Elliptic Circle real, imag: {}, {}",
        list_of_boundary_points[0].expect("REASON").real,
        list_of_boundary_points[0].expect("REASON").imag
    );

    fn move_to_first_hyperbolic_quadrant(z: Complex) -> Complex {
        let z1 = Complex {
            real: 0.9659258262890685,
            imag: -0.2588190451025206,
        };
        let z2 = Complex {
            real: 0.25881904510252146,
            imag: 0.965925826289068,
        };
        let z3 = Complex {
            real: 0.25881904510252085,
            imag: -0.9659258262890682,
        };
        let z4 = Complex {
            real: 0.965925826289068,
            imag: 0.2588190451025199,
        };
        if test_whether_in_circle(z, z1, z2) == -1 && test_whether_in_circle(z, z3, z4) == -1 {
            z
        } else {
            let w1 = left_turn_about_alpha(z);
            if test_whether_in_circle(w1, z1, z2) == -1 && test_whether_in_circle(w1, z3, z4) == -1 {
                w1
            } else {
                let w2 = left_turn_about_alpha(w1);
                if test_whether_in_circle(w2, z1, z2) == -1 && test_whether_in_circle(w2, z3, z4) == -1 {
                    w2
                } else {
                    let w3 = left_turn_about_alpha(w2);
                    w3
                }
            }
        }
    }

    fn move_to_right_third_plane(z: Complex) -> Complex {
        let theta = z.argument();
        if theta <= PI / 6.0 || theta > 0.833333333333 * 2.0 * PI {
            z
        } else if theta > PI / 6.0 && theta <= PI {
            backwards_double_elliptic_rotation_about_zero(z)
        } else {
            double_elliptic_rotation_about_zero(z)
        }
    }

    fn move_closer_to_zero(z: Complex) -> Complex {
        let w1 = move_to_first_hyperbolic_quadrant(z);
        let w2 = flip_about_alpha(w1);
        let w3 = move_to_right_third_plane(w2);
        w3
    }

    let w1 = Complex {
        real: 0.99,
        imag: 0.01,
    };

    let w6 = move_closer_to_zero(w1);
    println!("Right Third Plane real, imag: {}, {}", w6.real, w6.imag);

    let w7 = move_closer_to_zero(w6);
    println!("Right Third Plane real, imag: {}, {}", w7.real, w7.imag);

    let w8 = move_closer_to_zero(w7);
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
            let mut z = convert_to_complex(x as i32, y as i32, width as i32);
            let mut r = z.abs2();

            let mut i = 1;
            if r < 1.0 {
                if r > 0.5 {
                    while r > 0.5 && i < 10 {
                        let w = move_closer_to_zero(z);
                        z = w;
                        r = z.abs2();
                        i += 1;
                    }
                }
            }

            let mut f1 = inital_flag_for_unit_disc(z);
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

            let c = convert_flag_to_colour(f1);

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
          TESTER.neg(),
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
