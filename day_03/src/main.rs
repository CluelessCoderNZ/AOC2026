mod model;

use model::{BoxVertices, LogBox2D, RotatedBox2D, TreeCell, TreeGrid};
use tracing::trace;
use whakatatare::Problem;
use whakatatare::common::grid::{Box2D, Grid2D, Size2D};

fn check_box<B: BoxVertices>(grid: &Grid2D<TreeCell>, test_box: &B) -> bool {
    test_box
        .vertices()
        .into_iter()
        .all(|point|
            grid.get(point).is_some_and(|cell| *cell == TreeCell::Tree)
        )
}

fn part_one(grid: TreeGrid) -> usize {
    let trees = grid.0
        .element_iter_filtered(&TreeCell::Tree)
        .map(|(_, point)| point);

    let mut boxes = Vec::new();

    for tree in trees {
        let dy = grid.0.height - tree.y;
        for size in 1..dy {
            let test_box = Box2D::from_origin_and_size(
                tree,
                Size2D::new(size, size)
            );

            if check_box(&grid.0, &test_box) {
                let log = LogBox2D {
                    grid: &grid.0,
                    box_vertices: &test_box,
                };
                trace!(?log);

                boxes.push(test_box);
            }
        }
    }

    boxes.len()
}

fn part_two(grid: TreeGrid) -> usize {
    let trees = grid.0
        .element_iter_filtered(&TreeCell::Tree)
        .map(|(_, point)| point);

    let mut boxes = Vec::new();

    for tree in trees {
        let dy = grid.0.height - tree.y;
        for size in 1..dy {
            let test_box = Box2D::from_origin_and_size(
                tree,
                Size2D::new(size, size)
            );

            for rotated_box in RotatedBox2D::iter_from(test_box) {
                let rotate_test = LogBox2D {
                    grid: &grid.0,
                    box_vertices: &rotated_box,
                };
                trace!(?rotate_test);

                if check_box(&grid.0, &rotated_box) {
                    let log = LogBox2D {
                        grid: &grid.0,
                        box_vertices: &rotated_box,
                    };
                    trace!(?log);

                    boxes.push(rotated_box);
                }
            }
        }
    }

    boxes.len()
}

fn main() {
    let problem_one = Problem::new("Day Three - Part One")
        .named_example("1_A", include_str!("part_one/example_1_a"), 1)
        .named_example("1_B", include_str!("part_one/example_1_b"), 1)
        .named_example("1_C", include_str!("part_one/example_1_c"), 1)
        .named_example("1_D", include_str!("part_one/example_1_d"), 1)
        .named_example("2_A", include_str!("part_one/example_2_a"), 2)
        .named_example("2_B", include_str!("part_one/example_2_b"), 2)
        .named_example("2_C", include_str!("part_one/example_2_c"), 2)
        .named_example("2_D", include_str!("part_one/example_2_d"), 2)
        .named_example("5", include_str!("part_one/example_5"), 5)
        .named_example("30", include_str!("part_one/example_30"), 30)
        .named_input("Input", include_str!("input"))
        .solution(part_one);

    let problem_two = Problem::new("Day Three - Part Two")
        .named_example("1_A", include_str!("part_two/example_1_a"), 1)
        .named_example("1_B", include_str!("part_two/example_1_b"), 1)
        .named_example("1_C", include_str!("part_two/example_1_c"), 1)
        .named_example("1_D", include_str!("part_two/example_1_d"), 1)
        .named_example("5", include_str!("part_two/example_5"), 5)
        .named_example("6_A", include_str!("part_two/example_6_a"), 6)
        .named_example("6_B", include_str!("part_two/example_6_b"), 6)
        .named_example("196", include_str!("part_two/example_196"), 196)
        .named_input("Input", include_str!("input"))
        .solution(part_two);

    problem_one.solve();
    problem_two.solve();
}
