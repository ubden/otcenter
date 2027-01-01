# encoding: utf-8
# Loads the stored project into a CODESYS controller: a full download of one application, its boot application and the source archive.
# IT CHANGES A MACHINE: every variable except the persistent ones starts from its initial value, and from the next restart of the
# controller on the new program is the one that runs.
#
# It refuses to run without -TriedOnSpare (started without run-codesys.ps1: --tried-on-spare). With it you say that you have tried this
# very line on a spare controller on the bench. The try itself needs it too: until then use the line only there.
#
# Needs   what run-codesys.ps1 needs, compiler and script engine 3.5.10 or later. The application must already be stopped: the script never
#         stops or starts one. A person does that at the machine. An engineer who is online keeps the script out (3.5 SP17 and later).
# Set up  otcenter-bridge tool add "CODESYS load" --for write --minutes 180 -- C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "C:\OTCenter\engineering\codesys\run-codesys.ps1" -Exe "C:\Program Files\CODESYS 3.5.20.0\CODESYS\Common\CODESYS.exe" -ProfileName "CODESYS V3.5 SP20" -Script codesys_load.py "folder={folder}" "address={address}" "confirm={extra}"
#         and, to use it, the same line with -TriedOnSpare at its end, first on the bench.
#         confirm=      the name of the controller as the network scan of CODESYS shows it; write it into the field of the device for {extra}
#         application=  needed if the project has more than one; only this one is loaded
#         gateway=, port=  only if the computer has several gateways, or the port is not 11740
# Exit    0 loaded, and CODESYS calls the running application the same as the project; 3 protected, 4 no answer, 5 sign-in refused, 6 refused
#         or failed for another reason (all four only before the load). After the load began every failure is 1, and its line says how far it came.
#
# Without a window CODESYS answers its own questions "with default values". So everything they would ask is proved first, or the script
# refuses: the controller at the address appears in the network scan with the name of confirm= and with type, id and version of the
# project; the project builds without an error and is not set to simulation; the application in the controller is stopped and nothing is
# forced. A controller which the scan of the gateway does not show, such as one behind a router, is refused.
#
# Between the check that the application is stopped and the load there are some seconds in which somebody could start it. Nobody else may
# work on the controller meanwhile.
#
# Not for controllers with a safety controller: a login can interrupt its connections. The script refuses when a name or an id in the
# project speaks of safety. That can miss, no call tells it for certain. Other applications in the controller are neither deleted nor
# looked at. An archive (.prj, .projectarchive) also installs its libraries and device descriptions on this computer.
#
# Sources https://content.helpme-codesys.com/en/ScriptingEngine/ScriptOnline.html (find_address_by_ip, perform_network_scan, login,
#         OnlineChangeOption, application_state, get_forced_expressions, create_boot_application, source_download, operation_state),
#         .../ScriptDeviceObject.html (get_device_identification, set_gateway_and_address), .../ScriptApplication.html (build, is_uptodate),
#         https://content.helpme-codesys.com/en/CODESYS%20Development%20System/_cds_cmd_login.html, _cds_cmd_load.html, _cds_commandline.html
#
# Not run with the maker's software yet.
import io
import os
import shutil
import sys
import tempfile

# Filled at the first connection, and right before the download: from there on the machine may have been changed.
online_now, sent = [], []
SAFETY = ("safety", "failsafe", "fail-safe", "sicherheit", "sil2", "sil3")


class Stop(Exception):
    def __init__(self, code, text):
        Exception.__init__(self, text)
        self.code = code
        self.text = text


def given():
    """name=value, one in a line of the file which run-codesys.ps1 writes."""
    path = os.environ.get("OTC_VALUES_FILE")
    if path:
        with io.open(path, encoding="utf-8-sig") as lines:
            words = [line for line in lines.read().splitlines() if line.strip()]
    else:
        words = sys.argv[1:]
    if "--tried-on-spare" not in words:
        raise Stop(1, "refused: -TriedOnSpare is missing; add it for a try on a spare controller on the bench, and use the line on a machine only after that; nothing was done")
    values = {}
    for word in words:
        if word == "--tried-on-spare":
            continue
        name, sign, value = word.partition("=")
        if not sign or name not in ("folder", "address", "port", "gateway", "application", "confirm"):
            raise Stop(1, u"wrong use, nothing was done: %s" % word)
        values[name] = value.strip()
    return values


def need(values, name):
    if not values.get(name):
        raise Stop(1, "wrong use, nothing was done: %s= is missing" % name)
    return values[name]


def reason(error):
    """The documentation names no exceptions for these cases, so the words of the message decide; a miss ends as 1."""
    text = u"%s" % (error,)
    small = text.lower()
    code = 1
    if "timeout" in small or "timed out" in small or "no device" in small:
        code = 4 if online_now else 1
    elif "encrypt" in small or "password" in small or "credential" in small or "access denied" in small \
            or "logon" in small or "not authorized" in small:
        code = 5 if online_now else 3
    return code, text


def finish(code, text):
    """run-codesys.ps1 reads the file: the exit code of the development system says nothing when it ends before the script."""
    path = os.environ.get("OTC_RESULT_FILE")
    if path:
        with io.open(path, "w", encoding="utf-8") as result:
            result.write(u"%d\n%s\n" % (code, u" ".join((u"%s" % (text,)).split())))
    if os.environ.get("OTC_HOST") == "shell":
        sys.exit(code)
    system.exit(code)


def project_in(folder, temp):
    found = [n for n in os.listdir(folder) if n.lower().endswith((".project", ".projectarchive", ".prj"))]
    if len(found) != 1:
        raise Stop(1, "nothing was sent, the folder must hold exactly one project, it holds %d" % len(found))
    copy = os.path.join(temp, found[0])
    shutil.copyfile(os.path.join(folder, found[0]), copy)
    if copy.lower().endswith(".project"):
        project = projects.open(copy)
    else:
        inner = os.path.join(temp, "inner")
        os.mkdir(inner)
        project = projects.open_archive(copy, inner + os.sep, True)
    if project is None:
        raise Stop(1, u"nothing was sent, %s was not opened" % found[0])
    return project


def refuse_safety(project):
    for thing in project.get_children(True):
        words = thing.get_name()
        if getattr(thing, "is_device", False):
            words = u"%s %s" % (words, thing.get_device_identification().id)
        if any(word in words.lower() for word in SAFETY):
            raise Stop(1, u"refused, nothing was sent: the project speaks of safety: %s" % words)


def application_of(project, name):
    found = [o for o in project.get_children(True) if getattr(o, "is_application", False)]
    if name:
        found = [o for o in found if o.get_name() == name]
    if len(found) != 1:
        raise Stop(1, u"nothing was sent, the project has %d applications%s; application= must name exactly one"
                   % (len(found), u" named " + name if name else u""))
    return found[0]


def device_above(thing):
    while thing is not None and not thing.is_root:
        if getattr(thing, "is_device", False):
            return thing
        thing = thing.parent
    raise Stop(1, "nothing was sent, the project has no device above its application")


def gateway_of(values):
    known = list(online.gateways)
    if values.get("gateway"):
        known = [g for g in known if g.name == values["gateway"]]
    if len(known) != 1:
        raise Stop(1, "nothing was sent, %d gateways fit; give gateway=" % len(known))
    return known[0]


def prove_controller(device, values):
    """The controller that answers at the address must be the named one and of the type of the project. Then exactly this one is set."""
    from System.Net import IPAddress
    confirm = need(values, "confirm")
    try:
        ip = IPAddress.Parse(need(values, "address"))
        port = int(values.get("port") or 11740)
    except Stop:
        raise
    except Exception:
        raise Stop(1, "wrong use, nothing was done: address= must be an IP address and port= a number")
    gateway = gateway_of(values)
    online_now.append(True)
    address = gateway.find_address_by_ip(ip, port)
    found = [d for d in gateway.perform_network_scan() if address and d.address == address]
    if len(found) != 1:
        raise Stop(1, u"refused, nothing was sent: the network scan shows %d controllers for %s, so nobody can tell which one it is"
                   % (len(found), ip))
    if found[0].device_name != confirm:
        raise Stop(1, u"refused, nothing was sent: the controller at %s is named %s, not %s" % (ip, found[0].device_name, confirm))
    there, here = found[0].device_id, device.get_device_identification()
    if (there.type, there.id, there.version) != (here.type, here.id, here.version):
        raise Stop(1, u"refused, nothing was sent: the controller is %s %s version %s, the project is for %s %s version %s"
                   % (there.type, there.id, there.version, here.type, here.id, here.version))
    device.set_gateway_and_address(gateway, address)
    if device.get_address() != address:
        raise Stop(1, "refused, nothing was sent: the address was not taken over into the project")
    if device.get_simulation_mode():
        raise Stop(1, "refused, nothing was sent: the project is set to simulation")


def prove_build(application):
    application.build()
    texts = []
    for category in system.get_message_categories(True):
        for severity in (Severity.FatalError, Severity.Error):
            texts.extend(u"%s" % m.text for m in system.get_message_objects(category, severity))
    if texts:
        raise Stop(1, u"nothing was sent, the project has %d errors, the first: %s" % (len(texts), texts[0]))


def prove_stopped(application):
    """Keep: "Do not online update. Do not download. Keep as it is." Anything but a clear answer refuses."""
    with online.create_online_application(application) as running:
        running.login(OnlineChangeOption.Keep, False)
        try:
            if not running.is_logged_in:
                raise Stop(1, "refused, nothing was sent: no login without a change was possible, so the state of the application is not known")
            state = running.application_state
            if state != ApplicationState.stop:
                raise Stop(1, u"refused, nothing was sent: the application must be stopped by a person at the machine, it is: %s" % state)
            if list(running.get_forced_expressions()):
                raise Stop(1, "refused, nothing was sent: the application has forced values")
        finally:
            running.logout()


def boot_is_valid(running, flag):
    """create_boot_application tells nothing. bootproject_valid: "bootproject matched to running application in RAM"."""
    from System import Convert
    for _ in range(10):
        if Convert.ToInt64(running.operation_state) & flag:
            return True
        system.delay(1000)
    return False


def load(values, temp):
    from System import Convert
    need(values, "confirm")
    valid = Convert.ToInt64(OperatingState.bootproject_valid)  # here, so that a missing name fails before anything is sent
    project = project_in(need(values, "folder"), temp)
    refuse_safety(project)
    application = application_of(project, values.get("application"))
    device = device_above(application)
    prove_build(application)
    if os.environ.get("OTC_USER"):
        online.set_default_credentials(os.environ["OTC_USER"], os.environ.get("OTC_PASSWORD") or "")
    prove_controller(device, values)
    prove_stopped(application)
    step = "the load was begun and failed, look at the controller"
    with online.create_online_application(application) as running:
        try:
            sent.append(True)
            # Never: "a full download is forced". False: applications which the project does not know are not deleted.
            running.login(OnlineChangeOption.Never, False)
            if not running.is_logged_in:
                raise Stop(1, "there was no login")
            if not application.is_uptodate:
                raise Stop(1, "the controller holds another program than the project")
            step = "the program was loaded, but not its boot application: after a restart the controller may run the old one"
            running.create_boot_application()
            if not boot_is_valid(running, valid):
                raise Stop(1, "CODESYS does not call the boot application valid")
            step = "the program and its boot application were loaded, but not the source archive"
            running.source_download()
            step = "everything was loaded, but the state afterwards is not the expected one, look at the controller"
            state = running.application_state
            if state != ApplicationState.stop:
                raise Stop(1, u"the application is not stopped: %s" % state)
        except:  # noqa: E722  exceptions of .NET need not derive from Exception here
            failure = sys.exc_info()[1]
            raise Stop(1, u"%s: %s" % (step, getattr(failure, "text", None) or failure))
        finally:
            try:
                running.logout()
            except Exception:
                # It must not hide how the load ended.
                pass
    return u"%s loaded with boot application and source archive, the same as the project; it is stopped, start it at the machine" \
        % application.get_name()


def work():
    values = given()
    if not os.path.isdir(need(values, "folder")):
        raise Stop(1, "nothing was done, the folder does not exist")
    temp = tempfile.mkdtemp(prefix="otc-")
    try:
        return load(values, temp)
    finally:
        try:
            if projects.primary:
                projects.primary.close()
        except Exception:
            # The copy goes away; it must not hide how the load ended.
            pass
        shutil.rmtree(temp, True)


code, text = 0, u""
try:
    text = work()
except Stop:
    stop = sys.exc_info()[1]
    code, text = stop.code, stop.text
except:  # noqa: E722
    code, text = reason(sys.exc_info()[1])
    if not sent:
        text += u"; nothing was sent"
if code and sent:
    code = 1
elif code == 1:
    code = 6
finish(code, text)
