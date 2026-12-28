//! Identity of an application, whatever its window, its title, its version or its folder.
//!
//! Three things tell applications apart, none of them alone:
//! - the identifier Windows uses to group taskbar buttons (AppUserModelID), when there is one. Applications of the Store
//!   always have one, and it separates a web application from the browser that runs it;
//! - the file name of the program. Its folder changes with each version, for some;
//! - the class of the window, without the numbers that change from one run or one version to the next. It separates the
//!   kinds of windows of one program.

use crate::model::look::Marks;

/// Shows the windows of Store applications on their behalf: its name says nothing about them.
const FRAME_HOST: &str = "ApplicationFrameHost.exe";
/// Folders with the same meaning on every computer, by the name written in a profile. The last ones belong to the user.
pub const FOLDERS: [&str; 7] = [
    "%ProgramFiles%",
    "%ProgramFiles(x86)%",
    "%SystemRoot%",
    "%ProgramData%",
    "%LocalAppData%",
    "%AppData%",
    "%UserProfile%",
];
/// The first ones say nothing about the user, whatever is under them.
const PORTABLE: usize = 4;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct AppId {
    /// File name, such as `firefox.exe`.
    pub program: String,
    /// AppUserModelID, empty if the application has none.
    pub model: String,
    /// See [`AppId::stable_class`].
    pub class: String,
}

/// Application remembered by a profile.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct App {
    pub id: AppId,
    /// Where its program was, starting with one of [`FOLDERS`] or a drive. Empty if unknown or not kept.
    pub place: String,
    /// The user agrees to start it when it is missing.
    pub launch: bool,
    /// What the user gave to its tab.
    pub marks: Marks,
}

/// How much a window looks like a remembered one. The best first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Fit {
    /// Same application, same kind of window.
    Same,
    /// Same application, another kind of window, or a kind that changed with a version.
    Close,
}

impl AppId {
    /// Class of a window without what changes: `HwndWrapper[App;;1f3c…]` gives `HwndWrapper`, `Qt5152QWindowIcon` gives
    /// `QtQWindowIcon`.
    pub fn stable_class(class: &str) -> String {
        let head = class.split(['[', '{', ';', ':']).next().unwrap_or("");
        let head = if head.starts_with("WindowsForms") { "WindowsForms" } else { head };
        head.chars().filter(|c| !c.is_ascii_digit() && !c.is_control()).take(80).collect::<String>().trim().to_owned()
    }

    /// Identifier fit for a comparison, or empty. Firefox and Thunderbird use a number made from their folder: it says
    /// where they are, not what they are.
    pub fn clean_model(model: &str) -> String {
        let plain = |c: char| c.is_ascii_alphanumeric() || "._-!{}+ ()".contains(c);
        let number = model.len() == 16 && model.bytes().all(|b| b.is_ascii_hexdigit());
        if model.len() > 160 || number || !model.chars().all(plain) || model.contains("..") {
            return String::new();
        }
        model.to_owned()
    }

    fn is_host(&self) -> bool {
        self.program.eq_ignore_ascii_case(FRAME_HOST)
    }

    /// Enough to recognize something.
    pub fn is_usable(&self) -> bool {
        is_program(&self.program) && !(self.is_host() && self.model.is_empty())
    }

    /// Whether `open`, the identity of an open window, is this application.
    pub fn fit(&self, open: &Self) -> Option<Fit> {
        let same_program = self.program.eq_ignore_ascii_case(&open.program);
        let same_model = self.model.eq_ignore_ascii_case(&open.model);
        let known = !self.model.is_empty() && !open.model.is_empty();
        let same = if known {
            // The program of a Store application may be its host or itself, depending on the state of the window.
            same_model && (same_program || self.is_host() || open.is_host() || self.is_packaged())
        } else {
            same_program && !self.is_host()
        };
        same.then_some(if self.class == open.class && known == !self.model.is_empty() { Fit::Same } else { Fit::Close })
    }

    /// Identifiers of installed packages look like `Name_1a2b3c4d5e6f7!App`.
    pub fn is_packaged(&self) -> bool {
        self.model.split_once('!').is_some_and(|(family, app)| family.contains('_') && !app.is_empty())
    }

    /// Short name of the application, the same from one run to the next: its program, or its identity in Windows if its
    /// windows belong to a program that shows many applications.
    pub fn key(&self) -> Option<String> {
        self.is_usable().then(|| if self.is_host() { &self.model } else { &self.program }.to_lowercase())
    }

    /// Name for the user: `firefox`, or what the package says for a Store application behind its host.
    pub fn label(&self) -> String {
        if self.is_host() {
            let family = self.model.split(['_', '!']).next().unwrap_or("");
            let last = family.rsplit('.').next().unwrap_or(family);
            return if last.is_empty() { tr!("applications.store").into() } else { last.to_owned() };
        }
        self.program.rsplit_once('.').map_or(self.program.as_str(), |p| p.0).to_owned()
    }
}

/// A file name that can only be a program: no folder, no argument, no other kind of file.
pub fn is_program(name: &str) -> bool {
    let bad = |c: char| c.is_control() || r#"\/:*?"<>|%"#.contains(c);
    name.len() > 4
        && name.len() <= 120
        && name.get(name.len() - 4..).is_some_and(|e| e.eq_ignore_ascii_case(".exe"))
        && !name.contains(bad)
        && !name.starts_with(['.', ' ', '-'])
}

/// What [`AppId::key`] can give, and nothing else.
pub fn is_key(name: &str) -> bool {
    is_program(name) || !name.is_empty() && name.contains('!') && AppId::clean_model(name) == name
}

/// A place that ends with this program and cannot lead anywhere else.
pub fn is_place(place: &str, program: &str) -> bool {
    let mut parts = place.split('\\');
    let root = parts.next().unwrap_or("");
    let drive = root.len() == 2 && root.as_bytes()[0].is_ascii_alphabetic() && root.ends_with(':');
    let middle: Vec<&str> = parts.collect();
    let sound = |p: &&str| {
        !p.is_empty() && !p.contains(|c: char| c.is_control() || r#"/:*?"<>|%"#.contains(c)) && !p.ends_with(['.', ' '])
    };
    place.len() <= 400
        && (drive || FOLDERS.contains(&root))
        && middle.iter().all(sound)
        && middle.last().is_some_and(|l| l.eq_ignore_ascii_case(program))
}

/// The place if it means the same thing elsewhere and says nothing about the user, else nothing.
pub fn portable_place(place: &str) -> String {
    let root = place.split('\\').next().unwrap_or("");
    let common = FOLDERS[..PORTABLE].contains(&root)
        // Usual folder of the applications installed for one user.
        || place.get(..24).is_some_and(|p| p.eq_ignore_ascii_case(r"%LocalAppData%\Programs\"));
    if common { place.to_owned() } else { String::new() }
}

/// Writes a path with the first of [`FOLDERS`] that contains it. `folders`: their real places, in the same order.
pub fn shorten(path: &str, folders: &[(&str, String)]) -> String {
    let inside = |root: &str| {
        let rest = path.get(root.len()..)?;
        (!root.is_empty() && path.get(..root.len())?.eq_ignore_ascii_case(root) && rest.starts_with('\\'))
            .then_some(rest)
    };
    folders.iter().find_map(|(name, root)| Some(format!("{name}{}", inside(root)?))).unwrap_or_else(|| path.to_owned())
}

/// Real path of a place.
pub fn expand(place: &str, folders: &[(&str, String)]) -> Option<String> {
    if !place.starts_with('%') {
        return Some(place.to_owned()).filter(|p| !p.is_empty());
    }
    folders
        .iter()
        .find_map(|(name, root)| Some(format!("{root}{}", place.strip_prefix(name)?)))
        .filter(|p| !p.starts_with('\\'))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(program: &str, model: &str, class: &str) -> AppId {
        AppId { program: program.into(), model: model.into(), class: AppId::stable_class(class) }
    }

    #[test]
    fn the_same_application_is_recognized_after_an_update_or_elsewhere() {
        let code = id("Code.exe", "Microsoft.VisualStudioCode", "Chrome_WidgetWin_1");
        assert_eq!(code.fit(&id("code.exe", "microsoft.visualstudiocode", "Chrome_WidgetWin_1")), Some(Fit::Same));
        assert_eq!(code.fit(&id("Code.exe", "", "Chrome_WidgetWin_1")), Some(Fit::Close), "identifier not told yet");
        let qt = id("vlc.exe", "", "Qt5152QWindowIcon");
        assert_eq!(qt.fit(&id("vlc.exe", "", "Qt671QWindowIcon")), Some(Fit::Same), "class with a version");
        let wpf = id("app.exe", "", "HwndWrapper[app.exe;;0c1f]");
        assert_eq!(wpf.fit(&id("app.exe", "", "HwndWrapper[app.exe;;77aa]")), Some(Fit::Same), "class of one run");
    }

    #[test]
    fn different_applications_never_match() {
        let edge = id("msedge.exe", "MSEdge", "Chrome_WidgetWin_1");
        assert_eq!(edge.fit(&id("Code.exe", "Microsoft.VisualStudioCode", "Chrome_WidgetWin_1")), None, "same class");
        assert_eq!(edge.fit(&id("msedge.exe", "MSEdge.App.Calendar", "Chrome_WidgetWin_1")), None, "web application");
    }

    #[test]
    fn store_applications_are_told_apart_although_one_program_shows_them_all() {
        let class = "ApplicationFrameWindow";
        let calc = id("ApplicationFrameHost.exe", "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App", class);
        let clock = id("ApplicationFrameHost.exe", "Microsoft.WindowsAlarms_8wekyb3d8bbwe!App", class);
        assert_eq!((calc.fit(&calc), calc.fit(&clock)), (Some(Fit::Same), None));
        assert_eq!(calc.fit(&id("ApplicationFrameHost.exe", "", class)), None, "unknown application");
        assert!(!id("ApplicationFrameHost.exe", "", class).is_usable());
        assert_eq!(calc.label(), "WindowsCalculator");
        let own =
            id("CalculatorApp.exe", "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App", "Windows.UI.Core.CoreWindow");
        assert_eq!(calc.fit(&own), Some(Fit::Close));
    }

    #[test]
    fn a_number_made_from_a_folder_is_not_an_identity() {
        let a = AppId { model: AppId::clean_model("308046B0AF4A39CB"), ..id("firefox.exe", "", "MozillaWindowClass") };
        assert_eq!(a.fit(&id("firefox.exe", "", "MozillaWindowClass")), Some(Fit::Same));
        assert_eq!(AppId::clean_model("Mozilla.Firefox_n80bbvh6b1yt2!App"), "Mozilla.Firefox_n80bbvh6b1yt2!App");
        for bad in ["a/b", "a\"b", "a..b", "a\nb", "a:b", "a%b"] {
            assert_eq!(AppId::clean_model(bad), "", "{bad}");
        }
    }

    #[test]
    fn a_place_leads_only_to_its_program() {
        assert!(is_place(r"%ProgramFiles%\Mozilla Firefox\firefox.exe", "firefox.exe"));
        assert!(is_place(r"D:\Tools\a.exe", "A.exe"));
        for bad in [
            r"%ProgramFiles%\..\Windows\System32\cmd.exe",
            r"\\server\share\cmd.exe",
            r"%TEMP%\cmd.exe",
            r"C:cmd.exe",
            r"cmd.exe",
            r"C:\a\b.exe",
            r"C:\a/cmd.exe",
            r"C:\a\\cmd.exe",
            r"C:\x:y\cmd.exe",
            r"C:\a \cmd.exe",
        ] {
            assert!(!is_place(bad, "cmd.exe"), "{bad}");
        }
    }

    #[test]
    fn a_path_is_written_without_the_name_of_the_user() {
        let folders = [
            ("%ProgramFiles%", r"C:\Program Files".to_owned()),
            ("%ProgramFiles(x86)%", r"C:\Program Files (x86)".to_owned()),
            ("%LocalAppData%", r"C:\Users\me\AppData\Local".to_owned()),
            ("%UserProfile%", r"C:\Users\me".to_owned()),
        ];
        for (path, want) in [
            (r"c:\program files\A\a.exe", r"%ProgramFiles%\A\a.exe"),
            (r"C:\Program Files (x86)\A\a.exe", r"%ProgramFiles(x86)%\A\a.exe"),
            (r"C:\Users\me\AppData\Local\Programs\A\a.exe", r"%LocalAppData%\Programs\A\a.exe"),
            (r"C:\Users\me\tools\a.exe", r"%UserProfile%\tools\a.exe"),
            (r"D:\a.exe", r"D:\a.exe"),
        ] {
            let short = shorten(path, &folders);
            assert_eq!(short, want);
            assert!(expand(&short, &folders).is_some_and(|p| p.eq_ignore_ascii_case(path)));
        }
        assert_eq!(expand(r"%Nothing%\a.exe", &folders), None);
        assert_eq!(portable_place(r"%LocalAppData%\Programs\A\a.exe"), r"%LocalAppData%\Programs\A\a.exe");
        assert_eq!(portable_place(r"%LocalAppData%\Client\a.exe"), "");
        assert_eq!(portable_place(r"D:\a.exe"), "");
    }

    #[test]
    fn store_applications_have_different_names() {
        let id = |program: &str, model: &str| AppId { program: program.into(), model: model.into(), class: "W".into() };
        let host = "ApplicationFrameHost.exe";
        assert_eq!(id("Code.exe", "Microsoft.Code").key().as_deref(), Some("code.exe"));
        assert_eq!(id(host, "Calc_8wek!App").key().as_deref(), Some("calc_8wek!app"));
        assert!(is_key("calc_8wek!app") && is_key("code.exe") && !is_key("code") && !is_key("..!x/y"));
        assert_eq!(id(host, "").key(), None, "it could be any of them");
    }
}
