// Backs up a CPU or a panel into one .s7pbkp file with the SIMATIC Automation Tool SDK. Writes nothing to the device.
//
//   needs   SIMATIC Automation Tool SDK V5.0 for Windows (it is bought, with its own licence terms; the trial has no
//           backup of CPUs) and .NET 8; no TIA Portal. The device must stand in the catalog of the SDK, and a CPU is
//           reached through its own interface only, not through a CM or CP
//   build   see siemens-sat.csproj
//   first   run "siemens-sat-read.exe interfaces --out <empty folder>" by hand: the names of the network cards are needed below
//   source  "SIMATIC Automation Tool SDK Windows user guide", V5.0 SP3, 04/2025, A5E45253030-AM, pages 39 to 43, 90, 129 to 136,
//           177, 178, 185, 199, 202 to 207
//           https://cache.industry.siemens.com/dl/files/789/109986789/att_1321430/v2/SAT_SDK_UserGuide_Windows_en-US_en-US.pdf
//
//   otcenter-bridge tool add "SIMATIC backup" --for read --minutes 60 -- C:\OTCenter\tools\sat-read\siemens-sat-read.exe backup --interface "<network card>" --address "{address}" --out "{folder}"
//
// Not run with the maker's software yet.
//
// Leaves device.s7pbkp. It is not readable text; only the restore of the SDK or of the tool itself takes it.
//   --allow-in-run           the guide does not say whether a backup changes the mode of a CPU, so a CPU that does not stand
//                            is refused without this. Add it after a try on a spare CPU. The mode is read again afterwards.
//   --allow-runtime-stop     a panel ends its runtime for the backup and starts it again (entry 68373729 of Siemens): nobody
//                            can operate the machine there meanwhile. Without this a panel is refused.
//   --what full|recipes|users, --channel PN_IE|Ethernet      only for panels
//   --subnet 255.255.255.0, --router <address>, --certificate <SHA-256 of the CPU>
// Passwords come from the environment only: OTC_USER and OTC_PASSWORD.
// Ends with 0 done, 3 protected, 4 not reachable, 5 password refused, else failed.

using System;
using System.Collections.Generic;
using System.IO;
using Siemens.Automation.AutomationTool.API;

namespace OtcTools
{
    internal static class ReadProgram
    {
        private static int Main(string[] args) => Sat.Run(() => Start(args));

        private static string Start(string[] args)
        {
            if (args.Length == 0) throw new ToolException(Exit.Usage, "use: siemens-sat-read.exe interfaces|backup --out <empty folder> ...");
            Dictionary<string, string> o = Sat.Parse(args,
                new[] { "interface", "address", "subnet", "router", "out", "what", "channel", "certificate" }, new[] { "allow-in-run", "allow-runtime-stop" });
            DirectoryInfo target = Sat.EmptyFolder(Sat.Need(o, "out"));
            if (args[0] == "interfaces")
            {
                List<string> cards = Sat.Cards(new Network());
                if (cards.Count == 0) throw new ToolException(Exit.Failed, "the SDK shows no network card of this computer");
                File.WriteAllLines(Path.Combine(target.FullName, "interfaces.txt"), cards);
                foreach (string card in cards) Console.WriteLine(card);
                return "network cards: " + cards.Count;
            }
            if (args[0] != "backup") throw new ToolException(Exit.Usage, "unknown command: " + args[0]);

            IProfinetDevice device = Sat.Device(o);
            string file = Path.Combine(target.FullName, "device.s7pbkp");
            string mode;
            if (device is ICPU cpu) mode = BackUp(cpu, file, o.ContainsKey("allow-in-run"));
            else if (device is IHMI hmi) mode = BackUp(hmi, file, o);
            else throw new ToolException(Exit.Failed, "this device is neither a CPU nor a panel: the SDK has no backup for it");

            var info = new FileInfo(file);
            if (!info.Exists || info.Length == 0) throw new ToolException(Exit.Failed, "the SDK reported success but left no backup file");
            return "backup of '" + device.Name + "': " + info.Length + " bytes; " + mode;
        }

        private static string BackUp(ICPU cpu, string file, bool inRun)
        {
            if (!cpu.BackupSupported) throw new ToolException(Exit.Failed, "this CPU or its firmware does not support a backup");
            if (!cpu.BackupAllowed) throw new ToolException(Exit.Failed, "the CPU does not allow a backup now (BackupAllowed is false)");
            OperatingState before = cpu.OperatingMode;
            if (!inRun && before != OperatingState.Stop)
                throw new ToolException(Exit.Refused, "refused: the CPU is in " + before + " and the guide does not say what a backup does to it; try it on a spare CPU, then add --allow-in-run");
            cpu.Selected = true;
            try { Sat.Check(cpu.Backup(file), "backup of the CPU"); }
            finally { cpu.Selected = false; }
            Sat.Check(cpu.RefreshStatus(), "status after the backup");
            OperatingState after = cpu.OperatingMode;
            if (after != before) throw new ToolException(Exit.Failed, "the mode of the CPU changed during the backup from " + before + " to " + after + "; look at the CPU");
            return "the CPU is in " + after + " as before";
        }

        private static string BackUp(IHMI hmi, string file, Dictionary<string, string> o)
        {
            BackupType type = (o.TryGetValue("what", out string what) ? what : "full") switch
            {
                "full" => BackupType.FullBackup,
                "recipes" => BackupType.Recipes,
                "users" => BackupType.UserAdministration,
                _ => throw new ToolException(Exit.Usage, "--what is full, recipes or users")
            };
            if (!o.ContainsKey("allow-runtime-stop")) throw new ToolException(Exit.Refused, "refused: the panel ends its runtime for a backup and --allow-runtime-stop was not given");
            Sat.Channel(hmi, o);
            if (!hmi.BackupSupported) throw new ToolException(Exit.Failed, "this panel does not support a backup through the SDK");
            if (!hmi.BackupAllowed) throw new ToolException(Exit.Failed, "the panel does not allow a backup now (BackupAllowed is false)");
            hmi.Selected = true;
            try { Sat.Check(hmi.Backup(file, type), "backup of the panel"); }
            finally { hmi.Selected = false; }
            return "the panel ended its runtime for it: look whether it runs again";
        }
    }
}
