//! Every command of TabSpace, described once: its name, what it needs, what it is given, and how careful to be.
//!
//! This is data without any function. The shortcuts, the menus, the palette, the command line, the corners, the edges and
//! the gestures all name a command from this table, and `app/run.rs` is the only place that knows how to do it.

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
    pub const fn title(self) -> &'static str {
        match self {
            Self::Tabs => "Tabs",
            Self::Groups => "Groups",
            Self::Layout => "Layout",
            Self::Spaces => "Spaces",
            Self::Workspaces => "Workspaces",
            Self::Navigation => "Navigation",
            Self::Windows => "Windows",
            Self::Appearance => "Appearance",
            Self::Settings => "Settings",
            Self::Application => "Application",
        }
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
    /// One of these words. Each one comes with its text.
    Word(&'static [(&'static str, &'static str)]),
}

impl Takes {
    /// Name of what is expected, for a person.
    pub const fn title(self) -> &'static str {
        match self {
            Self::Nothing => "",
            Self::Place => "tab number",
            Self::Tab => "tab",
            Self::Group | Self::OtherGroup => "group",
            Self::Space | Self::ScreenSpace => "Space",
            Self::Workspace => "workspace",
            Self::Application => "application",
            Self::Word(_) => "choice",
        }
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
    SplitAcross,
    SplitDown,
    AddPane,
    RemovePane,
    CloseSplit,
    SwapPanes,
    EqualPanes,
    RotatePanes,
    NextPane,
    PreviousPane,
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
    Shortcuts,
    Inputs,
    HoldInputs,
    Integration,
    ToggleAltTab,
    ToggleTaskbar,
    NoIntegration,
    ForgetRecent,
    Quit,
);

/// Description of a command.
#[derive(Debug, Clone, Copy)]
pub struct Command {
    pub id: Id,
    /// Never changes from one version to the next: shortcuts and scripts use it.
    pub name: &'static str,
    pub category: Category,
    pub title: &'static str,
    /// One sentence that adds something to the title.
    pub about: &'static str,
    /// Other words that find it.
    pub words: &'static str,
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

const fn new(id: Id, name: &'static str, category: Category, title: &'static str, about: &'static str) -> Command {
    Command {
        id,
        name,
        category,
        title,
        about,
        words: "",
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
    const fn words(self, words: &'static str) -> Self {
        Self { words, ..self }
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
    ("none", "No color"),
    ("red", "Red"),
    ("orange", "Orange"),
    ("yellow", "Yellow"),
    ("green", "Green"),
    ("teal", "Teal"),
    ("blue", "Blue"),
    ("purple", "Purple"),
    ("pink", "Pink"),
]);
const ORDERS: Takes = Takes::Word(&[
    ("application", "By application"),
    ("application-down", "By application, from Z to A"),
    ("name", "By name"),
    ("name-down", "By name, from Z to A"),
    ("use", "Last used first"),
    ("use-down", "Last used last"),
]);
const PLACES: Takes = Takes::Word(&[
    ("default", "Same as the other bars"),
    ("top", "On top"),
    ("bottom", "At the bottom"),
    ("left", "On the left"),
    ("right", "On the right"),
]);
const PICTURES: Takes = Takes::Word(&[
    ("none", "No icon"),
    ("active", "The application in front"),
    ("application", "The present application, whichever is in front"),
    ("tabspace", "TabSpace"),
    ("work", "Work"),
    ("code", "Code"),
    ("web", "Web"),
    ("mail", "Mail"),
    ("files", "Files"),
    ("music", "Music"),
    ("game", "Game"),
    ("study", "Study"),
    ("star", "Star"),
    ("home", "Home"),
    ("file", "An icon file\u{2026}"),
]);
const DENSITIES: Takes = Takes::Word(&[
    ("default", "Same as the other bars"),
    ("normal", "Normal"),
    ("compact", "Compact"),
    ("icons", "Icons only"),
]);
const THEMES: Takes = Takes::Word(&[("system", "Same as Windows"), ("light", "Light"), ("dark", "Dark")]);

/// Every command.
///
/// Only the first shortcuts exist by default, and no digit: on a French keyboard, AltGr is Ctrl+Alt and types # { [ | @ ].
/// Every shortcut is taken away from all the applications, so the user decides of the others.
#[rustfmt::skip]
pub const ALL: &[Command] = &{
    use Category::*;
    [
    new(Id::NextTab, "tabs.next", Tabs, "Next tab", "Goes to the tab on the right, or below.")
        .words("switch forward").needs(Needs::Group).repeats().key("next-tab", "Ctrl+Alt+Right"),
    new(Id::PreviousTab, "tabs.previous", Tabs, "Previous tab", "Goes to the tab on the left, or above.")
        .words("switch back").needs(Needs::Group).repeats().key("previous-tab", "Ctrl+Alt+Left"),
    new(Id::LastTab, "tabs.last-used", Tabs, "Last used tab", "Goes back to the tab used before this one.")
        .words("recent toggle").needs(Needs::Group).key("recent-tab", "none"),
    new(Id::GoToTab, "tabs.go-to", Tabs, "Go to tab number", "Goes to a tab of this group by its place.")
        .words("index position").takes(Takes::Place).needs(Needs::Group),
    new(Id::ActivateTab, "tabs.activate", Tabs, "Go to a tab", "Goes to one tab, in any group and any Space.")
        .words("find window switch").takes(Takes::Tab),
    new(Id::MoveTabRight, "tabs.move-right", Tabs, "Move the tab right", "Exchanges the tab with the next one.")
        .words("reorder down").needs(Needs::Group).repeats().key("move-tab-right", "Ctrl+Alt+Shift+Right"),
    new(Id::MoveTabLeft, "tabs.move-left", Tabs, "Move the tab left", "Exchanges the tab with the previous one.")
        .words("reorder up").needs(Needs::Group).repeats().key("move-tab-left", "Ctrl+Alt+Shift+Left"),
    new(Id::ListTabs, "tabs.show-list", Tabs, "List the tabs", "Opens the list of the tabs of this group.")
        .words("menu all").needs(Needs::Group).key("list-tabs", "Ctrl+Alt+Down"),
    new(Id::TabMenu, "tabs.show-menu", Tabs, "Menu of the tab", "Opens the menu of the tab in use.")
        .words("context").needs(Needs::Group).key("tab-menu", "none"),
    new(Id::RenameTab, "tabs.rename", Tabs, "Name the tab", "Gives the tab a name of its own. The window keeps its title.")
        .words("title label rename").needs(Needs::Group).key("rename-tab", "none"),
    new(Id::PinTab, "tabs.pin", Tabs, "Pin or unpin the tab", "A pinned tab stays first, reduced to its icon.")
        .words("keep unpin").needs(Needs::Group).key("pin-tab", "none"),
    new(Id::ColorTab, "tabs.color", Tabs, "Color the tab", "Gives a color to the tab, or to the chosen ones.")
        .words("tint").takes(COLORS).needs(Needs::Group),
    new(Id::SortTabs, "tabs.sort", Tabs, "Sort the tabs", "Sorts the tabs of this group once. Pinned ones stay first.")
        .words("order arrange").takes(ORDERS).needs(Needs::Group),
    new(Id::SplitTabs, "tabs.new-group", Tabs, "New group with the chosen tabs", "Takes the chosen tabs out of this group, together.")
        .words("split selected extract").needs(Needs::ChosenTabs),
    new(Id::TabsToGroup, "tabs.move-to-group", Tabs, "Move the tab to a group", "Moves the tab, or the chosen ones, to another group of this Space.")
        .words("transfer send selected").takes(Takes::OtherGroup).needs(Needs::Group),
    new(Id::TabsToSpace, "tabs.move-to-space", Tabs, "Move the tab to a Space", "Moves the tab, or the chosen ones, to another Space.")
        .words("transfer send selected desktop").takes(Takes::Space).needs(Needs::GroupAndSpaces).later(),
    new(Id::TabsToNewSpace, "tabs.move-to-new-space", Tabs, "Move the tab to a new Space", "Creates a Space and moves the tab, or the chosen ones, there.")
        .words("transfer send selected desktop create").needs(Needs::GroupAndSpaces).later(),
    new(Id::DetachTab, "tabs.detach", Tabs, "Detach the tab", "The tab, or the chosen ones, become independent windows again.")
        .words("ungroup remove selected").needs(Needs::Group),
    new(Id::CloseTab, "tabs.close", Tabs, "Close the window", "Asks the application to close this window. It may offer to save.")
        .words("exit").needs(Needs::Group).deliberate().later(),
    new(Id::CloseChosen, "tabs.close-selected", Tabs, "Close the chosen tabs", "Asks each chosen window to close.")
        .words("exit").needs(Needs::ChosenTabs).deliberate().later(),
    new(Id::CloseOthers, "tabs.close-others", Tabs, "Close the other tabs", "Asks every other window of this group to close, except the pinned ones.")
        .words("exit only").needs(Needs::Group).deliberate().later(),

    new(Id::NewGroup, "groups.new", Groups, "New group", "Opens the list of the windows that can be put together.")
        .words("create merge windows picker").key("new-group", "Ctrl+Alt+G"),
    new(Id::ActivateGroup, "groups.activate", Groups, "Go to a group", "Brings a group to the front, in any Space.")
        .words("switch find").takes(Takes::Group),
    new(Id::LastGroup, "groups.last-used", Groups, "Go to the last group", "Goes back to the group in use before this one.")
        .words("previous recent back toggle"),
    new(Id::TaskbarGroup, "groups.toggle-taskbar-grouping", Groups, "One taskbar button for the group, or one per window", "Only for this group, whatever the settings say.")
        .words("explorer combine").needs(Needs::Group),
    new(Id::NextGroup, "switcher.next-group", Navigation, "Next group", "Goes through the groups, always in the same order.")
        .words("cycle forward"),
    new(Id::PreviousGroup, "switcher.previous-group", Navigation, "Previous group", "Goes through the groups the other way.")
        .words("cycle back"),
    new(Id::AddWindows, "groups.add-windows", Groups, "Add windows to the group", "Opens the list of the windows that can join this group.")
        .words("picker").needs(Needs::Group),
    new(Id::OpenInGroup, "groups.open-application", Groups, "Open an application in the group", "Starts an application whose window becomes a tab.")
        .words("launch start new plus").takes(Takes::Application).needs(Needs::Group).later(),
    new(Id::RenameGroup, "groups.rename", Groups, "Name the group", "Gives this group a name.")
        .words("title label rename").needs(Needs::Group),
    new(Id::MergeGroup, "groups.merge", Groups, "Merge the group into another", "All the tabs of this group go to another group of this Space.")
        .words("join combine").takes(Takes::OtherGroup).needs(Needs::Group),
    new(Id::GroupToSpace, "groups.move-to-space", Groups, "Move the group to a Space", "Moves the whole group to another Space. If a window does not follow, all come back.")
        .words("transfer send desktop").takes(Takes::Space).needs(Needs::GroupAndSpaces).later(),
    new(Id::GroupToNewSpace, "groups.move-to-new-space", Groups, "Move the group to a new Space", "Creates a Space and moves this group there.")
        .words("transfer send desktop create").needs(Needs::GroupAndSpaces).later(),
    new(Id::OnTop, "groups.toggle-topmost", Groups, "Keep the group on top, or not", "The group stays above the windows of the other applications.")
        .words("always pin above topmost").needs(Needs::Group),
    new(Id::ColorGroup, "groups.color", Groups, "Color the group", "Gives a color to this group.")
        .words("tint").takes(COLORS).needs(Needs::Group),
    new(Id::GroupIcon, "groups.set-icon", Groups, "Icon of the group", "Shown in the bar, the switcher, Mission Control, the palette and the taskbar.")
        .words("picture emblem logo").takes(PICTURES).needs(Needs::Group),
    new(Id::Dissolve, "groups.dissolve", Groups, "Dissolve the group", "Every tab becomes an independent window again. Nothing is closed.")
        .words("ungroup separate").needs(Needs::Group).undone_by(Id::Reform),
    new(Id::Reform, "groups.restore-dissolved", Groups, "Restore the last dissolved group", "Puts together again the windows that are still open.")
        .words("undo reform"),

    new(Id::SplitAcross, "layout.split-left-right", Layout, "Show two tabs side by side", "The tab in use on the left, the last used one on the right, or the chosen tabs.")
        .words("split view pane columns vertical tile").needs(Needs::Group),
    new(Id::SplitDown, "layout.split-top-bottom", Layout, "Show two tabs one above the other", "The tab in use on top, the last used one below, or the chosen tabs.")
        .words("split view pane rows horizontal tile").needs(Needs::Group),
    new(Id::AddPane, "layout.add-pane", Layout, "Show another tab beside", "Chooses the tab to show beside the visible ones.")
        .words("split view pane companion second").takes(Takes::Place).needs(Needs::Group),
    new(Id::RemovePane, "layout.remove-pane", Layout, "Hide this pane", "The tab stays in the group, and the others take its room.")
        .words("split view remove").needs(Needs::Group),
    new(Id::CloseSplit, "layout.close-split", Layout, "Show one tab at a time", "Closes the split view. Every tab stays in the group.")
        .words("split view pane end single unsplit").needs(Needs::Group),
    new(Id::SwapPanes, "layout.swap-panes", Layout, "Swap the panes", "The pane in use changes places with the next one.")
        .words("split view exchange").needs(Needs::Group),
    new(Id::EqualPanes, "layout.equalize", Layout, "Give the panes the same size", "As a double click on a separator does.")
        .words("split view equal balance half").needs(Needs::Group),
    new(Id::RotatePanes, "layout.rotate", Layout, "Turn the split view", "From side by side to one above the other, and back.")
        .words("pane orientation direction flip").needs(Needs::Group),
    new(Id::NextPane, "layout.focus-next", Layout, "Next pane", "Gives the keyboard to the next visible tab.")
        .words("split view focus switch").needs(Needs::Group).repeats(),
    new(Id::PreviousPane, "layout.focus-previous", Layout, "Previous pane", "Gives the keyboard to the previous visible tab.")
        .words("split view focus switch").needs(Needs::Group).repeats(),
    new(Id::ExpandPane, "layout.toggle-expanded", Layout, "Expand the pane, or restore the split view", "The pane in use takes the whole group for a while.")
        .words("zoom full maximize focus").needs(Needs::Group),

    new(Id::NextSpace, "spaces.next", Spaces, "Next Space", "Goes to the Space on the right.")
        .words("desktop virtual switch").needs(Needs::Spaces).later(),
    new(Id::PreviousSpace, "spaces.previous", Spaces, "Previous Space", "Goes to the Space on the left.")
        .words("desktop virtual switch").needs(Needs::Spaces).later(),
    new(Id::SwitchSpace, "spaces.switch", Spaces, "Go to a Space", "Goes to one Space.")
        .words("desktop virtual").takes(Takes::Space).needs(Needs::Spaces).later(),
    new(Id::NewSpace, "spaces.create", Spaces, "New Space", "Creates a Space and goes there.")
        .words("desktop virtual add").needs(Needs::Spaces).later(),
    new(Id::Navigator, "spaces.navigator", Spaces, "Navigate the Spaces", "Opens the small list of the Spaces and their groups.")
        .words("desktop virtual list").key("spaces", "Ctrl+Alt+Up"),

    new(Id::EnableScreenSpaces, "screen-spaces.enable", Spaces, "Give each screen its own Spaces", "Each screen changes alone. The virtual desktops of Windows stay as they are.")
        .words("independent monitor display").undone_by(Id::DisableScreenSpaces),
    new(Id::DisableScreenSpaces, "screen-spaces.disable", Spaces, "Turn the Spaces of the screens off", "Every window comes back. The Spaces and what they hold are remembered.")
        .words("independent monitor display native").undone_by(Id::EnableScreenSpaces),
    new(Id::NextScreenSpace, "screen-spaces.next", Spaces, "Next Space of the screen", "Only this screen changes, unless the screens are linked.")
        .words("independent monitor display switch right"),
    new(Id::PreviousScreenSpace, "screen-spaces.previous", Spaces, "Previous Space of the screen", "Only this screen changes, unless the screens are linked.")
        .words("independent monitor display switch left"),
    new(Id::SwitchScreenSpace, "screen-spaces.switch", Spaces, "Go to a Space of a screen", "The screen of this Space shows it. The others do not change.")
        .words("independent monitor display").takes(Takes::ScreenSpace),
    new(Id::NewScreenSpace, "screen-spaces.create", Spaces, "New Space on the screen", "Adds a Space to this screen and shows it.")
        .words("independent monitor display add"),
    new(Id::RenameScreenSpace, "screen-spaces.rename", Spaces, "Name the Space of the screen", "Gives a name to the Space that this screen shows.")
        .words("independent monitor display title label"),
    new(Id::RemoveScreenSpace, "screen-spaces.remove", Spaces, "Remove a Space of a screen", "Only an empty Space can be removed, and a screen keeps at least one.")
        .words("independent monitor display delete close").takes(Takes::ScreenSpace),
    new(Id::ScreenSpaceRight, "screen-spaces.move-right", Spaces, "Move the Space of the screen right", "Exchanges the Space that this screen shows with the next one.")
        .words("independent monitor display reorder"),
    new(Id::ScreenSpaceLeft, "screen-spaces.move-left", Spaces, "Move the Space of the screen left", "Exchanges the Space that this screen shows with the previous one.")
        .words("independent monitor display reorder"),
    new(Id::GroupToScreenSpace, "screen-spaces.move-group", Spaces, "Move the group to a Space of a screen", "The whole group goes there, with its layout.")
        .words("independent monitor display send transfer").takes(Takes::ScreenSpace).needs(Needs::Group),
    new(Id::WindowToScreenSpace, "screen-spaces.move-window", Spaces, "Move the window to a Space of a screen", "The window in use goes there, with its group if it has one.")
        .words("independent monitor display send transfer application").takes(Takes::ScreenSpace),
    new(Id::Everywhere, "screen-spaces.toggle-everywhere", Spaces, "Keep the window whatever the Space, or not", "The window in use, or its group, stays when its screen changes.")
        .words("independent monitor display sticky all always visible"),
    new(Id::LinkScreens, "screen-spaces.toggle-linked", Spaces, "Link the screens, or not", "Linked, all the screens go to the Space of the same place together.")
        .words("independent monitor display together"),
    new(Id::SpacesGoBack, "screen-spaces.go-back", Spaces, "Take the Spaces back to their screen", "For a screen that is plugged in again: its Spaces waited on the main one.")
        .words("independent monitor display reconnect restore"),
    new(Id::ToggleFull, "screen-spaces.toggle-full", Spaces, "Between the full screen and the rest", "Goes to the Space of an application in full screen, such as a virtual machine, or back to what was there.")
        .words("independent monitor display virtual machine vm host guest hypervisor remote film video fullscreen"),
    new(Id::ShowAllWindows, "screen-spaces.show-all", Spaces, "Show every window of the Spaces", "Brings back all that waits in another Space, until a screen changes again.")
        .words("independent monitor display emergency lost recover"),
    new(Id::ScreenSpaces, "settings.screen-spaces", Settings, "Spaces of the screens", "What belongs to them, and which screen the commands are for.")
        .words("independent monitor display options preferences"),

    new(Id::Workspaces, "workspaces.manage", Workspaces, "Workspaces", "Opens the list of the saved workspaces.")
        .words("manager profiles"),
    new(Id::SaveWorkspace, "workspaces.save", Workspaces, "Save a workspace", "Chooses what to save: this Space, or several.")
        .words("profile store remember"),
    new(Id::PreviewWorkspace, "workspaces.preview", Workspaces, "Open a workspace\u{2026}", "Shows what would move, start and be created. Nothing is done before you say so.")
        .words("profile launch start").takes(Takes::Workspace),
    new(Id::RestoreWorkspace, "workspaces.restore", Workspaces, "Restore a workspace", "Puts the open windows back at once. Starts no application and creates no Space.")
        .words("profile regroup").takes(Takes::Workspace).later().undone_by(Id::UndoRestoration),
    new(Id::CancelRestoration, "workspaces.cancel", Workspaces, "Stop the restoration", "Stops the restoration under way.")
        .words("abort"),
    new(Id::UndoRestoration, "workspaces.undo", Workspaces, "Undo the last restoration", "Puts the windows back where they were before it.")
        .words("back revert"),
    new(Id::Rules, "workspaces.rules", Workspaces, "Automatic rules", "Opens the rules that sort new windows.")
        .words("automation"),
    new(Id::PauseRules, "workspaces.pause-rules", Workspaces, "Pause or resume the automatic rules", "New windows are left alone while the rules are paused.")
        .words("automation stop"),

    new(Id::MissionControl, "mission-control.open", Navigation, "Mission Control", "Shows every Space, group and window.")
        .words("overview expose search").key("mission-control", "Ctrl+Alt+M"),
    new(Id::Palette, "palette.open", Navigation, "Command palette", "Finds commands, tabs, groups, Spaces and workspaces.")
        .words("search find run").key("palette", "Ctrl+Alt+P"),
    new(Id::Switcher, "switcher.open", Navigation, "Switcher", "Goes to a group or a window, the last used first.")
        .words("alt tab recent windows").key("switcher", "Ctrl+Alt+S"),

    new(Id::MinimizeGroup, "windows.minimize-group", Windows, "Minimize the group", "Minimizes the group with all its tabs.")
        .words("hide").needs(Needs::Group),
    new(Id::MaximizeGroup, "windows.toggle-maximized", Windows, "Maximize the group, or restore it", "The group fills the screen, or takes its size back.")
        .words("full size").needs(Needs::Group),
    new(Id::ShowDesktop, "windows.show-desktop", Windows, "Show the desktop", "As Win+D does. Once more, the windows come back.")
        .words("minimize all").later(),

    new(Id::VerticalTabs, "appearance.toggle-vertical-tabs", Appearance, "Vertical tabs, or not", "The tabs of this group go to the left, or back to their usual side.")
        .words("side column").needs(Needs::Group),
    new(Id::BarSide, "appearance.bar-side", Appearance, "Side of the tabs", "Side where the tabs of this group are.")
        .words("position vertical").takes(PLACES).needs(Needs::Group),
    new(Id::BarSize, "appearance.bar-size", Appearance, "Size of the tabs", "Size of the tabs of this group.")
        .words("density compact").takes(DENSITIES).needs(Needs::Group),
    new(Id::HideBar, "appearance.toggle-hidden-tabs", Appearance, "Hide the tabs, or not", "The tabs of this group hide until the pointer comes.")
        .words("auto-hide").needs(Needs::Group),
    new(Id::ShowBar, "appearance.show-tabs", Appearance, "Show the hidden tabs", "Brings out tabs that hide, until you are done.")
        .words("reveal bar").needs(Needs::Group).key("show-bar", "none"),
    new(Id::ThemeOf, "appearance.theme", Appearance, "Theme", "Colors of TabSpace.")
        .words("dark light mode").takes(THEMES),

    new(Id::Shortcuts, "settings.shortcuts", Settings, "Keyboard shortcuts", "Lists every command with its shortcut, and changes them.")
        .words("keys hotkeys bindings options preferences"),
    new(Id::Inputs, "settings.inputs", Settings, "Corners, edges and gestures", "Chooses what the mouse can start.")
        .words("mouse hot options preferences"),
    new(Id::HoldInputs, "settings.pause-inputs", Settings, "Pause or resume corners, edges and gestures", "They do nothing until you resume them, or restart TabSpace.")
        .words("mouse stop suspend"),
    new(Id::Integration, "settings.integration", Settings, "Switcher and Windows", "Settings of the switcher, and what TabSpace takes over from Windows.")
        .words("alt tab taskbar options preferences"),
    new(Id::ToggleAltTab, "settings.toggle-alt-tab", Settings, "Give Alt+Tab to TabSpace, or back to Windows", "With TabSpace, Alt+Tab goes through the groups.")
        .words("switcher keyboard replace"),
    new(Id::ToggleTaskbar, "settings.toggle-taskbar", Settings, "One taskbar button per group, or per window", "Applies to every group that has no choice of its own.")
        .words("explorer grouping combine"),
    new(Id::NoIntegration, "settings.reset-integration", Settings, "Give everything back to Windows", "Alt+Tab, the taskbar and the Spaces are as without TabSpace. Groups and workspaces stay.")
        .words("disable stop taskbar alt tab"),

    new(Id::ForgetRecent, "application.forget-recent", Application, "Forget the recent commands", "Empties the list of the commands last used in the palette.")
        .words("clear history privacy"),
    new(Id::Quit, "application.quit", Application, "Restore everything and quit", "Every window goes back to its own place. Nothing is closed.")
        .words("exit stop").deliberate().key("quit", "Ctrl+Alt+Shift+Q"),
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
            assert!(!c.title.is_empty() && c.about.ends_with('.'), "{}: {}", c.name, c.about);
            for o in &ALL[..i] {
                assert!(o.name != c.name && o.title != c.title, "{} twice", c.name);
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
