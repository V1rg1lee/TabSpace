//! The tool that follows the translations, on small invented projects: `examples/i18n`.

#[path = "../examples/i18n/tool/mod.rs"]
mod tool;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use tabspace::model::text::{self, Plural};
use tool::project::{Project, Status};

const HEAD: &str = "@format = 1\n@code = xx\n@name = Invented\n@plural = slavic\n@state = complete\n";
const EN_APP: &str = "@format = 1\n@code = en\n@name = English\n@plural = one\n@state = complete\n\n# Words\n\
    menu.close = Close\nmenu.open = Open {name}\nmenu.help = Two\\nlines, a \\\\ and a space\\s\n\
    menu.tabs[one] = {n} tab\nmenu.tabs[other] = {n} tabs\n";
const XX_APP: &str = "menu.close = Xclose\nmenu.open = {name} xopen\nmenu.help = Xtwo\\nlines\n\
    menu.tabs[one] = {n} xa\nmenu.tabs[few] = {n} xb\nmenu.tabs[many] = {n} xc\n";
const EN_ISL: &str = "; Remark\n[CustomMessages]\nTitle=Choose%none\nWrong=%1 is wrong\n";
const XX_ISL: &str = "[CustomMessages]\nTitle=Xchoose%nxone\nWrong=Xwrong: %1\n";
const README: &str = "# Program\n\n<!-- languages: names only -->\n<!-- end of the languages -->\n\nIt does things.\n";
const LIST: &str = "| English | Translation | When |\n|---|---|---|\n| `locales/en.lang` | `x` | first |\n\
    ## Only in English\n\n| `docs/OTHER.md` | |\n";
const LIST_ROWS: &str =
    "| `README.md` | `x` | first |\n| `docs/GUIDE.md` | `x` | first |\n| `docs/MORE.md` | `x` | then |\n\n";
const EVERY_KEY: [&str; 6] = ["menu.close", "menu.open", "menu.help", "menu.tabs", "Title", "Wrong"];

/// A project in a folder of its own, removed at the end.
struct Trial(PathBuf);

impl Drop for Trial {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

impl Trial {
    /// English only.
    fn english() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let name = format!("tabspace-i18n-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
        let t = Self(std::env::temp_dir().join(name));
        t.write("locales/en.lang", EN_APP);
        t.write("installer/languages/en.isl", EN_ISL);
        t.write("installer/languages/ChineseSimplified.isl", "[Messages]\n");
        t.write("docs/i18n/MANIFEST.md", LIST);
        t.write("README.md", README);
        t
    }
    /// The same with an invented language, translated, but that nobody has read.
    fn translated() -> Self {
        let t = Self::english();
        t.write("locales/xx.lang", &format!("{HEAD}{XX_APP}"));
        t.write("installer/languages/xx.isl", XX_ISL);
        t
    }
    /// The same, read by someone: ready for a release.
    fn reviewed() -> Self {
        let t = Self::translated();
        let mut args = vec!["acknowledge", "--lang", "xx"];
        EVERY_KEY.iter().for_each(|k| args.extend(["--key", k]));
        t.ok(&args);
        t.ok(&["check", "--release"]);
        t
    }
    /// The same with documents. Apart, since git is asked for each of their versions, which takes time.
    fn documented() -> Self {
        let t = Self::reviewed();
        t.change("docs/i18n/MANIFEST.md", "## Only", &format!("{LIST_ROWS}## Only"));
        t.write("docs/GUIDE.md", "# Guide\n");
        t.write("docs/MORE.md", "# More\n");
        t.write("docs/i18n/xx/README.md", "# Xprogram\n");
        t.write("docs/i18n/xx/GUIDE.md", "# Xguide\n");
        assert!(t.refused(&["check"]).contains("the first line must be"));
        t.ok(&["acknowledge", "--lang", "xx", "--document", "README.md", "--document", "docs/GUIDE.md"]);
        t.ok(&["check", "--release"]);
        t
    }
    fn write(&self, name: &str, text: &str) {
        let path = self.0.join(name);
        fs::create_dir_all(path.parent().expect("a folder")).expect("a folder of the test");
        fs::write(path, text).expect("a file of the test");
    }
    fn read(&self, name: &str) -> String {
        fs::read_to_string(self.0.join(name)).expect("a file of the test")
    }
    fn change(&self, name: &str, from: &str, to: &str) {
        let text = self.read(name);
        assert!(text.contains(from), "{name} has no {from:?}");
        self.write(name, &text.replace(from, to));
    }
    fn run(&self, args: &[&str]) -> (u8, String) {
        tool::run(&self.0, args)
    }
    fn ok(&self, args: &[&str]) -> String {
        let (code, said) = self.run(args);
        assert_eq!(code, 0, "{args:?}: {said}");
        said
    }
    fn refused(&self, args: &[&str]) -> String {
        let (code, said) = self.run(args);
        assert_ne!(code, 0, "{args:?}: {said}");
        said
    }
    fn status(&self, key: &str) -> Status {
        let p = Project::load(&self.0).expect("a project");
        p.languages[0].items.iter().find(|i| i.key == key).map(|i| i.status).expect("a message")
    }
    /// The messages that are not up to date.
    fn others(&self) -> Vec<(String, Status)> {
        let p = Project::load(&self.0).expect("a project");
        let items = p.languages[0].items.iter().filter(|i| i.status != Status::Current);
        items.map(|i| (i.key.clone(), i.status)).collect()
    }
    /// An English-only change: allowed every day, refused for a release.
    fn waits_for_a_release(&self) {
        assert!(self.ok(&["check"]).contains("warning: "));
        assert!(self.refused(&["check", "--release"]).contains("error: "));
    }
}

fn only(key: &str, status: Status) -> Vec<(String, Status)> {
    vec![(key.to_owned(), status)]
}

#[test]
fn sha256_gives_the_published_digests() {
    let empty = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
    let abc = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    let two_blocks = "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1";
    let million = "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0";
    assert_eq!(tool::sha256::hex(b""), empty);
    assert_eq!(tool::sha256::hex(b"abc"), abc);
    assert_eq!(tool::sha256::hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"), two_blocks);
    assert_eq!(tool::sha256::hex(&vec![b'a'; 1_000_000]), million);
}

#[test]
fn a_project_without_translation_has_nothing_to_do() {
    let t = Trial::english();
    assert!(t.ok(&["check", "--release"]).contains("No translation yet"));
    t.ok(&["status"]);
    t.ok(&["report"]);
}

#[test]
fn a_new_english_text_is_missing() {
    let t = Trial::reviewed();
    t.change("locales/en.lang", "# Words", "menu.new = New");
    assert_eq!(t.others(), only("menu.new", Status::Missing));
    t.waits_for_a_release();
}

#[test]
fn another_english_wording_makes_the_translation_stale() {
    let t = Trial::reviewed();
    t.change("locales/en.lang", "= Close", "= Shut");
    assert_eq!(t.others(), only("menu.close", Status::Stale));
    t.waits_for_a_release();
    let said = t.ok(&["diff", "--lang", "xx"]);
    assert!(said.contains("en: Shut") && said.contains("xx: Xclose") && said.contains("made from the English text"));
    let json = t.ok(&["diff", "--lang", "xx", "--json"]);
    assert!(
        json.contains("\"key\":\"menu.close\",\"status\":\"stale\",\"english\":\"Shut\",\"translation\":\"Xclose\"")
    );
    assert!(
        t.ok(&["check", "--github"]).contains("::warning title=Translations::locales/xx.lang: 1 stale: menu.close")
    );
    // Said again as before, the text that was read is the right one again.
    t.change("locales/en.lang", "= Shut", "= Close");
    assert_eq!(t.others(), []);
}

#[test]
fn a_removed_english_text_leaves_an_obsolete_translation() {
    let t = Trial::reviewed();
    t.change("locales/en.lang", "menu.close = Close\n", "");
    assert_eq!(t.others(), only("menu.close", Status::Obsolete));
    t.waits_for_a_release();
    assert!(t.refused(&["acknowledge", "--lang", "xx", "--key", "menu.close"]).contains("obsolete"));
    t.change("locales/xx.lang", "menu.close = Xclose\n", "");
    t.ok(&["check", "--release"]);
    // What is left of it goes with the next texts that are read.
    t.ok(&["acknowledge", "--lang", "xx", "--key", "menu.open"]);
    assert!(!t.read("locales/reviewed/xx.txt").contains("menu.close"));
}

#[test]
fn a_key_that_never_existed_is_a_mistake() {
    let t = Trial::reviewed();
    t.change("locales/xx.lang", "menu.close =", "menu.closed =");
    assert_eq!(t.status("menu.closed"), Status::Invalid);
    assert_eq!(t.status("menu.close"), Status::Missing);
    t.refused(&["check"]);
}

#[test]
fn reading_one_text_says_nothing_of_the_others() {
    let t = Trial::reviewed();
    t.change("locales/en.lang", "= Close", "= Shut");
    t.change("locales/en.lang", "= Open {name}", "= Show {name}");
    let before = t.read("locales/reviewed/xx.txt");
    t.change("locales/xx.lang", "= Xclose", "= Xshut");
    // A corrected text is not a text that was read against the English one.
    assert_eq!(t.status("menu.close"), Status::Stale);
    t.ok(&["acknowledge", "--lang", "xx", "--key", "menu.close"]);
    assert_eq!(t.others(), only("menu.open", Status::Stale));
    let changed = before.lines().zip(t.read("locales/reviewed/xx.txt").lines()).filter(|(a, b)| a != b).count();
    assert_eq!(changed, 1);
}

#[test]
fn looking_writes_nothing() {
    let t = Trial::documented();
    t.change("locales/en.lang", "= Close", "= Shut");
    t.change("docs/GUIDE.md", "Guide", "Handbook");
    let files = ["locales/reviewed/xx.txt", "locales/xx.lang", "installer/languages/xx.isl", "docs/i18n/xx/GUIDE.md"];
    let before = files.map(|f| t.read(f));
    for args in [&["status"][..], &["status", "--json"], &["report"], &["report", "--json"], &["check"]] {
        t.ok(args);
    }
    for args in [&["diff", "--lang", "xx"][..], &["diff", "--lang", "xx", "--all", "--json"]] {
        t.ok(args);
    }
    t.refused(&["check", "--release"]);
    assert_eq!(files.map(|f| t.read(f)), before);
    assert_eq!(t.others(), only("menu.close", Status::Stale));
}

#[test]
fn a_text_that_was_read_is_up_to_date_again() {
    let t = Trial::reviewed();
    t.change("locales/en.lang", "= Close", "= Shut");
    t.ok(&["acknowledge", "--lang", "xx", "--key", "menu.close"]);
    assert_eq!(t.others(), []);
    t.ok(&["check", "--release"]);
}

#[test]
fn a_counted_text_is_one_message_with_all_its_forms() {
    let t = Trial::reviewed();
    // English has two forms, this language three: either one makes the three stale.
    for (from, to) in [("[one] = {n} tab", "[one] = {n} sheet"), ("[other] = {n} tabs", "[other] = {n} sheets")] {
        t.change("locales/en.lang", from, to);
        assert_eq!(t.others(), only("menu.tabs", Status::Stale));
        t.ok(&["acknowledge", "--lang", "xx", "--key", "menu.tabs"]);
    }
    t.change("locales/xx.lang", "menu.tabs[few] = {n} xb\n", "");
    assert_eq!(t.status("menu.tabs"), Status::Missing);
    assert!(t.ok(&["diff", "--lang", "xx"]).contains("forms without a text: few"));
    t.change("locales/xx.lang", "menu.tabs[many]", "menu.tabs[other]");
    assert_eq!(t.status("menu.tabs"), Status::Invalid);
}

#[test]
fn the_texts_of_the_installer_are_followed_too() {
    let t = Trial::reviewed();
    t.change("installer/languages/en.isl", "%1 is wrong", "%1 is not right");
    assert_eq!(t.others(), only("Wrong", Status::Stale));
    assert!(t.ok(&["check"]).contains("installer/languages/xx.isl: 1 stale: Wrong"));
    t.waits_for_a_release();
    t.ok(&["acknowledge", "--lang", "xx", "--key", "Wrong"]);
    fs::remove_file(t.0.join("installer/languages/xx.isl")).expect("a file of the test");
    assert_eq!(t.others().len(), 2);
    t.waits_for_a_release();
}

#[test]
fn wrong_translations_are_refused_every_day() {
    let app = "locales/xx.lang";
    let isl = "installer/languages/xx.isl";
    for (file, from, to, key) in [
        (app, "{name} xopen", "xopen", "menu.open"),
        (app, "{name} xopen", "{nom} xopen", "menu.open"),
        (app, "{name} xopen", "{name} {n} xopen", "menu.open"),
        (app, "{name} xopen", "{name xopen", "menu.open"),
        (app, "Xclose", "", "menu.close"),
        (app, "Xclose", "a \\t", "menu.close"),
        (app, "{n} xb", "xb", "menu.tabs"),
        (app, "menu.close = Xclose", "menu.close = a\nmenu.close = b", "menu.close"),
        (app, "menu.close =", "menu.close[one] =", "menu.close"),
        (isl, "%1", "", "Wrong"),
        (isl, "%1", "%2", "Wrong"),
        (isl, "%n", " ", "Title"),
        (isl, "%n", "% ", "Title"),
    ] {
        let t = Trial::reviewed();
        t.change(file, from, to);
        assert_eq!(t.others(), only(key, Status::Invalid), "{to:?}");
        assert!(t.refused(&["check"]).contains(key));
        t.refused(&["check", "--release"]);
        // No one can have read it and found it right.
        t.refused(&["acknowledge", "--lang", "xx", "--key", key]);
    }
}

#[test]
fn new_values_in_an_english_text_wait_for_the_translator() {
    let t = Trial::reviewed();
    t.change("locales/en.lang", "Open {name}", "Open {name} in {place}");
    assert_eq!(t.others(), only("menu.open", Status::Stale));
    t.waits_for_a_release();
    assert!(t.refused(&["acknowledge", "--lang", "xx", "--key", "menu.open"]).contains("{place} is missing"));
    t.change("locales/xx.lang", "{name} xopen", "{place}: {name} xopen");
    t.ok(&["acknowledge", "--lang", "xx", "--key", "menu.open"]);
    t.ok(&["check", "--release"]);
}

#[test]
fn a_translation_that_nobody_vouches_for_is_untracked() {
    let t = Trial::translated();
    assert_eq!(t.others().len(), EVERY_KEY.len());
    assert!(t.others().iter().all(|o| o.1 == Status::Untracked));

    let t = Trial::reviewed();
    let file = "locales/reviewed/xx.txt";
    let without: Vec<String> =
        t.read(file).lines().filter(|l| !l.contains("menu.close")).map(|l| format!("{l}\n")).collect();
    t.write(file, &without.concat());
    assert_eq!(t.others(), only("menu.close", Status::Untracked));
    t.waits_for_a_release();
    // Damaged, such as after a merge: a mistake, not a text to read again.
    t.write(file, &format!("{}<<<<<<< HEAD\napp menu.close 12\n", without.concat()));
    assert_eq!(t.status("menu.close"), Status::Untracked);
    t.refused(&["check"]);
}

#[test]
fn places_and_remarks_in_a_file_say_nothing() {
    let t = Trial::documented();
    let (head, texts) = EN_APP.split_once("# Words\n").expect("two parts");
    let turned: Vec<&str> = texts.lines().rev().collect();
    let text = format!("# Another remark\n{head}\n# More words\n{}\n", turned.join("\n\n"));
    t.write("locales/en.lang", &text.replace(" = ", "   =  ").replace('\n', "\r\n"));
    t.write("installer/languages/en.isl", &EN_ISL.replace("; Remark", "; Other\n; remarks").replace('\n', "\r\n"));
    t.write("README.md", &README.replace('\n', "\r\n"));
    assert_eq!(t.others(), []);
    t.ok(&["check", "--release"]);
}

#[test]
fn a_release_refuses_what_is_not_ready() {
    let t = Trial::reviewed();
    t.change("locales/en.lang", "= Close", "= Shut");
    let said = t.refused(&["check", "--release"]);
    assert!(said.contains("error: locales/xx.lang: 1 stale: menu.close") && said.contains("NOT ready"));

    // As a draft, it is left out, but then nothing may announce it.
    t.change("locales/xx.lang", "= complete", "= draft");
    assert!(t.refused(&["check", "--release"]).contains("the installer would offer it"));
    fs::remove_file(t.0.join("installer/languages/xx.isl")).expect("a file of the test");
    t.ok(&["check", "--release"]);
    t.change(
        "README.md",
        "-->\n<!-- end",
        "-->\n<p>English · <a href=\"docs/i18n/xx/README.md\">Invented</a></p>\n<!-- end",
    );
    assert!(t.refused(&["check", "--release"]).contains("README.md has a link to it"));
    t.ok(&["check"]);
}

#[test]
fn a_sheet_writes_down_only_what_was_marked() {
    let t = Trial::translated();
    let sheet = t.0.join("sheet.txt");
    let sheet = sheet.to_str().expect("a plain path");
    t.ok(&["diff", "--lang", "xx", "--to", sheet]);
    assert!(t.refused(&["diff", "--lang", "xx", "--to", sheet]).contains("not replaced"));
    let text = t.read("sheet.txt");
    assert_eq!(text.lines().filter(|l| l.starts_with("[ ]")).count(), EVERY_KEY.len());
    assert!(text.contains("    en [one]: {n} tab\n") && text.contains("    xx [few]: {n} xb\n"));
    assert!(t.refused(&["acknowledge", "--lang", "xx", "--from", sheet]).contains("Nothing to write down"));

    t.write("sheet.txt", &text.replace("[ ] app menu.c", "[x] app menu.c").replace("[ ] installer", "[x] installer"));
    t.ok(&["acknowledge", "--lang", "xx", "--from", sheet]);
    let left: Vec<String> = t.others().into_iter().map(|o| o.0).collect();
    assert_eq!(left, ["menu.help", "menu.open", "menu.tabs"]);

    // What changed after it was read must be read again, and nothing of the sheet is kept.
    let before = t.read("locales/reviewed/xx.txt");
    t.write("sheet.txt", &text.replace("[ ]", "[x]"));
    t.change("locales/xx.lang", "{name} xopen", "xopen {name}");
    let said = t.refused(&["acknowledge", "--lang", "xx", "--from", sheet]);
    assert!(said.contains("menu.open: the translation changed"));
    t.change("locales/xx.lang", "xopen {name}", "{name} xopen");
    t.change("locales/en.lang", "= Open {name}", "= Show {name}");
    let said = t.refused(&["acknowledge", "--lang", "xx", "--from", sheet]);
    assert!(said.contains("menu.open: the English text changed"));
    assert_eq!(t.read("locales/reviewed/xx.txt"), before);
}

#[test]
fn nothing_acknowledges_everything_at_once() {
    let t = Trial::translated();
    for args in [&["acknowledge", "--lang", "xx"][..], &["acknowledge", "--lang", "xx", "--all"]] {
        t.refused(args);
    }
    for key in ["*", "menu.*", "menu.", ""] {
        t.refused(&["acknowledge", "--lang", "xx", "--key", key]);
    }
    // One wrong key, and the right one is not written down either.
    t.refused(&["acknowledge", "--lang", "xx", "--key", "menu.close", "--key", "menu.none"]);
    assert!(!t.0.join("locales/reviewed/xx.txt").exists());
}

#[test]
fn documents_are_followed_with_the_texts() {
    let t = Trial::documented();
    t.change("docs/GUIDE.md", "Guide", "Handbook");
    let said = t.ok(&["check"]);
    assert!(said.contains("warning: docs/i18n/xx/GUIDE.md: stale") && said.contains("git diff "), "{said}");
    t.waits_for_a_release();
    t.ok(&["acknowledge", "--lang", "xx", "--document", "docs/GUIDE.md"]);
    t.ok(&["check", "--release"]);
    let page = t.read("docs/i18n/xx/GUIDE.md");
    assert!(page.starts_with("<!-- Translation of docs/GUIDE.md, version ") && page.ends_with("-->\n# Xguide\n"));

    // A page that can come later is only followed once it is there.
    t.write("docs/i18n/xx/MORE.md", "# Xmore\n");
    t.refused(&["check"]);
    t.ok(&["acknowledge", "--lang", "xx", "--document", "docs/MORE.md"]);
    t.ok(&["check", "--release"]);
    fs::remove_file(t.0.join("docs/i18n/xx/README.md")).expect("a file of the test");
    assert!(t.refused(&["check", "--release"]).contains("docs/i18n/xx/README.md: missing"));
}

#[test]
fn a_new_language_in_the_readme_is_not_work_for_the_others() {
    let t = Trial::documented();
    let line = "-->\n<p align=\"center\">English · <a href=\"docs/i18n/xx/README.md\">Invented</a></p>\n<!-- end";
    t.change("README.md", "-->\n<!-- end", line);
    t.ok(&["check", "--release"]);
    // A sentence there would be followed by nobody.
    t.change("README.md", "Invented</a>", "Invented</a> and more");
    assert!(t.refused(&["check"]).contains("in the line of the languages"));
    t.change("README.md", "Invented</a> and more", "Invented</a>");
    t.change("README.md", "It does things.", "It does other things.");
    assert!(t.ok(&["check"]).contains("docs/i18n/xx/README.md: stale"));
    t.waits_for_a_release();
}

/// The program decides what it shows: the tool must call the same lines wrong. The reference here is the real one.
#[test]
fn the_tool_and_the_program_refuse_the_same_lines() {
    let t = Trial::english();
    t.write("locales/en.lang", text::ENGLISH);
    let template = text::template("xx", "Invented", Plural::Slavic).replace("\r\n", "\n");
    // Every place filled with the English text above it, which has the right names between braces.
    let (mut good, mut above) = (String::new(), "");
    for l in template.lines() {
        match l.strip_prefix("# ").and_then(|l| l.strip_suffix(" =")) {
            Some(key) => good += &format!("{key} = {above}\n"),
            None => {
                above = l.strip_prefix("# ").unwrap_or_default();
                good += &format!("{l}\n");
            }
        }
    }
    let wrong = |t: &Trial| {
        let p = Project::load(&t.0).expect("a project");
        let app = p.languages[0].items.iter().filter(|i| i.resource.name() == "app");
        let mut keys: Vec<String> = app.filter(|i| i.status == Status::Invalid).map(|i| i.key.clone()).collect();
        keys.sort();
        keys
    };
    let refused = |content: &str| {
        let report = text::read(content, text::english()).expect("a head").1;
        let key = |f: &text::Flaw| f.what.split([':', ' ', '[']).next().unwrap_or_default().to_owned();
        let mut keys: Vec<String> = report.wrong.iter().map(key).collect();
        keys.sort();
        keys.dedup();
        keys
    };
    t.write("locales/xx.lang", &good);
    assert_eq!((wrong(&t), refused(&good)), (vec![], vec![]));
    let mut bad = good.clone();
    let lines: Vec<&str> = good.lines().filter(|l| !l.starts_with(['#', '@']) && l.contains(" = ")).collect();
    for (i, line) in lines.iter().enumerate().step_by(7) {
        let (key, value) = line.split_once(" = ").expect("a text");
        let other = match i % 6 {
            0 => format!("{key} = "),
            1 => format!("{key} = {value} {{other}}"),
            2 => format!("{key} = {}", value.replace(['{', '}'], "")),
            3 => format!("{key} = {value} \\x"),
            4 => format!("{key} = {value}\n{key} = {value}"),
            _ => format!("x{key} = {value} }}"),
        };
        bad = bad.replace(&format!("\n{line}\n"), &format!("\n{other}\n"));
    }
    t.write("locales/xx.lang", &bad);
    assert!(refused(&bad).len() > 100);
    let (tool, program) = (wrong(&t), refused(&bad));
    let apart = |a: &[String], b: &[String]| a.iter().filter(|k| !b.contains(k)).cloned().collect::<Vec<_>>();
    assert_eq!((apart(&tool, &program), apart(&program, &tool)), (vec![], vec![]));
}

#[test]
fn a_wrong_command_says_why() {
    let t = Trial::translated();
    for args in [&["statuts"][..], &["check", "--relase"], &["diff"], &["diff", "--lang"], &["diff", "--lang", "fr"]] {
        assert_eq!(t.run(args).0, 2, "{args:?}");
    }
    assert!(t.ok(&["help"]).contains("acknowledge"));
    assert_eq!(tool::run(Path::new("no such folder"), &["check"]).0, 2);
}
