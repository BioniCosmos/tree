use std::{
    collections::VecDeque,
    error,
    fmt::{self, Debug, Display, Formatter},
    mem, vec,
};

#[derive(Debug)]
pub struct Node<T> {
    value: T,
    left: Option<Box<Node<T>>>,
    right: Option<Box<Node<T>>>,
}

impl<T> Node<T> {
    pub fn invert(&mut self) {
        self.left.as_mut().map(|node| node.invert());
        self.right.as_mut().map(|node| node.invert());
        mem::swap(&mut self.left, &mut self.right);
    }

    pub fn pre_order_iter(&self) -> PreOrderIterator<'_, T> {
        PreOrderIterator {
            states: vec![TraversalState::Root(self)],
        }
    }

    pub fn in_order_iter(&self) -> InOrderIterator<'_, T> {
        InOrderIterator {
            states: vec![TraversalState::Left(self)],
        }
    }

    pub fn post_order_iter(&self) -> PostOrderIterator<'_, T> {
        PostOrderIterator {
            states: vec![TraversalState::Left(self)],
        }
    }

    pub fn level_order_iter(&self) -> LevelOrderIterator<'_, T> {
        LevelOrderIterator {
            queue: VecDeque::from([self]),
        }
    }
}

enum TraversalState<'a, T> {
    Root(&'a Node<T>),
    Left(&'a Node<T>),
    Right(&'a Node<T>),
}

pub struct PreOrderIterator<'a, T> {
    states: Vec<TraversalState<'a, T>>,
}

impl<'a, T> Iterator for PreOrderIterator<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        while let Some(state) = self.states.pop() {
            match state {
                TraversalState::Root(node) => {
                    self.states.push(TraversalState::Left(node));
                    if let Some(left) = node.left.as_ref() {
                        self.states.push(TraversalState::Root(left));
                    }
                    return Some(&node.value);
                }
                TraversalState::Left(node) => {
                    if let Some(right) = node.right.as_ref() {
                        self.states.push(TraversalState::Root(right));
                    }
                }
                TraversalState::Right(_) => unreachable!(),
            }
        }
        None
    }
}

pub struct InOrderIterator<'a, T> {
    states: Vec<TraversalState<'a, T>>,
}

impl<'a, T> Iterator for InOrderIterator<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        while let Some(state) = self.states.pop() {
            match state {
                TraversalState::Left(node) => {
                    self.states.push(TraversalState::Root(node));
                    if let Some(left) = node.left.as_ref() {
                        self.states.push(TraversalState::Left(left));
                    }
                }
                TraversalState::Root(node) => {
                    if let Some(right) = node.right.as_ref() {
                        self.states.push(TraversalState::Left(right));
                    }
                    return Some(&node.value);
                }
                TraversalState::Right(_) => unreachable!(),
            }
        }
        None
    }
}

pub struct PostOrderIterator<'a, T> {
    states: Vec<TraversalState<'a, T>>,
}

impl<'a, T> Iterator for PostOrderIterator<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        while let Some(state) = self.states.pop() {
            match state {
                TraversalState::Left(node) => {
                    self.states.push(TraversalState::Right(node));
                    if let Some(left) = node.left.as_ref() {
                        self.states.push(TraversalState::Left(left));
                    }
                }
                TraversalState::Right(node) => {
                    self.states.push(TraversalState::Root(node));
                    if let Some(right) = node.right.as_ref() {
                        self.states.push(TraversalState::Left(right));
                    }
                }
                TraversalState::Root(node) => return Some(&node.value),
            }
        }
        None
    }
}

pub struct LevelOrderIterator<'a, T> {
    queue: VecDeque<&'a Node<T>>,
}

impl<'a, T> Iterator for LevelOrderIterator<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        while let Some(node) = self.queue.pop_front() {
            if let Some(left) = node.left.as_ref() {
                self.queue.push_back(left);
            }
            if let Some(right) = node.right.as_ref() {
                self.queue.push_back(right);
            }
            return Some(&node.value);
        }
        None
    }
}

#[derive(Debug)]
pub struct Error;

impl error::Error for Error {}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "empty")
    }
}

impl<T: Clone + Debug> TryFrom<&[T]> for Node<T> {
    type Error = Error;

    fn try_from(value: &[T]) -> Result<Self, Self::Error> {
        enum State {
            Descend,
            Merge,
        }

        let mut params = vec![(State::Descend, 0)];
        let mut results = vec![];

        while let Some((state, i)) = params.pop() {
            match state {
                State::Descend => {
                    if i >= value.len() {
                        results.push(None);
                        continue;
                    }
                    params.push((State::Merge, i));
                    params.push((State::Descend, i * 2 + 2));
                    params.push((State::Descend, i * 2 + 1));
                }
                State::Merge => {
                    let right = results.pop().unwrap();
                    let left = results.pop().unwrap();
                    results.push(Some(Box::new(Node {
                        value: value[i].clone(),
                        left,
                        right,
                    })));
                }
            }
        }

        results.pop().flatten().ok_or(Error).map(|node| *node)
    }
}

impl<T: Display> Display for Node<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        fn fmt_node<T: Display>(
            node: &Node<T>,
            f: &mut Formatter<'_>,
            prefix: &str,
        ) -> fmt::Result {
            write!(f, "{}", node.value)?;
            match (&node.left, &node.right) {
                (None, None) => {}
                (Some(only), None) | (None, Some(only)) => {
                    writeln!(f)?;
                    write!(f, "{prefix}└── ")?;
                    fmt_node(only, f, &format!("{prefix}    "))?;
                }
                (Some(left), Some(right)) => {
                    writeln!(f)?;
                    write!(f, "{prefix}├── ")?;
                    fmt_node(left, f, &format!("{prefix}│   "))?;
                    writeln!(f)?;
                    write!(f, "{prefix}└── ")?;
                    fmt_node(right, f, &format!("{prefix}    "))?;
                }
            }
            Ok(())
        }
        fmt_node(self, f, "")
    }
}
