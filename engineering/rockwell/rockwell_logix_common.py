# Helpers shared by rockwell-logix-read.py and rockwell-logix-load.py. It is no tool of its own.
#
# Needs   nothing beyond Python; the software and the versions are named in the two main files.
# Sources The names of the L5X elements were compared with the open source library L5Sharp, https://github.com/tnunnink/L5Sharp ; no code
#         was copied. The maker describes them in 1756-RM014 (before: 1756-RM084), which could not be opened; that forced values are
#         exported as ForceData or ForceValue is known from the text a search engine shows of it.
#
# Not run with the maker's software yet.
import argparse
import hashlib
import os
import re
import sys
import xml.etree.ElementTree as ET

# The numbers otcenter-bridge knows. 3, 4, 5 and 6 also promise that nothing was written.
OK, FAILED, PROTECTED, NO_ANSWER, SIGN_IN, REFUSED = 0, 1, 3, 4, 5, 6

# Set by the script that loads: then a plain failure before the load ends with 6.
writes = False

# What was already done to the controller. As soon as it holds something, every failure ends with 1 and says so.
done = []


class Stop(Exception):
    def __init__(self, code, text):
        super().__init__(text)
        self.code = code


class Parser(argparse.ArgumentParser):
    """argparse with one line instead of several, and without -h: a tool that only prints its help has not done its work."""

    def __init__(self):
        super().__init__(allow_abbrev=False, add_help=False)

    def error(self, message):
        raise Stop(FAILED, f"wrong use: {message}")


def _fail(code, text):
    if done:
        # First, because the bridge keeps only the beginning of a long line.
        code, text = FAILED, f"{'; '.join(done)}; {text}"
    elif writes and code == FAILED:
        code, text = REFUSED, f"nothing was written: {text}"
    print(" ".join(text.split()), file=sys.stderr)
    return code


def run(main):
    """Runs an async main function. A failure becomes one line on stderr and an exit code."""
    import asyncio
    for stream in (sys.stdout, sys.stderr):
        stream.reconfigure(encoding="utf-8", errors="replace")
    try:
        asyncio.run(main())
        code = OK
    except Stop as stop:
        code = _fail(stop.code, str(stop))
    except KeyboardInterrupt:
        code = _fail(FAILED, "interrupted")
    except Exception as error:
        text = f"{type(error).__name__}: {error}"
        # No source names an error type for a refused access or a silent controller, so the words of the message decide.
        # An OSError is Python's own, about a file of this computer.
        denied = not isinstance(error, OSError) and re.search(r"access (is )?denied|not authori[sz]ed|permission|privilege", text, re.I)
        code = _fail(SIGN_IN if denied else NO_ANSWER if "RxE_COMM" in text else FAILED, text)
    sys.stdout.flush()
    sys.stderr.flush()
    sys.exit(code)


def import_sdk():
    try:
        import logix_designer_sdk
        import logix_designer_sdk.exceptions  # noqa: F401
    except ImportError:
        raise Stop(FAILED, "the Python package logix_designer_sdk is not installed; its wheel comes with the Logix Designer SDK")
    return logix_designer_sdk


def empty_folder(path):
    full = os.path.abspath(path)
    if not os.path.isdir(full):
        raise Stop(FAILED, f"the output folder does not exist: {full}")
    if os.listdir(full):
        raise Stop(FAILED, f"the output folder is not empty: {full}")
    return full


def project_file(path, endings=(".acd", ".l5x", ".l5k")):
    """A project, given as its file or as a folder: the first ending of the list of which the folder holds a file."""
    full = os.path.abspath(path)
    if os.path.isdir(full):
        for ending in endings:
            found = [name for name in os.listdir(full) if name.lower().endswith(ending)]
            if len(found) > 1:
                raise Stop(FAILED, f"the folder holds {len(found)} {ending} files, exactly one is needed: {full}")
            if found:
                return os.path.join(full, found[0])
    if not os.path.isfile(full):
        raise Stop(FAILED, f"no project found: {full}")
    if not full.lower().endswith(endings):
        raise Stop(FAILED, f"not one of {', '.join(endings)}: {full}")
    return full


def controller_of(l5x):
    if not os.path.isfile(l5x):
        raise Stop(FAILED, "the SDK left no L5X file")
    controller = ET.parse(l5x).getroot().find("Controller")
    if controller is None:
        raise Stop(FAILED, "the exported L5X has no Controller element")
    return controller


def refuse_safety(controller):
    """Nothing here works on a safety controller. In doubt it is one."""
    mark = None
    info = controller.find("SafetyInfo")
    if info is not None and (info.attrib or len(info)):
        mark = "it has safety settings"
    for element in controller.iter():
        if element.get("Class") == "Safety":
            mark = f"{element.tag} {element.get('Name', '')} has the class Safety"
            break
    if re.search(r"-L\d+[A-Z]*S", controller.get("ProcessorType", "")):
        mark = f"its type is {controller.get('ProcessorType')}"
    if mark:
        raise Stop(FAILED, f"refused: '{controller.get('Name')}' is a safety controller ({mark})")


def forces_in(controller):
    """Whether the project holds forced values: the element ForceData or the attribute ForceValue (see Sources)."""
    return any(element.tag == "ForceData" or element.get("ForceValue") is not None for element in controller.iter())


def edits_in(controller):
    """Whether online edits were not finished: a rung of another type than N, or text that is kept twice."""
    return any((element.tag == "Rung" and element.get("Type", "N") != "N") or element.get("OnlineEditType") is not None
               for element in controller.iter())


def file_name(name):
    safe = re.sub(r'[<>:"/\\|?*%\x00-\x1f]', lambda m: "%{:02X}".format(ord(m.group())), name).rstrip(". ") or "_"
    return safe + "%" if re.fullmatch(r"(?i)(con|prn|aux|nul|com\d|lpt\d)(\..*)?", safe) else safe


def write(path, lines):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8", newline="\r\n") as stream:
        stream.write("\n".join(lines) + "\n")


def _text(element):
    # itertext: in a project with several languages the text lies in elements below, one for each language
    return "" if element is None else "".join(element.itertext()).strip()


def _routine(element):
    """(lines to read, lines that decide whether the logic is the same)"""
    kind = element.get("Type", "")
    shown, logic = [f"routine {element.get('Name')} ({kind})"], [kind]
    description = _text(element.find("Description"))
    if description:
        shown.append(f"description: {description}")
    rungs, texts = element.findall("RLLContent"), element.findall("STContent")
    if rungs:
        for rung in (rung for content in rungs for rung in content.findall("Rung")):
            comment = _text(rung.find("Comment"))
            if comment:
                shown += ["", *("// " + part for part in comment.splitlines())]
            mark = "" if rung.get("Type", "N") == "N" else f" [{rung.get('Type')}]"  # an online edit that was not finished
            shown.append(f"{rung.get('Number')}{mark}: {_text(rung.find('Text'))}")
            logic.append(mark + _text(rung.find("Text")))
    elif texts:
        for content in texts:
            if content.get("OnlineEditType") is not None:
                shown.append(f"[{content.get('OnlineEditType')}]")
                logic.append(f"[{content.get('OnlineEditType')}]")
            for line in content.findall("Line"):
                shown.append((line.text or "").rstrip())
                logic.append((line.text or "").rstrip())
    else:  # function blocks and sequential function charts have no short text form
        raw = ET.canonicalize(ET.tostring(element, encoding="unicode"), strip_text=True).replace("><", ">\n<").split("\n")
        shown += raw
        logic += raw
    return shown, logic


def logic_of(controller):
    """{path: (lines to read, fingerprint of the logic)} and the list of protected parts"""
    found, protected = {}, []
    owners = [("programs", p) for p in controller.findall("Programs/Program")]
    owners += [("instructions", a) for a in controller.findall("AddOnInstructionDefinitions/AddOnInstructionDefinition")]
    for group, owner in owners:
        for routine in owner.findall("Routines/Routine"):
            shown, logic = _routine(routine)
            key = f"{group}/{file_name(owner.get('Name', ''))}/{file_name(routine.get('Name', ''))}"
            found[key] = (shown, hashlib.sha256("\n".join(logic).encode("utf-8")).hexdigest())
        protected += [f"{group}/{owner.get('Name')}/{e.get('Name', '?')}" for e in owner.iter("EncodedData")]
    definitions = controller.find("AddOnInstructionDefinitions")
    if definitions is not None:
        protected += [f"instructions/{e.get('Name', '?')}" for e in definitions.findall("EncodedData")]
    return found, sorted(set(protected))


def _table(owner, path, attributes, before=()):
    rows = []
    for element in owner.findall(path):
        values = [*before, *(f"{a}={element.get(a)}" for a in attributes if element.get(a) is not None)]
        rows.append("\t".join([*values, " ".join(_text(element.find("Description")).split())]).rstrip())
    return rows


def write_text(controller, folder):
    """Readable text without times and tag values, so that two versions of the same program are equal."""
    logic, protected = logic_of(controller)
    for key, (shown, _) in logic.items():
        write(os.path.join(folder, "logic", *key.split("/")) + ".txt", shown)
    write(os.path.join(folder, "logic.sha256"), [f"{mark}  {key}" for key, (_, mark) in sorted(logic.items())])
    columns = ("Name", "TagType", "DataType", "Dimensions", "AliasFor", "Constant", "ExternalAccess")
    tags = _table(controller, "Tags/Tag", columns)
    for program in controller.findall("Programs/Program"):
        tags += _table(program, "Tags/Tag", columns, (f"program {program.get('Name')}",))
    write(os.path.join(folder, "tags.txt"), tags)
    types = []
    for kind in controller.findall("DataTypes/DataType"):
        types.append(kind.get("Name", ""))
        types += [f"\t{m.get('Name')}\t{m.get('DataType')}\t{m.get('Dimension')}" for m in kind.findall("Members/Member")]
    write(os.path.join(folder, "types.txt"), types)
    write(os.path.join(folder, "modules.txt"),
          _table(controller, "Modules/Module", ("Name", "CatalogNumber", "Major", "Minor", "ParentModule", "Inhibited")))
    if protected:
        write(os.path.join(folder, "protected.txt"), protected)
    return logic, protected
