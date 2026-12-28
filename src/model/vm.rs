//! Programs that show another computer in a window: virtual machines and remote sessions.
//!
//! Known by the name of their program only. What runs inside is never looked at.

use super::text;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Guest {
    /// Executable, in lower case.
    program: &'static str,
    /// For the user, and for the Space made for it.
    pub name: &'static str,
    /// Key of [`Guest::release`].
    release: Option<&'static str>,
}

impl Guest {
    /// What gives the keyboard back to Windows, as its vendor documents it. `None`: not known for sure.
    pub fn release(&self) -> Option<&'static str> {
        self.release.map(text::text)
    }
}

const fn guest(program: &'static str, name: &'static str, release: Option<&'static str>) -> Guest {
    Guest { program, name, release }
}

/// None of these was tried with a real virtual machine: see `docs/VIRTUAL-MACHINES.md`.
const KNOWN: [Guest; 10] = [
    guest("virtualboxvm.exe", "VirtualBox", Some("full-screens.release.host-key")),
    guest("vmware.exe", "VMware", Some("full-screens.release.ctrl-alt")),
    guest("vmplayer.exe", "VMware Player", Some("full-screens.release.ctrl-alt")),
    guest("vmware-kvm.exe", "VMware KVM", None),
    guest("vmconnect.exe", "Hyper-V", Some("full-screens.release.ctrl-alt-left")),
    guest("windowssandboxclient.exe", "Windows Sandbox", None),
    guest("windowssandboxremotesession.exe", "Windows Sandbox", None),
    guest("qemu-system-x86_64.exe", "QEMU", Some("full-screens.release.ctrl-alt-g")),
    guest("mstsc.exe", "Remote Desktop", Some("full-screens.release.ctrl-alt-break")),
    guest("msrdc.exe", "Remote Desktop", None),
];

/// What this executable shows, if it is one of them. `path`: with or without its folder.
pub fn of(path: &str) -> Option<&'static Guest> {
    let name = path.rsplit(['\\', '/']).next()?;
    KNOWN.iter().find(|g| g.program.eq_ignore_ascii_case(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_guest_is_known_by_its_program_and_nothing_else() {
        assert_eq!(of(r"C:\Program Files\Oracle\VirtualBox\VirtualBoxVM.exe").map(|g| g.name), Some("VirtualBox"));
        assert_eq!(of("MSTSC.EXE").map(|g| g.name), Some("Remote Desktop"));
        // The manager of VirtualBox is an ordinary application.
        for other in [r"C:\Program Files\Oracle\VirtualBox\VirtualBox.exe", "notvmware.exe", "vmware", ""] {
            assert_eq!(of(other), None, "{other}");
        }
    }

    #[test]
    fn the_list_is_in_lower_case_and_without_twins() {
        for (i, g) in KNOWN.iter().enumerate() {
            assert_eq!(g.program, g.program.to_lowercase());
            assert!(KNOWN[..i].iter().all(|o| o.program != g.program), "{}", g.program);
        }
    }
}
