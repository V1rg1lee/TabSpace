//! Bureaux virtuels de Windows.
//!
//! **Tout s'exécute dans un processus auxiliaire de courte durée** ([`Helper`]) : ces interfaces
//! dépendent de l'Explorateur et peuvent faire tomber le programme qui les appelle. Constaté lors
//! d'un redémarrage de l'Explorateur : ni les onglets ni la récupération ne doivent en dépendre.
//!
//! La lecture passe par `IVirtualDesktopManager`, documentée. Déplacer la fenêtre d'un autre
//! programme et créer un bureau exigent des interfaces **internes non documentées** : elles sont
//! isolées dans [`Internal`], contrôlées à l'ouverture, et leur absence ne retire que ces deux fonctions.

use crate::platform::window::Win;
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use std::{env, ffi::c_void, ptr, thread};
use windows_sys::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, CLSCTX_LOCAL_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
};
use windows_sys::core::GUID;

type Raw = *mut c_void;

const MANAGER_CLSID: GUID = GUID::from_u128(0xaa509086_5ca9_4c25_8f95_589d3c07b48a);
const MANAGER_IID: GUID = GUID::from_u128(0xa5cd92ff_29be_454c_8d04_d82879fb3f1b);
const SHELL_CLSID: GUID = GUID::from_u128(0xc2f03a33_21f5_47fa_b4bb_156362a2f239);
const PROVIDER_IID: GUID = GUID::from_u128(0x6d5140c1_7436_11ce_8034_00aa006009fa);
const INTERNAL_SERVICE: GUID = GUID::from_u128(0xc5e0cdca_7b6e_41b2_9fc4_d93975cc467b);
/// Version 24H2 et suivantes (26100+). Windows change cet identifiant quand la table change.
const INTERNAL_IID: GUID = GUID::from_u128(0x53f5ca0b_158f_4124_900c_057158060b27);
const VIEWS_IID: GUID = GUID::from_u128(0x1841c6d7_4f9d_42c0_af41_8747538f10e5);

const fn to_u128(g: &GUID) -> u128 {
    (g.data1 as u128) << 96 | (g.data2 as u128) << 80 | (g.data3 as u128) << 64 | u64::from_be_bytes(g.data4) as u128
}

/// Pointeur COM possédé, relâché à la destruction.
#[derive(Debug)]
struct Com(Raw);

impl Drop for Com {
    fn drop(&mut self) {
        // SAFETY: `Release` est à l'indice 2 de toute interface COM ; la référence nous appartient.
        unsafe { self.slot::<unsafe extern "system" fn(Raw) -> u32>(2)(self.0) };
    }
}

impl Com {
    /// # Safety
    /// `F` doit être la signature exacte de la méthode à l'indice `i`.
    unsafe fn slot<F: Copy>(&self, i: usize) -> F {
        // SAFETY: un objet COM commence par un pointeur vers sa table de méthodes ;
        // l'appelant garantit l'indice et la signature.
        unsafe { (*self.0.cast::<*const *const c_void>()).add(i).cast::<F>().read() }
    }
    fn create(clsid: &GUID, ctx: u32, iid: &GUID) -> Option<Self> {
        let mut p = ptr::null_mut();
        // SAFETY: pointeurs valides ; `p` n'est utilisé qu'en cas de succès.
        let hr = unsafe { CoCreateInstance(clsid, ptr::null_mut(), ctx, iid, &mut p) };
        (hr >= 0 && !p.is_null()).then_some(Self(p))
    }
    fn service(&self, service: &GUID, iid: &GUID) -> Option<Self> {
        type Query = unsafe extern "system" fn(Raw, *const GUID, *const GUID, *mut Raw) -> i32;
        let mut p = ptr::null_mut();
        // SAFETY: `self` est un IServiceProvider, dont QueryService est à l'indice 3.
        let hr = unsafe { self.slot::<Query>(3)(self.0, service, iid, &mut p) };
        (hr >= 0 && !p.is_null()).then_some(Self(p))
    }
    /// Appelle une méthode `(this, out objet)`.
    ///
    /// # Safety
    /// La méthode `i` doit avoir cette signature.
    unsafe fn object(&self, i: usize) -> Option<Self> {
        let mut p = ptr::null_mut();
        // SAFETY: garanti par l'appelant.
        let hr = unsafe { self.slot::<unsafe extern "system" fn(Raw, *mut Raw) -> i32>(i)(self.0, &mut p) };
        (hr >= 0 && !p.is_null()).then_some(Self(p))
    }
}

/// Interfaces internes de l'Explorateur, version 24H2+.
#[derive(Debug)]
struct Internal {
    manager: Com,
    views: Com,
}

type TwoObjects = unsafe extern "system" fn(Raw, Raw, Raw) -> i32;

impl Internal {
    fn open() -> Option<Self> {
        let shell = Com::create(&SHELL_CLSID, CLSCTX_LOCAL_SERVER, &PROVIDER_IID)?;
        let it = Self {
            manager: shell.service(&INTERNAL_SERVICE, &INTERNAL_IID)?,
            views: shell.service(&VIEWS_IID, &VIEWS_IID)?,
        };
        (1..=256).contains(&it.count()?).then_some(it)
    }
    fn count(&self) -> Option<u32> {
        let mut n = 0u32;
        // SAFETY: indice 3 = GetCount(this, out).
        let hr =
            unsafe { self.manager.slot::<unsafe extern "system" fn(Raw, *mut u32) -> i32>(3)(self.manager.0, &mut n) };
        (hr >= 0).then_some(n)
    }
    fn id(desktop: &Com) -> Option<u128> {
        let mut g = GUID::from_u128(0);
        // SAFETY: indice 4 = GetId(this, out GUID) de IVirtualDesktop.
        let hr = unsafe { desktop.slot::<unsafe extern "system" fn(Raw, *mut GUID) -> i32>(4)(desktop.0, &mut g) };
        (hr >= 0).then(|| to_u128(&g))
    }
    fn find(&self, id: u128) -> Option<Com> {
        let g = GUID::from_u128(id);
        let mut p = ptr::null_mut();
        type Find = unsafe extern "system" fn(Raw, *const GUID, *mut Raw) -> i32;
        // SAFETY: indice 14 = FindDesktop(this, in GUID, out bureau).
        let hr = unsafe { self.manager.slot::<Find>(14)(self.manager.0, &g, &mut p) };
        (hr >= 0 && !p.is_null()).then_some(Com(p))
    }
    fn view(&self, w: Win) -> Option<Com> {
        let mut p = ptr::null_mut();
        type View = unsafe extern "system" fn(Raw, Raw, *mut Raw) -> i32;
        // SAFETY: indice 6 = GetViewForHwnd(this, hwnd, out vue) de IApplicationViewCollection.
        let hr = unsafe { self.views.slot::<View>(6)(self.views.0, w.hwnd(), &mut p) };
        (hr >= 0 && !p.is_null()).then_some(Com(p))
    }
}

/// Accès aux bureaux virtuels, avec ou sans les interfaces internes.
#[derive(Debug)]
pub struct Spaces {
    documented: Option<Com>,
    internal: Option<Internal>,
}

impl Spaces {
    /// Ouvre ce qui est disponible sur cette version de Windows.
    pub fn open() -> Self {
        // SAFETY: initialise COM sur ce fil ; un second appel est sans danger.
        unsafe { CoInitializeEx(ptr::null(), COINIT_APARTMENTTHREADED as u32) };
        let internal = if std::env::var_os("TABSPACE_SANS_INTERNE").is_some() { None } else { Internal::open() };
        Self { documented: Com::create(&MANAGER_CLSID, CLSCTX_INPROC_SERVER, &MANAGER_IID), internal }
    }
    /// Vrai si les fonctions non documentées répondent.
    pub fn can_move(&self) -> bool {
        self.internal.is_some()
    }
    /// Bureau d'une fenêtre (API documentée), 0 si inconnu.
    pub fn desktop_of(&self, w: Win) -> u128 {
        let mut g = GUID::from_u128(0);
        if let Some(m) = &self.documented {
            type GetId = unsafe extern "system" fn(Raw, Raw, *mut GUID) -> i32;
            // SAFETY: indice 4 = GetWindowDesktopId(this, hwnd, out GUID).
            unsafe { m.slot::<GetId>(4)(m.0, w.hwnd(), &mut g) };
        }
        to_u128(&g)
    }
    /// Nombre de bureaux (interface interne).
    pub fn count(&self) -> Option<u32> {
        self.internal.as_ref()?.count()
    }
    /// Bureau affiché (interface interne).
    pub fn current(&self) -> Option<u128> {
        // SAFETY: indice 6 = GetCurrentDesktop(this, out bureau).
        Internal::id(&unsafe { self.internal.as_ref()?.manager.object(6) }?)
    }
    /// Crée un bureau sans y aller (interface interne).
    pub fn create(&self) -> Option<u128> {
        // SAFETY: indice 11 = CreateDesktop(this, out bureau).
        Internal::id(&unsafe { self.internal.as_ref()?.manager.object(11) }?)
    }
    /// Déplace la fenêtre d'un autre programme vers un bureau (interface interne).
    pub fn move_window(&self, w: Win, desktop: u128) -> bool {
        let Some(i) = &self.internal else { return false };
        let (Some(v), Some(d)) = (i.view(w), i.find(desktop)) else { return false };
        // SAFETY: indice 4 = MoveViewToDesktop(this, vue, bureau).
        unsafe { i.manager.slot::<TwoObjects>(4)(i.manager.0, v.0, d.0) >= 0 }
    }
    /// Supprime un bureau ; Windows ramène ses fenêtres éventuelles sur `fallback`.
    pub fn remove(&self, desktop: u128, fallback: u128) -> bool {
        let Some(i) = &self.internal else { return false };
        if desktop == fallback {
            return false;
        }
        let (Some(d), Some(f)) = (i.find(desktop), i.find(fallback)) else { return false };
        // SAFETY: indice 13 = RemoveDesktop(this, bureau, repli).
        unsafe { i.manager.slot::<TwoObjects>(13)(i.manager.0, d.0, f.0) >= 0 }
    }
}

/// Nouveau bureau et bureau d'origine de chaque fenêtre, dans l'ordre demandé.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prepared {
    pub desktop: u128,
    pub origins: Vec<u128>,
}

/// Demandes adressées au processus auxiliaire. `None` ou faux : échec, plantage ou délai dépassé.
#[derive(Debug, Clone, Copy)]
pub struct Helper;

impl Helper {
    /// Argument qui lance l'auxiliaire.
    pub const ARG: &str = "--bureaux";
    /// Bien au-delà des 50 ms habituelles, sans figer l'interface si l'Explorateur ne répond pas.
    const LIMIT: Duration = Duration::from_millis(2500);

    /// Lance l'auxiliaire. Renvoie sa réussite et ce qu'il a eu le temps d'écrire.
    fn run(args: &[String]) -> Option<(bool, String)> {
        const NO_WINDOW: u32 = 0x0800_0000;
        let mut child = Command::new(env::current_exe().ok()?)
            .arg(Self::ARG)
            .args(args)
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .creation_flags(NO_WINDOW)
            .spawn()
            .ok()?;
        let began = Instant::now();
        while child.try_wait().ok()?.is_none() {
            if began.elapsed() > Self::LIMIT {
                // Notre propre processus auxiliaire, sans rien à perdre.
                let _ = child.kill();
                break;
            }
            thread::sleep(Duration::from_millis(5));
        }
        let out = child.wait_with_output().ok()?;
        Some((out.status.success(), String::from_utf8(out.stdout).ok()?))
    }
    fn done(args: &[String]) -> bool {
        Self::run(args).is_some_and(|r| r.0)
    }
    /// Crée un bureau et relève celui de chaque fenêtre, sans rien déplacer.
    pub fn prepare(wins: &[Win]) -> Option<Prepared> {
        let mut args = vec!["creer".to_owned()];
        args.extend(wins.iter().map(|w| w.0.to_string()));
        let (ok, text) = Self::run(&args)?;
        let ids: Vec<u128> =
            text.split_whitespace().map(|s| u128::from_str_radix(s, 16)).collect::<Result<_, _>>().ok()?;
        let (&desktop, origins) = ids.split_first()?;
        if ok && origins.len() == wins.len() {
            return Some(Prepared { desktop, origins: origins.to_vec() });
        }
        // Mort après avoir créé le bureau : sans ce ménage, il resterait vide et sans propriétaire.
        Self::remove(&[desktop], 0);
        None
    }
    /// Déplace des fenêtres, chacune vers le bureau indiqué.
    pub fn send(moves: &[(Win, u128)]) -> bool {
        let mut args = vec!["deplacer".to_owned()];
        args.extend(moves.iter().map(|(w, d)| format!("{}:{d:x}", w.0)));
        Self::done(&args)
    }
    /// Supprime des bureaux créés par le prototype.
    pub fn remove(desktops: &[u128], fallback: u128) -> bool {
        let mut args = vec!["retirer".to_owned(), format!("{fallback:x}")];
        args.extend(desktops.iter().map(|d| format!("{d:x}")));
        Self::done(&args)
    }
}

/// Corps du processus auxiliaire. Renvoie faux en cas d'échec.
pub fn serve(args: &[String]) -> bool {
    match env::var("TABSPACE_PANNE").as_deref() {
        Ok("plantage") => std::process::abort(),
        Ok("blocage") => thread::sleep(Duration::from_secs(20)),
        _ => {}
    }
    let hex = |s: &str| u128::from_str_radix(s, 16).ok();
    let sp = Spaces::open();
    let Some((verb, rest)) = args.split_first().filter(|_| sp.can_move()) else { return false };
    match verb.as_str() {
        "creer" => {
            let wins: Vec<Win> = rest.iter().filter_map(|s| s.parse().ok()).map(Win).collect();
            let origins: Vec<String> = wins.iter().map(|&w| format!("{:x}", sp.desktop_of(w))).collect();
            let Some(id) = sp.create() else { return false };
            println!("{id:x} {}", origins.join(" "));
            if env::var("TABSPACE_PANNE").as_deref() == Ok("apres-creation") {
                std::process::abort();
            }
            true
        }
        "deplacer" => rest.iter().all(|s| {
            s.split_once(':').and_then(|(w, d)| Some(sp.move_window(Win(w.parse().ok()?), hex(d)?))).unwrap_or(false)
        }),
        "retirer" => {
            let mut ids = rest.iter().filter_map(|s| hex(s));
            let home = ids.next().filter(|&d| d != 0).or_else(|| sp.current());
            home.is_some_and(|home| ids.filter(|&d| !sp.remove(d, home)).count() == 0)
        }
        _ => false,
    }
}
