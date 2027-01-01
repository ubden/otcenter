// Writes a .s7pbkp backup back into a CPU or a panel with the SIMATIC Automation Tool SDK. THIS CHANGES A MACHINE.
//
//   needs   the same as siemens-sat-read.cs; for a panel the same type and version as the one the backup came from
//   build   see siemens-sat.csproj
//   source  "SIMATIC Automation Tool SDK Windows user guide" (address in siemens-sat-read.cs), pages 100, 129 to 135, 157 to 160,
//           177, 181, 209
//
//   otcenter-bridge tool add "SIMATIC restore" --for write --minutes 180 -- C:\OTCenter\tools\sat-restore\siemens-sat-restore.exe restore --interface "<network card>" --address "{address}" --file "{folder}" --name "{extra}" --allow-stop
//
// {extra} is what the form of the device says: write the name there that the device itself reports.
// The line above refuses until --tried-on-spare is added to it. With that word the owner says that they have tried
// this very line on a spare controller on the bench. The try itself needs it too: until then use the line only there.
//
// Not run with the maker's software yet.
//
// The CPU goes to STOP and gets hardware configuration and program of the backup; everything else in it is gone. This program
// sends no start. The guide does not say in which mode a CPU is afterwards, so it may run by itself: the last line tells
// the mode. A panel has no runtime meanwhile.
// Always refused: a device that calls itself otherwise, a safety CPU or panel, a CPU or a backup with a safety program.
//   --subnet, --router, --certificate, --channel: see siemens-sat-read.cs
// Passwords come from the environment only: OTC_USER and OTC_PASSWORD for the device as it is now, OTC_FILE_USER and
// OTC_FILE_PASSWORD for the program in the backup, if that asks for a login afterwards.
// Ends with 0 only when the SDK calls the restore successful and the device answers again; 3 to 6 only while
// nothing was written; else 1.

using System;
using System.Collections.Generic;
using System.IO;
using Siemens.Automation.AutomationTool.API;

namespace OtcTools
{
    internal static class RestoreProgram
    {
        private static int Main(string[] args)
        {
            // From here on a failure before the restore says that nothing was touched, also one of the library itself.
            Sat.Writes = true;
            return Sat.Run(() => Start(args));
        }

        private static string Start(string[] args)
        {
            if (args.Length == 0 || args[0] != "restore") throw new ToolException(Exit.Usage, "use: siemens-sat-restore.exe restore --file <backup.s7pbkp or its folder> --name <name of the device> ...");
            if (Array.IndexOf(args, "--tried-on-spare") < 0)
                throw new ToolException(Exit.Refused, "refused: --tried-on-spare is missing; add it for a try on a spare controller on the bench, and use the line on a machine only after that");
            Dictionary<string, string> o = Sat.Parse(args,
                new[] { "interface", "address", "subnet", "router", "file", "name", "channel", "certificate" }, new[] { "tried-on-spare", "allow-stop" });
            string name = Sat.Need(o, "name");
            string file = Backup(Path.GetFullPath(Sat.Need(o, "file")));
            if (!o.ContainsKey("allow-stop")) throw new ToolException(Exit.Refused, "refused: a restore stops the device and --allow-stop was not given");

            IProfinetDevice device = Sat.Device(o);
            if (device.Name != name) throw new ToolException(Exit.Refused, "refused: the device at this address calls itself '" + device.Name + "', not '" + name + "'");
            if (device.Failsafe) throw new ToolException(Exit.Refused, "refused: this is a safety device");
            string last;
            if (device is ICPU cpu) last = Restore(cpu, file);
            else if (device is IHMI hmi) last = Restore(hmi, file, o);
            else throw new ToolException(Exit.Failed, "this device is neither a CPU nor a panel");
            // The backup brings its own name. Another one is a sign that it belongs to another machine.
            if (device.Name != name) throw new ToolException(Exit.Failed, "restored, but the device now calls itself '" + device.Name + "', not '" + name + "'");
            return last;
        }

        private static string Backup(string path)
        {
            if (Directory.Exists(path))
            {
                string[] found = Directory.GetFiles(path, "*.s7pbkp");
                if (found.Length != 1) throw new ToolException(Exit.Usage, "the folder holds " + found.Length + " .s7pbkp files, exactly one is needed");
                path = found[0];
            }
            var file = new FileInfo(path);
            if (!file.Exists || file.Length == 0) throw new ToolException(Exit.Usage, "no such file, or it is empty: " + path);
            return path;
        }

        private static string Restore(ICPU cpu, string file)
        {
            if (cpu.HasSafetyProgram) throw new ToolException(Exit.Refused, "refused: the CPU has a safety program");
            if (!cpu.RestoreSupported) throw new ToolException(Exit.Failed, "this CPU or its firmware does not support a restore");
            if (!cpu.RestoreAllowed) throw new ToolException(Exit.Failed, "the CPU does not allow a restore now (RestoreAllowed is false)");
            OperatingState before = cpu.OperatingMode;
            cpu.Selected = true;
            try
            {
                Sat.Check(cpu.SetBackupFile(file), "backup file");
                if (cpu.NewRestoreNameIsSafety) throw new ToolException(Exit.Refused, "refused: the backup holds a safety program");
                if (!cpu.NewRestoreNameIsValid) throw new ToolException(Exit.Failed, "the SDK does not accept this backup for this CPU: " + cpu.NewRestoreNameErrorCode.GetErrorDescription(Language.English));
                if (!string.IsNullOrEmpty(Environment.GetEnvironmentVariable("OTC_FILE_PASSWORD")))
                    Sat.Check(cpu.SetBackupFilePassword(Sat.Login("the backup", "OTC_FILE")), "password of the program in the backup");
                Sat.Done = "a restore was started and stops the CPU, look at the machine";
                Finished(cpu.Restore(), cpu.RestoreSucceeded, "restore of the CPU");
            }
            finally { cpu.Selected = false; }
            Sat.WaitFor(cpu, "restored, but the CPU does not answer");
            return "restored; the CPU was in " + before + " and is now in " + cpu.OperatingMode + "; this program did not start it, look at the machine";
        }

        private static string Restore(IHMI hmi, string file, Dictionary<string, string> o)
        {
            Sat.Channel(hmi, o);
            if (!hmi.RestoreSupported) throw new ToolException(Exit.Failed, "this panel does not support a restore through the SDK");
            if (!hmi.RestoreAllowed) throw new ToolException(Exit.Failed, "the panel does not allow a restore now (RestoreAllowed is false)");
            hmi.Selected = true;
            try
            {
                Sat.Check(hmi.SetBackupFile(file), "backup file");
                if (!hmi.NewRestoreNameIsValid) throw new ToolException(Exit.Failed, "the SDK does not accept this backup for this panel: " + hmi.NewRestoreNameErrorCode.GetErrorDescription(Language.English));
                Sat.Done = "a restore was started, the panel may have no runtime now";
                Finished(hmi.Restore(), hmi.RestoreSucceeded, "restore of the panel");
            }
            finally { hmi.Selected = false; }
            Sat.WaitFor(hmi, "restored, but the panel does not answer");
            return "restored, the panel answers; the SDK does not tell whether its runtime started again: look at the panel";
        }

        // RestoreSucceeded is "true when restore is successful even though an error could have been returned from internal refresh
        // status". So it decides, and a result without an error does not replace it.
        private static void Finished(Result result, bool succeeded, string what)
        {
            if (succeeded) { Sat.Remark(result, what); return; }
            Sat.Check(result, what);
            throw new ToolException(Exit.Failed, what + ": the SDK reports no error, but does not call it successful");
        }
    }
}
