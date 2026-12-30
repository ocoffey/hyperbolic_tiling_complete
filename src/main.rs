use image::{Rgb, ImageBuffer};
use std::{f64::consts::PI}; // 0.5.1
use std::ops::{Add, Div, Mul, Neg, Sub};
use std::cmp::Ordering;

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

enum ZeroOp {
    EllRot,
    DubEllRot,
    BackEllRot,
}

enum AlphaOp {
    EllRot,
    BEllRot,
    LeftTurn,
    Flip
}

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

    // for use in left turn about alpha
    fn left_alpha_invert(&self) -> Complex {
        Complex {
            real: self.imag,
            imag: -self.real
        }
    }

    fn argument(&self) -> f64 {
        match (self.real.partial_cmp(&0.0).unwrap(), self.imag >= 0.0) {
            (Ordering::Equal, true) => 0.5 * PI,
            (Ordering::Equal, false) => 1.5 * PI,
            (Ordering::Greater, true) => (self.imag / self.real).atan(),
            (Ordering::Greater, false) => (self.imag / self.real).atan() + 2.0 * PI,
            (Ordering::Less, _) => (self.imag / self.real).atan() + PI,
        }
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

    fn alpha_rot_ops(&self, op: AlphaOp) -> Self {
        let first = self
            .sub(ALPHA)
            .div(
                COMPLEX_UNITY.sub(
                    self.mul(ALPHA)
                )
            );
        let mid = match op {
            AlphaOp::EllRot => first.mul(OCTAGON_ROTATION_ANGLE),
            AlphaOp::BEllRot => first.mul(BACKWARDS_OCTAGON_ROTATION_ANGLE),
            AlphaOp::LeftTurn => first.left_alpha_invert(),
            AlphaOp::Flip => first.neg(),
        };
        mid.add(ALPHA)
            .div(
                COMPLEX_UNITY.add(
                    mid.mul(ALPHA)
                )
            )
    }

    //Inversion in Circle for Center of Elliptic Rotation

    fn inversion_in_circle_for_alpha(&self) -> Self {
        COMPLEX_UNITY.div(
            self.sub(COMPLEX_CENTRE)
                .conjugate()
        ).add(COMPLEX_CENTRE)
    }

    fn inital_flag_for_unit_disc(&self) -> i8 {
        match self.abs2() > 1.0 {
            true => 0,
            false => match (self.argument() / (2.0 * PI) * 6.0) as u8 {
                0 | 2 | 4 => 1,
                _ => -1,
            },
        }
    }

    fn test_whether_in_circle(&self, z2: Complex, z3: Complex) -> i8 {
        let aperture = (z2.argument() - z3.argument()) / 2.0;
        let z4 = z2.add(z3);
        let r = z4.abs_value();
        let magnitude = 1.0 / (aperture.cos()).abs();
        let radius = aperture.tan();
        let centre = Complex {
            real: (z4.real / r) * magnitude,
            imag: (z4.imag / r) * magnitude,
        };
        let offset = self.sub(centre);
        let distance2 = offset.abs2();
        if distance2 < radius * radius { -1 } else { 1 }
    }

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

    fn move_to_right_third_plane(&self) -> Self {
        let theta = self.argument();
        if theta <= PI / 6.0 || theta > 0.833333333333 * 2.0 * PI {
            self.clone()
        } else if theta > PI / 6.0 && theta <= PI {
            self.zero_rot_ops(ZeroOp::BackEllRot)
        } else {
            self.zero_rot_ops(ZeroOp::DubEllRot)
        }
    }

    fn move_closer_to_zero(&self) -> Self {
        self.move_to_first_hyperbolic_quadrant()
            .alpha_rot_ops(AlphaOp::Flip)
            .move_to_right_third_plane()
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
        match other.abs2() {
            0.0 => Complex {
                real: 0.0,
                imag: 0.0,
            },
            abs2other => Complex {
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

fn convert_flag_to_colour(flag: i8) -> [u8; 3] {
    match flag {
        0 => [200, 200, 200],
        1 => [255, 255, 255],
        _ => [0, 190, 0]
    }
}

    //Versions for Arguments
/*
    fn add_to_argument(a: f64, b: f64) -> f64 {
        let c = a + b;
        if c < 1.0 { a + b } else { c - 1.0 }
    }
*/

/*
    fn initial_angle_transformation_for_angle(a: f64) -> f64 {
        let b1 = a * 2.0 * PI;
        let QZ1 = Complex {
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

static WIDTH: u32 = 20480;
static HEIGHT: u32 = 20480;

static LIST_OF_BOUNDARY_POINTS: [Complex; 36] = [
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
            f1 = f1
                * z.test_whether_in_circle(
                    LIST_OF_BOUNDARY_POINTS[2 * i],
                    LIST_OF_BOUNDARY_POINTS[2 * i + 1],
                );
        }
    }
    Rgb(convert_flag_to_colour(f1))
}

fn main() {
    let f1 = Complex {
        real: -0.0,
        imag: -0.0,
    }.test_whether_in_circle(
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
        real: HEX_REAL,
        imag: -HEX_IMAG,
    };
    println!("Radius: {}", z0.abs_value());

    let z1 = Complex {
        real: 1.0,
        imag: 0.0,
    };

    let z2 = z0.inversion_in_circle_for_alpha();
    println!("Inverted: z2.real, z2.imag: {}, {}", z2.real, z2.imag);

    let z3 = z1.alpha_rot_ops(AlphaOp::EllRot);
    println!("Rotated: z3.real, z3.imag: {}, {}", z3.real, z3.imag);

    let w2 = convert_to_complex(140, 150, 512);
    let f2 = w2.inital_flag_for_unit_disc();
    let c2 = convert_flag_to_colour(f2);
    println!("Colours: {}, {}, {}", c2[0], c2[1], c2[2]);
    /*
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
            list_of_boundary_points[6 * i + j] = Some(list_of_boundary_points[6 * (i - 1) + j].expect("Boundary Point Not Found").zero_rot_ops(ZeroOp::EllRot));
        }
    }

    let list_of_boundary_points: [Complex; 36] = list_of_boundary_points.into_iter()
        .map(|x| x.unwrap())
        .collect::<Vec<Complex>>()
        .try_into()
        .unwrap();
    */

    // Precomputed
    /*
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
    */

    println!(
        "Elliptic Circle real, imag: {}, {}",
        LIST_OF_BOUNDARY_POINTS[0].real,
        LIST_OF_BOUNDARY_POINTS[0].imag
    );

    let w1 = Complex {
        real: 0.99,
        imag: 0.01,
    };

    let w6 = w1.move_closer_to_zero();
    println!("Right Third Plane real, imag: {}, {}", w6.real, w6.imag);

    let w7 = w6.move_closer_to_zero();
    println!("Right Third Plane real, imag: {}, {}", w7.real, w7.imag);

    let w8 = w7.move_closer_to_zero();
    println!("Right Third Plane real, imag: {}, {}", w8.real, w8.imag);

    //for i in 1..6 {
    //  for j in 0..6 {
    //    let mut w3 = list_of_boundary_points[6 * (i - 1) + j].expect("REASON");
    //  let mut w4 = zero_rot_ops(w3);
    //list_of_boundary_points[6 * i + j] = Some(w4);
    //println!("Real, Imag: {}, {}", w4.real, w4.imag);
    //  }
    //}

    let width = WIDTH;
    let height = HEIGHT;
    // let img = RgbImage::from_par_fn(width, height, f);
    // let mut img = RgbImage::new(width, height);

    // try from_par_fn ?? args to fn are the x and y coords
    let img = ImageBuffer::from_par_fn(width, height, compute_color);
    /*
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

    for (x, y, pix) in results {
        img.put_pixel(x, y, pix);
    }*/
    /*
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
    }*/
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
