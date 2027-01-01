// Reads with TIA Portal Openness: a station out of a CPU, a project as text. Never writes to a device.
//
//   needs   TIA Portal V16 or later with the products of the project, their licences and the option
//           "TIA Portal Openness"; the Windows user in the group "Siemens TIA Openness"; .NET Framework 4.8
//   build   siemens-tia-build.ps1, once for each version of TIA Portal
//   first   run "siemens-tia-read.exe interfaces --out <empty folder>" by hand on the screen: the firewall of
//           TIA Portal asks once ("Yes to all"), and the names of the network cards are needed below
//   source  https://docs.tia.siemens.cloud/r/en-us/v21.1/tia-portal-openness-api-for-automation-of-engineering-workflows/
//           pages "Uploading PLC device", "Archiving and Retrieving a project", "Exporting blocks", "Generate source
//           from block", "Comparing PLC software", "TIA Portal Openness firewall"; V16: system manual 11/2019, 7.19
//
//   otcenter-bridge tool add "TIA Portal read" --for read --minutes 60 -- C:\OTCenter\tools\siemens-tia-read.exe upload --address "{address}" --interface "<network card>" --out "{folder}"
//   otcenter-bridge tool add "TIA Portal text" --for export --minutes 60 -- C:\OTCenter\tools\siemens-tia-read.exe export --project "{project}" --out "{folder}"
//
// Not run with the maker's software yet.
//
// upload leaves station.zapNN (NN is the version of TIA Portal), text\, blocks.txt and, if there is a reason,
// protected.txt and not-exported.txt. export leaves the same without the archive.
// More options: --interface-number 1, --mode PN/IE, --formats xml,sources,sd,aml or none, --archive-name <file>,
// --upgrade (project of an older TIA Portal), --compile, --allow-missing-products, --user-kind ProjectUser,
// --trust-certificate (takes every certificate the CPU shows: TIA Portal gives no hash to compare).
// Other commands, by hand: fingerprint --address --interface --out, compare --project --plc --interface [--address] --out.
// Passwords come from the environment only: OTC_USER and OTC_PASSWORD for the CPU, OTC_PROJECT_USER and
// OTC_PROJECT_PASSWORD for a protected project.
// Ends with 0 done, 3 protected, 4 not reachable, 5 password refused, else failed. TIA Portal has no documented sign
// for "no answer" in an upload: that ends with 1 and its message.

using System;
using System.Collections.Generic;
using System.IO;
using System.Reflection;
using System.Text;
using Siemens.Engineering;
using Siemens.Engineering.Cax;
using Siemens.Engineering.Compiler;
using Siemens.Engineering.Connection;
using Siemens.Engineering.HW;
using Siemens.Engineering.HW.Features;
using Siemens.Engineering.Online;
using Siemens.Engineering.SW;
using Siemens.Engineering.SW.Blocks;
using Siemens.Engineering.SW.ExternalSources;
using Siemens.Engineering.SW.Tags;
using Siemens.Engineering.SW.Types;
using Siemens.Engineering.SW.Units;
using Siemens.Engineering.Upload;

namespace OtcTools
{
    internal static class Program
    {
        [STAThread]
        private static int Main(string[] args)
        {
            Tool.InstallResolver();                      // before the first Siemens type is touched
            return Tool.Run(delegate(DirectoryInfo scratch) { return Commands.Start(args, scratch); });
        }
    }

    internal static class Commands
    {
        private static readonly string[] Values = { "address", "interface", "interface-number", "mode", "out", "formats", "archive-name", "project", "plc", "user-kind" };
        private static readonly string[] Switches = { "allow-missing-products", "trust-certificate", "upgrade", "compile" };

        internal static string Start(string[] args, DirectoryInfo scratch)
        {
            if (args.Length == 0) throw new ToolException(Exit.Usage, "use: siemens-tia-read.exe upload|export|fingerprint|compare|interfaces --out <empty folder> ...");
            Dictionary<string, string> o = Tool.Parse(args, 1, Values, Switches);
            Tool.TrustCertificate = o.ContainsKey("trust-certificate");
            Tool.UserKind = Tool.Get(o, "user-kind", "ProjectUser");
            Portal.AllowMissing = o.ContainsKey("allow-missing-products");
            DirectoryInfo target = Tool.EmptyFolder(Tool.Need(o, "out"));
            switch (args[0])
            {
                case "upload": return Upload(o, target, scratch);
                case "export": return Export(o, target, scratch);
                case "fingerprint": return Fingerprint(o, target, scratch);
                case "compare": return Compare(o, target, scratch);
                case "interfaces": return Interfaces(target, scratch);
            }
            throw new ToolException(Exit.Usage, "unknown command: " + args[0]);
        }

        // ---------------------------------------------------------------- commands

        private static string Upload(Dictionary<string, string> o, DirectoryInfo target, DirectoryInfo scratch)
        {
            string address = Tool.Address(o);
            Tool.Need(o, "interface");
            Format formats = Formats(o);
            string name = Tool.Get(o, "archive-name", null);
            if (name != null && (Tool.SafeName(name) != name || !System.Text.RegularExpressions.Regex.IsMatch(name, @"\.zap[0-9_]+$")))
                throw new ToolException(Exit.Usage, "--archive-name is a file name that ends with .zapNN: TIA Portal retrieves no other");
            using (TiaPortal tia = Portal.Start())
            {
                Project project = tia.Projects.Create(scratch, "station");
                try
                {
                    UploadResult result = Portal.Station(project, o, address);
                    if (!Portal.Plcs(project).GetEnumerator().MoveNext()) throw new ToolException(Exit.Failed, "the station at " + address + " was read, but it holds no PLC");
                    project.Save();
                    if (name == null) name = "station" + ArchiveExtension(scratch);
                    project.Archive(target, name, ProjectArchivationMode.DiscardRestorableDataAndCompressed);
                    Tool.Check();
                    FileInfo archive = new FileInfo(Path.Combine(target.FullName, name));
                    if (!archive.Exists || archive.Length == 0) throw new ToolException(Exit.Failed, "TIA Portal left no archive of the station");
                    string text = ExportProject(project, target, formats, false, false);
                    return "station read into " + name + ", " + result.WarningCount + " warnings; " + text;
                }
                finally { Portal.Close(project); }
            }
        }

        // station.ap21 of the new project makes .zap21
        private static string ArchiveExtension(DirectoryInfo scratch)
        {
            foreach (FileInfo file in scratch.GetFiles("station.ap*", SearchOption.AllDirectories)) return ".z" + file.Extension.Substring(1);
            throw new ToolException(Exit.Failed, "the version of TIA Portal could not be read from the new project: give --archive-name station.zapNN");
        }

        private static string Export(Dictionary<string, string> o, DirectoryInfo target, DirectoryInfo scratch)
        {
            Format formats = Formats(o);
            FileInfo file = Tool.Project(Tool.Need(o, "project"));
            using (TiaPortal tia = Portal.Start())
            {
                Project project = Portal.OpenCopy(tia, file, scratch, o.ContainsKey("upgrade"));
                try { return ExportProject(project, target, formats, o.ContainsKey("compile"), true); }
                finally { Portal.Close(project); }
            }
        }

        private static string Fingerprint(Dictionary<string, string> o, DirectoryInfo target, DirectoryInfo scratch)
        {
            string address = Tool.Address(o);
            using (TiaPortal tia = Portal.Start())
            {
                Project project = tia.Projects.Create(scratch, "station"); // the manual asks for an open project
                try
                {
                    FingerprintDataProvider provider = tia.GetService<FingerprintDataProvider>();
                    if (provider == null) throw new ToolException(Exit.Failed, "this installation of TIA Portal offers no fingerprints");
                    Tool.SubscribeLegitimation(provider.Configuration);
                    ConfigurationAddress online = Portal.Card(provider.Configuration, o).Addresses.Create(address);
                    OnlineConfigurationDelegate questions = Tool.OnLegitimation;
                    FingerprintDataResult result = provider.GetFingerprintData(online, questions);
                    Tool.Check();
                    List<string> lines = new List<string>();
                    foreach (FingerprintDataItem item in result.FingerprintDataItems)
                        lines.Add(item.FingerprintDataIdentifier + "=" + item.FingerprintDataValue);
                    if (lines.Count == 0) throw new ToolException(Exit.Failed, "the CPU returned no fingerprint (S7-300 has none)");
                    lines.Sort(StringComparer.Ordinal);
                    Portal.WriteLines(target, "fingerprint.txt", lines);
                    return "fingerprint: " + lines.Count + " values";
                }
                finally { Portal.Close(project); }
            }
        }

        private static string Compare(Dictionary<string, string> o, DirectoryInfo target, DirectoryInfo scratch)
        {
            string wanted = Tool.Need(o, "plc");
            string address = o.ContainsKey("address") ? Tool.Address(o) : null;
            FileInfo file = Tool.Project(Tool.Need(o, "project"));
            using (TiaPortal tia = Portal.Start())
            {
                Project project = Portal.OpenCopy(tia, file, scratch, o.ContainsKey("upgrade"));
                try
                {
                    KeyValuePair<DeviceItem, PlcSoftware> plc = Portal.Plc(project, wanted);
                    bool atAddress = address != null && Portal.OnlineAt() != null && !Classic(plc.Key);
                    if (address != null && !atAddress && !Portal.Holds(plc.Key, address))
                        throw new ToolException(Exit.Usage, "this CPU or this version of TIA Portal goes online only with the address of the project, and that is not " + address);
                    List<string> lines = Portal.CompareAt(plc.Key, plc.Value, o, address, atAddress);
                    string text = "different or missing objects: " + lines.Count;
                    lines.Insert(0, text);
                    Portal.WriteLines(target, "compare.txt", lines);
                    return text;
                }
                finally { Portal.Close(project); }
            }
        }

        // S7-300, S7-400 and the CPUs of ET 200S and ET 200pro of that family, by order number.
        private static bool Classic(DeviceItem cpu)
        {
            return System.Text.RegularExpressions.Regex.IsMatch(cpu.TypeIdentifier ?? "", "6ES7 ?(3|4|15[14])");
        }

        private static string Interfaces(DirectoryInfo target, DirectoryInfo scratch)
        {
            using (TiaPortal tia = Portal.Start())
            {
                Project project = tia.Projects.Create(scratch, "station");
                try
                {
                    StationUploadProvider provider = project.GetService<StationUploadProvider>();
                    if (provider == null) throw new ToolException(Exit.Failed, "this installation of TIA Portal offers no station upload");
                    List<string> lines = new List<string>();
                    foreach (ConfigurationMode mode in provider.Configuration.Modes)
                        foreach (ConfigurationPcInterface card in mode.PcInterfaces)
                            lines.Add("mode=" + mode.Name + "\tinterface=" + card.Name + "\tnumber=" + card.Number);
                    if (lines.Count == 0) throw new ToolException(Exit.Failed, "TIA Portal shows no network card of this computer");
                    Portal.WriteLines(target, "interfaces.txt", lines);
                    foreach (string line in lines) Console.WriteLine(line);
                    return "network cards: " + lines.Count;
                }
                finally { Portal.Close(project); }
            }
        }

        // ---------------------------------------------------------------- text export

        [Flags]
        private enum Format { None = 0, Xml = 1, Sources = 2, Sd = 4, Aml = 8 }

        private static Format Formats(Dictionary<string, string> o)
        {
            Format formats = Format.None;
            foreach (string name in Tool.Get(o, "formats", "xml,sources").Split(','))
            {
                switch (name.Trim().ToLowerInvariant())
                {
                    case "xml": formats |= Format.Xml; break;
                    case "sources": formats |= Format.Sources; break;
                    case "sd": formats |= Format.Sd; break;
                    case "aml": formats |= Format.Aml; break;
                    case "none": break;
                    default: throw new ToolException(Exit.Usage, "unknown format: " + name + " (xml, sources, sd, aml, none)");
                }
            }
            return formats;
        }

        private sealed class Notes
        {
            internal readonly List<string> Protected = new List<string>();
            internal readonly List<string> Missed = new List<string>();
            internal readonly List<string> Index = new List<string>();
        }

        // must: the text is all that was asked for, so an export without any text is a failure.
        private static string ExportProject(Project project, DirectoryInfo target, Format formats, bool compile, bool must)
        {
            Notes notes = new Notes();
            DirectoryInfo text = target.CreateSubdirectory("text");
            foreach (KeyValuePair<DeviceItem, PlcSoftware> pair in Portal.Plcs(project))
            {
                PlcSoftware plc = pair.Value;
                DirectoryInfo folder = text.CreateSubdirectory(Tool.SafeName(plc.Name));
                if (compile)
                {
                    ICompilable compilable = plc.GetService<ICompilable>();
                    if (compilable != null)
                    {
                        CompilerResult compiled = compilable.Compile();
                        Console.WriteLine("compile " + plc.Name + ": " + compiled.State + ", errors " + compiled.ErrorCount);
                        if (compiled.ErrorCount > 0) notes.Missed.Add(plc.Name + "\tdoes not compile: " + compiled.ErrorCount + " errors; inconsistent blocks have no export");
                    }
                }
                PlcChecksumProvider checksum = plc.GetService<PlcChecksumProvider>();
                if (checksum != null)
                {
                    PropertyInfo lists = checksum.GetType().GetProperty("TextLists");       // not in the manual of V16
                    Portal.WriteLines(folder, "checksum.txt", new List<string> { "software=" + checksum.Software, "text lists=" + (lists == null ? "" : lists.GetValue(checksum, null)) });
                }
                if (formats == Format.None) continue;
                Part part = new Part { Formats = formats, Notes = notes, Sources = plc.ExternalSourceGroup };
                part.Software(plc.BlockGroup, plc.TypeGroup, plc.TagTableGroup, folder);
                PlcUnitProvider units = plc.GetService<PlcUnitProvider>();
                if (units == null) continue;
                foreach (PlcUnit unit in units.UnitGroup.Units)
                {
                    DirectoryInfo inside = folder.CreateSubdirectory("units").CreateSubdirectory(Tool.SafeName(unit.Name));
                    Part own = new Part { Formats = formats, Notes = notes, Sources = unit.ExternalSourceGroup };
                    own.Software(unit.BlockGroup, unit.TypeGroup, unit.TagTableGroup, inside);
                }
            }
            if ((formats & Format.Xml) != 0) ExportPanels(project, text, notes);
            if ((formats & Format.Aml) != 0) ExportHardware(project, text, notes);
            notes.Index.Sort(StringComparer.Ordinal);
            foreach (FileInfo file in text.GetFiles("*.xml", SearchOption.AllDirectories)) WithoutHeader(file);
            Portal.WriteLines(target, "blocks.txt", notes.Index);
            if (notes.Protected.Count > 0) Portal.WriteLines(target, "protected.txt", notes.Protected);
            if (notes.Missed.Count > 0) Portal.WriteLines(target, "not-exported.txt", notes.Missed);
            int files = 0;
            foreach (FileInfo file in text.GetFiles("*", SearchOption.AllDirectories)) if (file.Name != "checksum.txt") files++;
            if (must && formats != Format.None && files == 0)
                throw notes.Protected.Count > 0 && notes.Missed.Count == 0
                    ? new ToolException(Exit.Protected, "protected: no object of this project may be exported")
                    : new ToolException(Exit.Failed, "nothing of this project could be exported" + (notes.Missed.Count > 0 ? " (first: " + notes.Missed[0].Replace('\t', ' ') + ")" : ""));
            return "text: " + files + " files of " + notes.Index.Count + " blocks, " + notes.Protected.Count + " protected, "
                + notes.Missed.Count + " not exported" + (notes.Missed.Count > 0 ? " (see not-exported.txt)" : "");
        }

        // Devices and networks as AutomationML (CAx). The time of the export stands in the file; it is set to a fixed value, so that two
        // exports can be compared. Whether they are equal otherwise, and whether TIA Portal imports the changed file, was not tried.
        private static void ExportHardware(Project project, DirectoryInfo text, Notes notes)
        {
            CaxProvider cax = project.GetService<CaxProvider>();
            if (cax == null) { notes.Missed.Add("hardware as AML\tthis installation of TIA Portal offers no CAx export"); return; }
            FileInfo file = new FileInfo(Path.Combine(text.FullName, "hardware.aml"));
            FileInfo log = new FileInfo(Path.Combine(Path.GetTempPath(), "otc-cax-" + Guid.NewGuid().ToString("N") + ".log"));
            try
            {
                bool complete = cax.Export(project, file, log);
                if (!complete) notes.Missed.Add("hardware as AML\tTIA Portal reports errors of the CAx export; hardware.aml may be incomplete");
                if (File.Exists(log.FullName)) foreach (string line in File.ReadAllLines(log.FullName)) Console.WriteLine("cax: " + line);
            }
            catch (EngineeringException ex) { notes.Missed.Add("hardware as AML\t" + Tool.OneLine(ex.Message)); }
            finally { File.Delete(log.FullName); }
            if (!File.Exists(file.FullName)) return;
            string all = File.ReadAllText(file.FullName, Encoding.UTF8);
            File.WriteAllText(file.FullName, System.Text.RegularExpressions.Regex.Replace(all, "<LastWritingDateTime>[^<]*<", "<LastWritingDateTime>2000-01-01T00:00:00Z<"), new UTF8Encoding(false));
        }

        private sealed class Part
        {
            internal Format Formats;
            internal Notes Notes;
            internal PlcExternalSourceSystemGroup Sources;

            internal void Software(PlcBlockGroup blocks, PlcTypeSystemGroup types, PlcTagTableSystemGroup tables, DirectoryInfo folder)
            {
                Blocks(blocks, Path.Combine(folder.FullName, "blocks"));
                string typeFolder = Path.Combine(folder.FullName, "types");
                Types(types.Types, typeFolder);
                foreach (PlcTypeUserGroup group in types.Groups) TypeGroup(group, Path.Combine(typeFolder, Tool.SafeName(group.Name)));
                string tagFolder = Path.Combine(folder.FullName, "tags");
                Tables(tables.TagTables, tagFolder);
                foreach (PlcTagTableUserGroup group in tables.Groups) TableGroup(group, Path.Combine(tagFolder, Tool.SafeName(group.Name)));
            }

            private void Blocks(PlcBlockGroup group, string folder)
            {
                foreach (PlcBlock block in group.Blocks) Block(block, folder);
                foreach (PlcBlockUserGroup inner in group.Groups) Blocks(inner, Path.Combine(folder, Tool.SafeName(inner.Name)));
            }

            private void Block(PlcBlock block, string folder)
            {
                string language = block.ProgrammingLanguage.ToString();
                Notes.Index.Add(block.Name + "\tnumber=" + block.Number + "\tlanguage=" + language + "\tmodified=" + block.ModifiedDate.ToString("yyyy-MM-ddTHH:mm:ssZ"));
                bool hidden = Flag(block, "IsKnowHowProtected");
                if (hidden) Notes.Protected.Add(block.Name + "\tknow-how protected: only the interface is exported");
                string name = Tool.SafeName(block.Name);
                Directory.CreateDirectory(folder);
                if ((Formats & Format.Xml) != 0)
                    Try(block.Name + " as xml", delegate { block.Export(new FileInfo(Path.Combine(folder, name + ".xml")), ExportOptions.WithDefaults); });
                if (hidden) return;
                if ((Formats & Format.Sources) != 0)
                {
                    string extension = language == "SCL" ? ".scl" : language == "STL" ? ".awl" : language == "DB" ? ".db" : null;
                    if (extension != null)
                        Try(block.Name + " as source", delegate
                        {
                            Sources.GenerateSource(new List<PlcBlock> { block }, new FileInfo(Path.Combine(folder, name + extension)), GenerateOptions.None);
                        });
                }
                if ((Formats & Format.Sd) != 0) Document(block, block.Name, folder, name);
            }

            private void TypeGroup(PlcTypeUserGroup group, string folder)
            {
                Types(group.Types, folder);
                foreach (PlcTypeUserGroup inner in group.Groups) TypeGroup(inner, Path.Combine(folder, Tool.SafeName(inner.Name)));
            }

            private void Types(PlcTypeComposition types, string folder)
            {
                foreach (PlcType type in types)
                {
                    PlcType item = type;
                    string name = Tool.SafeName(item.Name);
                    Directory.CreateDirectory(folder);
                    if (Flag(item, "IsKnowHowProtected")) Notes.Protected.Add(item.Name + "\tknow-how protected data type");
                    if ((Formats & Format.Xml) != 0)
                        Try(item.Name + " as xml", delegate { item.Export(new FileInfo(Path.Combine(folder, name + ".xml")), ExportOptions.WithDefaults); });
                    if ((Formats & Format.Sources) != 0)
                        Try(item.Name + " as source", delegate
                        {
                            Sources.GenerateSource(new List<PlcType> { item }, new FileInfo(Path.Combine(folder, name + ".udt")), GenerateOptions.None);
                        });
                    if ((Formats & Format.Sd) != 0) Document(item, item.Name, folder, name);
                }
            }

            private void TableGroup(PlcTagTableUserGroup group, string folder)
            {
                Tables(group.TagTables, folder);
                foreach (PlcTagTableUserGroup inner in group.Groups) TableGroup(inner, Path.Combine(folder, Tool.SafeName(inner.Name)));
            }

            private void Tables(PlcTagTableComposition tables, string folder)
            {
                foreach (PlcTagTable table in tables)
                {
                    PlcTagTable item = table;
                    Directory.CreateDirectory(folder);
                    Try(item.Name + " as xml", delegate { item.Export(new FileInfo(Path.Combine(folder, Tool.SafeName(item.Name) + ".xml")), ExportOptions.WithDefaults); });
                }
            }

            // SIMATIC SD: ExportAsDocuments(DirectoryInfo, string), for blocks from V20, for data types from V21.
            private void Document(object item, string label, string folder, string name)
            {
                MethodInfo export = item.GetType().GetMethod("ExportAsDocuments", new Type[] { typeof(DirectoryInfo), typeof(string) });
                if (export == null) { Notes.Missed.Add(label + "\tthis version of TIA Portal has no SD export for it"); return; }
                Try(label + " as SD", delegate
                {
                    object result;
                    try { result = export.Invoke(item, new object[] { new DirectoryInfo(folder), name }); }
                    catch (TargetInvocationException ex) { throw ex.InnerException ?? ex; }
                    string state = result.GetType().GetProperty("State").GetValue(result, null).ToString();
                    if (state == "Error") throw new InvalidOperationException("the SD export ended with State Error");
                });
            }

            // One object that cannot be exported (inconsistent, F-system block, language without source) must not
            // lose all others: it is written down.
            private void Try(string what, Action action)
            {
                try { action(); }
                catch (EngineeringException ex) { Notes.Missed.Add(what + "\t" + Tool.OneLine(ex.Message)); }
                catch (InvalidOperationException ex) { Notes.Missed.Add(what + "\t" + Tool.OneLine(ex.Message)); }
            }
        }

        // The section DocumentInfo tells about the computer that exported and is ignored by an import (V16 manual, page 765).
        // Without its content two exports of the same block are the same file.
        private static void WithoutHeader(FileInfo file)
        {
            string all;
            Encoding encoding;
            using (StreamReader reader = new StreamReader(file.FullName, new UTF8Encoding(false), true)) { all = reader.ReadToEnd(); encoding = reader.CurrentEncoding; }
            int from = all.IndexOf("<DocumentInfo>", StringComparison.Ordinal);
            int to = all.IndexOf("</DocumentInfo>", StringComparison.Ordinal);
            if (from < 0 || to < from) return;
            File.WriteAllText(file.FullName, all.Substring(0, from) + "<DocumentInfo />" + all.Substring(to + "</DocumentInfo>".Length), encoding);
        }

        private static bool Flag(IEngineeringObject item, string attribute)
        {
            try { return Convert.ToBoolean(item.GetAttribute(attribute)); }
            catch (EngineeringException) { return false; }
        }

        // Panels configured with WinCC Basic/Comfort/Advanced: tag tables and screens. dynamic, because the
        // assembly of WinCC is only there when WinCC is installed. Unified panels are another class and are
        // not covered here.
        private static void ExportPanels(Project project, DirectoryInfo text, Notes notes)
        {
            foreach (DeviceItem item in Portal.Items(project))
            {
                SoftwareContainer container = ((IEngineeringServiceProvider)item).GetService<SoftwareContainer>();
                if (container == null || container.Software == null || container.Software.GetType().Name != "HmiTarget") continue;
                dynamic panel = container.Software;
                DirectoryInfo folder = text.CreateSubdirectory(Tool.SafeName((string)panel.Name));
                Tags(panel.TagFolder, folder.FullName + "\\tags", notes);
                Screens(panel.ScreenFolder, folder.FullName + "\\screens", notes);
            }
        }

        private static void Tags(dynamic group, string folder, Notes notes)
        {
            foreach (dynamic table in group.TagTables) ExportPanelObject(table, folder, notes);
            foreach (dynamic inner in group.Folders) Tags(inner, folder + "\\" + Tool.SafeName((string)inner.Name), notes);
        }

        private static void Screens(dynamic group, string folder, Notes notes)
        {
            foreach (dynamic screen in group.Screens) ExportPanelObject(screen, folder, notes);
            foreach (dynamic inner in group.Folders) Screens(inner, folder + "\\" + Tool.SafeName((string)inner.Name), notes);
        }

        private static void ExportPanelObject(dynamic item, string folder, Notes notes)
        {
            string name = (string)item.Name;
            Directory.CreateDirectory(folder);
            try { item.Export(new FileInfo(Path.Combine(folder, Tool.SafeName(name) + ".xml")), ExportOptions.WithDefaults); }
            catch (EngineeringException ex) { notes.Missed.Add(name + "\t" + Tool.OneLine(ex.Message)); }
        }
    }
}
