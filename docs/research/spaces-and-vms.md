# "Spaces" for Windows and virtual machines: feasibility study

25 December 2026. Partly done on the owner's PC, without installing a hypervisor or building the application.
Translated from French on 26 December 2026.

**What became of it in 0.6.0.** The two ways are described in the [guide](../VIRTUAL-MACHINES.md): a desktop of Windows with four fingers, which needed nothing new, and a
[Space of the screen](../SCREEN-SPACES.md) for the full screen of the machine. No real hypervisor was tried since, so everything marked [H] below still is.

| Question | Decision |
|---|---|
| A shortcut that works during the capture | not built. A hypervisor takes the keys first; getting them back would mean fighting its hook, or a driver. The user presses the release key, which the program tells |
| Recognizing the machines | by the name of the executable, for the name of the Space and the keys to press. No interface of a hypervisor is called |
| A native gesture made by TabSpace | not built. The one of Windows goes through the capture already |
| First hypervisor to try | VirtualBox: free, no account, works on Windows Home, one release key. The list of checks is in the guide |

Simulated with `local-machine`: a window that swallows every key and holds the pointer. Captured, the shortcut reaches the guest and not TabSpace; released, 10 changes out of 10.

**Reading the evidence**
- **[T]**: tested on this PC that day.
- **[D]**: documented by the vendor, link given.
- **[R]**: reported by a third party or read in a repository.
- **[H]**: hypothesis to be verified.

## 1. Conclusion

**It is feasible, and the part expected to be the hardest already exists in Windows.** A four-finger swipe changes virtual desktop even when a full-screen application captures the keyboard and the mouse.

This situation was simulated on the PC: **10 swipes out of 10 succeeded**, without a release key, and the window got the focus back on return. In the same situation, Ctrl+Win+arrow stayed blocked. **[T]** An article from 2018 describes [the same behaviour with real VMs](https://www.rahulpnath.com/blog/four-finger-swipe-gesture-to-switch-between-virtual-machines). **[R]**

This changes the project:

- **What is not a selling point:** "swiping between the host and a VM". Windows can do it as soon as the VM is put by hand on its own desktop.
- **What is really missing:** VMs recognized and arranged by themselves, and a single keyboard shortcut that also works from the VM.
- **The main risk is not technical, it is the competition.** Two recent Rust projects cover almost the whole long-term vision, without mentioning VMs:
  - [des-k](https://github.com/CanaanGM/des-k): spaces per screen, overview, three and four-finger gestures, layout restored after a restart;
  - [AutoSpaces](https://github.com/premekvibe/AutoSpaces): one desktop per maximized or full-screen window.

**Opinion:** make the small prototype centred on VMs. **Do not start the complete application from scratch**: try des-k and AutoSpaces first. If the prototype is conclusive, offering it to one of them is a serious option.

### To try as soon as a VM is available

1. Win+Tab, then "New desktop".
2. On that desktop, start the VM and make it full screen.
3. Swipe left or right with four fingers.

If that is already enough, the project loses much of its interest. Better to know before writing code.

## 2. The environment

| Item | Finding **[T]** | Consequence |
|---|---|---|
| Windows | 11 **Home**, 26H2, version 26300.10251 | No Hyper-V manager, no Windows Sandbox, no Remote Desktop server |
| Hypervisors | None installed; the virtualization platform runs for WSL | VirtualBox or VMware will have to live with it, probably slower **[H]** |
| Touchpad | Precision type, active, default settings | All the necessary gestures are available |
| Screens | 2 (3440×1440 and 1920×1080) | Ideal to test independence per screen |
| Resources | 2.4 GB of memory and 27 GB of disk free at that time | One light Linux VM, not two Windows VMs |
| Virtual desktops | 1 before and after the tests | Nothing was left behind |

**On this PC, only VirtualBox and VMware can be tested.** Hyper-V, Sandbox and a Remote Desktop target require another edition of Windows or another machine.

## 3. What Windows already does

| Feature of macOS | Native equivalent | Remaining limit |
|---|---|---|
| Swipe between spaces | [Four fingers left or right](https://support.microsoft.com/en-us/windows/touch-gestures-for-windows-a9d28305-4818-a5df-4e2b-e5590f850741) **[D]**; a gesture can also trigger a shortcut chosen in the advanced settings **[R]** | Animation cannot be changed by an application |
| Mission Control | Task View: three fingers up, or Win+Tab **[D]** | Does not tell a VM from an ordinary window **[H]** |
| Full screen = own space | Nothing equivalent | **Really missing** |
| Separate spaces per screen | Nothing: [Microsoft confirms](https://learn.microsoft.com/en-us/answers/questions/6011631/how-to-setup-a-independent-virtual-desktops-per-mo) that all screens change together **[D]** | **Really missing**, visible with two screens |
| Assign an application to a space | Nothing in the interface | **Really missing** |
| Saved layouts | [PowerToys Workspaces](https://learn.microsoft.com/en-us/windows/powertoys/workspaces) starts applications again in their place **[D]** | Little link with virtual desktops **[H]** |
| Universal tabs | Nothing | Covered by WindowTabs, Groupy and TidyTabs |

## 4. Can one switch without releasing the capture?

### Why the gesture gets through

Keyboard shortcuts go to the active window, and a hypervisor intercepts them for the guest. Gestures follow another path: Microsoft states that global gestures are handed [to the shell, not to the application](https://learn.microsoft.com/en-us/windows/win32/input-precisiontouchpad/precision-touchpad-portal). **[D]**

### The test made on the PC

A "fake VM" was written: a full-screen window that swallows keys and confines the pointer. Gestures were injected with the [official API](https://learn.microsoft.com/en-us/windows/win32/input-precisiontouchpad/createsyntheticpointerdevice2).

| Action during the capture | Result **[T]** |
|---|---|
| Ctrl+Win+arrow | Blocked, the desktop does not change |
| Four fingers, VM to host | 5 out of 5, in 252 to 260 ms |
| Four fingers, host to VM | 5 out of 5, in 257 to 301 ms |
| Focus given back to the VM on return | 5 out of 5, without a click |

These durations start at the first contact and include about 150 ms of finger movement. They tell when Windows reports the desktop as changed, not the end of the animation.

**What this test does not prove**
- A real hypervisor may capture differently, for example with its own keyboard driver.
- Real fingers are less regular than a simulated gesture.
- Perceived smoothness was not measured.

### The long-term risk

A foreground application can now claim these gestures with [TouchpadGesturesController](https://learn.microsoft.com/en-us/uwp/api/windows.ui.input.touchpadgesturescontroller). Microsoft mentions remote desktop clients among the intended developers. **[D]** If VMware or Microsoft one day pass the gestures on to the guest, the native gesture will stop working in that application. Nothing like it appears in the [news of VMware 26H2](https://techdocs.broadcom.com/us/en/vmware-cis/desktop-hypervisors/workstation-pro/26H2/release-notes/vmware-workstation-pro-26h2-release-notes.html), published on 17 December 2026. **[D]**

## 5. Compatibility by environment

Only the last line was tested, with the fake VM. The rest comes from sources or deductions.

| Environment | Four-finger gesture | Keyboard | Useful setting | Testable here |
|---|---|---|---|---|
| **VMware Workstation** | Reported to work with VMs **[R]** | Captured; Ctrl+Win can serve as [release keys](https://communities.vmware.com/t5/VMware-Workstation-Pro/Passing-Hotkeys-to-Host-for-Windows-10-Virtual-Desktop-Switching/td-p/1409134) **[R]** | Hot key preferences | Yes, [free](https://knowledge.broadcom.com/external/article/368667/), Broadcom account required |
| **VirtualBox** | Likely **[H]** | [Captured; Host key](https://docs.oracle.com/en/virtualization/virtualbox/7.1/user/Introduction.html) (right Ctrl) to release **[D]** | Turn off automatic keyboard capture **[R]** | Yes, free and without an account |
| **Hyper-V** | Likely **[H]** | The enhanced session [relies on Remote Desktop](https://learn.microsoft.com/en-us/windows-server/virtualization/hyper-v/enhanced-session-mode) **[D]** | Enhanced session | No, Home edition |
| **Windows Sandbox** | Likely **[H]** | Not verified | None known | No, [missing from the Home edition](https://learn.microsoft.com/en-us/windows/security/application-security/application-isolation/windows-sandbox/) **[D]** |
| **Remote Desktop** | Likely **[H]** | In full screen, Windows keys go [to the other PC by default](https://learn.microsoft.com/en-us/windows/win32/termserv/imsrdpclientsecuredsettings-keyboardhookmode) **[D]** | [`keyboardhook:i:0`](https://learn.microsoft.com/en-us/azure/virtual-desktop/rdp-properties) keeps them local **[D]** | Client yes, target no |
| **Ordinary applications** | Yes **[T]** | Normal | None | Yes |

**Common points of attention [H]**
- A VM spread over several screens creates several windows that must move together.
- A hypervisor run as administrator will escape an application that is not. [DeskFlip](https://github.com/AaronFeng753/DeskFlip) already reports this limit. **[R]**
- The captured pointer must be released on leaving and taken again on return. Windows did it with the fake VM.

## 6. Documented APIs and internal interfaces

| Need | Documented way | Internal way | Finding |
|---|---|---|---|
| Know which desktop a window is on | [IVirtualDesktopManager](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-ivirtualdesktopmanager) | | Works **[T]** |
| Move the window of **another** program | Refused: "access denied" on 3 attempts out of 3 **[T]** | Yes | **Unavoidable internal dependency** |
| Create, close or change desktop | Simulate the Windows shortcuts; works **[T]** | Yes, more precise | Fallback available |
| Simulate a gesture | CreateSyntheticPointerDevice2 | | Works **[T]**, documentation still marked "preview" |
| Read the fingers in the background | Raw Input, [existing example](https://github.com/emoacht/RawInput.Touchpad) | | Touchpad detected **[T]**, reading not tested |
| Receive global gestures | TouchpadGesturesController | | Present **[T]**, but only **in the foreground** |
| Live thumbnails | [DWM thumbnails](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/nf-dwmapi-dwmregisterthumbnail) | | Not tested between desktops |
| Customize the native animation | None found | | To be considered impossible |

The internal interfaces answer on version 26300. **[T]** They were only read.

**Fragility after updates.** An update of January 2025 [broke VirtualDesktopAccessor](https://github.com/Ciantic/VirtualDesktopAccessor/issues/99). In December 2026, a user of VirtualDesktop reported [a failure](https://github.com/MScholtes/VirtualDesktop/issues/114), gone the next day after another update. **[R]**

**Recommended protection:** isolate these calls in a small module, check the interfaces at startup and, on failure, switch to a reduced mode. That mode would keep the native gesture and the creation of desktops by shortcut. It could no longer arrange VMs automatically.

## 7. Native desktops or a custom layer?

| Criterion | Native desktops | Custom layer |
|---|---|---|
| Gesture from a VM | **Free, already working** | To be read ourselves; the user must first turn off the Windows gesture, as with des-k **[R]** |
| Smoothness | That of Windows | To be built with animated thumbnails |
| One screen at a time | Impossible | **Possible** |
| Risk after an update | Internal interfaces | Lower, mostly documented APIs |
| Risk in case of a crash | Low | Hidden windows to restore |
| Full-screen VM | Nothing to hide | Unknown behaviour if hidden **[H]** |

**Recommendation: start with native desktops.** They provide the gesture, the animation and the return of the focus. The custom layer is only justified for independence per screen. des-k and [IndepenDesk](https://github.com/harungecit/IndepenDesk) show that it can be done. **[R]** The risk of lost windows is real: an [open issue of des-k](https://github.com/CanaanGM/des-k/issues/50) reports that they do not come back after a forced stop.

## 8. Competitors and room to take

| Project | What it brings | What it does not do |
|---|---|---|
| [AutoSpaces](https://github.com/premekvibe/AutoSpaces) (Rust, GPL-3, 1★) | One desktop per maximized or full-screen window, applications assigned to a desktop, about 3 MB of memory claimed | No mention of VMs; native animations |
| [IndepenDesk](https://github.com/harungecit/IndepenDesk) (C#, 10★) | Desktops per screen, animated sliding, overview, gestures converted to Windows shortcuts | No mention of VMs; a gesture converted to a shortcut may be captured by the VM **[H]** |
| [WindowAssist](https://github.com/DOBOFood/WindowAssist) (AutoHotkey, 3★) | Desktops per screen, overview, automatic placement | No animation |
| **[des-k](https://github.com/CanaanGM/des-k)** (Rust, GPL-3, 4★, October 2026) | [Spaces per screen, overview, window search, gestures read directly, rules per application, restore after a restart](https://canaangm.github.io/des-k/); switch claimed in 40 to 90 ms | No mention of VMs; fades rather than sliding; **its shortcuts do not answer in front of a Remote Desktop** |
| [WindowTabs](https://github.com/leafOfTree/WindowTabs) (F#, 1,080★) | Tabs, groups, saved workspaces, gestures | No macOS-like spaces |
| [Groupy 2](https://www.stardock.com/products/groupy/) | Polished tabs, paid with a trial | No VMs **[H]** |
| [TidyTabs](https://www.nurgo-software.com/products/tidytabs) | Tabs, free for personal use | Same **[H]** |
| [VirtualDesktopAccessor](https://github.com/Ciantic/VirtualDesktopAccessor) (Rust, 1,143★) | Library for native desktops | Requires 24H2 or later; 26H2 not announced |
| [WindowsVirtualDesktopHelper](https://github.com/dankrusi/WindowsVirtualDesktopHelper) (988★) and [VirtualDesktop](https://github.com/MScholtes/VirtualDesktop) (804★) | Indicator and commands for desktops | Internal interfaces |
| [DeskFlip](https://github.com/AaronFeng753/DeskFlip) (C#, 5★) | Changes desktop by rubbing the edges of the screen | Turns itself off in full screen, so useless for a VM |
| [FancyZones](https://learn.microsoft.com/en-us/windows/powertoys/fancyzones) and [MultiMonitorTool](https://www.nirsoft.net/utils/multi_monitor_tool.html) | Zones and screen management | No spaces |
| VMware KVM | Shortcut to switch between VMware VMs **[H]** | A single hypervisor; documentation not found during this research |

**Is there real room?** Yes, but narrow. Most of the consistent integration imagined already exists in des-k. No project was found that treats VMs as spaces in their own right. des-k and AutoSpaces could add it, since they already have the foundations.

The difference must therefore come from what a general tool does not do:
1. recognize each VM by its name and always put it back in the same place;
2. handle the keyboard: a single shortcut that also works from the VM, where des-k stops;
3. show the host, the VMs and the remote sessions in one view, with their state;
4. offer a real slide, as on macOS.

**Demand is not proven.** Only a few discussions were found, often old, among them a [VirtualBox request 19 years old](https://www.virtualbox.org/ticket/1415). The public that uses full-screen VMs on a laptop is limited.

**Patent seen.** [US10511674](https://patents.google.com/patent/US10511674B2/en), assigned to VMware and active until 2035, has a similar title. Its text is about transferring a session from one device to another, which is not this idea. This is not legal advice.

## 9. A common Rust engine?

Yes for data and rules, no for everything else.

| Module | Role | Shared by |
|---|---|---|
| **Window registry** | Follow opening, full screen, focus and closing | Everything |
| **Rules and saving** | "This VM goes to this space", layouts | Everything |
| **VM detectors** | A small adapter per hypervisor | Spaces, overview |
| **Space provider** | Native desktops, then custom layer | Spaces, overview |
| **Input** | Shortcuts, touchpad reading | Spaces, tabs |
| **Rendering** | Thumbnails and animations | Overview, custom layer |
| **Tabs** | Tab bar attached to windows | Itself only |

**Tabs** are the least common part: they must follow each window to the pixel and handle countless exceptions. They would come last, or WindowTabs would be advised alongside.

**Libraries considered:** `windows` for the APIs, `winvd` (the one of VirtualDesktopAccessor) as a reference or dependency, saving in TOML. To stay light: react to events, never poll, and no rendering outside the overview.

## 10. The smallest useful prototype: "VM pass"

**Promise:** make a VM full screen, it gets its own desktop. Swipe to leave it. Leave full screen, everything goes back in place.

**Content**
- an icon near the clock, without a settings window;
- detection of full screen for VirtualBox and VMware, then for the fake VM;
- creation of a desktop with its name, moving the window and closing the desktop cleanly;
- **a single host/VM shortcut**, which must work during the capture;
- a check of the internal interfaces at startup, with a reduced mode.

**Out of scope:** tabs, overview, custom animation, independent screens.

**Order of work**
1. Write the fake VM again in Rust as an automatic test bench.
2. Automate the dedicated desktop with it.
3. Verify with a light Linux VM in VirtualBox, then in VMware.
4. Add the shortcut, the most uncertain part.

**Success criteria**

| Check | Proposed threshold |
|---|---|
| Round trips with a real gesture | 50 out of 50 per hypervisor |
| Keys left pressed | 0 |
| Focus and keyboard given back to the VM | 50 out of 50, without a click |
| Orphan desktop after a crash or closing | 0 |
| Processor at rest | Close to 0 % |
| Memory | Less than 15 MB |

**Stop if** the gesture fails with VirtualBox **and** VMware, or if des-k or AutoSpaces ("full screen only" mode) already gives the same experience with these VMs. **This second trial comes before writing code.**

**15-second demo:** Windows, a swipe, full-screen Ubuntu, a swipe, another VM, a swipe, back to Windows. No key pressed.

## 11. Roadmap

Each step must be useful alone and can be the last one.

| Step | Content | Continue if |
|---|---|---|
| **0. Trial by hand** | VM on its own desktop, real gesture, then des-k and AutoSpaces | A precise annoyance remains to be removed |
| **1. VM pass** | Prototype above | The criteria are met on two hypervisors |
| **2. Reliability** | Remote Desktop, several VMs, VM on two screens, failure log. Hyper-V and Sandbox with the help of testers | An update of Windows goes by without serious damage |
| **Decision** | Continue alone, or offer the VM module to des-k or AutoSpaces (both GPL-3) | A clear reason to stay independent exists |
| **3. Persistent spaces** | Assigned applications and VMs, layouts restored at startup | It is used every day |
| **4. Overview** | Host, VMs and sessions as thumbnails, with keyboard or mouse | It brings more than Win+Tab |
| **5. Independent screens** | Optional custom layer, animated transitions, restoration journal | No window lost during forced stops |
| **6. Tabs** | Tabbed groups, or integration with WindowTabs | Users ask for it |

Steps 3 to 5 would largely redo des-k. They only make sense if the previous decision is to stay independent.

## 12. Assessment by priority

| Priority | Assessment | Reason |
|---|---|---|
| Technical feasibility | **High** | Central mechanism verified on the PC |
| Compatibility between hypervisors | **Likely** | A single old testimony, no hypervisor tested here |
| Native feel | **High** with native desktops | It is the animation of Windows |
| Smooth transitions | **High** natively, **uncertain** with a custom layer | The DisplayLink screen will be demanding |
| Few resources | **High** | Events only; AutoSpaces claims 3 MB |
| Resistance to updates | **Medium** | Internal interfaces unavoidable to arrange VMs |
| Difference from what exists | **Low** for the complete application, **medium** for VMs | des-k covers most of it, except VMs |

## 13. What remains uncertain

- No real hypervisor was tested. It is the first thing to do.
- Whether a VM stays full screen when an internal interface moves it to another desktop was not verified.
- The documentation of VMware KVM and the quoted VMware discussion, known from a search excerpt, could not be read.
- The current prices of Groupy and of the professional licenses of TidyTabs were not noted.
- The features of the competitors come from their pages, not from trials.
