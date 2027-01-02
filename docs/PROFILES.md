# Format of the workspaces

Version 1, written by TabSpace since 0.5.0. 0.5.1 adds the optional keys marked so: older files are read as before, and 0.5.0 ignores
what it does not know. Text in UTF-8, one `key = value` per line, made to be read by a human.

| File | Holds |
|---|---|
| `state\profiles\<name>.txt` | one workspace |
| `state\rules.txt` | the active rules |
| `*.tabspace` | an exported workspace: the same format, with less in it |

`groups.txt` and `settings.txt` keep their format too. In `groups.txt`, 0.5.1 adds lines starting with `l` (look of the group) and `m` (what was
given to the tab above), with the keys below. An older version ignores them, and drops them when it writes the file again.

## Example

```
tabspace-profile 1
name = Development
icon = code
launch = yes
create-spaces = no

[space]
name = Work
id = 112233445566478899aabbccddeeff01

[group]
name = Project
active = 0
maximized = no
frame = 100 136 1500 980
screen = 0 0 1920 1080
work = 0 0 1920 1032
dpi = 96
primary = yes
model = ABC1234
[app]
program = Code.exe
id = Microsoft.VisualStudioCode
class = Chrome_WidgetWin_
place = %LocalAppData%\Programs\Microsoft VS Code\Code.exe
launch = yes
[app]
program = WindowsTerminal.exe
id = Microsoft.WindowsTerminal_8wekyb3d8bbwe!App
class = CASCADIA_HOSTING_WINDOW_CLASS
launch = yes

[rule]
name = Terminals
on = yes
program = WindowsTerminal.exe
action = group
group = Project
```

## Sections

A `[group]` belongs to the `[space]` above it, an `[app]` to the `[group]` above it. A group with one application is a window alone.

| Section | Key | Meaning |
|---|---|---|
| first lines | `name` | 40 characters at most |
| | `icon` | `work`, `code`, `study`, `research`, `game`, `chat`, `media`, `home` |
| | `launch`, `create-spaces` | what the page of the restoration offers first. Confirmed each time |
| `[space]` | `name`, `id` | the identifier Windows gave to the desktop, then its name if it is unknown |
| | `here = yes` | instead of both: wherever the user is |
| `[group]` | `name`, `active`, `maximized` | `active` counts from 0 |
| | `frame` | left, top, right, bottom of the windows, in pixels |
| | `screen`, `work`, `dpi`, `primary`, `model` | the screen it was on |
| | `color`, `icon`, `side`, `bar`, `hide`, `on-top` | 0.5.1. Look of the group; absent, the general settings apply |
| | `layout` | 0.5.4. Tabs visible together: `row` (side by side) or `column`, then `tab:share` for each pane, counted from 0, shares of 10,000, then `expanded` if one pane takes the whole group. Example: `row 0:5000 1:5000`. Absent, one tab is visible. Panes inside panes: `tree row 0:5000 column:5000( 1:5000 2:5000 )`. A damaged pane loses only itself; older versions ignore the line |
| | `screen-space` | 0.6.0. [Space of its screen](SCREEN-SPACES.md): its place from 1, `shown` or `hidden`, then its name if it has one. Example: `2 hidden Mail`. Written only while these Spaces are on. Without it, or with these Spaces off, the group stays on screen; older versions ignore the line |
| `[app]` | `program` | file name, never a folder |
| | `id` | AppUserModelID, if the application has a stable one |
| | `class` | class of the window, without the numbers that change |
| | `place` | where the program was; absent for an application of the Store |
| | `launch` | the user agrees to start it |
| | `pinned`, `color`, `name` | 0.5.1. What the user gave to the tab |
| | `stack` | Since 0.6.1-alpha.5. One line for each [stack](TABS.md#stacks-tabs-folded-into-one): see below. Older versions ignore it |
| `[rule]` | `name`, `on`, `program`, `id`, `class` | an empty `id` or `class` accepts any |
| | `when`, `match`, `stack` | Since 0.6.1-alpha.5, see [Conditions](#conditions-of-a-rule) |
| | `action` | `group`, `alone`, `ignore` |
| | `group`, `space`, `create-space` | |

`rules.txt` starts with `tabspace-rules 1`, or 2 when a rule has conditions or a stack, and holds only `[rule]` sections, in order of priority.

## Conditions of a rule

```
[rule]
name = Invoices
on = yes
match = all
when = title like invoice *
when = not program is notes.exe
action = group
group = Money
stack = Invoices
```

| Part | Values |
|---|---|
| `when` | `not` if it must be false, then what is looked at, how, and the text |
| looked at | `title`, `program`, `application` (its identifier), `class`, `kind` |
| how | `contains`, `is`, `starts`, `ends`, `like` (`*` for anything, `?` for one character) |
| `kind is` | `package` (from the Store), `web` (installed from a browser), `terminal`, `folder` (File Explorer), `fixed` (a window whose size cannot change) |
| `match` | `all` (without the line), or `any` |
| `stack` | name of the stack in the group, made if it is not there |

Capitals do not matter. Eight conditions at most. With conditions, `program` may be absent: the rule is then about any application. A rule with neither is refused.

**A condition that is not understood makes its rule unusable, never wider.** For the same reason a file with conditions is version 2: a version of TabSpace that does not know
them leaves the file alone, instead of applying the rule to every window of the program. Without conditions nor stacks, the file stays version 1, as before.

## How it is read

- **A later version is refused, and its file is left as it is.** Within one version, an unknown key or section is ignored: small additions do not
  need a new number. A change of meaning does, with a migration and its test.
- A damaged line loses only itself. A number out of bounds is dropped.
- Limits: 256 KB, 32 Spaces, 64 groups, 32 applications in a group, 64 rules.
- `program` must be a plain file name ending with `.exe`. `place` must end with this program, start with a drive or one of `%ProgramFiles%`,
  `%ProgramFiles(x86)%`, `%SystemRoot%`, `%ProgramData%`, `%LocalAppData%`, `%AppData%`, `%UserProfile%`, and hold no `..`, network path or stream.
  There is no key for arguments, documents or commands.
- A file is written beside the old one, then replaces it: a stop in the middle leaves the old one.

**From someone else** (Import), also: `launch` and `on` are off everywhere, `id` of the desktops is ignored, and `place` is kept only under the folders common to
every computer or `%LocalAppData%\Programs`.

**Exported**, a workspace loses the `name` given to its tabs, often that of a document or a person, `id` of the desktops, `model` of the screens, and every `place` in a folder of the user.

## Identity of an application

`id` when both sides have one, else `program`. The folder and the version never count, so an update changes nothing. `ApplicationFrameHost.exe`, which shows many
applications of the Store, is refused without an `id`. Firefox and Thunderbird use a number made from their folder as identifier: it is ignored.
The class only decides between several windows of the same application.
