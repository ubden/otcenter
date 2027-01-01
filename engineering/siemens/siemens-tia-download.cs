// Loads one PLC of a stored project into its CPU with TIA Portal Openness. THIS CHANGES A MACHINE.
//
//   needs   the same as siemens-tia-read.cs, and a version of TIA Portal whose Openness can be told the address of
//           the CPU for a load and for going online (V16 cannot; this program looks for the two calls)
//   for     S7-1200 and S7-1500 without safety, by their order numbers; everything else is refused
//   build   siemens-tia-build.ps1 -WithDownload; the exe has its own permission in the firewall of TIA Portal, so run
//           "siemens-tia-download.exe open" once by hand on the screen
//   source  https://docs.tia.siemens.cloud/r/en-us/v21.1/tia-portal-openness-api-for-automation-of-engineering-workflows/
//           pages "Downloading to PLC devices", "Supporting callbacks", "Running and stopping PLC", "Uploading PLC device",
//           "Comparing PLC software", "Setting PLC Online", "Failsafe_FCapabilityActivated"
//
//   otcenter-bridge tool add "TIA Portal load" --for write --minutes 180 -- C:\OTCenter\tools\siemens-tia-download.exe load --project "{folder}" --plc "{extra}" --address "{address}" --interface "<network card>" --what software --allow-stop
//
// {extra} is what the form of the device says: write the name of the PLC in the project there.
// The line above refuses until --tried-on-spare is added to it. With that word the owner says that they have tried
// this very line on a spare controller on the bench. The try itself needs it too: until then use the line only there.
//
// Not run with the maker's software yet.
//
// What it does: it reads the station at the address into a new project and goes on only when name, order number and
// firmware are those of the stored project and neither has a safety part. Then it compiles a copy of the stored
// project, loads it, goes online and compares the software. It cannot tell two CPUs with the same name, type and
// firmware apart. It never starts the CPU: a person does that at the machine.
//   --what software | all     all also loads the hardware configuration, only if the project holds the same address;
//                             compared afterwards is the software only
//   --allow-stop              TIA Portal may stop the CPU for the load; without it such a load is refused. It alone
//                             decides whether a stop is needed: it may also load into a running CPU without asking.
//   --accept-start-values     data blocks whose structure changed go back to their start values, kept values too
//   --keep <folder>           leaves download.txt and compare.txt there, in a new folder for each run
//   --interface-number 1, --mode PN/IE, --user-kind ProjectUser, --trust-certificate, passwords: see siemens-tia-read.cs
// Always refused: reset of the module, a lower protection level, another module than configured, a change of firmware,
// an end of tests that somebody runs, more than was asked for, and every question this program does not know.
// Ends with 0 only when the CPU was loaded and compared equal; 3 to 6 only while nothing was written; else 1.

using System;
using System.Collections.Generic;
using System.IO;
using System.Reflection;
using Siemens.Engineering;
using Siemens.Engineering.Compiler;
using Siemens.Engineering.Connection;
using Siemens.Engineering.Download;
using Siemens.Engineering.HW;
using Siemens.Engineering.SW;
using Siemens.Engineering.SW.Blocks;
using Siemens.Engineering.SW.Units;

namespace OtcTools
{
    internal static class Program
    {
        [STAThread]                                      // the questions then arrive on this thread
        private static int Main(string[] args)
        {
            Tool.InstallResolver();
            // From here on a failure before the first download says that nothing was touched, also one of TIA Portal itself.
            Tool.Writes = !(args.Length == 1 && args[0] == "open");
            return Tool.Run(delegate(DirectoryInfo scratch) { return Loading.Start(args, scratch); });
        }
    }

    internal static class Loading
    {
        private static readonly string[] Values = { "address", "interface", "interface-number", "mode", "project", "plc", "what", "user-kind", "keep" };
        private static readonly string[] Switches = { "tried-on-spare", "allow-stop", "accept-start-values", "trust-certificate" };

        private static bool allowStop, startValues, hardware, stopped, stands, reset;

        internal static string Start(string[] args, DirectoryInfo scratch)
        {
            if (args.Length == 1 && args[0] == "open") return AskFirewall();
            if (args.Length == 0 || args[0] != "load") throw new ToolException(Exit.Usage, "use: siemens-tia-download.exe load --project <file or folder> --plc <name> ...");
            if (Array.IndexOf(args, "--tried-on-spare") < 0)
                throw new ToolException(Exit.Refused, "refused: --tried-on-spare is missing; add it for a try on a spare controller on the bench, and use the line on a machine only after that");
            Dictionary<string, string> o = Tool.Parse(args, 1, Values, Switches);
            Tool.TrustCertificate = o.ContainsKey("trust-certificate");
            Tool.UserKind = Tool.Get(o, "user-kind", "ProjectUser");
            allowStop = o.ContainsKey("allow-stop");
            startValues = o.ContainsKey("accept-start-values");
            string name = Tool.Need(o, "plc");
            string address = Tool.Address(o);
            Tool.Need(o, "interface");
            string what = Tool.Need(o, "what");
            if (what != "software" && what != "all") throw new ToolException(Exit.Usage, "--what is software or all");
            hardware = what == "all";
            if (startValues && !allowStop) throw new ToolException(Exit.Usage, "--accept-start-values stops the CPU, so it needs --allow-stop");
            FileInfo file = Tool.Project(Tool.Need(o, "project"));
            DirectoryInfo reports = Reports(Tool.Get(o, "keep", null), scratch);

            MethodInfo download = typeof(DownloadProvider).GetMethod("Download", new Type[] {
                typeof(IConfiguration), typeof(ConfigurationAddress), typeof(DownloadConfigurationDelegate), typeof(DownloadConfigurationDelegate), typeof(DownloadOptions) });
            if (download == null || Portal.OnlineAt() == null)
                throw new ToolException(Exit.Refused, "refused: this version of TIA Portal cannot be told the address of the CPU, so it is not sure which one it would load");

            using (TiaPortal tia = Portal.Start())
            {
                string type = Identify(tia, o, name, address, scratch);
                Project project = Portal.OpenCopy(tia, file, scratch, false);
                try
                {
                    KeyValuePair<DeviceItem, PlcSoftware> plc = Portal.Plc(project, name);
                    if (plc.Key.TypeIdentifier != type)
                        throw new ToolException(Exit.Refused, "refused: the CPU at " + address + " is " + type + ", the project is for " + plc.Key.TypeIdentifier);
                    RefuseSafety(plc.Key, plc.Value, "the project");
                    if (hardware && !Portal.Holds(plc.Key, address))
                        throw new ToolException(Exit.Refused, "refused: the project gives the CPU another address than " + address + "; with --what all it would get that one");
                    Compile(plc.Value);
                    Load(download, plc.Key, plc.Value, o, address, reports);

                    List<string> lines = Portal.CompareAt(plc.Key, plc.Value, o, address, true);
                    Portal.WriteLines(reports, "compare.txt", lines.Count == 0 ? new List<string> { "identical" } : lines);
                    if (lines.Count > 0) throw new ToolException(Exit.Failed, "the software in the CPU differs from the project in " + lines.Count + " places (first: " + lines[0].Replace('\t', ' ') + ")");
                    return "loaded, the software in the CPU equals the project" + (hardware ? "; the hardware configuration was loaded, but not compared" : "")
                        + (reset ? "; data blocks may have gone back to their start values" : "")
                        + (stands ? "; the CPU is in STOP: a person starts it at the machine"
                            : stopped ? "; TIA Portal was allowed to stop the CPU: look at its mode" : "; TIA Portal did not ask to stop the CPU: look at its mode");
                }
                finally { Portal.Close(project); }
            }
        }

        // Only opens TIA Portal, so that its firewall asks for this exe.
        private static string AskFirewall()
        {
            using (Portal.Start()) return "TIA Portal opened for this program";
        }

        private static DirectoryInfo Reports(string keep, DirectoryInfo scratch)
        {
            if (keep == null) return scratch.CreateSubdirectory("reports");
            if (!Directory.Exists(keep)) throw new ToolException(Exit.Usage, "the folder for --keep does not exist: " + keep);
            return Directory.CreateDirectory(Path.Combine(Path.GetFullPath(keep), DateTime.Now.ToString("yyyyMMdd-HHmmss")));
        }

        // ---------------------------------------------------------------- which CPU is it

        // Reads the station at the address. A new or empty CPU has none and is refused: load it by hand.
        private static string Identify(TiaPortal tia, Dictionary<string, string> o, string name, string address, DirectoryInfo scratch)
        {
            Project project = tia.Projects.Create(scratch, "station");
            try
            {
                Portal.Station(project, o, address);
                List<KeyValuePair<DeviceItem, PlcSoftware>> found = new List<KeyValuePair<DeviceItem, PlcSoftware>>(Portal.Plcs(project));
                if (found.Count != 1) throw new ToolException(Exit.Refused, "refused: the station at " + address + " has " + found.Count + " PLCs, exactly one is supported");
                DeviceItem cpu = found[0].Key;
                PlcSoftware plc = found[0].Value;
                if (plc.Name != name) throw new ToolException(Exit.Refused, "refused: the CPU at " + address + " is '" + plc.Name + "', not '" + name + "'");
                if (!System.Text.RegularExpressions.Regex.IsMatch(cpu.TypeIdentifier ?? "", @"^OrderNumber:(6ES7|6AG[12]) ?(21\d|51\d)-"))
                    throw new ToolException(Exit.Refused, "refused: only S7-1200 and S7-1500 are supported, this CPU is " + cpu.TypeIdentifier);
                RefuseSafety(cpu, plc, "the CPU");
                return cpu.TypeIdentifier;
            }
            finally { Portal.Close(project); }
        }

        // The attribute switches the F-capability of a CPU. A CPU that has it is a safety controller, used as one or not.
        private static void RefuseSafety(DeviceItem cpu, PlcSoftware plc, string where)
        {
            bool failsafe = true;
            try { cpu.GetAttribute("Failsafe_FCapabilityActivated"); }
            catch (EngineeringNotSupportedException) { failsafe = false; }      // documented for an attribute that does not exist
            if (!failsafe) failsafe = HasSafetyBlock(plc.BlockGroup);
            PlcUnitProvider units = plc.GetService<PlcUnitProvider>();
            if (!failsafe && units != null)
                foreach (PlcUnit unit in units.UnitGroup.Units) failsafe = failsafe || HasSafetyBlock(unit.BlockGroup);
            if (failsafe) throw new ToolException(Exit.Refused, "refused: " + where + " is a safety controller or has a safety program");
        }

        private static bool HasSafetyBlock(PlcBlockGroup group)
        {
            foreach (PlcBlock block in group.Blocks)
                if (block.ProgrammingLanguage.ToString().StartsWith("F_", StringComparison.Ordinal)) return true;
            foreach (PlcBlockUserGroup inner in group.Groups)
                if (HasSafetyBlock(inner)) return true;
            return false;
        }

        // ---------------------------------------------------------------- the load

        private static void Compile(PlcSoftware plc)
        {
            ICompilable compilable = plc.GetService<ICompilable>();
            if (compilable == null) throw new ToolException(Exit.Failed, "TIA Portal offers no compile for " + plc.Name);
            CompilerResult result = compilable.Compile();
            Tool.Check();
            Console.WriteLine("compile: " + result.State + ", errors " + result.ErrorCount + ", warnings " + result.WarningCount);
            if (result.ErrorCount > 0 || result.State.ToString() == "Error") throw new ToolException(Exit.Failed, "the project does not compile: " + result.ErrorCount + " errors");
        }

        private static void Load(MethodInfo download, DeviceItem cpu, PlcSoftware plc, Dictionary<string, string> o, string address, DirectoryInfo reports)
        {
            DownloadProvider provider = cpu.GetService<DownloadProvider>();
            if (provider == null) throw new ToolException(Exit.Failed, "TIA Portal offers no download for " + plc.Name);
            Tool.NewConnection();
            Tool.SubscribeLegitimation(provider.Configuration);
            ConfigurationTargetInterface way = Portal.Card(provider.Configuration, o).TargetInterfaces[0];
            ConfigurationAddress online = way.Addresses.Create(address);
            DownloadConfigurationDelegate before = OnQuestion;
            DownloadConfigurationDelegate after = OnQuestionAfter;
            DownloadOptions options = hardware ? DownloadOptions.Hardware | DownloadOptions.Software : DownloadOptions.Software;

            DownloadResult result;
            Tool.Loading = true;
            try { result = (DownloadResult)download.Invoke(provider, new object[] { way, online, before, after, options }); }
            catch (TargetInvocationException ex)
            {
                // A refusal of ours before the load cancels it. Any other error may come from the middle.
                if (Tool.Pending == null && Tool.Done == null) Tool.Done = "the load may have begun, look at the CPU";
                throw ex.InnerException ?? ex;
            }
            finally { Tool.Loading = false; }
            Tool.Done = "the load ran" + (stopped ? " and the CPU was stopped for it" : "") + ", look at the CPU";
            Tool.Check();

            List<string> report = new List<string>();
            report.Add("plc=" + plc.Name);
            report.Add("options=" + options);
            Messages(result.Messages, 0, report);
            report.Add("state=" + result.State + " errors=" + result.ErrorCount + " warnings=" + result.WarningCount + " stopped=" + stopped);
            Portal.WriteLines(reports, "download.txt", report);
            foreach (string line in report) Console.WriteLine(line);
            if (result.State == DownloadResultState.Error || result.ErrorCount > 0)
                throw new ToolException(Exit.Failed, "the load ended with " + result.ErrorCount + " errors (first: " + FirstError(report) + ")");
        }

        // Before the load. An exception here "will cancel download" (page "Downloading to PLC devices").
        private static void OnQuestion(object question)
        {
            Tool.InQuestion = true;
            try { Answer(question); }
            finally { Tool.InQuestion = false; }
        }

        private static void Answer(object question)
        {
            string kind = question.GetType().Name;
            string text = kind + " (" + Tool.Message(question) + ")";
            Console.WriteLine("question: " + text);
            switch (kind)
            {
                case "DownloadConfiguration": return;    // the base class only carries information
                case "CheckBeforeDownload":
                    question.GetType().GetProperty("Checked").SetValue(question, true, null);
                    return;
                case "AllBlocksDownload": Tool.Select(question, "DownloadAllBlocks"); return;
                case "ConsistentBlocksDownload":
                case "AlarmTextLibrariesDownload": Tool.Select(question, "ConsistentDownload"); return;
                case "LoadIdentificationData": Tool.Select(question, "LoadNothing"); return;
                case "ModuleReadAccessPassword":
                case "ModuleWriteAccessPassword": Tool.GivePassword(question); return;
                case "BlockBindingPassword":
                case "PlcMasterSecretPassword":
                    throw Tool.Stop(Exit.Protected, "protected: TIA Portal asks for " + kind + ", which this program does not hold");
                case "SafetyProgram":
                    throw Tool.Stop(Exit.Refused, "refused: the target has a safety program");
                case "OverwriteSystemData":
                    if (!hardware) break;
                    Tool.Select(question, "Overwrite");
                    return;
                case "StopModules":
                    if (!allowStop) throw Tool.Stop(Exit.Refused, "refused: the load needs a stop of the CPU and --allow-stop was not given");
                    Stopping();
                    Tool.Select(question, "StopAll");
                    return;
                case "DataBlockReinitialization":
                    if (!startValues) throw Tool.Stop(Exit.Refused, "refused: the load would set data blocks back to their start values (" + Tool.Message(question) + "); --accept-start-values was not given");
                    Stopping();
                    reset = true;
                    Tool.Select(question, "StopPlcAndReinitialize");
                    return;
            }
            throw Tool.Stop(Exit.Refused, "refused: TIA Portal asks " + text + ", which this program does not answer; load by hand in TIA Portal");
        }

        private static void Stopping()
        {
            stopped = true;
            Tool.Done = "the CPU was asked to stop, look at it";
        }

        // After the load, but before its result and the comparison are known: so the CPU is never started here.
        private static void OnQuestionAfter(object question)
        {
            Tool.Done = "the load ran" + (stopped ? " and the CPU was stopped for it" : "") + ", look at the CPU";
            string kind = question.GetType().Name;
            Console.WriteLine("question after the load: " + kind + " (" + Tool.Message(question) + ")");
            if (kind == "DownloadConfiguration") return;
            if (kind == "StartModules") { Tool.Select(question, "NoAction"); stands = true; return; }
            throw Tool.Stop(Exit.Refused, "TIA Portal asks " + kind + " after the load, which this program does not answer");
        }

        private static void Messages(DownloadResultMessageComposition messages, int level, List<string> lines)
        {
            if (messages == null) return;
            foreach (DownloadResultMessage message in messages)
            {
                lines.Add(new string(' ', level * 2) + message.State + ": " + Tool.OneLine(message.Message));
                Messages(message.Messages, level + 1, lines);
            }
        }

        private static string FirstError(List<string> report)
        {
            foreach (string line in report)
                if (line.TrimStart().StartsWith("Error", StringComparison.Ordinal)) return line.Trim();
            return "no message";
        }
    }
}
