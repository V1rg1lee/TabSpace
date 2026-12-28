# Virtual machines and remote sessions

> **No real virtual machine was tried.** No hypervisor is installed on the computer of the tests. What is called "simulated" here was done with a window of the
> bench that takes the whole screen, keeps every key and holds the pointer, as such a program does. The rest comes from the documentation of the vendors.

## Two ways to go from the machine to Windows and back

| | On a desktop of Windows | In its own [Space of a screen](SCREEN-SPACES.md) |
|---|---|---|
| Set up | move the window of the machine to another desktop, then make it full screen | choose the program in **Full screens with their own Space** |
| Go there and back | **four fingers** to the left or right | release the keyboard, then your shortcut for *Between the full screen and the rest* |
| With the keyboard held by the machine | the gesture works: 10 out of 10, **simulated** | the shortcut goes to the machine: **release it first**. Simulated: 10 changes out of 10, about 30 ms each |
| The other screens | change too | stay as they are |

**On a laptop with a touchpad, take the first one**: Windows gives the gesture to its own shell before any program. **With several screens**, the second one leaves the others alone.

## Give the keyboard back

A program that shows another computer may keep the whole keyboard, shortcuts of TabSpace included. TabSpace does not go around that: it tells you the keys the first time.

| Program | Recognized as | Keys that give the keyboard back, from its vendor |
|---|---|---|
| `VirtualBoxVM.exe` | VirtualBox | the Host key: right `Ctrl` unless you changed it |
| `vmware.exe`, `vmplayer.exe` | VMware, VMware Player | `Ctrl+Alt` |
| `vmconnect.exe` | Hyper-V | `Ctrl+Alt+←` |
| `qemu-system-x86_64.exe` | QEMU | `Ctrl+Alt+G` |
| `mstsc.exe` | Remote Desktop | `Ctrl+Alt+Break`, which also leaves the full screen |
| `msrdc.exe`, Windows Sandbox, VMware KVM | their name | not known for sure |

Always possible, whatever holds the keyboard:

- four fingers on the touchpad, if the machine is alone on its desktop of Windows;
- `Ctrl+Alt+Del`, which Windows keeps for itself;
- from another program or a script: `tabspace-cli screen-spaces toggle-full`. Simulated: the machine leaves the screen, and gives the keyboard and the pointer back.

## What TabSpace does, and does not

- It knows these programs by the name of their executable. It never looks at what runs inside, asks for no password, and writes no name of a machine.
- The Space has the name of the program ("VirtualBox") and goes away with the full screen.
- It never starts, stops, pauses or changes a machine.
- With several machines of the same program, each full screen should have its own Space: **not tried**.
- A machine spread over several screens has one window per screen: **not handled**, only the one in use gets a Space.
- A program run as administrator cannot be moved by TabSpace.

## To be tried with a real one

**VirtualBox** is the one to begin with: free, without an account, works on Windows Home, and its release key is a single key. A small Linux is enough. Then VMware
Workstation, whose keyboard driver is different. Hyper-V and Windows Sandbox need another edition of Windows.

| # | Check | Expected |
|---|---|---|
| 1 | Full screen of the machine | its own Space after one second; the other windows leave; the other screen does not change |
| 2 | Shortcut without releasing the keyboard | nothing in Windows |
| 3 | Release key, then the shortcut, 50 times | Windows, then the machine, still in full screen, without a click |
| 4 | Keys left down in the machine after a change | none |
| 5 | Pointer after a change | free in Windows, taken again in the machine |
| 6 | Four fingers with the machine on its own desktop of Windows, 50 times | desktop changed every time |
| 7 | Resolution of the guest after ten changes | the same: the window never changes size |
| 8 | End of the full screen, stop of the machine, crash of the program | its Space goes away, nothing is lost |
| 9 | TabSpace killed while the machine is away | the machine is back in full screen |
| 10 | Machine on two screens | to be described |
| 11 | Remote Desktop with "Apply Windows key combinations" on this computer, then on the remote one | the shortcut works in the first case only |
