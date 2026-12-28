const CURVE_STEPS: usize = 24;

#[derive(Debug, Clone, Copy)]
pub struct ShapeSample {
    pub boundary: f32,

    pub inside: bool,
}
#[derive(Debug)]
pub struct AppleShape {
    points: Vec<[f32; 2]>,
}

impl AppleShape {
    pub fn new() -> Self {
        let curves: [[[f32; 2]; 4]; 8] = [
            [
                [0.0, -0.68],
                [-0.08, -0.88],
                [-0.28, -1.00],
                [-0.48, -0.98],
            ],
            [
                [-0.48, -0.98],
                [-0.78, -0.98],
                [-0.98, -0.78],
                [-1.00, -0.42],
            ],
            [
                [-1.00, -0.42],
                [-1.04, -0.05],
                [-0.93, 0.48],
                [-0.72, 0.76],
            ],
            [
                [-0.72, 0.76],
                [-0.52, 0.98],
                [-0.24, 1.00],
                [0.00, 0.91],
            ],
            [
                [0.00, 0.91],
                [0.24, 1.00],
                [0.52, 0.98],
                [0.72, 0.76],
            ],
            [
                [0.72, 0.76],
                [0.93, 0.48],
                [1.04, -0.05],
                [1.00, -0.42],
            ],
            [
                [1.00, -0.42],
                [0.98, -0.78],
                [0.78, -0.98],
                [0.48, -0.98],
            ],
            [
                [0.48, -0.98],
                [0.28, -1.00],
                [0.08, -0.88],
                [0.00, -0.68],
            ],
        ];

        let mut points = Vec::with_capacity(curves.len() * CURVE_STEPS);
        for curve in curves {
            for step in 0..CURVE_STEPS {
                let t = step as f32 / CURVE_STEPS as f32;
                points.push(Self::bezier(curve, t));
            }
        }

        Self { points }
    }

    fn bezier(curve: [[f32; 2]; 4], t: f32) -> [f32; 2] {
        let [p0, p1, p2, p3] = curve;

        let one_minus_t = 1.0 - t;

        let a = one_minus_t * one_minus_t * one_minus_t;
        let b = 3.0 * one_minus_t * one_minus_t * t;
        let c = 3.0 * one_minus_t * t * t;
        let d = t * t * t;

        [
            a * p0[0] + b * p1[0] + c * p2[0] + d * p3[0],
            a * p0[1] + b * p1[1] + c * p2[1] + d * p3[1],
        ]
    }
    fn distance_to_segment(
        x: f32,
        y: f32,
        a: [f32; 2],
        b: [f32; 2],
    ) -> f32 {
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];

        let length_squared = dx * dx + dy * dy;

        let t = if length_squared == 0.0 {
            0.0
        } else {
            (((x - a[0]) * dx + (y - a[1]) * dy) / length_squared)
                .clamp(0.0, 1.0)
        };

        let nearest_x = a[0] + t * dx;
        let nearest_y = a[1] + t * dy;

        let offset_x = x - nearest_x;
        let offset_y = y - nearest_y;

        offset_x * offset_x + offset_y * offset_y
    }

    pub fn sample(&self, x: f32, y: f32) -> ShapeSample {
        let mut inside = false;
        let mut minimum_distance_squared = f32::INFINITY;

        let count = self.points.len();

        for i in 0..count {
            let a = self.points[i];
            let b = self.points[(i + 1) % count];

            if (a[1] > y) != (b[1] > y) {
                let intersection_x =
                    a[0] + (y - a[1]) * (b[0] - a[0]) / (b[1] - a[1]);

                if x < intersection_x {
                    inside = !inside;
                }
            }

            let distance_squared =
                Self::distance_to_segment(x, y, a, b);

            minimum_distance_squared =
                minimum_distance_squared.min(distance_squared);
        }

        let distance = minimum_distance_squared.sqrt();

        ShapeSample {
            boundary: if inside { distance } else { -distance },
            inside,
        }
    }
}

impl Default for AppleShape {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn center_is_inside_apple() {
        let apple = AppleShape::new();
        assert!(apple.sample(0.0, 0.0).inside);
    }

    #[test]
    fn distant_point_is_outside_apple() {
        let apple = AppleShape::new();
        assert!(!apple.sample(2.0, 0.0).inside);
    }

    #[test]
    fn upper_indentation_is_outside_apple() {
        let apple = AppleShape::new();
        assert!(!apple.sample(0.0, -0.85).inside);
    }

    #[test]
    fn boundary_has_correct_sign() {
        let apple = AppleShape::new();

        assert!(apple.sample(0.0, 0.0).boundary > 0.0);
        assert!(apple.sample(2.0, 0.0).boundary < 0.0);
    }

    #[test]
    fn left_and_right_sides_are_inside() {
        let apple = AppleShape::new();

        assert!(apple.sample(-0.7, 0.0).inside);
        assert!(apple.sample(0.7, 0.0).inside);
    }
}