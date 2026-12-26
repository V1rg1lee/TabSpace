//! Géométrie des groupes : calculs purs, sans appel à Windows.

/// Rectangle en pixels physiques, bords droit et bas exclus.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rect {
    pub l: i32,
    pub t: i32,
    pub r: i32,
    pub b: i32,
}

impl Rect {
    pub const fn new(l: i32, t: i32, r: i32, b: i32) -> Self {
        Self { l, t, r, b }
    }
    pub const fn w(self) -> i32 {
        self.r - self.l
    }
    pub const fn h(self) -> i32 {
        self.b - self.t
    }
    pub const fn contains(self, x: i32, y: i32) -> bool {
        x >= self.l && x < self.r && y >= self.t && y < self.b
    }
    pub const fn offset(self, dx: i32, dy: i32) -> Self {
        Self::new(self.l + dx, self.t + dy, self.r + dx, self.b + dy)
    }
    /// Vrai si chaque bord diffère d'au plus `tol` pixels.
    pub fn close_to(self, o: Self, tol: i32) -> bool {
        [self.l - o.l, self.t - o.t, self.r - o.r, self.b - o.b].iter().all(|d| d.abs() <= tol)
    }
    pub const fn covers(self, o: Self) -> bool {
        self.l <= o.l && self.t <= o.t && self.r >= o.r && self.b >= o.b
    }
}

/// Bordures invisibles d'une fenêtre : écart entre son rectangle et sa partie visible.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Margins {
    pub l: i32,
    pub t: i32,
    pub r: i32,
    pub b: i32,
}

impl Margins {
    pub const fn between(window: Rect, visible: Rect) -> Self {
        Self { l: visible.l - window.l, t: visible.t - window.t, r: window.r - visible.r, b: window.b - visible.b }
    }
    /// Rectangle de fenêtre dont la partie visible sera exactement `visible`.
    pub const fn around(self, visible: Rect) -> Rect {
        Rect::new(visible.l - self.l, visible.t - self.t, visible.r + self.r, visible.b + self.b)
    }
}

/// Descend le haut du cadre s'il ne reste pas la place de la barre dans la zone de travail.
pub fn fit_below_bar(frame: Rect, work: Rect, bar: i32) -> Rect {
    let top = frame.t.max(work.t + bar);
    Rect { t: top, b: frame.b.max(top + bar * 2), ..frame }
}

/// Ramène dans la zone de travail un cadre mémorisé, dont l'écran a pu disparaître.
pub fn bring_into(frame: Rect, work: Rect) -> Rect {
    let (w, h) = (frame.w().clamp(1, work.w().max(1)), frame.h().clamp(1, work.h().max(1)));
    let (l, t) = (frame.l.clamp(work.l, work.r - w), frame.t.clamp(work.t, work.b - h));
    Rect::new(l, t, l + w, t + h)
}

/// Cadre d'un groupe agrandi : toute la zone de travail moins la barre.
pub const fn filled(work: Rect, bar: i32) -> Rect {
    Rect::new(work.l, work.t + bar, work.r, work.b)
}

/// Convertit une taille logique (96 ppp) en pixels physiques.
pub const fn scale(v: i32, dpi: u32) -> i32 {
    (v * dpi as i32 + 48) / 96
}

/// Positions des onglets dans une barre : `count` onglets de largeur égale, bornée.
pub fn tab_rects(count: usize, bar: Rect, dpi: u32) -> Vec<Rect> {
    // Le bouton « + », puis une poignée toujours libre pour déplacer le groupe.
    let (pad, plus, grip) = (scale(6, dpi), scale(40, dpi), scale(48, dpi));
    let free = bar.w() - 2 * pad - plus - grip;
    let width = (free / count.max(1) as i32).clamp(scale(44, dpi), scale(240, dpi));
    (0..count as i32).map(|i| Rect::new(bar.l + pad + i * width, bar.t, bar.l + pad + (i + 1) * width, bar.b)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn margins_round_trip() {
        let (win, vis) = (Rect::new(93, 100, 507, 407), Rect::new(100, 100, 500, 400));
        assert_eq!(Margins::between(win, vis).around(vis), win);
    }

    #[test]
    fn a_window_at_the_top_leaves_room_for_the_bar_and_keeps_its_bottom() {
        let work = Rect::new(0, 0, 1920, 1032);
        let got = fit_below_bar(Rect::new(0, 0, 960, 1032), work, 36);
        assert_eq!(got, Rect::new(0, 36, 960, 1032));
        let low = Rect::new(10, 200, 500, 600);
        assert_eq!(fit_below_bar(low, work, 36), low);
    }

    #[test]
    fn a_frame_from_a_missing_monitor_comes_back_whole() {
        let work = Rect::new(0, 0, 1920, 1032);
        for f in [Rect::new(5000, 40, 5800, 600), Rect::new(-3000, -900, -100, 2000), Rect::default()] {
            assert!(work.covers(bring_into(f, work)), "{f:?}");
        }
        let inside = Rect::new(10, 20, 500, 600);
        assert_eq!(bring_into(inside, work), inside);
    }

    #[test]
    fn negative_monitor_coordinates_work() {
        let work = Rect::new(-1428, -1180, 492, -148);
        assert_eq!(filled(work, 36), Rect::new(-1428, -1144, 492, -148));
        assert_eq!(fit_below_bar(Rect::new(-1428, -1180, 0, -400), work, 36).t, -1144);
    }

    #[test]
    fn tabs_do_not_overlap_and_stay_in_order() {
        for n in 1..30 {
            let tabs = tab_rects(n, Rect::new(0, 0, 1200, 36), 96);
            assert_eq!(tabs.len(), n);
            assert!(tabs.windows(2).all(|p| p[0].r == p[1].l), "{n} onglets");
        }
    }
}
