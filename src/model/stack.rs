//! A stack: some tabs of a group that go under one name, and that the user can fold.
//!
//! It is only a way to arrange the tabs of one group. There is no stack inside a stack, and a window in a stack is a tab
//! like any other: everything that works on tabs works on it. Which tabs are in it is kept by [`crate::model::tabs`].

use crate::model::look::Tint;
use crate::model::session::clean_name;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Stack {
    /// Unique in its group.
    pub id: u32,
    /// Given by the user, empty if none.
    pub name: String,
    pub tint: Option<Tint>,
    /// Only its head shows, and those of its tabs that are on the screen.
    pub folded: bool,
}

impl Stack {
    /// Reads what [`fmt::Display`] writes: `3 folded red Name`. A color that is not known is as good as none.
    pub fn read(text: &str) -> Option<Self> {
        let mut f = text.splitn(4, ' ');
        let id = f.next()?.parse().ok().filter(|n| *n != 0)?;
        let folded = match f.next()? {
            "folded" => true,
            "open" => false,
            _ => return None,
        };
        let tint = Tint::parse(f.next()?);
        Some(Self { id, folded, tint, name: clean_name(f.next().unwrap_or("")) })
    }
}

/// More than anyone makes in one group: a damaged file stops there.
pub const MOST: usize = 64;

/// Those of these stacks that have some of `members`, each with its own. `members`: windows, and the number of their stack.
pub fn packs<T: Copy>(stacks: &[Stack], members: &[(T, Option<u32>)]) -> Vec<(Stack, Vec<T>)> {
    let of = |s: &Stack| members.iter().filter(|m| m.1 == Some(s.id)).map(|m| m.0).collect::<Vec<T>>();
    stacks.iter().map(|s| (s.clone(), of(s))).filter(|p| !p.1.is_empty()).collect()
}

impl fmt::Display for Stack {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let tint = self.tint.map_or_else(|| "none".to_owned(), Tint::word);
        let text =
            format!("{} {} {tint} {}", self.id, if self.folded { "folded" } else { "open" }, clean_name(&self.name));
        f.write_str(text.trim_end())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stack_is_read_back_and_a_bad_one_is_none() {
        for s in [
            Stack { id: 3, name: "Budget 2027".into(), tint: Some(Tint::Red), folded: true },
            Stack { id: 1, name: String::new(), tint: None, folded: false },
            Stack { id: 9, name: "a".into(), tint: Some(Tint::Custom(0x0012_3456)), folded: false },
        ] {
            assert_eq!(Stack::read(&s.to_string()), Some(s));
        }
        for bad in ["", "0 open none A", "x open none", "1 ajar none A", "1", "1 open"] {
            assert_eq!(Stack::read(bad), None, "{bad}");
        }
        assert_eq!(Stack::read("2 open octarine A").map(|s| (s.tint, s.name)), Some((None, "A".into())));
    }
}
