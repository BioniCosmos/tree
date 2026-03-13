use std::{
    collections::VecDeque,
    fmt::{self, Debug, Display, Formatter},
    mem, vec,
};

pub struct Tree<T>(Option<Node<T>>);

#[derive(Debug)]
struct Node<T> {
    value: T,
    left: Option<Box<Node<T>>>,
    right: Option<Box<Node<T>>>,
}

impl<T> Tree<T> {
    pub fn invert(&mut self) {
        if let Some(node) = self.0.as_mut() {
            node.invert();
        }
    }

    pub fn pre_order_iter(&self) -> PreOrderIterator<'_, T> {
        PreOrderIterator {
            states: self
                .0
                .as_ref()
                .map(|node| vec![TraversalState::Root(node)])
                .unwrap_or_default(),
        }
    }

    pub fn in_order_iter(&self) -> InOrderIterator<'_, T> {
        InOrderIterator {
            states: self
                .0
                .as_ref()
                .map(|node| vec![TraversalState::Left(node)])
                .unwrap_or_default(),
        }
    }

    pub fn post_order_iter(&self) -> PostOrderIterator<'_, T> {
        PostOrderIterator {
            states: self
                .0
                .as_ref()
                .map(|node| vec![TraversalState::Left(node)])
                .unwrap_or_default(),
        }
    }

    pub fn level_order_iter(&self) -> LevelOrderIterator<'_, T> {
        LevelOrderIterator {
            queue: self
                .0
                .as_ref()
                .map(|node| VecDeque::from([node]))
                .unwrap_or_default(),
        }
    }
}

impl<T: Clone> Tree<T> {
    pub fn from_optional(values: impl IntoIterator<Item = Option<T>>) -> Self {
        let mut values = values.into_iter();
        let Some(value) = values.next().flatten() else {
            return Self(None);
        };

        let mut root = Node {
            value,
            left: None,
            right: None,
        };
        let mut queue = VecDeque::from([&mut root]);
        while let Some(node) = queue.pop_front() {
            if let Some(value) = values.next().flatten() {
                node.left = Some(Box::new(Node {
                    value,
                    left: None,
                    right: None,
                }));
                queue.push_back(node.left.as_mut().unwrap());
            }

            if let Some(value) = values.next().flatten() {
                node.right = Some(Box::new(Node {
                    value,
                    left: None,
                    right: None,
                }));
                queue.push_back(node.right.as_mut().unwrap());
            }
        }

        Self(Some(root))
    }
}

impl<T> Node<T> {
    fn invert(&mut self) {
        if let Some(node) = self.left.as_mut() {
            node.invert();
        }
        if let Some(node) = self.right.as_mut() {
            node.invert();
        }
        mem::swap(&mut self.left, &mut self.right);
    }
}

impl<T: Clone, List: IntoIterator<Item = T>> From<List> for Tree<T> {
    fn from(value: List) -> Self {
        Self::from_optional(value.into_iter().map(Some))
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
        if let Some(node) = self.queue.pop_front() {
            if let Some(left) = node.left.as_ref() {
                self.queue.push_back(left);
            }
            if let Some(right) = node.right.as_ref() {
                self.queue.push_back(right);
            }
            Some(&node.value)
        } else {
            None
        }
    }
}

impl<T: Display> Display for Tree<T> {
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
        if let Some(node) = self.0.as_ref() {
            fmt_node(node, f, "")
        } else {
            Ok(())
        }
    }
}
