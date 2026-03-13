use std::fmt::{self, Display, Formatter};

#[derive(Default)]
pub struct Heap<T>(Vec<T>);

impl<T> Heap<T> {
    pub fn new() -> Self {
        Self(Vec::new())
    }

    pub fn peek(&self) -> Option<&T> {
        self.0.first()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn left_of(&self, i: usize) -> Option<(usize, &T)> {
        let left_index = i * 2 + 1;
        self.0.get(left_index).map(|left| (left_index, left))
    }

    fn right_of(&self, i: usize) -> Option<(usize, &T)> {
        let right_index = i * 2 + 2;
        self.0.get(right_index).map(|right| (right_index, right))
    }

    fn parent_of(&self, i: usize) -> Option<(usize, &T)> {
        if i == 0 {
            return None;
        }

        let parent_index = (i - 1) / 2;
        self.0
            .get(parent_index)
            .map(|parent| (parent_index, parent))
    }
}

impl<T: PartialOrd> Heap<T> {
    pub fn push(&mut self, x: T) {
        self.0.push(x);
        if !self.is_empty() {
            self.compare_and_up(self.len() - 1);
        }
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }

        let x = self.0.swap_remove(0);
        self.compare_and_down(0);
        Some(x)
    }

    pub fn into_sorted_vec(mut self) -> Vec<T> {
        let mut xs = Vec::with_capacity(self.len());
        while let Some(x) = self.pop() {
            xs.push(x);
        }
        xs
    }

    fn compare_and_down(&mut self, i: usize) {
        let mut largest_index = i;

        if let Some((left_index, left)) = self.left_of(i)
            && *left > self.0[largest_index]
        {
            largest_index = left_index;
        }
        if let Some((right_index, right)) = self.right_of(i)
            && *right > self.0[largest_index]
        {
            largest_index = right_index;
        }

        if i != largest_index {
            self.0.swap(i, largest_index);
            self.compare_and_down(largest_index);
        }
    }

    fn compare_and_up(&mut self, i: usize) {
        if let Some((parent_index, parent)) = self.parent_of(i)
            && self.0[i] > *parent
        {
            self.0.swap(i, parent_index);
            self.compare_and_up(parent_index);
        }
    }
}

impl<T: Display> Display for Heap<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        const BAR: &str = "│   ";
        const MID: &str = "├── ";
        const END: &str = "└── ";
        const SPACES: &str = "    ";

        fn print<T: Display>(
            f: &mut Formatter,
            xs: &[T],
            i: usize,
            padding: String,
        ) -> fmt::Result {
            let left = i * 2 + 1;
            let right = i * 2 + 2;

            write!(f, "{}", xs[i])?;

            if left >= xs.len() {
                return Ok(());
            }

            if right >= xs.len() {
                return write!(f, "\n{padding}{END}{}", xs[left]);
            }

            write!(f, "\n{padding}{MID}")?;
            print(f, xs, left, padding.clone() + BAR)?;

            write!(f, "\n{padding}{END}")?;
            print(f, xs, right, padding + SPACES)?;

            Ok(())
        }

        if self.is_empty() {
            return Ok(());
        }
        print(f, &self.0, 0, "".to_owned())
    }
}

impl<T: Clone + PartialOrd, U: AsRef<[T]>> From<U> for Heap<T> {
    fn from(value: U) -> Self {
        let mut heap = Self(value.as_ref().to_vec());
        for i in (0..heap.len() / 2).rev() {
            heap.compare_and_down(i);
        }
        heap
    }
}
