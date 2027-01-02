# Workspaces and automatic rules

A **workspace** is a saved description of Spaces, groups and applications. Restoring it puts the windows that are open back in
their groups, order and places. It can also start what is missing, if you ask.

Open the window of the workspaces from the icon near the clock (**Workspaces…**), or from Mission Control (**Workspaces…**, or
`Ctrl+O`). In Mission Control, **Save this Space…** or `Ctrl+S` saves the Space you are looking at.

![A saved workspace, with what may be started](images/workspace-light.png)

## Save

**Save what is open…**, then tick one or several Spaces, or a single group, and give a name. Nothing moves.

| Kept | Never kept |
|---|---|
| Spaces and groups, with their names | titles, documents, web addresses |
| applications, order of the tabs, tab in front | command lines, accounts |
| places, sizes, screen, maximized or not, [split view](LAYOUTS.md) | numbers of windows or processes |
| the rules that send windows to these groups | contents or pictures of windows |

On the page of a workspace: **Rename** (`F2`), a picture, **Update from what is open**, **Duplicate**, **Export…**, **Delete…** (asks first).
Updating keeps the name, the picture and your choices.

## Restore

**Restore…** first shows what will happen. Nothing has moved yet.

![What will happen, before it happens](images/workspace-preview-light.png)

| Choice | Off | On |
|---|---|---|
| Start the missing applications | they are listed as missing | those ticked start, without any document |
| Create the missing Spaces | their windows stay where they are | the Spaces are created |
| Take windows out of other groups | a window in another group is left there | it may be taken |

The first two follow the preferences of the workspace, the last one is always off at first.

What TabSpace does, in order: it looks for the windows, moves them to their Space, forms the groups, orders the tabs, gives the places,
then shows the right tab. It never closes an application, and leaves the windows that the workspace does not name.

- **Which window?** The same application first, then the same kind of window, then the one that is already in the right group or Space.
  If several could do, the line says so: click it to choose another one. The title is never used.
- **What cannot move is named with the reason**: administrator, full screen, not responding, shown on all desktops, excluded.
- **Starting an application** is not a success until its window is there. After 30 seconds, it is reported as missing. At most three start
  at the same time. TabSpace only starts the program itself, or an application of the Store by its identifier: no document, argument, script or shell.
- **Screens**: each screen is recognized by its model, then by its size and its role. If it is gone, the places are kept in proportion on the main
  one, always inside the work area. Nothing is rearranged when a screen comes or goes.

**Cancel** stops at once: what is already in place stays there. **Undo** gives the last restoration back: groups, Spaces and places.
It does not close the applications that were started, and it is forgotten when TabSpace stops.

If TabSpace stops in the middle, every window comes back to where it was before any group, as after any other stop.

### Spaces of the screens

With [this option](SCREEN-SPACES.md) on, a workspace also remembers in which Space of its screen each group was, and which one was shown. The restoration makes the Spaces
that are missing and shows the same ones again; undoing it gives the previous ones back. With the option off, everything opens on screen, and the preview says so. The Space of a
full screen is not saved.

## Automatic rules

There is none at first. Without a rule, TabSpace takes a window by itself only to form again a group that it remembers (`regroup`, in the [settings](USER_GUIDE.md#settings)).

![Two rules about the same application, and which one wins](images/rules-light.png)

**Automatic rules** → **New rule…**: choose an open application, then what happens to its **new** windows:

| Action | Effect |
|---|---|
| Put it in a group | joins the group of this name. If there is none, the second window that fits forms it with the first |
| Leave it alone, on a Space | goes to this Space, in no group |
| Never touch this application | wins over every other rule |

- A rule may name a **Space**. If it does not exist, the window stays where it is, unless **Create this Space if it is missing** is ticked. You are never taken there.
- **Add a condition…** looks at the title, the program, the identifier of the application, the class or the kind of window. The text can be contained, exact, at the start, at the
  end, or have `*` and `?` in it. All the conditions must be true, or any of them. With *Any application*, conditions alone decide.
- A rule can put the window in a **stack** of its group, made if it is not there.
- **Only for this kind of window** limits the rule to one class of window, for the applications that have several kinds.
- The first rule that fits wins; the arrow moves a rule up. The list says when two rules are about the same windows.
- To know why a window is in a group, right-click its tab: *Placed by the rule "…"*.
- **Try on the open windows…** says, for each open window, what the rules would do with it and why, and moves nothing. **Apply to these windows** then does it, once. This is
  the only way a rule acts on a window that was there before it.
- Many applications open first and take their title afterwards. A window that no rule wants yet is looked at three more times, until 6 seconds after it opened, if a rule is about
  titles. Not if you moved it meanwhile, and never again later: a page that changes its title does not move.
- A rule without conditions is not wider than before, and the rules already written are read as they are. Regular expressions do not exist: `*` and `?` are enough for a
  title, and a library for the rest would be a dependency.
- Titles are compared and forgotten. They are never written in the logs or the files: only the text that you typed is.

What a rule never does:

- touch the windows that were already open when it was made or switched on, except to welcome a new one beside them, or when you ask for it;
- take back a window. Once you have moved it, taken it out of a group or to another Space, it stays there;
- act while a button of the mouse is down, during a drag, in Mission Control or during a restoration: it waits;
- touch a full screen window, a dialog box, a window that cannot be resized, or an excluded application.

A window is looked at about a third of a second after it first comes to the front. One that opens behind the others waits until you go to it.
**Pause all the rules until TabSpace restarts** is in the list, and also in the menu of the icon once there are rules.

## Import and export

**Export…** writes a `.tabspace` file without the identifiers of your desktops and screens, nor any folder of your own. The names you gave to Spaces and
groups, and the list of the applications, are in it: read it before you share it.

**Import…** never starts nor moves anything. Every "may be started" and every rule is off, whatever the file says. Places outside the usual folders are
dropped, and names lose the characters that nobody sees. See [the format](PROFILES.md).

## Command line

For scripts of your own, while TabSpace runs: [`tabspace-cli.exe`](CLI.md), which waits for the answer.

```powershell
.\tabspace-cli.exe workspaces list
.\tabspace-cli.exe workspaces preview "My work"
.\tabspace-cli.exe workspaces restore "My work"
.\tabspace-cli.exe workspaces cancel
.\tabspace-cli.exe workspaces undo
.\tabspace-cli.exe workspaces save
.\tabspace-cli.exe workspaces manage
```

`restore` puts back the windows that are open. It starts no application and creates no Space: `preview` opens the page where you can ask for it. `save` opens the page where you choose what to save.
