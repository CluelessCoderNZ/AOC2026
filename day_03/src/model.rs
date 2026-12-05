use nu_ansi_term::Color;
use std::fmt::{Debug, Display, Formatter};
use whakatatare::common::grid::{Box2D, Grid2D, Grid2DHighlight, Grid2DParser, Point2D, Vector2D};
use whakatatare::parser::InputParser;

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeCell {
    #[default]
    Dirt,
    Tree
}

impl TryFrom<char> for TreeCell {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '.' => Ok(TreeCell::Dirt),
            '#' => Ok(TreeCell::Tree),
            _ => Err(())
        }
    }
}

impl Display for TreeCell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let char = match self {
            TreeCell::Dirt => Color::Rgb(120, 85, 35)
                .on(Color::Rgb(92, 64, 51))
                .paint("."),
            TreeCell::Tree => Color::Green
                .on(Color::Rgb(92, 64, 51))
                .paint("#"),
        };
        write!(f, "{}", char)
    }
}

#[derive(Clone)]
pub struct TreeGrid(pub(crate) Grid2D<TreeCell>);

impl TryFrom<&str> for TreeGrid {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let parser = Grid2DParser::default();
        let grid = parser.parse_input(value).map_err(|_| ())?;

        Ok(TreeGrid(grid))
    }
}

impl Debug for TreeGrid {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

pub trait BoxVertices {
    fn vertices(&self) -> [Point2D; 4];
}

impl BoxVertices for Box2D {
    fn vertices(&self) -> [Point2D; 4] {
        [
            Point2D::new(self.min.x, self.min.y),
            Point2D::new(self.min.x, self.max.y),
            Point2D::new(self.max.x, self.min.y),
            Point2D::new(self.max.x, self.max.y)
        ]
    }
}

pub struct RotatedBox2D {
    box2d: Box2D,
    gradient: isize
}

impl RotatedBox2D {
    pub(crate) fn iter_from(box2d: Box2D) -> impl Iterator<Item=RotatedBox2D> {
        let size = box2d.size().width;
        (-size..size)
            .map(move |gradient| RotatedBox2D {
                box2d: box2d.clone(),
                gradient
            })
    }
}

impl BoxVertices for RotatedBox2D {
    fn vertices(&self) -> [Point2D; 4] {
        let grad_vec = Vector2D::new(
            -self.gradient,
            self.gradient
        );

        [
            Point2D::new(self.box2d.min.x, self.box2d.min.y),
            Point2D::new(self.box2d.min.x, self.box2d.max.y) + Vector2D::new(grad_vec.x, 0),
            Point2D::new(self.box2d.max.x, self.box2d.min.y) + Vector2D::new(0, grad_vec.y),
            Point2D::new(self.box2d.max.x, self.box2d.max.y) + Vector2D::new(grad_vec.x, grad_vec.y)
        ]

    }
}

pub struct LogBox2D<'a, B: BoxVertices> {
    pub(crate) grid: &'a Grid2D<TreeCell>,
    pub(crate) box_vertices: &'a B,
}

impl<'a, B: BoxVertices> Debug for LogBox2D<'a, B> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let mut highlighter = Grid2DHighlight::new(self.grid);
        let highlight_char = Color::Red.on(Color::Black).paint("#").to_string();

        for vertex in self.box_vertices.vertices() {
            highlighter.highlights.insert(
                vertex,
                highlight_char.clone()
            );
        }

        write!(f, "{}", highlighter)
    }
}