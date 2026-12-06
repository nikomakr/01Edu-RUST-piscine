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

impl Drawable for Line {
    fn color(&self) -> Color {
        fn color(&self) -> Color {
            Color::rgb(255, 0, 0)
        }
    }

    fn draw(&self, image: &mut Image) {
        tfn draw(&self, image: &mut Image) {
            let dx = self.end.x - self.start.x;
            let dy = self.end.y - self.start.y;
            let steps = dx.abs().max(dy.abs()).max(1);

        for i in 0..=steps {
            let x = self.start.x + dx * i / steps;
            let y = self.start.y + dy * i / steps;
            image.display(x, y, self.color());
        }
    }
}