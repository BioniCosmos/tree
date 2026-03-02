use std::{
    error,
    fmt::{self, Debug, Display, Formatter},
};

#[derive(Debug)]
pub struct Node<T> {
    value: T,
    left: Option<Box<Node<T>>>,
    right: Option<Box<Node<T>>>,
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
