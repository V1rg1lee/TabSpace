//! A layout is a short sequence of cuts. Replaying only valid cuts guarantees a complete tiling.
use super::geom::Rect;

pub const MAX_LAYOUTS: usize = 6;
pub const MAX_ZONES: usize = 6;
const UNITS: i32 = 60;
const MIN: i32 = 10;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Layout {
    cuts: Vec<(usize, bool, i32)>,
}

pub fn scale_zone(cell: Rect, area: Rect) -> Rect {
    let x = |v| area.l + area.w() * v / UNITS;
    let y = |v| area.t + area.h() * v / UNITS;
    Rect::new(x(cell.l), y(cell.t), x(cell.r), y(cell.b))
}

pub fn cut_offset(length: i32, percent: i32) -> Option<i32> {
    if length < 2 * MIN {
        return None;
    }
    Some(((length * percent.clamp(0, 100) + 50) / 100).clamp(MIN, length - MIN))
}

impl Layout {
    pub fn cells(&self) -> Vec<Rect> {
        let mut out = vec![Rect::new(0, 0, UNITS, UNITS)];
        for &(i, vertical, offset) in &self.cuts {
            let r = out[i];
            let (a, b) = if vertical {
                (Rect { r: r.l + offset, ..r }, Rect { l: r.l + offset, ..r })
            } else {
                (Rect { b: r.t + offset, ..r }, Rect { t: r.t + offset, ..r })
            };
            out[i] = a;
            out.insert(i + 1, b);
        }
        out
    }
    pub fn count(&self) -> usize {
        self.cuts.len() + 1
    }
    pub fn split(&mut self, i: usize, vertical: bool, percent: i32) -> bool {
        let Some(&rect) = self.cells().get(i) else { return false };
        let Some(offset) = cut_offset(if vertical { rect.w() } else { rect.h() }, percent) else { return false };
        self.add(i, vertical, offset)
    }
    fn add(&mut self, i: usize, vertical: bool, offset: i32) -> bool {
        let Some(&rect) = self.cells().get(i) else { return false };
        let len = if vertical { rect.w() } else { rect.h() };
        if self.count() >= MAX_ZONES || !(MIN..=len - MIN).contains(&offset) {
            return false;
        }
        self.cuts.push((i, vertical, offset));
        true
    }
    pub fn undo(&mut self) {
        self.cuts.pop();
    }
    pub fn word(&self) -> String {
        self.cuts
            .iter()
            .map(|(i, v, n)| format!("{i}:{}:{n}", if *v { "x" } else { "y" }))
            .collect::<Vec<_>>()
            .join(" ")
    }
    pub fn parse(line: &str) -> Option<Self> {
        let mut result = Self::default();
        for word in line.split_whitespace() {
            let (i, rest) = word.split_once(':')?;
            let (axis, n) = rest.split_once(':')?;
            if !matches!(axis, "x" | "y") || !result.add(i.parse().ok()?, axis == "x", n.parse().ok()?) {
                return None;
            }
        }
        (result.count() > 1).then_some(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn editor_cuts_tile_odd_screens_and_round_trip() {
        let mut layout = Layout::default();
        let screen = Rect::new(-1919, -35, 0, 1010);
        for (i, v, p) in [(0, true, 30), (1, false, 70), (0, false, 50), (2, true, 10), (3, true, 90)] {
            assert!(layout.split(i, v, p));
            let cells: Vec<_> = layout.cells().into_iter().map(|c| scale_zone(c, screen)).collect();
            for (j, a) in cells.iter().enumerate() {
                assert!(screen.covers(*a));
                assert!(cells[..j].iter().all(|b| a.r <= b.l || b.r <= a.l || a.b <= b.t || b.b <= a.t));
            }
            assert_eq!(cells.iter().map(|r| r.w() * r.h()).sum::<i32>(), screen.w() * screen.h());
            assert_eq!(Layout::parse(&layout.word()).as_ref(), Some(&layout));
        }
        assert!(!layout.split(0, true, 50));
        layout.undo();
        assert_eq!(layout.count(), 5);
        for invalid in ["", "0:x:0", "0:y:51", "1:x:20", "0:z:30", "0:x:10 0:x:5"] {
            assert!(Layout::parse(invalid).is_none());
        }
    }
}
