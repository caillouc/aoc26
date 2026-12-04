#![allow(dead_code)]
use super::position::Position;
use std::slice::Iter;

pub struct Grid<T> {
    data: Vec<Vec<T>>,
    x_max: usize,
    y_max: usize,
}

impl<T> Grid<T> {
    pub fn from(data: Vec<Vec<T>>) -> Self {
        let x_max = data[0].len();
        let y_max = data.len();
        Self { data, x_max, y_max }
    }

    pub fn get_from_pos(&self, pos: Position) -> Option<&T> {
        let x = usize::try_from(pos.x_i32()).ok()?;
        let y = usize::try_from(pos.y_i32()).ok()?;
        self.data.get(y)?.get(x)
    }

    pub fn get(&self, x: usize, y: usize) -> Option<&T> {
        self.get_from_pos(Position::from(x, y))
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.data.iter().flatten()
    }

    pub fn enumerate(&self) -> impl Iterator<Item = (Position, &T)> {
        self.data.iter().enumerate().flat_map(|(y, row)| {
            row.iter()
                .enumerate()
                .map(move |(x, v)| (Position::from(x, y), v))
        })
    }

    pub fn contains_pos(&self, pos: Position) -> bool {
        pos.is_valid(self.x_max, self.y_max)
    }

    pub fn first_row(&self) -> Option<&Vec<T>> {
        self.data.get(0)
    }

    pub fn rows(&self) -> Iter<Vec<T>> {
        self.data.iter()
    }
}
