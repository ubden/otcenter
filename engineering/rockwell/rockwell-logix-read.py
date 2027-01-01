# Reads the program out of a ControlLogix or CompactLogix controller, or turns a stored project into L5X and text.
#
# Needs   Studio 5000 Logix Designer in the major version of the controller, 33 or later for "upload" (31 for "export"); the Logix
#         Designer SDK with its Python package and licence; Python 3.12 or later; the service LdSdkService; FactoryTalk Linx with a
#         driver that reaches the controller. The bridge must run as the Windows user who has the licence and the rights.
# Set up  otcenter-bridge tool add "Logix read" --for read --minutes 60 -- "C:\Program Files\Python312\python.exe" "C:\OTCenter\engineering\rockwell\rockwell-logix-read.py" upload --path "AB_ETH-1\{address}" --out "{folder}"
#         otcenter-bridge tool add "Logix export" --for export --minutes 60 -- "C:\Program Files\Python312\python.exe" "C:\OTCenter\engineering\rockwell\rockwell-logix-read.py" export --project "{project}" --out "{folder}"
#         --path is the path as FactoryTalk Linx shows it, for a controller in slot 0 of a rack "AB_ETH-1\{address}\Backplane\0".
#         --confirm "{extra}"  with "upload": ends with a failure if the controller has another name than the field of the device says.
#         --no-l5x  leaves the L5X out: it holds the time and the values of all tags, so it differs every night.
#         --revision 37  with "export": converts the copy to this major version first.
# Leaves  controller.ACD ("upload" only, complete), controller.L5X, logic\*, logic.sha256, tags.txt, types.txt, modules.txt, protected.txt
# Exit    0 done, 3 everything is source protected ("export"), 4 no answer, 5 access refused, 1 every other failure
#
# It only reads: no change of the mode, no download, no value, no memory card. Safety controllers are refused. Parts with source
# protection stay encoded and are listed. FactoryTalk Security decides by the Windows user; there is no password to hand over.
#
# Sources https://github.com/zwood16/ai-plugins/blob/main/plugins/logix-designer-sdk/skills/logix-designer-sdk/reference/api.md (the calls,
#         taken by its author from the maker's package 2.0.2), https://github.com/enav2653/LogixAutoBackup (the same calls in use),
#         https://compatibility.rockwellautomation.com/GeneratedReleaseNote.aspx?v1=64744 (versions, licence, FactoryTalk Linx).
#         The maker's guide LDSDK-GR001 could not be opened; the full description lies beside the package on your computer.
#
# Not run with the maker's software yet.
import os
import shutil
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import rockwell_logix_common as common  # noqa: E402


async def upload(sdk, options, out):
    target = os.path.join(out, "controller.ACD")
    project = await sdk.LogixProject.upload_to_new_project(target, options.path, sdk.StdOutEventLogger())
    try:
        await project.save_as(os.path.join(out, "controller.L5X"), False, False)
    finally:
        project.close()
    if not os.path.isfile(target) or os.path.getsize(target) == 0:
        raise common.Stop(common.FAILED, "the SDK reported success but left no project file")


async def export(sdk, options, out):
    source = common.project_file(options.project)
    scratch = tempfile.mkdtemp(prefix="otc-logix-")  # Logix Designer writes beside a project it opens: work on a copy
    try:
        copy = os.path.join(scratch, "copy" + os.path.splitext(source)[1])
        shutil.copyfile(source, copy)
        if options.revision:
            project = await sdk.LogixProject.convert(copy, options.revision, sdk.StdOutEventLogger())
        else:
            project = await sdk.LogixProject.open_logix_project(copy, sdk.StdOutEventLogger())
        try:
            await project.save_as(os.path.join(out, "controller.L5X"), False, False)
        finally:
            project.close()
    finally:
        shutil.rmtree(scratch, ignore_errors=True)


async def main():
    parser = common.Parser()
    parser.add_argument("command", choices=("upload", "export"))
    parser.add_argument("--path")
    parser.add_argument("--project")
    parser.add_argument("--confirm")
    parser.add_argument("--revision", type=int)
    parser.add_argument("--no-l5x", action="store_true")
    parser.add_argument("--out", required=True)
    options = parser.parse_args()
    reads = options.command == "upload"
    if not (options.path if reads else options.project):
        raise common.Stop(common.FAILED, "wrong use: --path is missing" if reads else "wrong use: --project is missing")
    out = common.empty_folder(options.out)
    sdk = common.import_sdk()
    await (upload if reads else export)(sdk, options, out)
    l5x = os.path.join(out, "controller.L5X")
    controller = common.controller_of(l5x)
    common.refuse_safety(controller)
    if reads and options.confirm is not None and controller.get("Name") != options.confirm:
        raise common.Stop(common.FAILED, f"the controller at this path is '{controller.get('Name')}', not '{options.confirm}'")
    logic, protected = common.write_text(controller, out)
    if options.no_l5x:
        os.remove(l5x)
    if protected and not logic and not reads:
        raise common.Stop(common.PROTECTED, "protected: every routine of this project is source protected")
    print(f"{controller.get('Name')}, {controller.get('ProcessorType')}: {len(logic)} routines as text, {len(protected)} protected")


if __name__ == "__main__":
    common.run(main)
