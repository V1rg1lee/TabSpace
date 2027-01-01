//! Every command of TabSpace, described once: its name, what it needs, what it is given, and how careful to be.
//!
//! This is data without any function. The shortcuts, the menus, the palette, the command line, the corners, the edges and
//! the gestures all name a command from this table, and `app/run.rs` is the only place that knows how to do it.

use super::text;
use std::fmt;

/// Where a command is listed. The order is that of the lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Tabs,
    Groups,
    /// Several tabs of a group visible at once.
    Layout,
    Spaces,
    Workspaces,
    Navigation,
    Windows,
    Appearance,
    Settings,
    Application,
}

impl Category {
    pub const ALL: [Self; 10] = [
        Self::Tabs,
        Self::Groups,
        Self::Layout,
        Self::Spaces,
        Self::Workspaces,
        Self::Navigation,
        Self::Windows,
        Self::Appearance,
        Self::Settings,
        Self::Application,
    ];
    /// Its text in the language files.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Tabs => "category.tabs",
            Self::Groups => "category.groups",
            Self::Layout => "category.layout",
            Self::Spaces => "category.spaces",
            Self::Workspaces => "category.workspaces",
            Self::Navigation => "category.navigation",
            Self::Windows => "category.windows",
            Self::Appearance => "category.appearance",
            Self::Settings => "category.settings",
            Self::Application => "category.application",
        }
    }
    /// Never changes with the language: the command line reads it.
    pub fn name(self) -> &'static str {
        self.key().trim_start_matches("category.")
    }
    pub fn title(self) -> &'static str {
        text::text(self.key())
    }
}

/// What a command is given, apart from what it acts on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Takes {
    Nothing,
    /// Place of a tab in the group in use, from 1.
    Place,
    /// A tab, in any group.
    Tab,
    Group,
    /// An open group other than the one in use.
    OtherGroup,
    Space,
    /// A Space of one screen, made by TabSpace.
    ScreenSpace,
    Workspace,
    /// One of the applications that the "+" button offers.
    Application,
    /// One of these words. Each one comes with the key of its text.
    Word(&'static [(&'static str, &'static str)]),
}

impl Takes {
    /// One word for what is expected: end of the keys of the texts that speak of it.
    pub const fn kind(self) -> &'static str {
        match self {
            Self::Nothing => "",
            Self::Place => "place",
            Self::Tab => "tab",
            Self::Group | Self::OtherGroup => "group",
            Self::Space | Self::ScreenSpace => "space",
            Self::Workspace => "workspace",
            Self::Application => "application",
            Self::Word(_) => "choice",
        }
    }
    pub const fn key(self) -> &'static str {
        match self {
            Self::Nothing => "",
            Self::Place => "target.place",
            Self::Tab => "target.tab",
            Self::Group | Self::OtherGroup => "target.group",
            Self::Space | Self::ScreenSpace => "target.space",
            Self::Workspace => "target.workspace",
            Self::Application => "target.application",
            Self::Word(_) => "target.choice",
        }
    }
    /// Name of what is expected, for a person.
    pub fn title(self) -> &'static str {
        text::text(self.key())
    }
}

/// What a command acts on. Without it, the command cannot run, and says why.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Needs {
    Nothing,
    /// The window in front is in a group.
    Group,
    /// Several tabs of a group are chosen.
    ChosenTabs,
    /// Windows lets TabSpace use the virtual desktops.
    Spaces,
    /// Both of them.
    GroupAndSpaces,
}

/// How careful to be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Care {
    /// Changes nothing that the user would miss.
    Free,
    /// Closes windows, or TabSpace itself: the command line must say `--yes`, and no corner, edge or gesture can do it.
    Deliberate,
}

macro_rules! ids {
    ($($id:ident),* $(,)?) => {
        /// A command, for the code.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum Id { $($id),* }
        /// Every command, in the order of [`ALL`].
        #[cfg(test)]
        const IDS: &[Id] = &[$(Id::$id),*];
    };
}

ids!(
    NextTab,
    PreviousTab,
    LastTab,
    GoToTab,
    ActivateTab,
    MoveTabRight,
    MoveTabLeft,
    ListTabs,
    TabMenu,
    RenameTab,
    PinTab,
    ColorTab,
    SortTabs,
    SplitTabs,
    TabsToGroup,
    TabsToSpace,
    TabsToNewSpace,
    DetachTab,
    CloseTab,
    CloseChosen,
    CloseOthers,
    StackTabs,
    SelectStack,
    FoldStack,
    FoldStacks,
    UnfoldStacks,
    RenameStack,
    ColorStack,
    LeaveStack,
    StackRight,
    StackLeft,
    StackToGroup,
    StackToNewGroup,
    Unstack,
    CloseStack,
    NewGroup,
    ActivateGroup,
    LastGroup,
    TaskbarGroup,
    NextGroup,
    PreviousGroup,
    AddWindows,
    OpenInGroup,
    RenameGroup,
    MergeGroup,
    GroupToSpace,
    GroupToNewSpace,
    OnTop,
    ColorGroup,
    GroupIcon,
    Dissolve,
    Reform,
    DissolveAll,
    SplitAcross,
    SplitDown,
    AddPane,
    SplitPane,
    RemovePane,
    CloseSplit,
    SwapPanes,
    EqualPanes,
    RotatePanes,
    NextPane,
    PreviousPane,
    FocusPane,
    MovePane,
    ExpandPane,
    NextSpace,
    PreviousSpace,
    SwitchSpace,
    NewSpace,
    Navigator,
    EnableScreenSpaces,
    DisableScreenSpaces,
    NextScreenSpace,
    PreviousScreenSpace,
    SwitchScreenSpace,
    NewScreenSpace,
    RenameScreenSpace,
    RemoveScreenSpace,
    ScreenSpaceRight,
    ScreenSpaceLeft,
    GroupToScreenSpace,
    WindowToScreenSpace,
    Everywhere,
    LinkScreens,
    SpacesGoBack,
    ToggleFull,
    ShowAllWindows,
    ScreenSpaces,
    Workspaces,
    SaveWorkspace,
    PreviewWorkspace,
    RestoreWorkspace,
    CancelRestoration,
    UndoRestoration,
    Rules,
    PauseRules,
    MissionControl,
    Palette,
    Switcher,
    MinimizeGroup,
    MaximizeGroup,
    ShowDesktop,
    VerticalTabs,
    BarSide,
    BarSize,
    HideBar,
    ShowBar,
    ThemeOf,
    Preferences,
    Shortcuts,
    Inputs,
    HoldInputs,
    Integration,
    ToggleAltTab,
    ToggleTaskbar,
    NoIntegration,
    Language,
    ForgetRecent,
    Tour,
    Quit,
);

/// Description of a command.
#[derive(Debug, Clone, Copy)]
pub struct Command {
    pub id: Id,
    /// Never changes from one version to the next: shortcuts and scripts use it.
    pub name: &'static str,
    pub category: Category,
    pub takes: Takes,
    pub needs: Needs,
    pub care: Care,
    /// Runs again while its shortcut is held.
    pub repeats: bool,
    /// Goes on after the answer: Windows or the applications need time.
    pub later: bool,
    /// Takes back what this one did.
    pub undone_by: Option<Id>,
    /// Name of its shortcut in the settings, for the commands that have a line of their own there.
    pub key: Option<&'static str>,
    /// Shortcut of a new installation, or `none`.
    pub shortcut: &'static str,
}

const fn new(id: Id, name: &'static str, category: Category) -> Command {
    Command {
        id,
        name,
        category,
        takes: Takes::Nothing,
        needs: Needs::Nothing,
        care: Care::Free,
        repeats: false,
        later: false,
        undone_by: None,
        key: None,
        shortcut: "none",
    }
}

impl Command {
    /// Key of one of its texts: `title`, `about` or `words`.
    pub fn text_key(&self, what: &str) -> String {
        format!("command.{}.{what}", self.name)
    }
    pub fn title(&self) -> &'static str {
        text::text(&self.text_key("title"))
    }
    /// One sentence that adds something to the title.
    pub fn about(&self) -> &'static str {
        text::text(&self.text_key("about"))
    }
    /// Other words that find it. In another language, those of English find it too, and its English title.
    pub fn words(&self) -> String {
        let words = text::in_english(&self.text_key("words"));
        if text::code() == "en" {
            return words.to_owned();
        }
        format!("{} {} {words}", text::text(&self.text_key("words")), text::in_english(&self.text_key("title")))
    }
    const fn takes(self, takes: Takes) -> Self {
        Self { takes, ..self }
    }
    const fn needs(self, needs: Needs) -> Self {
        Self { needs, ..self }
    }
    const fn deliberate(self) -> Self {
        Self { care: Care::Deliberate, ..self }
    }
    const fn repeats(self) -> Self {
        Self { repeats: true, ..self }
    }
    const fn later(self) -> Self {
        Self { later: true, ..self }
    }
    const fn undone_by(self, id: Id) -> Self {
        Self { undone_by: Some(id), ..self }
    }
    /// Line of the settings that holds its shortcut, and what it says at first.
    const fn key(self, key: &'static str, shortcut: &'static str) -> Self {
        Self { key: Some(key), shortcut, ..self }
    }
}

const COLORS: Takes = Takes::Word(&[
    ("none", "choice.color.none"),
    ("red", "choice.color.red"),
    ("orange", "choice.color.orange"),
    ("yellow", "choice.color.yellow"),
    ("green", "choice.color.green"),
    ("teal", "choice.color.teal"),
    ("blue", "choice.color.blue"),
    ("purple", "choice.color.purple"),
    ("pink", "choice.color.pink"),
]);
const ORDERS: Takes = Takes::Word(&[
    ("application", "choice.sort.application"),
    ("application-down", "choice.sort.application-down"),
    ("name", "choice.sort.name"),
    ("name-down", "choice.sort.name-down"),
    ("use", "choice.sort.use"),
    ("use-down", "choice.sort.use-down"),
]);
const PLACES: Takes = Takes::Word(&[
    ("default", "choice.side.default"),
    ("top", "choice.side.top"),
    ("bottom", "choice.side.bottom"),
    ("left", "choice.side.left"),
    ("right", "choice.side.right"),
]);
const EDGES: Takes = Takes::Word(&[
    ("left", "choice.side.left"),
    ("right", "choice.side.right"),
    ("top", "choice.side.top"),
    ("bottom", "choice.side.bottom"),
]);
const PICTURES: Takes = Takes::Word(&[
    ("none", "choice.icon.none"),
    ("active", "choice.icon.active"),
    ("application", "choice.icon.application"),
    ("tabspace", "choice.icon.tabspace"),
    ("work", "choice.icon.work"),
    ("code", "choice.icon.code"),
    ("web", "choice.icon.web"),
    ("mail", "choice.icon.mail"),
    ("files", "choice.icon.files"),
    ("music", "choice.icon.music"),
    ("game", "choice.icon.game"),
    ("study", "choice.icon.study"),
    ("star", "choice.icon.star"),
    ("home", "choice.icon.home"),
    ("file", "choice.icon.file"),
]);
const DENSITIES: Takes = Takes::Word(&[
    ("default", "choice.size.default"),
    ("normal", "choice.size.normal"),
    ("compact", "choice.size.compact"),
    ("icons", "choice.size.icons"),
]);
const THEMES: Takes =
    Takes::Word(&[("system", "choice.theme.system"), ("light", "choice.theme.light"), ("dark", "choice.theme.dark")]);

/// Every command.
///
/// Only the first shortcuts exist by default, and no digit: on a French keyboard, AltGr is Ctrl+Alt and types # { [ | @ ].
/// Every shortcut is taken away from all the applications, so the user decides of the others.
#[rustfmt::skip]
pub const ALL: &[Command] = &{
    use Category::*;
    [
    new(Id::NextTab, "tabs.next", Tabs).needs(Needs::Group).repeats().key("next-tab", "Ctrl+Alt+Right"),
    new(Id::PreviousTab, "tabs.previous", Tabs).needs(Needs::Group).repeats().key("previous-tab", "Ctrl+Alt+Left"),
    new(Id::LastTab, "tabs.last-used", Tabs).needs(Needs::Group).key("recent-tab", "none"),
    new(Id::GoToTab, "tabs.go-to", Tabs).takes(Takes::Place).needs(Needs::Group),
    new(Id::ActivateTab, "tabs.activate", Tabs).takes(Takes::Tab),
    new(Id::MoveTabRight, "tabs.move-right", Tabs).needs(Needs::Group).repeats().key("move-tab-right", "Ctrl+Alt+Shift+Right"),
    new(Id::MoveTabLeft, "tabs.move-left", Tabs).needs(Needs::Group).repeats().key("move-tab-left", "Ctrl+Alt+Shift+Left"),
    new(Id::ListTabs, "tabs.show-list", Tabs).needs(Needs::Group).key("list-tabs", "Ctrl+Alt+Down"),
    new(Id::TabMenu, "tabs.show-menu", Tabs).needs(Needs::Group).key("tab-menu", "none"),
    new(Id::RenameTab, "tabs.rename", Tabs).needs(Needs::Group).key("rename-tab", "none"),
    new(Id::PinTab, "tabs.pin", Tabs).needs(Needs::Group).key("pin-tab", "none"),
    new(Id::ColorTab, "tabs.color", Tabs).takes(COLORS).needs(Needs::Group),
    new(Id::SortTabs, "tabs.sort", Tabs).takes(ORDERS).needs(Needs::Group),
    new(Id::SplitTabs, "tabs.new-group", Tabs).needs(Needs::ChosenTabs),
    new(Id::TabsToGroup, "tabs.move-to-group", Tabs).takes(Takes::OtherGroup).needs(Needs::Group),
    new(Id::TabsToSpace, "tabs.move-to-space", Tabs).takes(Takes::Space).needs(Needs::GroupAndSpaces).later(),
    new(Id::TabsToNewSpace, "tabs.move-to-new-space", Tabs).needs(Needs::GroupAndSpaces).later(),
    new(Id::DetachTab, "tabs.detach", Tabs).needs(Needs::Group),
    new(Id::CloseTab, "tabs.close", Tabs).needs(Needs::Group).deliberate().later(),
    new(Id::CloseChosen, "tabs.close-selected", Tabs).needs(Needs::ChosenTabs).deliberate().later(),
    new(Id::CloseOthers, "tabs.close-others", Tabs).needs(Needs::Group).deliberate().later(),

    new(Id::StackTabs, "stacks.create", Tabs).needs(Needs::Group).undone_by(Id::Unstack),
    new(Id::SelectStack, "stacks.select", Tabs).needs(Needs::Group),
    new(Id::FoldStack, "stacks.toggle-folded", Tabs).needs(Needs::Group),
    new(Id::FoldStacks, "stacks.fold-all", Tabs).needs(Needs::Group).undone_by(Id::UnfoldStacks),
    new(Id::UnfoldStacks, "stacks.unfold-all", Tabs).needs(Needs::Group).undone_by(Id::FoldStacks),
    new(Id::RenameStack, "stacks.rename", Tabs).needs(Needs::Group),
    new(Id::ColorStack, "stacks.color", Tabs).takes(COLORS).needs(Needs::Group),
    new(Id::LeaveStack, "stacks.remove-tab", Tabs).needs(Needs::Group),
    new(Id::StackRight, "stacks.move-right", Tabs).needs(Needs::Group).repeats(),
    new(Id::StackLeft, "stacks.move-left", Tabs).needs(Needs::Group).repeats(),
    new(Id::StackToGroup, "stacks.move-to-group", Tabs).takes(Takes::OtherGroup).needs(Needs::Group),
    new(Id::StackToNewGroup, "stacks.new-group", Tabs).needs(Needs::Group),
    new(Id::Unstack, "stacks.dissolve", Tabs).needs(Needs::Group),
    new(Id::CloseStack, "stacks.close", Tabs).needs(Needs::Group).deliberate().later(),

    new(Id::NewGroup, "groups.new", Groups).key("new-group", "Ctrl+Alt+G"),
    new(Id::ActivateGroup, "groups.activate", Groups).takes(Takes::Group),
    new(Id::LastGroup, "groups.last-used", Groups),
    new(Id::TaskbarGroup, "groups.toggle-taskbar-grouping", Groups).needs(Needs::Group),
    new(Id::NextGroup, "switcher.next-group", Navigation),
    new(Id::PreviousGroup, "switcher.previous-group", Navigation),
    new(Id::AddWindows, "groups.add-windows", Groups).needs(Needs::Group),
    new(Id::OpenInGroup, "groups.open-application", Groups).takes(Takes::Application).needs(Needs::Group).later(),
    new(Id::RenameGroup, "groups.rename", Groups).needs(Needs::Group),
    new(Id::MergeGroup, "groups.merge", Groups).takes(Takes::OtherGroup).needs(Needs::Group),
    new(Id::GroupToSpace, "groups.move-to-space", Groups).takes(Takes::Space).needs(Needs::GroupAndSpaces).later(),
    new(Id::GroupToNewSpace, "groups.move-to-new-space", Groups).needs(Needs::GroupAndSpaces).later(),
    new(Id::OnTop, "groups.toggle-topmost", Groups).needs(Needs::Group),
    new(Id::ColorGroup, "groups.color", Groups).takes(COLORS).needs(Needs::Group),
    new(Id::GroupIcon, "groups.set-icon", Groups).takes(PICTURES).needs(Needs::Group),
    new(Id::Dissolve, "groups.dissolve", Groups).needs(Needs::Group).undone_by(Id::Reform),
    new(Id::Reform, "groups.restore-dissolved", Groups),
    new(Id::DissolveAll, "groups.dissolve-all", Groups).undone_by(Id::Reform),

    new(Id::SplitAcross, "layout.split-left-right", Layout).needs(Needs::Group),
    new(Id::SplitDown, "layout.split-top-bottom", Layout).needs(Needs::Group),
    new(Id::AddPane, "layout.add-pane", Layout).takes(Takes::Place).needs(Needs::Group),
    new(Id::SplitPane, "layout.split-pane", Layout).takes(EDGES).needs(Needs::Group),
    new(Id::RemovePane, "layout.remove-pane", Layout).needs(Needs::Group),
    new(Id::CloseSplit, "layout.close-split", Layout).needs(Needs::Group),
    new(Id::SwapPanes, "layout.swap-panes", Layout).needs(Needs::Group),
    new(Id::EqualPanes, "layout.equalize", Layout).needs(Needs::Group),
    new(Id::RotatePanes, "layout.rotate", Layout).needs(Needs::Group),
    new(Id::NextPane, "layout.focus-next", Layout).needs(Needs::Group).repeats(),
    new(Id::PreviousPane, "layout.focus-previous", Layout).needs(Needs::Group).repeats(),
    new(Id::FocusPane, "layout.focus-pane", Layout).takes(EDGES).needs(Needs::Group).repeats(),
    new(Id::MovePane, "layout.move-pane", Layout).takes(EDGES).needs(Needs::Group),
    new(Id::ExpandPane, "layout.toggle-expanded", Layout).needs(Needs::Group),

    new(Id::NextSpace, "spaces.next", Spaces).needs(Needs::Spaces).later(),
    new(Id::PreviousSpace, "spaces.previous", Spaces).needs(Needs::Spaces).later(),
    new(Id::SwitchSpace, "spaces.switch", Spaces).takes(Takes::Space).needs(Needs::Spaces).later(),
    new(Id::NewSpace, "spaces.create", Spaces).needs(Needs::Spaces).later(),
    new(Id::Navigator, "spaces.navigator", Spaces).key("spaces", "Ctrl+Alt+Up"),

    new(Id::EnableScreenSpaces, "screen-spaces.enable", Spaces).undone_by(Id::DisableScreenSpaces),
    new(Id::DisableScreenSpaces, "screen-spaces.disable", Spaces).undone_by(Id::EnableScreenSpaces),
    new(Id::NextScreenSpace, "screen-spaces.next", Spaces),
    new(Id::PreviousScreenSpace, "screen-spaces.previous", Spaces),
    new(Id::SwitchScreenSpace, "screen-spaces.switch", Spaces).takes(Takes::ScreenSpace),
    new(Id::NewScreenSpace, "screen-spaces.create", Spaces),
    new(Id::RenameScreenSpace, "screen-spaces.rename", Spaces),
    new(Id::RemoveScreenSpace, "screen-spaces.remove", Spaces).takes(Takes::ScreenSpace),
    new(Id::ScreenSpaceRight, "screen-spaces.move-right", Spaces),
    new(Id::ScreenSpaceLeft, "screen-spaces.move-left", Spaces),
    new(Id::GroupToScreenSpace, "screen-spaces.move-group", Spaces).takes(Takes::ScreenSpace).needs(Needs::Group),
    new(Id::WindowToScreenSpace, "screen-spaces.move-window", Spaces).takes(Takes::ScreenSpace),
    new(Id::Everywhere, "screen-spaces.toggle-everywhere", Spaces),
    new(Id::LinkScreens, "screen-spaces.toggle-linked", Spaces),
    new(Id::SpacesGoBack, "screen-spaces.go-back", Spaces),
    new(Id::ToggleFull, "screen-spaces.toggle-full", Spaces),
    new(Id::ShowAllWindows, "screen-spaces.show-all", Spaces),
    new(Id::ScreenSpaces, "settings.screen-spaces", Settings),

    new(Id::Workspaces, "workspaces.manage", Workspaces),
    new(Id::SaveWorkspace, "workspaces.save", Workspaces),
    new(Id::PreviewWorkspace, "workspaces.preview", Workspaces).takes(Takes::Workspace),
    new(Id::RestoreWorkspace, "workspaces.restore", Workspaces).takes(Takes::Workspace).later().undone_by(Id::UndoRestoration),
    new(Id::CancelRestoration, "workspaces.cancel", Workspaces),
    new(Id::UndoRestoration, "workspaces.undo", Workspaces),
    new(Id::Rules, "workspaces.rules", Workspaces),
    new(Id::PauseRules, "workspaces.pause-rules", Workspaces),

    new(Id::MissionControl, "mission-control.open", Navigation).key("mission-control", "Ctrl+Alt+M"),
    new(Id::Palette, "palette.open", Navigation).key("palette", "Ctrl+Alt+P"),
    new(Id::Switcher, "switcher.open", Navigation).key("switcher", "Ctrl+Alt+S"),

    new(Id::MinimizeGroup, "windows.minimize-group", Windows).needs(Needs::Group),
    new(Id::MaximizeGroup, "windows.toggle-maximized", Windows).needs(Needs::Group),
    new(Id::ShowDesktop, "windows.show-desktop", Windows).later(),

    new(Id::VerticalTabs, "appearance.toggle-vertical-tabs", Appearance).needs(Needs::Group),
    new(Id::BarSide, "appearance.bar-side", Appearance).takes(PLACES).needs(Needs::Group),
    new(Id::BarSize, "appearance.bar-size", Appearance).takes(DENSITIES).needs(Needs::Group),
    new(Id::HideBar, "appearance.toggle-hidden-tabs", Appearance).needs(Needs::Group),
    new(Id::ShowBar, "appearance.show-tabs", Appearance).needs(Needs::Group).key("show-bar", "none"),
    new(Id::ThemeOf, "appearance.theme", Appearance).takes(THEMES),

    new(Id::Preferences, "settings.open", Settings),
    new(Id::Shortcuts, "settings.shortcuts", Settings),
    new(Id::Inputs, "settings.inputs", Settings),
    new(Id::HoldInputs, "settings.pause-inputs", Settings),
    new(Id::Integration, "settings.integration", Settings),
    new(Id::ToggleAltTab, "settings.toggle-alt-tab", Settings),
    new(Id::ToggleTaskbar, "settings.toggle-taskbar", Settings),
    new(Id::NoIntegration, "settings.reset-integration", Settings),
    new(Id::Language, "settings.language", Settings),

    new(Id::ForgetRecent, "application.forget-recent", Application),
    new(Id::Tour, "application.tour", Application),
    new(Id::Quit, "application.quit", Application).deliberate().key("quit", "Ctrl+Alt+Shift+Q"),
    ]
};

impl Id {
    pub fn get(self) -> &'static Command {
        &ALL[self as usize]
    }
}

impl fmt::Display for Id {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.get().name)
    }
}

/// The command with this name.
pub fn find(name: &str) -> Option<&'static Command> {
    ALL.iter().find(|c| c.name.eq_ignore_ascii_case(name))
}

/// Name of the command that looks the most like a wrong one, if any does.
pub fn closest(name: &str) -> Option<&'static str> {
    let name = name.to_ascii_lowercase();
    let best = ALL.iter().map(|c| (distance(&name, c.name), c.name)).min()?;
    (best.0 <= 1 + name.len() / 5).then_some(best.1)
}

/// Letters to add, remove or change to go from one word to the other.
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut corner = std::mem::replace(&mut row[0], i + 1);
        for (j, y) in b.iter().enumerate() {
            let change = corner + usize::from(x != *y);
            corner = row[j + 1];
            row[j + 1] = change.min(corner + 1).min(row[j] + 1);
        }
    }
    row[b.len()]
}

/// What was chosen for a command, in a form that outlives a restart: never the number of a window, and never a title.
///
/// A name alone would not be enough, since it can change or be given twice; an identifier alone may be lost. Both are kept
/// when there are both, and whoever looks for the target decides.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Arg {
    /// From 1.
    Place(u8),
    Space {
        id: u128,
        name: String,
    },
    /// Its number is never given twice, so its name is not needed.
    ScreenSpace(u32),
    Group(GroupRef),
    /// An application of a group. `name`: the one that the user gave to the tab, or nothing.
    Tab {
        group: GroupRef,
        app: String,
        name: String,
    },
    /// Name of its file, which stays when the workspace gets another name.
    Workspace(String),
    /// See [`crate::model::app_id::AppId::key`].
    Application(String),
    Word(String),
}

/// A group: its own number, given once for all, and its name if it has one.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct GroupRef {
    pub key: u64,
    pub name: String,
}

/// Separates the parts of a target. It cannot be in a file name, and names lose it.
const BAR: char = '|';

/// A name as it is written in a target.
pub fn flat(name: &str) -> String {
    crate::model::session::clean_name(&name.replace(BAR, "/"))
}

impl Arg {
    /// Reads what [`fmt::Display`] writes, for a command that expects it.
    pub fn parse(takes: Takes, text: &str) -> Option<Self> {
        let text = text.trim();
        let mut parts = text.split(BAR).map(str::trim);
        let first = parts.next().filter(|p| !p.is_empty())?;
        let mut next = || parts.next().unwrap_or("").to_owned();
        let group = |name: String| Some(GroupRef { key: u64::from_str_radix(first, 16).ok()?, name });
        let arg = match takes {
            Takes::Nothing => return None,
            Takes::Place => Self::Place(first.parse().ok().filter(|n| (1..=99).contains(n))?),
            Takes::Space => Self::Space { id: u128::from_str_radix(first, 16).ok()?, name: next() },
            Takes::ScreenSpace => Self::ScreenSpace(first.parse().ok().filter(|&n| n != 0)?),
            Takes::Group | Takes::OtherGroup => Self::Group(group(next())?),
            Takes::Tab => Self::Tab { group: group(next())?, app: next(), name: next() },
            Takes::Workspace => {
                let plain = |c: char| c.is_ascii_alphanumeric() || "-_. ".contains(c);
                Self::Workspace(Some(first).filter(|s| s.chars().all(plain) && !s.contains(".."))?.to_owned())
            }
            Takes::Application => {
                Self::Application(Some(first).filter(|p| crate::model::app_id::is_key(p))?.to_lowercase())
            }
            Takes::Word(all) => {
                Self::Word(all.iter().find(|w| w.0.eq_ignore_ascii_case(first)).map(|w| w.0.to_owned())?)
            }
        };
        // Something more would be a mistake: better nothing than something else than what was meant.
        parts.next().is_none().then_some(arg)
    }
}

impl fmt::Display for Arg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Place(n) => write!(f, "{n}"),
            Self::ScreenSpace(n) => write!(f, "{n}"),
            Self::Space { id, name } => write!(f, "{id:x}{BAR}{}", flat(name)),
            Self::Group(g) => write!(f, "{:x}{BAR}{}", g.key, flat(&g.name)),
            Self::Tab { group, app, name } => {
                write!(f, "{:x}{BAR}{}{BAR}{app}{BAR}{}", group.key, flat(&group.name), flat(name))
            }
            Self::Workspace(s) | Self::Application(s) | Self::Word(s) => f.write_str(s),
        }
    }
}

/// A command, ready to run.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Call {
    pub id: Id,
    pub arg: Option<Arg>,
}

impl From<Id> for Call {
    fn from(id: Id) -> Self {
        Self { id, arg: None }
    }
}

impl Call {
    pub fn with(id: Id, arg: Arg) -> Self {
        Self { id, arg: Some(arg) }
    }
    /// `tabs.next`, or `spaces.switch 1f2e|Work`. Without its target, a command that wants one asks for it.
    pub fn parse(text: &str) -> Option<Self> {
        let (name, rest) = text.trim().split_once(char::is_whitespace).unwrap_or((text.trim(), ""));
        let c = find(name)?;
        let arg = if rest.trim().is_empty() { None } else { Some(Arg::parse(c.takes, rest)?) };
        Some(Self { id: c.id, arg })
    }
}

impl fmt::Display for Call {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.arg {
            Some(a) => write!(f, "{} {a}", self.id),
            None => write!(f, "{}", self.id),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::shortcut::Shortcut;

    #[test]
    fn every_command_is_described_once_at_its_own_place() {
        assert_eq!(ALL.len(), IDS.len());
        for (i, c) in ALL.iter().enumerate() {
            assert_eq!((c.id, c.id as usize), (IDS[i], i), "{} is not at its place", c.name);
            let (noun, verb) = c.name.split_once('.').unwrap_or_else(|| panic!("{}: a noun, then a verb", c.name));
            let plain = |w: &str| !w.is_empty() && w.chars().all(|c| c.is_ascii_lowercase() || c == '-');
            assert!(plain(noun) && plain(verb), "{}", c.name);
            // The command line gives its own meaning to these.
            assert!(!["list", "help"].contains(&verb), "{} would hide a word of the command line", c.name);
            assert!(!c.title().is_empty() && c.about().ends_with('.'), "{}: {}", c.name, c.about());
            for o in &ALL[..i] {
                assert!(o.name != c.name && o.title() != c.title(), "{} twice", c.name);
                assert!(c.key.is_none() || o.key != c.key, "{:?} twice", c.key);
            }
            assert_eq!(find(c.name).map(|f| f.id), Some(c.id));
            assert!(c.undone_by.is_none_or(|u| u != c.id));
        }
    }

    #[test]
    fn only_these_shortcuts_exist_by_default() {
        let mut seen: Vec<Shortcut> = Vec::new();
        for c in ALL.iter().filter(|c| c.shortcut != "none") {
            let s = Shortcut::parse(c.shortcut).expect(c.shortcut);
            assert_eq!(s.to_string(), c.shortcut);
            assert!(!seen.contains(&s) && c.key.is_some(), "{}", c.name);
            assert!(!s.key.is_digit(), "{}: AltGr types something there on many keyboards", c.name);
            seen.push(s);
        }
        // The nine of 0.5.1, the palette and the switcher. Another one would be taken away from every application.
        assert_eq!(seen.len(), 11);
    }

    trait Digit {
        fn is_digit(&self) -> bool;
    }
    impl Digit for u16 {
        fn is_digit(&self) -> bool {
            (0x30..=0x39).contains(self)
        }
    }

    #[test]
    fn a_call_is_read_back() {
        let group = GroupRef { key: 0xbeef, name: "Work | home".into() };
        let calls = [
            Call::from(Id::NextTab),
            Call::with(Id::GoToTab, Arg::Place(3)),
            Call::with(Id::SwitchSpace, Arg::Space { id: u128::MAX - 5, name: "Été 2027".into() }),
            Call::with(Id::SwitchSpace, Arg::Space { id: 12, name: String::new() }),
            Call::with(Id::SwitchScreenSpace, Arg::ScreenSpace(7)),
            Call::with(Id::RestoreWorkspace, Arg::Workspace("coding-1".into())),
            Call::with(Id::ColorGroup, Arg::Word("teal".into())),
            Call::with(Id::OpenInGroup, Arg::Application("my app.exe".into())),
            Call::with(Id::OpenInGroup, Arg::Application("calculator_8wek!app".into())),
        ];
        for c in calls {
            assert_eq!(Call::parse(&c.to_string()), Some(c.clone()), "{c}");
        }
        let c = Call::with(Id::ActivateTab, Arg::Tab { group, app: "firefox.exe".into(), name: "Notes".into() });
        assert_eq!(c.to_string(), "tabs.activate beef|Work / home|firefox.exe|Notes");
        assert_eq!(Call::parse(&c.to_string()).map(|c| c.to_string()), Some(c.to_string()));
    }

    #[test]
    fn a_call_that_means_nothing_is_refused_whole() {
        for bad in [
            "",
            "tabs",
            "tabs.fly",
            "tabs.next 3",
            "tabs.go-to 0",
            "tabs.go-to first",
            "screen-spaces.switch 0",
            "tabs.go-to 3|4",
            "spaces.switch Work",
            "workspaces.restore ..\\secret",
            "workspaces.restore a/b",
            "groups.color octarine",
            "groups.open-application cmd.exe /c calc",
            "groups.open-application C:\\x\\a.exe",
        ] {
            assert_eq!(Call::parse(bad), None, "{bad}");
        }
        // Without its target, the command asks for it.
        assert_eq!(Call::parse("groups.color"), Some(Id::ColorGroup.into()));
    }

    #[test]
    fn a_mistyped_name_finds_its_neighbour() {
        for (typed, want) in [("tab.next", "tabs.next"), ("tabs.nxt", "tabs.next"), ("palete.open", "palette.open")] {
            assert_eq!(closest(typed), Some(want), "{typed}");
        }
        assert_eq!((closest("format.disk"), closest("x"), closest("")), (None, None, None));
        assert_eq!((distance("abc", "abc"), distance("abc", "axc"), distance("", "abc")), (0, 1, 3));
    }
}
