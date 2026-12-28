# Command line

`tabspace-cli.exe` stands next to `tabspace.exe`. It asks the TabSpace that is running, prints the answer, and ends.

```powershell
.\tabspace-cli.exe command list
.\tabspace-cli.exe tabs next
.\tabspace-cli.exe spaces switch Work
.\tabspace-cli.exe groups activate "My project"
.\tabspace-cli.exe workspaces restore Development
.\tabspace-cli.exe tabs color green --group Work
.\tabspace-cli.exe groups set-icon star --group Work
.\tabspace-cli.exe settings reset-integration
```

| Words | Answer |
|---|---|
| `command list [category]` | every [command](COMMANDS.md) |
| `command help NAME` | what it does, needs and is given |
| `command check NAME [TARGET]` | whether it could run now, and why not. Changes nothing |
| `command run NAME [TARGET]` | runs it. `tabs next` is short for `command run tabs.next` |
| `tabs list`, `groups list`, `spaces list`, `workspaces list` | what there is |
| `language list` | languages that were found, and how far they are translated |
| `language check FILE` | what is wrong or missing in a [language file](../TRANSLATING.md). Code 1 if a line is wrong, or if a file that says it is complete is not |
| `language new CODE FORMS NAME` | writes a file to translate in the present folder, never over another one |

A target is a name, a number of the list, or `id:` and an identifier of the list. A name that fits several things is refused.

| Option | Effect |
|---|---|
| `--json` | answer for a program |
| `--group NAME` | acts on this group instead of the one in front |
| `--titles` | with `tabs list`: the titles of the windows too. Without it, they are never printed |
| `--yes` | needed by the commands that close something |
| `--` | what follows is not an option |

The Spaces of the screens, once the option is on: `screen-spaces next`, `screen-spaces switch 2`, `screen-spaces switch Mail`, `screen-spaces toggle-full`. The
screen is the one that [the option](SCREEN-SPACES.md#use) says.

## Results

| Code | Meaning |
|---|---|
| 0 | done, or started for what takes time: moving to a Space, restoring |
| 1 | refused, with the reason: nothing in front is a group, no such target… |
| 2 | words that mean nothing. The nearest command is proposed |
| 3 | **TabSpace is not running. It is never started by this program** |
| 4 | no answer in time: the command may still have run |
| 5 | `--yes` is missing |

With `--json`, a command answers `{"result": "done", "message": "…"}`. `command list`, `command help` and `language` work without TabSpace.

**Languages.** What is meant to be read follows the language of TabSpace. What a program reads does not: the words above, the names of commands, the codes, the heads of the
lists, and every answer with `--json`, which stays in English.

## Safety

- The question is a window message, on this computer, between two programs of the **same user in the same session**. No port, no file, no network.
- Only the commands of the list exist. There is none that runs a program with arguments, a script or a shell, and a target is only compared with names.
- 4096 bytes at most, control characters refused.
- Any program of the same user can do the same with the mouse and the keyboard: this gives it nothing more. `--yes` protects from a mistake, not from
  such a program.

Verified by `command-line`: every code above except 4, `--json`, damaged messages of another program, no title without `--titles`.

`tabspace.exe` still understands the few words of earlier versions, such as `restore`, for the scripts that use them.
