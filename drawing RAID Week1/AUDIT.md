# Audit

## Functional

- [X] Can you confirm that the module `geometrical_shapes` was created?

Try to run the command `cargo run`.

- [X] Does the program compile and run without any error or warning?
- [X] Does the program produce a png file called `image.png`?

Open the module `geometrical_shapes`.

- [X] Can you confirm that the traits `Displayable` and `Drawable` were created?

Try to open `image.png`.

- [X] Does the image contain lines, circles, rectangles and triangles?
- [X] Are the shapes drawn with different colors?

## Unit Tests

Run the command `cargo test`.

- [X] Do all tests pass without errors? [Reference line 101-103 due to known warning]
- [X] Are there specific tests for the `random` function bounds (e.g., checking that points stay within the image width/height)?
- [X] Are there tests for shape initialization, such as checking if a `Rectangle` handles inverted coordinates correctly?

## Bonus

- [X] Can you draw a pentagon?
- [X] Can you draw a cube?
