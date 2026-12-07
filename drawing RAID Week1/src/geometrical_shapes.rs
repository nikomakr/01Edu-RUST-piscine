use rand::Rng;
use raster::{Color, Image};

pub trait Displayable {
    fn display(&mut self, x: i32, y: i32, color: Color);
}

pub trait Drawable {
    fn draw(&self, image: &mut Image);
    fn color(&self) -> Color;
}

pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    pub fn new(x: i32, y: i32) -> Point {
        Point { x, y }
    }

    pub fn random(width: i32, height: i32) -> Point {
        let mut rng = rand::thread_rng();
        Point::new(rng.gen_range(0..width), rng.gen_range(0..height))
    }
}

impl Drawable for Point {
    fn color(&self) -> Color {
        Color::rgb(0, 255, 0)
    }

    fn draw(&self, image: &mut Image) {
        image.display(self.x, self.y, self.color());
    }
}

fn draw_segment(start: &Point, end: &Point, color: Color, image: &mut Image) {
    let dx = end.x - start.x;
    let dy = end.y - start.y;
    let steps = dx.abs().max(dy.abs()).max(1);

    for i in 0..=steps {
        let x = start.x + dx * i / steps;
        let y = start.y + dy * i / steps;
        image.display(x, y, color.clone());
    }
}

pub struct Line {
    pub start: Point,
    pub end: Point,
}

impl Line {
    pub fn new(start: &Point, end: &Point) -> Line {
        Line {
            start: Point::new(start.x, start.y),
            end: Point::new(end.x, end.y),
        }
    }

    pub fn random(width: i32, height: i32) -> Line {
        let start = Point::random(width, height);
        let end = Point::random(width, height);
        Line::new(&start, &end)
    }
}

impl Drawable for Line {
    fn color(&self) -> Color {
        Color::rgb(255, 0, 0)
    }

    fn draw(&self, image: &mut Image) {
        draw_segment(&self.start, &self.end, self.color(), image);
    }
}

pub struct Triangle {
    pub a: Point,
    pub b: Point,
    pub c: Point,
}

impl Triangle {
    pub fn new(a: &Point, b: &Point, c: &Point) -> Triangle {
        Triangle {
            a: Point::new(a.x, a.y),
            b: Point::new(b.x, b.y),
            c: Point::new(c.x, c.y),
        }
    }
}

impl Drawable for Triangle {
    fn color(&self) -> Color {
        Color::rgb(0, 0, 255)
    }

    fn draw(&self, image: &mut Image) {
        draw_segment(&self.a, &self.b, self.color(), image);
        draw_segment(&self.b, &self.c, self.color(), image);
        draw_segment(&self.c, &self.a, self.color(), image);
    }
}

pub struct Rectangle {
    pub top_left: Point,
    pub bottom_right: Point,
}

impl Rectangle {
    pub fn new(a: &Point, b: &Point) -> Rectangle {
        Rectangle {
            top_left: Point::new(a.x.min(b.x), a.y.min(b.y)),
            bottom_right: Point::new(a.x.max(b.x), a.y.max(b.y)),
        }
    }
}

impl Drawable for Rectangle {
    fn color(&self) -> Color {
        Color::rgb(255, 255, 0)
    }

    fn draw(&self, image: &mut Image) {
        let top_right = Point::new(self.bottom_right.x, self.top_left.y);
        let bottom_left = Point::new(self.top_left.x, self.bottom_right.y);

        draw_segment(&self.top_left, &top_right, self.color(), image);
        draw_segment(&top_right, &self.bottom_right, self.color(), image);
        draw_segment(&self.bottom_right, &bottom_left, self.color(), image);
        draw_segment(&bottom_left, &self.top_left, self.color(), image);
    }
}

pub struct Circle {
    pub center: Point,
    pub radius: i32,
}

impl Circle {
    pub fn new(center: &Point, radius: i32) -> Circle {
        Circle {
            center: Point::new(center.x, center.y),
            radius,
        }
    }

    pub fn random(width: i32, height: i32) -> Circle {
        let mut rng = rand::thread_rng();
        let radius = rng.gen_range(5..=60);
        Circle::new(&Point::random(width, height), radius)
    }
}

impl Drawable for Circle {
    fn color(&self) -> Color {
        Color::rgb(255, 0, 255)
    }

    fn draw(&self, image: &mut Image) {
        let r = self.radius;
        let (cx, cy) = (self.center.x, self.center.y);

        for d in -r..=r {
            let e = ((r * r - d * d) as f64).sqrt().round() as i32;
            image.display(cx + d, cy + e, self.color());
            image.display(cx + d, cy - e, self.color());
            image.display(cx + e, cy + d, self.color());
            image.display(cx - e, cy + d, self.color());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn random_point_stays_inside_image() {
        for _ in 0..1000 {
            let p = Point::random(100, 50);
            assert!(p.x >= 0 && p.x < 100);
            assert!(p.y >= 0 && p.y < 50);
        }
    }

    #[test]
    fn rectangle_handles_reversed_points() {
        let r = Rectangle::new(&Point::new(150, 300), &Point::new(50, 60));
        assert_eq!(r.top_left.x, 50);
        assert_eq!(r.top_left.y, 60);
        assert_eq!(r.bottom_right.x, 150);
        assert_eq!(r.bottom_right.y, 300);
    }

    #[test]
    fn line_with_identical_points_draws_without_panic() {
        let p = Point::new(5, 5);
        let line = Line::new(&p, &p);
        let mut image = Image::blank(10, 10);
        line.draw(&mut image);
    }
}

pub struct Pentagon {
    pub points: [Point; 5],
}

impl Pentagon {
    pub fn new(points: [&Point; 5]) -> Pentagon {
        Pentagon {
            points: points.map(|p| Point::new(p.x, p.y)),
        }
    }
}

impl Drawable for Pentagon {
    fn color(&self) -> Color {
        Color::rgb(255, 128, 0)
    }

    fn draw(&self, image: &mut Image) {
        for i in 0..5 {
            draw_segment(
                &self.points[i],
                &self.points[(i + 1) % 5],
                self.color(),
                image,
            );
        }
    }
}

const DEPTH: i32 = 30;

pub struct Cube {
    pub top_left: Point,
    pub size: i32,
}

impl Cube {
    pub fn new(top_left: &Point, size: i32) -> Cube {
        Cube {
            top_left: Point::new(top_left.x, top_left.y),
            size,
        }
    }
}

impl Drawable for Cube {
    fn color(&self) -> Color {
        Color::rgb(0, 255, 255)
    }

    fn draw(&self, image: &mut Image) {
        let (x, y, s) = (self.top_left.x, self.top_left.y, self.size);

        let front = [
            Point::new(x, y),
            Point::new(x + s, y),
            Point::new(x + s, y + s),
            Point::new(x, y + s),
        ];
        let back = [
            Point::new(x + DEPTH, y - DEPTH),
            Point::new(x + s + DEPTH, y - DEPTH),
            Point::new(x + s + DEPTH, y + s - DEPTH),
            Point::new(x + DEPTH, y + s - DEPTH),
        ];

        for i in 0..4 {
            let j = (i + 1) % 4;
            draw_segment(&front[i], &front[j], self.color(), image);
            draw_segment(&back[i], &back[j], self.color(), image);
            draw_segment(&front[i], &back[i], self.color(), image);
        }
    }
}
