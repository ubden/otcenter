//! `otcenter service …`: the server as a Windows service with an account of its own.

use std::{
    cell::Cell,
    ffi::OsString,
    net::SocketAddr,
    path::{Path, PathBuf},
    sync::Mutex,
    time::Duration,
};

use jiff::ZonedDateTime;
use otc_service::{
    CARDS, Failed, Harm, Held, Plan, SERVER, State, arguments, command, harm, install, is_network,
    keep_for, let_in, make_for, movable_by_others, needs_administrator, option, own_sid, owner,
    remove, service_sid, start, state, stop, warn, warn_about_place,
};
use otc_store::{Db, StoreError, setting};
use tracing_subscriber::{
    EnvFilter,
    fmt::{format::Writer, time::FormatTime},
};

use crate::{
    DataLock,
    logs::DailyLog,
    previous::{check_database, is_copy_of, note_that_it_works},
    serve::{check_address, serve},
};

fn plan(program: &Path, dir: &Path, listen: SocketAddr) -> Plan {
    let mut arguments = vec!["--data".into(), dir.into(), "service".into(), "run".into()];
    arguments.extend(["--listen".into(), listen.to_string().into()]);
    Plan {
        name: SERVER,
        description: "Central management of PLCs, HMI panels, industrial PCs and IoT boards.",
        program: program.into(),
        arguments,
        // Windows makes this account by itself; it has no password and few rights.
        account: Some(format!(r"NT SERVICE\{SERVER}")),
        automatic: true,
        again_after: [5, 30, 120].map(Duration::from_secs).into(),
        access: None,
        // Only going through folders, which every program may. Windows would also let a service
        // act in the name of whoever connects to it, and that leads to all rights.
        privileges: Some(&["SeChangeNotifyPrivilege"]),
    }
}

/// What the installed service was told, such as its data folder.
pub fn installed_option(name: &str) -> Result<Option<OsString>, Failed> {
    Ok(arguments(SERVER)?.and_then(|given| option(&given, name)))
}

/// Everybody can make folders below ProgramData. Whoever has prepared this one would know the
/// passwords in it, so it has to come from the service, from Windows, from an administrator or
/// from the person who installs.
fn check_owners(dir: &Path) -> Result<(), Failed> {
    let known = [
        "S-1-5-32-544".into(),
        "S-1-5-18".into(),
        service_sid(SERVER),
        own_sid()?,
    ];
    let inside = std::fs::read_dir(dir)?.map(|entry| entry.map(|e| e.path()));
    for path in std::iter::once(Ok(dir.to_owned())).chain(inside) {
        let path = path?;
        if known.contains(&owner(&path)?) {
            continue;
        }
        let (at, dir) = (path.display(), dir.display());
        return Err(Failed::new(
            Failed::OTHER,
            format!(
                "{at} başka bir kullanıcıya ait; içindeki parolaları o kişi biliyor olabilir. Veriler sizinse yönetici olarak şunu yazıp yeniden deneyin: icacls \"{dir}\" /setowner *S-1-5-32-544 /T /C. Değilse klasörü başka yere taşıyın."
            ),
            format!(
                "{at} belongs to another user, who may know the passwords in it. If the data is yours, enter this as administrator and try again: icacls \"{dir}\" /setowner *S-1-5-32-544 /T /C. Otherwise move the folder away."
            ),
        ));
    }
    Ok(())
}

/// Paths of Windows mean the same with small and capital letters.
fn lower(path: &Path) -> PathBuf {
    path.to_string_lossy().to_lowercase().into()
}

/// The folders with programs of OTCenter: this one, the installed ones, and the folder in
/// question when there is one in it.
fn programs(folder: &Path) -> Result<Vec<PathBuf>, Failed> {
    let mut list = vec![std::env::current_exe()?, folder.join("otcenter.exe")];
    for name in [SERVER, CARDS] {
        list.extend(command(name)?.map(|(program, _)| program));
    }
    list.retain(|program| program.is_absolute() && program.is_file());
    let folders = list.iter().filter_map(|program| program.parent());
    Ok(folders.map(Into::into).collect())
}

/// What a folder is for, in Turkish and in English.
type Role = [&'static str; 2];
const DATA: Role = ["veri klasörü", "data folder"];
const BACKUPS: Role = ["yedek klasörü", "backup folder"];

/// Refuses a folder that the service must not get rights on. `below_programs`: a folder of its
/// own below the programs of OTCenter is fine.
fn check_place(folder: &Path, role: Role, below_programs: bool) -> Result<(), Failed> {
    let own = programs(folder)?;
    let (at, [ad, name]) = (folder.display(), role);
    let (neden, reason) = match harm(folder, &own) {
        None => return Ok(()),
        Some(Harm::Within(place)) if below_programs && own.contains(&place) => return Ok(()),
        Some(Harm::Disk) => (
            "hizmete bütün diske erişim verilmiş olurdu".into(),
            "the service would get access to the whole disk".into(),
        ),
        // A drive letter that a person has connected. The service does not see it.
        Some(Harm::Network) if role == BACKUPS => {
            return Err(Failed::new(
                Failed::OTHER,
                format!(
                    r"{at} başka bir bilgisayara gidiyor. Ağdaki yedek klasörünü \\sunucu\paylaşım biçiminde yazın."
                ),
                format!(
                    r"{at} leads to another computer. Write a backup folder in the network as \\server\share."
                ),
            ));
        }
        Some(Harm::Network) => (
            "başka bir bilgisayarda".into(),
            "it is on another computer".into(),
        ),
        Some(Harm::Holds(place)) if own.contains(&place) => (
            "OTCenter'ın programları bu klasörün içinde ve hizmet onları değiştirebilirdi".into(),
            "the programs of OTCenter are in it, and the service could change them".into(),
        ),
        Some(Harm::Holds(place)) => (
            format!(
                "hizmete {} içindeki her şeye erişim verilmiş olurdu",
                place.display()
            ),
            format!(
                "the service would get access to everything in {}",
                place.display()
            ),
        ),
        Some(Harm::Within(place)) => (
            format!("{} klasörünün içinde", place.display()),
            format!("it lies in {}", place.display()),
        ),
    };
    Err(Failed::new(
        Failed::OTHER,
        format!("{at} {ad} olamaz: {neden}. Ayrı bir klasör seçin."),
        format!("{at} cannot be the {name}: {reason}. Choose a folder of its own."),
    ))
}

/// The folder loses all its other access rights, so it has to be ours beyond doubt.
fn check_folder(dir: &Path) -> Result<(), Failed> {
    check_place(dir, DATA, true)?;
    let is_ours = || {
        ["otcenter.db", "master.key"]
            .iter()
            .any(|f| dir.join(f).exists())
    };
    let is_empty = || {
        std::fs::read_dir(dir).map_or(true, |mut files| {
            // The lock of a server that never got further.
            files.all(|f| f.is_ok_and(|f| f.file_name() == "otcenter.lock"))
        })
    };
    if is_ours() || is_empty() {
        return Ok(());
    }
    let at = dir.display();
    Err(Failed::new(
        Failed::OTHER,
        format!(
            "{at} içinde başka dosyalar var. Hizmet kurulurken veri klasörüne yalnızca OTCenter ve yöneticiler erişebilir hâle gelir; boş bir klasör seçin."
        ),
        format!(
            "There are other files in {at}. Installing the service leaves the data folder to OTCenter and the administrators only; choose an empty folder."
        ),
    ))
}

/// The backup folder when it is not in the data folder.
fn apart(dir: &Path, storage: &str) -> Option<PathBuf> {
    let at = std::path::absolute(dir.join(storage)).ok()?;
    (!lower(&at).starts_with(lower(dir))).then_some(at)
}

/// The backup folder that was chosen earlier, when it is not in the data folder.
fn chosen_backups(dir: &Path) -> Result<Option<PathBuf>, Failed> {
    let db = dir.join("otcenter.db");
    if !db.exists() {
        return Ok(None);
    }
    let db = Db::open(&db)?;
    // The server finds a database that is up to date already, so its log will not say this.
    if let Some(Err(e)) = db.kept() {
        warn(
            format_args!(
                "Uyarı: Veritabanının biçimi değişti, ama önceki hâlinin kopyası alınamadı: {e}. Önceki sürüm onu artık açamaz."
            ),
            format_args!(
                "Warning: The database has a new format now, but it could not be copied before: {e}. The earlier version cannot open it any more."
            ),
        );
    }
    let chosen: Option<String> = db.run_blocking(|c| setting(c, "storage"))?;
    Ok(chosen.and_then(|storage| apart(dir, &storage)))
}

/// The folders outside the data folder that the service gets rights on. A person may name any
/// harmless one. What the database says counts only at the first installation: later the
/// service itself could have written it there, to be let in somewhere else.
fn outside(dir: &Path, named: Option<PathBuf>, is_known: bool) -> Result<Vec<PathBuf>, Failed> {
    let named = named.map(std::path::absolute).transpose()?;
    // The other computer decides about a network folder.
    let named = named.filter(|at| !is_network(at));
    if let Some(at) = &named {
        check_place(at, BACKUPS, lower(at).starts_with(lower(dir)))?;
    }
    let is_fine = |at: &PathBuf| !is_network(at) && check_place(at, BACKUPS, false).is_ok();
    let chosen = match is_known {
        true => None,
        false => chosen_backups(dir)?.filter(is_fine),
    };
    Ok(named.into_iter().chain(chosen).collect())
}

fn refused(at: &Path, e: std::io::Error) -> Failed {
    let at = at.display();
    Failed::new(
        Failed::OTHER,
        format!("{at} klasörünün erişim hakları ayarlanamadı: {e}"),
        format!("Cannot set the access rights of the folder {at}: {e}"),
    )
}

/// Closes the folder and only then looks whose files are in it: before that somebody could
/// still put one there. A folder that is foreign from the beginning stays as it is.
fn close(
    folder: &Held,
    account: &str,
    look: impl Fn(&Path) -> Result<(), Failed>,
) -> Result<(), Failed> {
    look(folder.path())?;
    let closed = folder.close_for(account);
    closed.map_err(|e| refused(folder.path(), e))?;
    look(folder.path())
}

/// Gives the service its rights on a backup folder.
fn open_up(folder: &Path, data: &Held, account: &str) -> Result<(), Failed> {
    let wrong = |e| refused(folder, e);
    std::fs::create_dir_all(folder).map_err(wrong)?;
    let held = std::fs::canonicalize(folder).and_then(|real| Held::open(&real));
    let held = held.map_err(wrong)?;
    // It has these rights there already.
    if lower(held.path()).starts_with(lower(data.path())) {
        return Ok(());
    }
    // Again: since the first look somebody could have put a link in the way.
    check_place(held.path(), BACKUPS, false)?;
    let_in(held.path(), account).map_err(wrong)
}

/// The database is again as the earlier program has left it, and nobody else gets the data
/// folder while this lives.
struct PutBack {
    /// What the new program has made of the database, if it has changed it.
    raised: Option<PathBuf>,
    _alone: DataLock,
}

/// `None` when there is nothing to go back to.
type WentBack = Result<Option<PutBack>, Failed>;

/// The data folder of a server that was stopped just now. After a crash Windows starts it again
/// up to two minutes later, also when it has worked and was stopped on purpose meanwhile. So it
/// may be there once more. `stop_again` returns whether there was one.
fn take(dir: &Path, stop_again: &impl Fn() -> Result<bool, Failed>) -> Result<DataLock, Failed> {
    for _ in 0..3 {
        match DataLock::take(dir) {
            Err(e) if e.code == Failed::IN_USE => {
                // It may also have ended by itself just now.
                if !stop_again()? {
                    break;
                }
            }
            taken => return taken,
        }
    }
    DataLock::take(dir)
}

/// While the service stands still. Returns the data folder, which nobody else gets as long as
/// that lives, and the way back for the database, for the case that the new program changes it
/// and then fails. Only an earlier program that is `another` one needs that, and only when it
/// works with this folder.
fn settle<Stop: Fn() -> Result<bool, Failed>>(
    dir: &Path,
    backups: Option<PathBuf>,
    is_known: bool,
    is_another: bool,
    stop_again: Stop,
) -> Result<(DataLock, impl FnOnce() -> WentBack + use<Stop>), Failed> {
    let account = service_sid(SERVER);
    let wrong = |e| refused(dir, e);
    make_for(dir, &account).map_err(wrong)?;
    // While it is held nobody can put another folder in its place.
    let held = Held::open(dir).map_err(wrong)?;
    check_place(held.path(), DATA, true)?;
    // A server that somebody has started by hand would lose its folder.
    let alone = take(held.path(), &stop_again)?;
    // Before the database is opened: only a folder that we trust is read.
    close(&held, &account, check_owners)?;
    let open = outside(dir, backups, is_known)?;
    keep_for(held.path(), &account).map_err(wrong)?;
    for folder in open {
        open_up(&folder, &held, &account)?;
    }
    let before = (is_known && is_another).then(|| Db::before(&held.path().join("otcenter.db")));
    let before = before.transpose()?;
    // The folder stays held until then: the new server has worked in it meanwhile.
    let way_back = move || {
        let Some(before) = before else {
            return Ok(None);
        };
        let alone = take(held.path(), &stop_again)?;
        check_database(held.path())?;
        match before.put_back() {
            Ok(raised) => Ok(Some(PutBack {
                raised,
                _alone: alone,
            })),
            Err(StoreError::NotFound(_)) => Err(Failed::new(
                Failed::OTHER,
                "yeni program onu değiştirmeden önce kopyası alınamamış",
                "there is no copy from before the new program has changed it",
            )),
            Err(e) => Err(e.into()),
        }
    };
    Ok((alone, way_back))
}

/// What an installation asks of Windows. Tests stand in for it.
trait Manager {
    /// Returns whether it was running, or on its way.
    fn stop(&self) -> Result<bool, Failed>;
    fn install(&self, plan: &Plan) -> Result<(), Failed>;
    fn start(&self) -> Result<(), Failed>;
    /// It neither runs nor is it on the way to that.
    fn has_ended(&self) -> bool;
}

struct Windows;

impl Manager for Windows {
    fn stop(&self) -> Result<bool, Failed> {
        stop(SERVER)
    }

    fn install(&self, plan: &Plan) -> Result<(), Failed> {
        install(plan)
    }

    fn start(&self) -> Result<(), Failed> {
        start(SERVER).map(drop)
    }

    fn has_ended(&self) -> bool {
        state(SERVER).is_ok_and(|now| !is_up(now))
    }
}

/// One that is just starting runs as well.
fn is_up(state: Option<State>) -> bool {
    !matches!(state, None | Some(State::Stopped(_)))
}

/// Puts `new` in the place of the server that was there. When any step fails the plant is
/// watched as before, whatever was wrong with the new settings. `settle` returns what keeps the
/// data folder closed to every server, and the way back for the database. `was_running` becomes
/// true as well when Windows brings the earlier server up only now, after a crash, and it has to
/// be stopped.
fn exchange<Alone, Back>(
    service: &impl Manager,
    new: &Plan,
    earlier: Option<&Plan>,
    was_running: &Cell<bool>,
    settle: impl FnOnce() -> Result<(Alone, Back), Failed>,
) -> Result<(), Failed>
where
    Back: FnOnce() -> WentBack,
{
    let (mut way_back, mut goes_on) = (None, false);
    let change = || {
        let stop = || {
            let was_up = service.stop()?;
            was_running.set(was_running.get() || was_up);
            Ok(())
        };
        // Before the new settings: the data folder counts as known from then on, so it has to
        // be closed to others. That can take a while, and an earlier server with another folder
        // may be back by then.
        let settled = stop().and_then(|()| settle());
        let settled = settled.and_then(|settled| stop().map(|()| settled));
        // What is stopped from here on is the new one.
        goes_on = was_running.get();
        let (alone, back) = settled?;
        way_back = Some(back);
        // The earlier one that comes up only now does not get the data, and Windows tries it
        // again a little later.
        service.install(new)?;
        drop(alone);
        service.start()
    };
    let Err(e) = change() else {
        return Ok(());
    };
    let is_changed = way_back.is_some();
    // A server that needs long for its start is not stopped just before it is ready.
    if is_changed && !service.has_ended() {
        return Err(e);
    }
    // With the same settings there is nothing to go back to.
    let earlier = earlier.filter(|plan| is_changed && *plan != new);
    let way_back = way_back.filter(|_| earlier.is_some());
    // Windows starts a server that has crashed again after a few seconds. Until the earlier one
    // is registered it finds the data folder locked, and cannot change the database once more.
    let data = match way_back.map_or(Ok(None), |put_back| put_back()) {
        Ok(data) => data,
        // The earlier program could never read the raised database. The new one may still get
        // over what was wrong.
        Err(again) => {
            let (neden, reason) = halves(&again);
            return Err(and(
                &e,
                &format!(
                    "Veritabanı güncellemeden önceki hâline döndürülemedi: {neden}. Önceki program onu açamayacağı için yeni program kurulu kaldı; Windows onu yeniden dener."
                ),
                &format!(
                    "The database could not be put back as it was before the update: {reason}. The earlier program could not open it, so the new one stays installed; Windows tries it again."
                ),
            ));
        }
    };
    let settings = earlier.map_or(Ok(()), |plan| service.install(plan));
    let data = data.and_then(|back| back.raised);
    // Also when Windows did not take all of the settings: they are secondary now.
    let started = match goes_on {
        true => service.start(),
        false => Ok(()),
    };
    let e = match data {
        None => e,
        Some(raised) => {
            let raised = raised.display();
            and(
                &e,
                &format!(
                    "Veritabanı güncellemeden önceki hâline döndü; yeni programın değiştirdiği hâli duruyor: {raised}"
                ),
                &format!(
                    "The database is as it was before the update; the one that the new program has changed is kept: {raised}"
                ),
            )
        }
    };
    let (turkish, english) = match (settings, started) {
        (_, Err(again)) => {
            let (neden, reason) = halves(&again);
            (
                format!("Önceki sunucu da başlatılamadı: {neden}"),
                format!("The earlier server could not be started either: {reason}"),
            )
        }
        (Err(again), Ok(())) => {
            let (neden, reason) = halves(&again);
            (
                format!("Önceki ayarlar tam geri konamadı: {neden}"),
                format!("The earlier settings could not be put back completely: {reason}"),
            )
        }
        (Ok(()), Ok(())) if goes_on => (
            "Sunucu önceki ayarlarıyla yeniden çalışıyor.".into(),
            "The server runs again with its earlier settings.".into(),
        ),
        (Ok(()), Ok(())) if earlier.is_some() => (
            "Hizmetin önceki ayarları geri kondu.".into(),
            "The service has its earlier settings again.".into(),
        ),
        (Ok(()), Ok(())) => return Err(e),
    };
    Err(and(&e, &turkish, &english))
}

/// The Turkish and the English text.
fn halves(e: &Failed) -> (&str, &str) {
    e.text.split_once('\n').unwrap_or((&e.text, &e.text))
}

/// One more sentence in each language. The setup program shows one line of each.
fn and(e: &Failed, turkish: &str, english: &str) -> Failed {
    let ended = |text: &str| format!("{}.", text.trim_end_matches('.'));
    let (first, second) = halves(e);
    Failed::new(
        e.code,
        format!("{} {turkish}", ended(first)),
        format!("{} {english}", ended(second)),
    )
}

/// Refuses what cannot work while the server still runs. Returns the folders outside the data
/// folder that a person has named.
fn check(dir: &Path, listen: SocketAddr, backups: Option<PathBuf>) -> Result<Vec<PathBuf>, Failed> {
    check_address(listen)?;
    check_folder(dir)?;
    outside(dir, backups, true)
}

/// During an update the setup has registered the earlier server where its copy lies
/// (`service hold`), so the way back leads there.
pub fn install_service(
    dir: &Path,
    listen: SocketAddr,
    backups: Option<PathBuf>,
) -> Result<(), Failed> {
    needs_administrator()?;
    let program = std::env::current_exe()?;
    let before = command(SERVER)?;
    for folder in check(dir, listen, backups.clone())? {
        std::fs::create_dir_all(&folder).map_err(|e| refused(&folder, e))?;
    }
    warn_about_place(&program);
    let new = plan(&program, dir, listen);
    // The service has worked in this folder, so it could have written the settings in it.
    let known = before
        .as_ref()
        .and_then(|(_, given)| option(given, "--data"));
    let is_known = known.is_some_and(|at| lower(at.as_ref()) == lower(dir));
    let earlier = before.map(|(at, arguments)| Plan {
        // The setup of the same version was run once more: there is no earlier one.
        program: match is_copy_of(&at, &program) {
            true => program.clone(),
            false => at,
        },
        arguments,
        ..new.clone()
    });
    let is_another = |plan: &Plan| lower(&plan.program) != lower(&program);
    let is_another = earlier.as_ref().is_some_and(is_another);
    let was_running = Cell::new(is_up(state(SERVER)?));
    let stop_again =
        || stop(SERVER).inspect(|was_up| was_running.set(was_running.get() || *was_up));
    exchange(&Windows, &new, earlier.as_ref(), &was_running, || {
        settle(dir, backups, is_known, is_another, stop_again)
    })?;
    // Without this the next update does not trust the program unless it runs at that moment.
    if let Err(e) = note_that_it_works(&program) {
        eprintln!("Uyarı: Programın çalıştığı not edilemedi: {e}");
        eprintln!("Warning: Cannot note that the program works: {e}");
    }
    // Only now: a folder above that was missing has been made, with the rights of its place.
    if let Some(above) = movable_by_others(dir) {
        let above = above.display();
        eprintln!(
            "Uyarı: Yönetici olmayanlar da {above} klasörünün adını değiştirebilir ve yerine, parolalarını bildikleri başka bir veri klasörü koyabilir. Veri klasörü için ProgramData gibi, yalnızca yöneticilerin değiştirebildiği bir yer daha güvenlidir."
        );
        eprintln!(
            "Warning: Not only administrators can rename {above}, and put another data folder in its place whose passwords they know. A place that only administrators can change, such as ProgramData, is safer for the data folder."
        );
    }
    println!("{SERVER} hizmeti kuruldu ve çalışıyor: http://{listen}");
    println!("The service {SERVER} is installed and running: http://{listen}");
    Ok(())
}

pub fn remove_service(dir: &Path) -> Result<(), Failed> {
    let at = dir.display();
    match remove(SERVER)? {
        true => {
            println!("{SERVER} hizmeti kaldırıldı. Veri klasörüne dokunulmadı: {at}");
            println!("The service {SERVER} was removed. The data folder was not touched: {at}");
        }
        false => {
            println!("{SERVER} hizmeti zaten kurulu değildi.");
            println!("The service {SERVER} was not installed.");
        }
    }
    Ok(())
}

pub fn service_status() -> Result<(), Failed> {
    match state(SERVER)? {
        None => Err(Failed::new(
            Failed::NOT_INSTALLED,
            format!("{SERVER} hizmeti kurulu değil."),
            format!("The service {SERVER} is not installed."),
        )),
        Some(State::Running { process }) => {
            println!("{SERVER} çalışıyor (işlem {process}).");
            println!("{SERVER} is running (process {process}).");
            Ok(())
        }
        Some(State::Stopped(code)) => Err(Failed::new(
            Failed::NOT_RUNNING,
            format!("{SERVER} kurulu ama durmuş (son kod {code})."),
            format!("{SERVER} is installed but stopped (last code {code})."),
        )),
        Some(State::Changing) => Err(Failed::new(
            Failed::NOT_RUNNING,
            format!("{SERVER} şu anda başlıyor ya da duruyor."),
            format!("{SERVER} is starting or stopping at the moment."),
        )),
    }
}

/// The time on the clock of this computer, as a person would look for it.
struct Clock;

impl FormatTime for Clock {
    fn format_time(&self, w: &mut Writer<'_>) -> std::fmt::Result {
        write!(
            w,
            "{}",
            ZonedDateTime::now().strftime("%Y-%m-%d %H:%M:%S%.3f")
        )
    }
}

/// Everything that a window would show goes to files.
fn begin_log(dir: &Path) {
    let filter = EnvFilter::try_from_env("OTCENTER_LOG").unwrap_or_else(|_| EnvFilter::new("info"));
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .with_ansi(false)
        .with_timer(Clock)
        .with_writer(Mutex::new(DailyLog::new(dir.join("logs"))))
        .try_init();
    std::panic::set_hook(Box::new(|panic| tracing::error!("{panic}")));
}

/// Started by Windows, never by a person.
pub fn run_service(dir: PathBuf, listen: SocketAddr) -> Result<(), Failed> {
    otc_service::run(SERVER, move |control| {
        begin_log(&dir);
        crate::serve::become_service();
        let runtime = match tokio::runtime::Runtime::new() {
            Ok(runtime) => runtime,
            Err(e) => {
                tracing::error!("{e}");
                return Failed::OTHER;
            }
        };
        let work = serve(dir.clone(), listen, |_| control.ready(), control.stopped());
        let done = runtime.block_on(work);
        // The lock in `done` is held until this is over.
        runtime.shutdown_timeout(Duration::from_secs(3));
        match done {
            Ok(_) => 0,
            Err(e) => {
                tracing::error!("{e}");
                e.code
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, fs};

    use super::*;

    #[test]
    fn the_service_has_an_account_of_its_own_and_comes_back_after_a_crash() {
        let plan = plan(
            Path::new(r"C:\Program Files\OTCenter\otcenter.exe"),
            Path::new(r"C:\ProgramData\OTCenter"),
            ([127, 0, 0, 1], 8470).into(),
        );
        let info = plan.info();
        assert_eq!(info.name, "OTCenter");
        assert_eq!(info.display_name, "OTCenter");
        assert_eq!(info.account_name.unwrap(), r"NT SERVICE\OTCenter");
        assert!(info.account_password.is_none() && plan.automatic);
        let words: Vec<_> = info.launch_arguments.iter().map(|a| a.to_str()).collect();
        let words: Vec<_> = words.into_iter().flatten().collect();
        assert_eq!(
            words,
            [
                "--data",
                r"C:\ProgramData\OTCenter",
                "service",
                "run",
                "--listen",
                "127.0.0.1:8470"
            ]
        );
        let again = plan.failure_actions().actions.unwrap();
        let pauses: Vec<_> = again.iter().map(|a| a.delay.as_secs()).collect();
        assert_eq!(pauses, [5, 30, 120]);
    }

    /// No service holds the data folder.
    fn never() -> Result<bool, Failed> {
        Ok(false)
    }

    #[test]
    fn a_server_that_windows_has_started_once_more_is_stopped_again() {
        let dir = tempfile::tempdir().unwrap();
        let server = RefCell::new(DataLock::take(dir.path()).ok());
        assert!(take(dir.path(), &|| Ok(server.take().is_some())).is_ok());
        // Somebody has started it by hand. Nobody stops that one.
        server.replace(DataLock::take(dir.path()).ok());
        let code = |stop: fn() -> _| take(dir.path(), &stop).err().unwrap().code;
        assert_eq!(code(never), Failed::IN_USE);
        // One that comes back again and again
        assert_eq!(code(|| Ok(true)), Failed::IN_USE);
        assert_eq!(code(|| Err(Failed::other("?"))), Failed::OTHER);
        // One that ends by itself just when it should be stopped
        let ends = || Ok(server.take().is_none());
        assert!(take(dir.path(), &ends).is_ok());
    }

    #[test]
    fn only_a_folder_of_ours_is_locked_up() {
        let e = check_folder(Path::new(r"C:\")).unwrap_err();
        assert!(e.text.contains("the whole disk"), "{e}");
        let dir = tempfile::tempdir().unwrap();
        assert!(check_folder(&dir.path().join("new")).is_ok());
        assert!(check_folder(dir.path()).is_ok());
        fs::write(dir.path().join("otcenter.lock"), "").unwrap();
        assert!(check_folder(dir.path()).is_ok());
        fs::write(dir.path().join("holiday.jpg"), "x").unwrap();
        let e = check_folder(dir.path()).unwrap_err();
        assert!(e.text.contains("There are other files"), "{e}");
        fs::write(dir.path().join("otcenter.db"), "").unwrap();
        assert!(check_folder(dir.path()).is_ok());
    }

    #[test]
    fn data_beside_the_programs_does_not_open_them_to_the_service() {
        let refused = |dir: &Path, why: &str| {
            let e = check_folder(dir).unwrap_err();
            assert!(e.text.contains("cannot be the data folder"), "{e}");
            assert!(e.text.contains(why), "{e}");
        };
        // The server was once started with its data here.
        let dir = tempfile::tempdir().unwrap();
        for name in ["otcenter.exe", "otcenter.db"] {
            fs::write(dir.path().join(name), "").unwrap();
        }
        refused(dir.path(), "the programs of OTCenter are in it");
        assert!(check_folder(&dir.path().join("data")).is_ok());

        let own = std::env::current_exe().unwrap();
        let own = own.parent().unwrap();
        refused(own, "the programs of OTCenter are in it");
        refused(own.parent().unwrap(), "the programs of OTCenter are in it");
        assert!(check_folder(&own.join("data of a test")).is_ok());

        let at = |name: &str| PathBuf::from(std::env::var_os(name).unwrap());
        let windows = at("SystemRoot");
        let everything = format!("everything in {}", windows.display());
        refused(&windows, &everything);
        refused(&windows.join("System32"), "it lies in");
        refused(&at("ProgramFiles").join("Other"), "it lies in");
        refused(&at("ProgramData"), "everything in");
        refused(Path::new(r"\\nas\otcenter"), "on another computer");
        assert!(check_place(&at("ProgramData").join("OTCenter"), DATA, true).is_ok());
    }

    #[test]
    fn an_address_that_the_server_refuses_costs_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let get = |listen: &str| check(dir.path(), listen.parse().unwrap(), None);
        let runtime = tokio::runtime::Runtime::new().unwrap();
        for bad in ["0.0.0.0:8470", "192.168.1.5:8470", "[::]:8470"] {
            let e = get(bad).unwrap_err();
            let served = serve(dir.path().into(), bad.parse().unwrap(), |_| {}, async {});
            assert_eq!(Some(e), runtime.block_on(served).err(), "{bad}");
        }
        assert_eq!(get("127.0.0.1:8470"), Ok(vec![]));
        assert_eq!(get("[::1]:8470"), Ok(vec![]));
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
    }

    #[test]
    fn a_service_that_is_just_starting_runs() {
        assert!(is_up(Some(State::Running { process: 1 })));
        assert!(is_up(Some(State::Changing)));
        assert!(!is_up(Some(State::Stopped(0))));
        assert!(!is_up(None));
    }

    /// Stands in for Windows. The step `bad` fails, but unless `always` only for the new server.
    struct Trial {
        bad: &'static str,
        always: bool,
        /// Instead of ending, the server is still on its way when the patience is over.
        is_slow: bool,
        installed: RefCell<Option<Plan>>,
        runs: Cell<bool>,
        steps: RefCell<Vec<&'static str>>,
    }

    impl Trial {
        fn go(&self, step: &'static str, is_new: bool) -> Result<(), Failed> {
            self.steps.borrow_mut().push(step);
            match (is_new || self.always) && step == self.bad {
                true => Err(Failed::new(Failed::NO_START, "Olmadı", "It failed")),
                false => Ok(()),
            }
        }

        fn has_new(&self) -> bool {
            let installed = self.installed.borrow();
            installed
                .as_ref()
                .is_some_and(|p| p.program == new_plan().program)
        }
    }

    impl Manager for Trial {
        fn stop(&self) -> Result<bool, Failed> {
            // Also when Windows says that it took too long.
            let was_up = self.runs.replace(false);
            self.go("stop", true).map(|()| was_up)
        }

        fn install(&self, plan: &Plan) -> Result<(), Failed> {
            *self.installed.borrow_mut() = Some(plan.clone());
            self.go("install", self.has_new())
        }

        fn start(&self) -> Result<(), Failed> {
            self.go("start", self.has_new())?;
            self.runs.set(true);
            Ok(())
        }

        fn has_ended(&self) -> bool {
            !self.is_slow
        }
    }

    fn new_plan() -> Plan {
        plan(
            Path::new(r"D:\new\otcenter.exe"),
            Path::new(r"D:\new"),
            ([127, 0, 0, 1], 9000).into(),
        )
    }

    fn earlier_plan() -> Plan {
        plan(
            Path::new(r"C:\old\otcenter.exe"),
            Path::new(r"C:\old"),
            ([127, 0, 0, 1], 1).into(),
        )
    }

    /// The database was not changed.
    fn no_way() -> WentBack {
        Ok(None)
    }

    #[test]
    fn whatever_fails_the_earlier_server_goes_on() {
        let new = new_plan();
        let mut earlier = earlier_plan();
        earlier.arguments.push("--backups".into());
        let run = |bad, always, before: Option<&Plan>, was_running| {
            let trial = Trial {
                bad,
                always,
                is_slow: false,
                installed: RefCell::new(before.cloned()),
                runs: Cell::new(was_running),
                steps: RefCell::default(),
            };
            let settle = || trial.go("settle", true).map(|()| ((), no_way));
            let done = exchange(&trial, &new, before, &Cell::new(was_running), settle);
            (done, trial)
        };
        for bad in ["stop", "settle", "install", "start"] {
            let (done, trial) = run(bad, false, Some(&earlier), true);
            let e = done.unwrap_err();
            assert_eq!(e.code, Failed::NO_START);
            assert_eq!(
                e.text,
                "Olmadı. Sunucu önceki ayarlarıyla yeniden çalışıyor.\n\
                 It failed. The server runs again with its earlier settings."
            );
            assert_eq!(trial.installed.borrow().as_ref(), Some(&earlier), "{bad}");
            assert!(trial.runs.get(), "{bad}");

            // What stood still stays so, and settings that nobody has touched need no word.
            let (done, trial) = run(bad, false, Some(&earlier), false);
            let text = done.unwrap_err().text;
            let is_told = text.contains("has its earlier settings again");
            assert_eq!(is_told, matches!(bad, "install" | "start"), "{text}");
            assert_eq!(trial.installed.borrow().as_ref(), Some(&earlier), "{bad}");
            assert!(!trial.runs.get(), "{bad}");

            let (done, trial) = run(bad, false, None, false);
            assert_eq!(done.unwrap_err().text, "Olmadı\nIt failed");
            assert!(!trial.runs.get());
        }

        // Nothing is promised that did not happen.
        let (done, trial) = run("start", true, Some(&earlier), true);
        let text = done.unwrap_err().text;
        assert!(
            text.ends_with("The earlier server could not be started either: It failed"),
            "{text}"
        );
        assert!(!trial.runs.get());
        let (done, trial) = run("install", true, Some(&earlier), true);
        let text = done.unwrap_err().text;
        assert!(
            text.ends_with("could not be put back completely: It failed"),
            "{text}"
        );
        assert!(trial.runs.get(), "the plant is watched all the same");

        let (done, trial) = run("", false, Some(&earlier), true);
        assert_eq!(done, Ok(()));
        assert_eq!(trial.installed.borrow().as_ref(), Some(&new));
        assert!(trial.runs.get());
        assert_eq!(
            *trial.steps.borrow(),
            ["stop", "settle", "stop", "install", "start"]
        );
    }

    /// The setup has put the new program where the earlier one was, and has registered the copy of
    /// that one before.
    #[test]
    fn after_an_update_that_failed_the_copy_stays_registered() {
        let new = new_plan();
        let earlier = Plan {
            program: r"D:\new\previous\otcenter.exe".into(),
            ..new.clone()
        };
        for (bad, was_running) in ["stop", "settle", "install", "start"]
            .into_iter()
            .flat_map(|bad| [(bad, false), (bad, true)])
        {
            let trial = Trial {
                bad,
                always: false,
                is_slow: false,
                installed: RefCell::new(Some(earlier.clone())),
                runs: Cell::new(was_running),
                steps: RefCell::default(),
            };
            let settle = || trial.go("settle", true).map(|()| ((), no_way));
            let was_running_then = Cell::new(was_running);
            let done = exchange(&trial, &new, Some(&earlier), &was_running_then, settle);
            assert_eq!(done.unwrap_err().code, Failed::NO_START);
            assert_eq!(trial.installed.borrow().as_ref(), Some(&earlier), "{bad}");
            assert_eq!(trial.runs.get(), was_running, "{bad}");
        }
    }

    #[test]
    fn a_server_with_the_same_settings_is_only_started_again() {
        let new = new_plan();
        for (is_slow, was_running) in [(false, true), (false, false), (true, true)] {
            let trial = Trial {
                bad: "start",
                always: true,
                is_slow,
                installed: RefCell::new(Some(new.clone())),
                runs: Cell::new(was_running),
                steps: RefCell::default(),
            };
            let settle = || {
                let no_way = || -> WentBack { panic!("this program can read what it has written") };
                Ok(((), no_way))
            };
            exchange(&trial, &new, Some(&new), &Cell::new(was_running), settle).unwrap_err();
            let mut steps = vec!["stop", "stop", "install", "start"];
            // Nobody touches a server that is still starting.
            steps.extend((was_running && !is_slow).then_some("start"));
            assert_eq!(*trial.steps.borrow(), steps);
        }
    }

    #[test]
    fn a_server_that_is_still_starting_is_left_alone() {
        let (new, earlier) = (new_plan(), earlier_plan());
        let trial = Trial {
            bad: "start",
            always: false,
            is_slow: true,
            installed: RefCell::new(Some(earlier.clone())),
            runs: Cell::new(true),
            steps: RefCell::default(),
        };
        let settle = || {
            let no_way = || -> WentBack { panic!("the server works with its data") };
            Ok(((), no_way))
        };
        let e = exchange(&trial, &new, Some(&earlier), &Cell::new(true), settle).unwrap_err();
        assert_eq!(e.text, "Olmadı\nIt failed", "nothing else is promised");
        assert_eq!(*trial.steps.borrow(), ["stop", "stop", "install", "start"]);
        assert_eq!(trial.installed.borrow().as_ref(), Some(&new));
    }

    /// Windows starts it after a crash, although it stood still when all this began.
    #[test]
    fn a_server_that_comes_back_in_the_middle_goes_on_as_well() {
        let (new, earlier) = (new_plan(), earlier_plan());
        // Before the new one is registered it is the earlier one, and after that the new one.
        for (bad, was_running, comes_back, goes_on) in [
            ("settle", false, false, true),
            ("start", false, false, false),
            ("start", true, false, true),
            ("install", false, true, true),
            ("start", false, true, true),
        ] {
            let trial = Trial {
                bad,
                always: false,
                is_slow: false,
                installed: RefCell::new(Some(earlier.clone())),
                runs: Cell::new(was_running),
                steps: RefCell::default(),
            };
            let stopped = Cell::new(was_running);
            let settle = || {
                if bad == "settle" {
                    stopped.set(true);
                }
                trial.go("settle", true)?;
                // With another data folder nothing keeps it from its work.
                trial.runs.set(comes_back);
                let back = || {
                    stopped.set(true);
                    no_way()
                };
                Ok(((), back))
            };
            exchange(&trial, &new, Some(&earlier), &stopped, settle).unwrap_err();
            assert_eq!(trial.runs.get(), goes_on, "{bad}");
            assert_eq!(trial.installed.borrow().as_ref(), Some(&earlier), "{bad}");
        }
    }

    /// Windows could start the earlier one until the new one is registered.
    #[test]
    fn nobody_gets_the_data_before_the_new_server_starts() {
        struct Alone<'a>(&'a Trial);
        impl Drop for Alone<'_> {
            fn drop(&mut self) {
                self.0.steps.borrow_mut().push("free");
            }
        }
        for (bad, steps) in [
            (
                "",
                &["stop", "settle", "stop", "install", "free", "start"][..],
            ),
            (
                "install",
                &[
                    "stop", "settle", "stop", "install", "free", "install", "start",
                ],
            ),
        ] {
            let trial = Trial {
                bad,
                always: false,
                is_slow: false,
                installed: RefCell::new(Some(earlier_plan())),
                runs: Cell::new(true),
                steps: RefCell::default(),
            };
            let settle = || trial.go("settle", true).map(|()| (Alone(&trial), no_way));
            let earlier = Some(earlier_plan());
            let done = exchange(
                &trial,
                &new_plan(),
                earlier.as_ref(),
                &Cell::new(true),
                settle,
            );
            assert_eq!(done.is_ok(), bad.is_empty());
            assert_eq!(*trial.steps.borrow(), steps);
        }
    }

    #[test]
    fn the_earlier_program_gets_its_database_back() {
        let (new, earlier) = (new_plan(), earlier_plan());
        let dir = tempfile::tempdir().unwrap();
        let run = |put_back: &dyn Fn() -> WentBack| {
            let trial = Trial {
                bad: "start",
                always: false,
                is_slow: false,
                installed: RefCell::new(Some(earlier.clone())),
                runs: Cell::new(true),
                steps: RefCell::default(),
            };
            let back = || {
                trial.steps.borrow_mut().push("put back");
                put_back()
            };
            let was_running = Cell::new(true);
            let settle = || Ok(((), back));
            let done = exchange(&trial, &new, Some(&earlier), &was_running, settle);
            let e = done.unwrap_err();
            assert_eq!(e.code, Failed::NO_START);
            (e.text, trial)
        };
        // Before the earlier program can be started by anybody.
        let goes_back = |trial: &Trial| {
            assert_eq!(trial.installed.borrow().as_ref(), Some(&earlier));
            assert!(trial.runs.get());
            let steps = [
                "stop", "stop", "install", "start", "put back", "install", "start",
            ];
            assert_eq!(*trial.steps.borrow(), steps);
        };
        let (text, trial) = run(&|| {
            Ok(Some(PutBack {
                raised: Some(r"D:\new\otcenter.db.v9-1".into()),
                _alone: DataLock::take(dir.path())?,
            }))
        });
        goes_back(&trial);
        assert!(text.contains(r"has changed is kept: D:\new\otcenter.db.v9-1. The server runs"));
        assert!(text.contains(r"hâli duruyor: D:\new\otcenter.db.v9-1. Sunucu"));
        assert!(DataLock::take(dir.path()).is_ok(), "the server needs it");
        let (text, trial) = run(&|| Ok(None));
        goes_back(&trial);
        assert!(!text.contains("database"), "{text}");

        // It could not read the database, so the new program stays: Windows starts it again.
        let (text, trial) = run(&|| Err(Failed::new(1, "yok", "it is gone")));
        assert!(text.contains("before the update: it is gone. The earlier program could not"));
        assert_eq!(trial.installed.borrow().as_ref(), Some(&new));
        let steps = ["stop", "stop", "install", "start", "put back"];
        assert_eq!(*trial.steps.borrow(), steps);
    }

    fn is_administrator() -> bool {
        let is = otc_service::is_administrator();
        if !is {
            eprintln!("not tried: needs administrator rights");
        }
        is
    }

    /// An account of Windows with few rights stands for another person.
    const OTHER: &str = "S-1-5-19";

    fn icacls(path: &Path, what: &[&str]) -> String {
        let done = std::process::Command::new("icacls")
            .arg(path)
            .args(what)
            .output()
            .unwrap();
        assert!(done.status.success());
        String::from_utf8_lossy(&done.stdout).into_owned()
    }

    fn give(path: &Path, sid: &str) {
        icacls(path, &["/setowner", &format!("*{sid}")]);
    }

    #[test]
    fn a_folder_that_somebody_else_has_prepared_is_refused() {
        if !is_administrator() {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("otcenter.db");
        fs::write(&db, "").unwrap();
        check_owners(dir.path()).unwrap();
        let rights = icacls(dir.path(), &[]);
        for path in [dir.path(), &db] {
            give(path, OTHER);
            let e = check_owners(dir.path()).unwrap_err();
            assert!(e.text.contains(&path.display().to_string()), "{e}");
            assert!(e.text.contains("belongs to another user"), "{e}");
            // Also when the service has worked in this folder.
            for is_known in [false, true] {
                let e = settle(dir.path(), None, is_known, false, never);
                let e = e.err().unwrap();
                assert!(e.text.contains("belongs to another user"), "{e}");
            }
            assert_eq!(icacls(dir.path(), &[]), rights, "it stays as it was");
            give(path, "S-1-5-32-544");
        }
        assert!(settle(dir.path(), None, true, false, never).is_ok());
        assert_ne!(icacls(dir.path(), &[]), rights);
    }

    #[test]
    fn the_last_look_at_the_owners_is_at_a_closed_folder() {
        if !is_administrator() {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let held = Held::open(dir.path()).unwrap();
        // The place of the temporary files can have a short name, too.
        let open = icacls(held.path(), &[]);
        let looks = RefCell::new(vec![]);
        close(&held, &service_sid(SERVER), |at| {
            looks.borrow_mut().push(icacls(at, &[]) == open);
            Ok(())
        })
        .unwrap();
        assert_eq!(looks.take(), [true, false]);
        // What came in between the two looks.
        let e = close(&held, &service_sid(SERVER), |at| {
            let file = at.join("master.key");
            match file.exists() {
                true => check_owners(at),
                false => {
                    fs::write(&file, "x").unwrap();
                    give(&file, OTHER);
                    Ok(())
                }
            }
        });
        assert!(e.unwrap_err().text.contains("belongs to another user"));
    }

    #[test]
    fn rights_go_to_the_place_that_was_looked_at() {
        if !is_administrator() {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let at = |name: &str| dir.path().join(name);
        let account = service_sid(SERVER);
        let data = at("data");
        make_for(&data, &account).unwrap();
        let data = Held::open(&data).unwrap();
        let may = |folder: &Path| {
            let list = icacls(folder, &[]);
            list.contains(&account) || list.contains(r"NT SERVICE\OTCenter")
        };
        open_up(&at("Yedek"), &data, &account).unwrap();
        assert!(may(&at("Yedek")));

        // Since the first look somebody has put a link to the programs in the way.
        let programs = at("programs");
        fs::create_dir(&programs).unwrap();
        fs::write(programs.join("otcenter.exe"), "x").unwrap();
        let link = at("link");
        let made = std::process::Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            .args([&link, &programs])
            .output();
        assert!(made.unwrap().status.success());
        let e = open_up(&link, &data, &account).unwrap_err();
        assert!(e.text.contains("cannot be the backup folder"), "{e}");
        assert!(!may(&programs));
        let e = settle(&link, None, true, false, never).err().unwrap();
        assert!(e.text.contains("a link to another place"), "{e}");
        let e = settle(&link.join("."), None, true, false, never).err();
        assert!(e.is_some() && !may(&programs));
    }

    #[test]
    fn only_another_program_needs_the_database_from_before() {
        if !is_administrator() {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("otcenter.db");
        drop(Db::open(&path).unwrap());
        // What a newer program would leave behind.
        let raise = || {
            let db = Db::open_copy(&path).unwrap();
            let version = db.run_blocking(|c| {
                Ok(c.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))?)
            });
            drop(db);
            let version = version.unwrap();
            let mut copy = path.clone().into_os_string();
            copy.push(format!(".v{version}"));
            fs::copy(&path, copy).unwrap();
            let db = Db::open(&path).unwrap();
            db.run_blocking(|c| Ok(c.pragma_update(None, "user_version", version + 1)?))
                .unwrap();
        };
        // The new one may just be starting again, also when it has not raised it yet.
        let (alone, back) = settle(dir.path(), None, true, true, never).unwrap();
        assert!(DataLock::take(dir.path()).is_err(), "nobody gets it");
        drop(alone);
        let back = back().unwrap().unwrap();
        assert!(back.raised.is_none(), "nobody has raised it");
        assert!(DataLock::take(dir.path()).is_err(), "nobody gets it yet");
        drop(back);
        for (is_known, is_another) in [(true, false), (false, true), (true, true)] {
            let (_, back) = settle(dir.path(), None, is_known, is_another, never).unwrap();
            raise();
            let done = back().unwrap();
            assert_eq!(done.is_some(), is_known && is_another);
            if let Some(done) = done {
                assert!(done.raised.as_ref().unwrap().exists());
                assert!(DataLock::take(dir.path()).is_err(), "nobody gets it yet");
                drop(done);
                assert!(Db::open(&path).is_ok());
                return;
            }
            assert!(Db::open(&path).is_err());
            // As it was, for the next round.
            let c = otc_store::Connection::open(&path).unwrap();
            let now = c.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0));
            c.pragma_update(None, "user_version", now.unwrap() - 1)
                .unwrap();
        }
    }

    #[test]
    fn the_database_cannot_open_a_folder_to_the_service_later() {
        let dir = tempfile::tempdir().unwrap();
        let elsewhere = tempfile::tempdir().unwrap();
        let keep = |path: &Path| {
            let db = Db::open(&dir.path().join("otcenter.db")).unwrap();
            let path = path.to_str().unwrap().to_owned();
            db.run_blocking(|c| otc_store::set_setting(c, "storage", &path))
                .unwrap();
        };
        let get =
            |named: Option<&Path>, is_known| outside(dir.path(), named.map(Into::into), is_known);
        let windows = PathBuf::from(std::env::var_os("SystemRoot").unwrap());
        keep(elsewhere.path());
        assert_eq!(get(None, false).unwrap(), [elsewhere.path()]);
        assert!(get(None, true).unwrap().is_empty());
        for bad in [&windows.join("System32"), Path::new(r"C:\")] {
            keep(bad);
            assert!(get(None, false).unwrap().is_empty());
            let e = get(Some(bad), true).unwrap_err();
            assert!(e.text.contains("cannot be the backup folder"), "{e}");
        }
        keep(Path::new(r"\\nas\yedek"));
        assert!(get(None, false).unwrap().is_empty());
        assert!(
            get(Some(Path::new(r"\\nas\yedek")), true)
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            get(Some(elsewhere.path()), true).unwrap(),
            [elsewhere.path()]
        );
    }

    #[test]
    fn a_backup_folder_is_understood_however_it_is_written() {
        let dir = tempfile::tempdir().unwrap();
        let get = |named: &str| outside(dir.path(), Some(named.into()), true);
        let here = std::env::current_dir().unwrap();
        assert_eq!(get("Yedek"), Ok(vec![here.join("Yedek")]));
        assert_eq!(get(r"D:\a\..\Yedek"), Ok(vec![r"D:\Yedek".into()]));
        assert_eq!(get("D:/Yedek"), Ok(vec![r"D:\Yedek".into()]));
        assert_eq!(get("//nas/yedek"), Ok(vec![]));

        let own = std::env::current_exe().unwrap();
        let own = own.parent().unwrap().display();
        for (bad, why) in [
            (format!(r"{own}\Yedek"), format!("it lies in {own}")),
            (
                format!("{own}"),
                "the programs of OTCenter are in it".into(),
            ),
            (r"D:\a\..".into(), "the whole disk".into()),
        ] {
            let e = get(&bad).unwrap_err();
            assert!(e.text.contains(&why), "{e}");
        }
        // Nothing is opened that the service does not have anyway.
        let data = PathBuf::from(format!(r"{own}\data of a test"));
        let backups = data.join("backups");
        let open = outside(&data, Some(backups.clone()), true);
        assert_eq!(open, Ok(vec![backups]));
    }

    #[test]
    fn a_backup_folder_elsewhere_is_found() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(chosen_backups(dir.path()).unwrap(), None);
        let keep = |path: String| {
            let db = Db::open(&dir.path().join("otcenter.db")).unwrap();
            db.run_blocking(|c| otc_store::set_setting(c, "storage", &path))
                .unwrap();
        };
        keep(dir.path().join("backups").to_str().unwrap().into());
        assert_eq!(chosen_backups(dir.path()).unwrap(), None);
        keep(r"D:\Yedek".into());
        let found = chosen_backups(dir.path()).unwrap();
        assert_eq!(found, Some(r"D:\Yedek".into()));
    }
}
