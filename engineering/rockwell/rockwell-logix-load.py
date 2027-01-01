# Loads a stored .ACD project into a ControlLogix or CompactLogix controller, reads it back and compares the logic.
# IT CHANGES A MACHINE: the download replaces the whole program and the values of all tags.
#
# It refuses to run without --tried-on-spare. With this switch you say that you have tried this very line on a spare controller on the
# bench. The try itself needs it too: until then use the line only there.
#
# Needs   the same as rockwell-logix-read.py, version 33 or later. The controller must already be in Program mode; the script never changes
#         the mode. A person switches it at the machine before the load and starts it afterwards.
# Set up  otcenter-bridge tool add "Logix load" --for write --minutes 180 -- "C:\Program Files\Python312\python.exe" "C:\OTCenter\engineering\rockwell\rockwell-logix-load.py" --project "{folder}" --path "AB_ETH-1\{address}" --confirm "{extra}" --keep "D:\OTCenter before a load"
#         and, to use it, the same line with --tried-on-spare at its end, first on the bench.
#         --confirm  the name of the controller, as its program holds it; write it into the field of the device for {extra}
#         --keep     an existing folder; every run leaves before.ACD, loaded.ACD (needed to go online later), after.ACD and result.txt there.
#                    Without it before.ACD is kept only after a failure, in the temporary folder, and the message names it.
# Exit    0 loaded and compared equal, 4 no answer, 5 access refused (both only before the download), 6 refused or failed before the download, 1 failed after it began
#
# Refused before anything is sent: a safety controller; another name, type or major version than the stored project; a controller that is
# not in Program; forced values or unfinished online edits in the stored project or in the controller; a controller whose program could
# not be read first. Compared afterwards are the routines, not the tags, tasks and modules; protected parts only by their names.
#
# Sources see rockwell-logix-read.py ("Controller must already be in PROGRAM. Does NOT change mode or save afterward"); the same order of
#         calls: https://github.com/RockwellAutomation/ra-logix-cicd (LogixDesigner_ClassLibrary/LogixDesigner.cs); forces after a download:
#         1756-PM004, https://literature.rockwellautomation.com/idc/groups/literature/documents/pm/1756-pm004_-en-p.pdf (seen as a search result only)
#
# Not run with the maker's software yet.
import os
import shutil
import sys
import tempfile
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import rockwell_logix_common as common  # noqa: E402


async def upload(sdk, path, target, l5x):
    project = await sdk.LogixProject.upload_to_new_project(target, path, sdk.StdOutEventLogger())
    try:
        await project.save_as(l5x, True, False)
    finally:
        project.close()
    if not os.path.isfile(target) or os.path.getsize(target) == 0:
        raise common.Stop(common.FAILED, "the SDK reported an upload but left no project file")
    return common.controller_of(l5x)


def refuse_unclear(controller, which):
    common.refuse_safety(controller)
    if common.forces_in(controller):
        raise common.Stop(common.FAILED, f"refused: the {which} holds forced values; a person has to look at them")
    if common.edits_in(controller):
        raise common.Stop(common.FAILED, f"refused: the {which} holds online edits that were not finished")


async def main():
    parser = common.Parser()
    for name in ("--project", "--path", "--confirm"):
        parser.add_argument(name, required=True)
    parser.add_argument("--keep")
    parser.add_argument("--tried-on-spare", action="store_true")
    options = parser.parse_args()
    if not options.tried_on_spare:
        raise common.Stop(common.FAILED, "refused: --tried-on-spare is missing; add it for a try on a spare controller on the bench, and use the line on a machine only after that; nothing was done")
    if options.keep and not os.path.isdir(options.keep):
        raise common.Stop(common.FAILED, f"the folder for --keep does not exist: {options.keep}")
    source = common.project_file(options.project, (".acd",))
    sdk = common.import_sdk()
    scratch = tempfile.mkdtemp(prefix="otc-logix-")
    out = scratch
    project = None
    try:
        if options.keep:
            out = os.path.join(os.path.abspath(options.keep), time.strftime("%Y%m%d-%H%M%S"))
            os.mkdir(out)
        copy = os.path.join(scratch, "stored.ACD")
        shutil.copyfile(source, copy)
        project = await sdk.LogixProject.open_logix_project(copy, sdk.StdOutEventLogger())
        await project.save_as(os.path.join(scratch, "stored.L5X"), True, False)
        stored = common.controller_of(os.path.join(scratch, "stored.L5X"))
        refuse_unclear(stored, "stored project")

        present = await upload(sdk, options.path, os.path.join(out, "before.ACD"), os.path.join(scratch, "before.L5X"))
        refuse_unclear(present, "controller")
        if present.get("Name") != options.confirm:
            raise common.Stop(common.FAILED, f"refused: the controller at this path is '{present.get('Name')}', not '{options.confirm}'")
        for what in ("Name", "ProcessorType", "MajorRev"):
            if not present.get(what) or present.get(what) != stored.get(what):
                raise common.Stop(common.FAILED, f"refused: {what} is '{present.get(what)}' in the controller and '{stored.get(what)}' in the project")

        await project.set_communications_path(options.path)
        mode = (await project.read_controller_mode()).name  # right before the download: a person may turn the key at any time
        if mode != "PROGRAM":
            raise common.Stop(common.FAILED, f"refused: the controller is in {mode}, not in Program; a person switches it at the machine")
        common.done.append("the download was started, look at the controller before anybody starts it")
        await project.download()
        await project.save_as(os.path.join(out, "loaded.ACD"), True, False)

        after = await upload(sdk, options.path, os.path.join(out, "after.ACD"), os.path.join(scratch, "after.L5X"))
        want, hidden = common.logic_of(stored)
        have, hidden_now = common.logic_of(after)
        wrong = sorted(k for k in want.keys() | have.keys() if k not in want or k not in have or want[k][1] != have[k][1])
        wrong += sorted(f"{k} (protected)" for k in set(hidden) ^ set(hidden_now))
        common.write(os.path.join(out, "result.txt"),
                     [f"controller {after.get('Name')} {after.get('ProcessorType')}", f"routines compared {len(want)}, different {len(wrong)}"]
                     + [f"different: {k}" for k in wrong] + [f"protected, not compared: {k}" for k in hidden])
        if after.get("Name") != options.confirm or wrong:
            raise common.Stop(common.FAILED, f"loaded, but {len(wrong)} parts differ from the project (first: {wrong[0] if wrong else 'the name'})")
        if not want:
            raise common.Stop(common.FAILED, "loaded, but there is no routine whose text could be compared")
        mode = (await project.read_controller_mode()).name
        if mode != "PROGRAM":
            raise common.Stop(common.FAILED, f"loaded and equal, but the controller is now in {mode}, not in Program")
        rest = f", {len(hidden)} protected parts could not be compared" if hidden else ""
        print(f"loaded, {len(want)} routines read back and equal{rest}; the controller is in Program, a person starts it")
    except BaseException:
        saved = os.path.join(scratch, "before.ACD")
        if common.done and out == scratch and os.path.isfile(saved):  # the only copy of what the controller held
            kept = os.path.join(tempfile.gettempdir(), time.strftime("otc-before-%Y%m%d-%H%M%S.ACD"))
            os.replace(saved, kept)  # moved, not copied: that works on a full disk too
            common.done.append(f"program before: {kept}")
        raise
    finally:
        if project is not None:
            project.close()
        shutil.rmtree(scratch, ignore_errors=True)


if __name__ == "__main__":
    common.writes = True
    common.run(main)
