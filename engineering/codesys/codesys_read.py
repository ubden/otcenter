# encoding: utf-8
# Fetches the source archive that is stored in a CODESYS controller, or turns CODESYS projects into text. It never writes to a device.
#
# Needs   what run-codesys.ps1 needs; that script starts this one inside the development system. Only a controller to which somebody has
#         sent the source archive has one ("Source download"). IT NEED NOT BELONG TO THE RUNNING PROGRAM: the archive is what was sent
#         last, and nothing here compares the two.
# Set up  otcenter-bridge tool add "CODESYS source" --for read --minutes 60 -- C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "C:\OTCenter\engineering\codesys\run-codesys.ps1" -Exe "C:\Program Files\CODESYS 3.5.20.0\CODESYS\Common\CODESYS.exe" -ProfileName "CODESYS V3.5 SP20" -Script codesys_read.py action=source open=yes "project=D:\Projects\{extra}.project" "address={address}" "folder={folder}"
#         otcenter-bridge tool add "CODESYS export" --for export --minutes 60 -- C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "C:\OTCenter\engineering\codesys\run-codesys.ps1" -Exe "C:\Program Files\CODESYS 3.5.20.0\CODESYS\Common\CODESYS.exe" -ProfileName "CODESYS V3.5 SP20" -Script codesys_read.py action=export "project={project}" "folder={folder}"
#         project=  source: any project with the right controller in it, needed to tell the type; it is only copied
#         device=   source, instead of project=: <type>,<id>,<version> of the controller
#         open=yes  source: also turns the archive into text; when that fails, the archive alone is left and the last line says so
#         application=, gateway=, port=  only if the project has several applications, the computer several gateways, or the port is not 11740
# Leaves  source: Archive.prj, with open=yes also Archive.export and Archive.xml
#         export: for each .project, .projectarchive and .prj one .export (the format of CODESYS) and one .xml (PLCopen; objects that this
#         format cannot hold are missing there)
# Exit    0 done, 3 protected, 4 no answer, 5 sign-in refused, 1 every other failure. The documentation names no exceptions for 3, 4 and 5,
#         so the words of the message decide; a miss ends as 1.
#
# Opening an archive takes only its compile information; versions before the parameter existed also install its libraries and device
# descriptions on this computer. A controller with encrypted communication may first need a person who trusts its certificate in the window.
#
# Sources https://content.helpme-codesys.com/en/ScriptingEngine/ScriptProjects.html (open, open_archive, create),
#         .../ScriptProject.html (export_native, export_xml), .../ScriptDeviceObject.html (set_gateway_and_ip_address),
#         .../ScriptOnline.html (gateways, set_default_credentials, connect, upload_source), .../ScriptSystem.html (exit)
#
# Not run with the maker's software yet.
import io
import os
import shutil
import sys
import tempfile

# What the words "password" and "encrypted" speak of: the project, or from the first connection on the controller.
online_now = []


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
    values = {}
    for word in words:
        name, sign, value = word.partition("=")
        if not sign or name not in ("action", "folder", "project", "device", "address", "port", "gateway", "application", "open"):
            raise Stop(1, u"wrong use: %s" % word)
        values[name] = value.strip()
    return values


def need(values, name):
    if not values.get(name):
        raise Stop(1, "wrong use: %s= is missing" % name)
    return values[name]


def reason(error):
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


def copy_of(path, folder):
    """The project of the owner stays untouched: opening one leaves files beside it."""
    if not os.path.isfile(path):
        raise Stop(1, u"there is no file %s" % path)
    copy = os.path.join(folder, os.path.basename(path))
    shutil.copyfile(path, copy)
    return copy


def open_project(path, folder):
    """`folder` is an empty one of our own."""
    copy = copy_of(path, folder)
    if path.lower().endswith((".projectarchive", ".prj")):
        inner = os.path.join(folder, "inner")
        os.mkdir(inner)
        try:
            project = projects.open_archive(copy, inner + os.sep, True, categories_to_extract=[ArchiveCategories.compileinfo])
        except TypeError:
            # Older versions do not know this parameter.
            project = projects.open_archive(copy, inner + os.sep, True)
    else:
        project = projects.open(copy)
    if project is None:
        raise Stop(1, u"%s was not opened" % os.path.basename(path))
    return project


def application_of(project, name):
    if not name:
        if project.active_application is None:
            raise Stop(1, "the project has no active application; give application=")
        return project.active_application
    found = [o for o in project.find(name, True) if getattr(o, "is_application", False)]
    if len(found) != 1:
        raise Stop(1, u"the project has %d applications named %s" % (len(found), name))
    return found[0]


def device_above(thing):
    while thing is not None and not thing.is_root:
        if getattr(thing, "is_device", False):
            return thing
        thing = thing.parent
    raise Stop(1, "the project has no device above its application")


def point(device, values):
    """Sets the address, in the opened copy only."""
    from System.Net import IPAddress
    try:
        ip = IPAddress.Parse(need(values, "address"))
        port = int(values.get("port") or 11740)
    except Stop:
        raise
    except Exception:
        raise Stop(1, "wrong use: address= must be an IP address and port= a number")
    gateway = values.get("gateway")
    if not gateway:
        known = list(online.gateways)
        if len(known) != 1:
            raise Stop(1, "this computer has %d gateways; give gateway=" % len(known))
        gateway = str(known[0].guid)
    device.set_gateway_and_ip_address(gateway, ip, port)
    if device.get_simulation_mode():
        raise Stop(1, "the project is set to simulation, so no controller would be read")


def filled(path, what):
    if not os.path.isfile(path) or os.path.getsize(path) == 0:
        raise Stop(1, "%s was not written" % what)


def export(project, target):
    """Both open formats of everything in the project; `target` is a path without ending."""
    things = list(project.get_children(False))
    if not things:
        raise Stop(1, "the project is empty")
    project.export_native(things, target + ".export", recursive=True)
    filled(target + ".export", "the native export")
    project.export_xml(objects=things, path=target + ".xml", recursive=True, export_folder_structure=True, declarations_as_plaintext=True)
    filled(target + ".xml", "the PLCopen XML")


def do_source(values, temp):
    folder, address = need(values, "folder"), need(values, "address")
    first = os.path.join(temp, "first")
    os.mkdir(first)
    if values.get("project"):
        project = open_project(values["project"], first)
        device = device_above(application_of(project, values.get("application")))
    else:
        parts = [p.strip() for p in need(values, "device").split(",")]
        if len(parts) != 3 or not parts[0].isdigit():
            raise Stop(1, "wrong use: device= must be <type>,<id>,<version>")
        project = projects.create(os.path.join(first, "empty.project"))
        project.add("Device", int(parts[0]), parts[1], parts[2])
        device = project.find("Device", True)[0]
    point(device, values)
    online_now.append(True)
    if os.environ.get("OTC_USER"):
        online.set_default_credentials(os.environ["OTC_USER"], os.environ.get("OTC_PASSWORD") or "")
    archive = os.path.join(folder, "Archive.prj")
    with online.create_online_device(device) as controller:
        controller.connect()
        try:
            controller.upload_source(archive)
        finally:
            controller.disconnect()
    filled(archive, "the source archive")
    project.close()
    del online_now[:]
    text = u"source archive read from %s" % address
    if values.get("open") == "yes":
        second = os.path.join(temp, "second")
        os.mkdir(second)
        try:
            project = open_project(archive, second)
            export(project, os.path.join(folder, "Archive"))
            project.close()
        except:  # noqa: E722  exceptions of .NET need not derive from Exception here
            failure = sys.exc_info()[1]
            # The archive is the backup. It is worth keeping when it cannot be opened here.
            for ending in (".export", ".xml"):
                if os.path.exists(os.path.join(folder, "Archive" + ending)):
                    os.remove(os.path.join(folder, "Archive" + ending))
            text += u"; it could not be turned into text: %s" % (getattr(failure, "text", None) or failure,)
    return text


def do_export(values, temp):
    folder, source = need(values, "folder"), need(values, "project")
    if os.path.isfile(source):
        top, files = os.path.dirname(source), [source]
    else:
        top = source
        files = [os.path.join(where, name) for where, _, names in os.walk(source)
                 for name in names if name.lower().endswith((".project", ".projectarchive", ".prj"))]
    if not files:
        raise Stop(1, u"no project under %s" % source)
    for number, path in enumerate(sorted(files)):
        own = os.path.join(temp, str(number))
        os.mkdir(own)
        # The ending stays in the name: line1.project and line1.projectarchive may lie side by side.
        target = os.path.join(folder, os.path.relpath(path, top))
        if not os.path.isdir(os.path.dirname(target)):
            os.makedirs(os.path.dirname(target))
        project = open_project(path, own)
        try:
            export(project, target)
        finally:
            project.close()
    return "%d projects turned into text" % len(files)


def work():
    values = given()
    action = {"source": do_source, "export": do_export}.get(need(values, "action"))
    if action is None:
        raise Stop(1, "wrong use: action= must be source or export")
    if not os.path.isdir(need(values, "folder")):
        raise Stop(1, "the folder does not exist")
    temp = tempfile.mkdtemp(prefix="otc-")
    try:
        return action(values, temp)
    finally:
        try:
            if projects.primary:
                projects.primary.close()
        except Exception:
            # The copy goes away; it must not hide the reason.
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
finish(code, text)
