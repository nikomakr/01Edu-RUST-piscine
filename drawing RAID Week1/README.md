# drawing

Repo to create for this project: <https://learn.01founders.co/git/nmakridi/drawing>

Rust project version: 1.85.1

## Instructions

The purpose of this exercise is to create an image like the example below.

![example](images/image%20drawing.png)

You will need to do the following:

1. Copy the code in the [usage](https://github.com/01-edu/public/tree/master/subjects/drawing#usage) to your `main.rs`.
2. Create a module called `geometrical_shapes` in another file.
3. Define the logic for creating and working with shapes in `geometrical_shapes`. Create the following traits:
   - `Drawable`, which contains the methods `draw` and `color`.
   - `Displayable`, which contains the method `display`.
   - Define them according to the way they are called in `main.rs`.
4. In order to compile and run `main.rs`, define some structures. You are free to implement all the shapes with whatever internal structure you see fit, but you must provide an associated function `new` for all the shapes:
   - **Point**: a new point should be created from two `i32` values.
   - **Line**: a new line should be created from references to two different points.
   - **Triangle**: a new triangle should be created from references to three different points.
   - **Rectangle**: a new rectangle should be created from references to two different points.
   - **Circle**: a new circle should be created from a reference to a point representing the centre, and an `i32` value representing the circle's radius.
5. Create the associated function `random` for `Line`, `Point` and `Circle`. Derive their signatures from the usage.
6. Each shape must be drawn in a different colour.
7. Add the dependencies in your `Cargo.toml`.

## Unit tests

Implement unit tests within your `geometrical_shapes` module to ensure your logic is sound. Specifically, your tests should:

- Verify that `random` functions never produce points outside the specified image dimensions.
- Verify that shapes (such as `Rectangle`) are correctly initialised even if the points are provided in reverse order.
- Test edge cases, such as a line where both points are at the same coordinate.

## Bonus

You may optionally implement the following shapes, including the structures and traits needed to draw them:

- Pentagon
- Cube

## Usage

```rust
mod geometrical_shapes;

use geometrical_shapes as gs;
use gs::{Displayable, Drawable};
use raster::{Color, Image};

fn main() {
    let mut image = Image::blank(1000, 1000);

    gs::Line::random(image.width, image.height).draw(&mut image);

    gs::Point::random(image.width, image.height).draw(&mut image);

    let rectangle = gs::Rectangle::new(&gs::Point::new(150, 300), &gs::Point::new(50, 60));
    rectangle.draw(&mut image);

    let triangle = gs::Triangle::new(
        &gs::Point::new(500, 500),
        &gs::Point::new(250, 700),
        &gs::Point::new(700, 800),
    );
    triangle.draw(&mut image);

    for _ in 1..50 {
        gs::Circle::random(image.width, image.height).draw(&mut image);
    }

    raster::save(&image, "image.png").unwrap();
}

impl Displayable for Image {
    fn display(&mut self, x: i32, y: i32, color: Color) {
        if x >= 0 && x < self.width && y >= 0 && y < self.height {
            self.set_pixel(x, y, color).unwrap();
        }
    }
}
```

## Expected output

A PNG file: `image.png`

## Notions

- [Image processing library](https://docs.rs/raster/0.2.0/raster/)
- [Traits](https://doc.rust-lang.org/stable/book/ch10-02-traits.html)

## Dependencies

- [raster](https://docs.rs/raster/latest/raster/) 0.2.0: image library used by the usage code.

### Known build warning

`cargo build` reports that `bitflags` 0.7.0, `num-bigint` 0.1.45 and `num-rational` 0.1.43 contain code that a future Rust version will reject. These are dependencies of `raster`, not project code. The build passes on Rust 1.85.1. The warning can't be removed without replacing `raster`, which would change the usage code in the brief.

## Team

- Team leader: Niko (the repo is owned by Niko)
- Team members: Amal, Claudia, Sabri, Musab

This is a group project. We work together in pair programming sessions, writing and reviewing the code as a team, and push all commits from one laptop (Niko's). The commit history shows one author, but every change is the work of the whole team.
