//! Réglages : un fichier texte « clé = valeur », lisible et modifiable à la main.

/// Couleurs de l'interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeChoice {
    #[default]
    System,
    Light,
    Dark,
}

/// Hauteur de la barre d'onglets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BarSize {
    #[default]
    Normal,
    Compact,
}

impl BarSize {
    /// Hauteur visible, en pixels logiques.
    pub const fn height(self) -> i32 {
        match self {
            Self::Normal => 36,
            Self::Compact => 28,
        }
    }
}

/// Ce que devient un groupe mémorisé quand TabSpace redémarre.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Regroup {
    /// Mêmes fenêtres, ou à défaut une fenêtre de la même application (après un redémarrage du PC).
    #[default]
    Applications,
    /// Seulement si les fenêtres d'origine sont toujours ouvertes.
    SameWindows,
    Never,
}

/// Réglages complets. Les lignes inconnues sont conservées telles quelles.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub theme: ThemeChoice,
    pub bar: BarSize,
    pub regroup: Regroup,
    pub hotkeys: bool,
    /// Noms d'exécutables en minuscules, triés.
    excluded: Vec<String>,
    unknown: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: ThemeChoice::default(),
            bar: BarSize::default(),
            regroup: Regroup::default(),
            hotkeys: true,
            excluded: Vec::new(),
            unknown: Vec::new(),
        }
    }
}

/// Nom d'exécutable en minuscules, tiré d'un chemin complet ou d'un simple nom.
fn exe_name(path: &str) -> String {
    path.rsplit(['\\', '/']).next().unwrap_or(path).trim().to_lowercase()
}

const THEMES: [(&str, ThemeChoice); 3] =
    [("systeme", ThemeChoice::System), ("clair", ThemeChoice::Light), ("sombre", ThemeChoice::Dark)];
const BARS: [(&str, BarSize); 2] = [("normale", BarSize::Normal), ("compacte", BarSize::Compact)];
const REGROUPS: [(&str, Regroup); 3] =
    [("applications", Regroup::Applications), ("memes-fenetres", Regroup::SameWindows), ("non", Regroup::Never)];
const SWITCH: [(&str, bool); 2] = [("oui", true), ("non", false)];

fn read<T: Copy>(table: &[(&str, T)], word: &str, into: &mut T) -> bool {
    let found = table.iter().find(|(n, _)| *n == word);
    if let Some((_, v)) = found {
        *into = *v;
    }
    found.is_some()
}

fn name<T: PartialEq>(table: &[(&'static str, T)], value: &T) -> &'static str {
    table.iter().find(|(_, v)| v == value).map_or("", |(n, _)| n)
}

impl Settings {
    pub fn parse(text: &str) -> Self {
        let mut s = Self::default();
        for line in text.trim_start_matches('\u{feff}').lines().map(str::trim) {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (key, value) = line.split_once('=').map_or((line, ""), |(k, v)| (k.trim(), v.trim()));
            let word = value.to_lowercase();
            let known = match key.to_lowercase().as_str() {
                "theme" => read(&THEMES, &word, &mut s.theme),
                "barre" => read(&BARS, &word, &mut s.bar),
                "regrouper" => read(&REGROUPS, &word, &mut s.regroup),
                "raccourcis" => read(&SWITCH, &word, &mut s.hotkeys),
                "exclure" if !word.is_empty() => {
                    s.exclude(value);
                    true
                }
                _ => false,
            };
            if !known {
                s.unknown.push(line.to_owned());
            }
        }
        s
    }

    pub fn to_text(&self) -> String {
        let mut t = format!(
            "# Réglages de TabSpace. Relus au démarrage.\n\
             # theme : systeme, clair, sombre\ntheme = {}\n\
             # barre : normale, compacte\nbarre = {}\n\
             # regrouper au démarrage : applications, memes-fenetres, non\nregrouper = {}\n\
             raccourcis = {}\n\
             # Une ligne « exclure = programme.exe » par application à ne jamais grouper.\n",
            name(&THEMES, &self.theme),
            name(&BARS, &self.bar),
            name(&REGROUPS, &self.regroup),
            name(&SWITCH, &self.hotkeys),
        );
        for e in &self.excluded {
            t += &format!("exclure = {e}\n");
        }
        for u in &self.unknown {
            t += &format!("{u}\n");
        }
        t
    }

    pub fn excluded(&self) -> &[String] {
        &self.excluded
    }
    pub fn excludes(&self, path: &str) -> bool {
        self.excluded.contains(&exe_name(path))
    }
    pub fn exclude(&mut self, path: &str) {
        let n = exe_name(path);
        if let Err(at) = self.excluded.binary_search(&n) {
            self.excluded.insert(at, n);
        }
    }
    pub fn include(&mut self, path: &str) {
        let n = exe_name(path);
        self.excluded.retain(|e| *e != n);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_round_trip_keeps_unknown_lines() {
        let mut s = Settings { theme: ThemeChoice::Dark, bar: BarSize::Compact, ..Settings::default() };
        s.regroup = Regroup::SameWindows;
        s.hotkeys = false;
        s.exclude(r"C:\Jeux\Jeu.EXE");
        s.unknown.push("futur = 3".into());
        assert_eq!(Settings::parse(&s.to_text()), s);
    }

    #[test]
    fn a_bad_value_falls_back_to_the_default_and_is_kept() {
        let s = Settings::parse("\u{feff}theme = violet\nBARRE = Compacte\n");
        assert_eq!((s.theme, s.bar), (ThemeChoice::System, BarSize::Compact));
        assert!(s.to_text().contains("theme = violet"));
    }

    #[test]
    fn exclusion_ignores_case_and_folder() {
        let mut s = Settings::default();
        s.exclude("Discord.exe");
        assert!(s.excludes(r"D:\Apps\DISCORD.EXE") && !s.excludes("notdiscord.exe"));
        s.exclude("discord.exe");
        assert_eq!(s.excluded().len(), 1);
        s.include("DISCORD.exe");
        assert!(!s.excludes("discord.exe"));
    }
}
