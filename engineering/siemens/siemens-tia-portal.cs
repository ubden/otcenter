// Helpers of siemens-tia-read.cs and siemens-tia-download.cs that use TIA Portal Openness: open the
// program and a copy of a project, choose the network card, read a station, go online, compare.
// Built by siemens-tia-build.ps1. The sources stand in the two main files.
// Not run with the maker's software yet.

using System;
using System.Collections;
using System.Collections.Generic;
using System.IO;
using System.Reflection;
using System.Text;
using Siemens.Engineering;
using Siemens.Engineering.Compare;
using Siemens.Engineering.Connection;
using Siemens.Engineering.HW;
using Siemens.Engineering.HW.Features;
using Siemens.Engineering.Online;
using Siemens.Engineering.SW;
using Siemens.Engineering.Upload;

namespace OtcTools
{
    internal static class Portal
    {
        internal static bool AllowMissing = false;

        internal static TiaPortal Start()
        {
            TiaPortal tia;
            using (Tool.WatchOpening()) tia = new TiaPortal(TiaPortalMode.WithoutUserInterface);
            tia.Confirmation += delegate(object sender, ConfirmationEventArgs e) { Tool.Dismiss(e, e.Text); };
            return tia;
        }

        internal static void Close(Project project)
        {
            Tool.Closing = true;
            try { project.Close(); }
            catch (Exception ex) { Console.WriteLine("note: the project was not closed: " + Tool.OneLine(ex.Message)); }
            finally { Tool.Closing = false; }
        }

        // ---------------------------------------------------------------- projects

        // Only ever a copy in our own folder is opened: opening, compiling and going online may write into a project.
        internal static Project OpenCopy(TiaPortal tia, FileInfo file, DirectoryInfo scratch, bool upgrade)
        {
            DirectoryInfo folder = scratch.CreateSubdirectory("project");
            UmacDelegate login = OnProjectLogin;         // called only for a project with user management
            Project project;
            if (file.Extension.StartsWith(".zap", StringComparison.OrdinalIgnoreCase))
                project = upgrade ? tia.Projects.RetrieveWithUpgrade(file, folder, login) : tia.Projects.Retrieve(file, folder, login);
            else
            {
                FileInfo copy = Copy(file, folder);
                project = upgrade ? tia.Projects.OpenWithUpgrade(copy, login) : tia.Projects.Open(copy, login);
            }
            Tool.Check();
            if (project == null) throw new ToolException(Exit.Failed, "TIA Portal did not open the project");
            return project;
        }

        private static FileInfo Copy(FileInfo file, DirectoryInfo target)
        {
            string root = file.Directory.FullName.TrimEnd('\\');
            foreach (string folder in Directory.GetDirectories(root, "*", SearchOption.AllDirectories))
                Directory.CreateDirectory(target.FullName + folder.Substring(root.Length));
            foreach (string item in Directory.GetFiles(root, "*", SearchOption.AllDirectories))
                File.Copy(item, target.FullName + item.Substring(root.Length));
            return new FileInfo(Path.Combine(target.FullName, file.Name));
        }

        private static void OnProjectLogin(UmacCredentials credentials)
        {
            string user = Tool.Variable("OTC_PROJECT_USER");
            string password = Tool.Variable("OTC_PROJECT_PASSWORD");
            if (user == null || password == null) throw Tool.Stop(Exit.Protected, "protected: the project asks for a user; OTC_PROJECT_USER and OTC_PROJECT_PASSWORD are not set");
            credentials.Type = UmacUserType.Project;
            credentials.Name = user;
            credentials.SetPassword(Tool.Secure(password));
        }

        // ---------------------------------------------------------------- the way to the CPU

        internal static ConfigurationPcInterface Card(ConnectionConfiguration configuration, Dictionary<string, string> o)
        {
            string name = Tool.Need(o, "interface");
            string modeName = Tool.Get(o, "mode", "PN/IE");
            int number;
            if (!int.TryParse(Tool.Get(o, "interface-number", "1"), out number)) throw new ToolException(Exit.Usage, "--interface-number is not a number");
            ConfigurationMode mode = configuration.Modes.Find(modeName);
            if (mode == null) throw new ToolException(Exit.Usage, "TIA Portal knows no connection mode " + modeName);
            ConfigurationPcInterface card = mode.PcInterfaces.Find(name, number);
            if (card == null) throw new ToolException(Exit.Usage, "TIA Portal knows no interface '" + name + "' number " + number + "; siemens-tia-read.exe interfaces lists them");
            return card;
        }

        // Reads the station at the address into a new project. Nothing is written to the device.
        internal static UploadResult Station(Project project, Dictionary<string, string> o, string address)
        {
            StationUploadProvider provider = project.GetService<StationUploadProvider>();
            if (provider == null) throw new ToolException(Exit.Failed, "this installation of TIA Portal offers no station upload");
            Tool.NewConnection();
            Tool.SubscribeLegitimation(provider.Configuration);
            ConfigurationAddress online = Card(provider.Configuration, o).Addresses.Create(address);
            UploadConfigurationDelegate questions = OnUpload;
            UploadResult result = provider.StationUpload(online, questions);
            Tool.Check();
            Print(result.Messages, 0);
            Console.WriteLine("upload: " + result.State + ", errors " + result.ErrorCount + ", warnings " + result.WarningCount);
            if (result.State == UploadResultState.Error || result.ErrorCount > 0 || result.UploadedStation == null)
                throw new ToolException(Exit.Failed, "the station was not read completely: " + FirstError(result.Messages));
            return result;
        }

        private static void OnUpload(object question)
        {
            if (Tool.Is(question, "UploadPasswordConfiguration") || Tool.Is(question, "ModuleReadAccessPassword")
                || Tool.Is(question, "ModuleWriteAccessPassword") || Tool.Is(question, "PasswordReadAccess"))
            {
                Tool.GivePassword(question);
                return;
            }
            if (Tool.Is(question, "UploadMissingProducts"))
            {
                if (!AllowMissing)
                    throw Tool.Stop(Exit.Refused, "the station needs products that are not installed here (" + Tool.Message(question) + ")");
                Tool.Select(question, "TryUpload");
                return;
            }
            string kind = question.GetType().Name;
            if (kind == "UploadConfiguration")
            {
                Console.WriteLine("note: " + Tool.Message(question)); // the base class only carries information
                return;
            }
            throw Tool.Stop(Exit.Refused, "unknown question of TIA Portal before the upload: " + kind + " " + Tool.Message(question));
        }

        private static void Print(UploadResultMessageComposition messages, int level)
        {
            if (messages == null) return;
            foreach (UploadResultMessage message in messages)
            {
                Console.WriteLine(new string(' ', level * 2) + message.State + ": " + Tool.OneLine(message.Message));
                Print(message.Messages, level + 1);
            }
        }

        private static string FirstError(UploadResultMessageComposition messages)
        {
            if (messages != null)
                foreach (UploadResultMessage message in messages)
                {
                    if (message.State != UploadResultState.Error) continue;
                    string inner = FirstError(message.Messages);
                    return inner != "no message" ? inner : Tool.OneLine(message.Message);
                }
            return "no message";
        }

        // GoOnline(ConfigurationAddress) is "only possible for Plus-Plcs (Plc1200, Plc1500,...)", and the manual of V16 does
        // not have it, so it is looked up. Null: this version of TIA Portal goes online only with the address of the project.
        internal static MethodInfo OnlineAt()
        {
            return typeof(OnlineProvider).GetMethod("GoOnline", new Type[] { typeof(ConfigurationAddress) });
        }

        internal static List<string> CompareAt(DeviceItem cpu, PlcSoftware plc, Dictionary<string, string> o, string address, bool atAddress)
        {
            OnlineProvider online = cpu.GetService<OnlineProvider>();
            if (online == null) throw new ToolException(Exit.Failed, "TIA Portal offers no online connection for " + plc.Name);
            Tool.NewConnection();
            Tool.SubscribeLegitimation(online.Configuration);
            ConfigurationPcInterface pc = Card(online.Configuration, o);
            OnlineState state;
            if (atAddress)
            {
                try { state = (OnlineState)OnlineAt().Invoke(online, new object[] { pc.Addresses.Create(address) }); }
                catch (TargetInvocationException ex) { throw ex.InnerException ?? ex; }
            }
            else
            {
                if (!online.Configuration.ApplyConfiguration(pc.TargetInterfaces[0])) throw new ToolException(Exit.Failed, "TIA Portal did not take the interface " + pc.Name);
                state = online.GoOnline();
            }
            try
            {
                Tool.Check();
                if (state != OnlineState.Online)         // the manual writes the state as "Not reachable"
                    throw new ToolException(state.ToString() == "Protected" ? Exit.Protected : state.ToString().Equals("NotReachable", StringComparison.OrdinalIgnoreCase) ? Exit.NoAnswer : Exit.Failed, "the CPU is not online: " + state);
                CompareResult result = plc.CompareToOnline();
                Tool.Check();
                List<string> lines = new List<string>();
                int same = Differences(result.RootElement, "", lines);
                if (same == 0 && lines.Count == 0) throw new ToolException(Exit.Failed, "TIA Portal compared nothing, so nobody knows whether the CPU holds this project");
                return lines;
            }
            finally
            {
                try { online.GoOffline(); }
                catch (Exception ex) { Console.WriteLine("note: TIA Portal did not go offline: " + Tool.OneLine(ex.Message)); }
            }
        }

        // Everything that TIA Portal does not call identical is a difference, also a state this program does not know.
        // Gives back how many are identical: "CompareIrrelevant" is neither.
        private static int Differences(CompareResultElement element, string path, List<string> lines)
        {
            string state = element.ComparisonResult.ToString();
            string here = path + "/" + (string.IsNullOrEmpty(element.LeftName) ? element.RightName : element.LeftName);
            int same = state == "ObjectsIdentical" || state == "FolderContentsIdentical" ? 1 : 0;
            if (same == 0 && state != "CompareIrrelevant") lines.Add(state + "\t" + here + "\t" + Tool.OneLine(element.DetailedInformation));
            foreach (CompareResultElement child in element.Elements) same += Differences(child, here, lines);
            return same;
        }

        internal static bool Holds(DeviceItem item, string address)
        {
            NetworkInterface network = ((IEngineeringServiceProvider)item).GetService<NetworkInterface>();
            if (network != null)
                foreach (Node node in network.Nodes)
                {
                    try { if (Convert.ToString(node.GetAttribute("Address")) == address) return true; }
                    catch (EngineeringException) { }     // a node without an address
                }
            foreach (DeviceItem inner in item.DeviceItems)
                if (Holds(inner, address)) return true;
            return false;
        }

        // ---------------------------------------------------------------- walking through a project

        internal static IEnumerable<KeyValuePair<DeviceItem, PlcSoftware>> Plcs(Project project)
        {
            foreach (DeviceItem item in Items(project))
            {
                SoftwareContainer container = ((IEngineeringServiceProvider)item).GetService<SoftwareContainer>();
                PlcSoftware plc = container == null ? null : container.Software as PlcSoftware;
                if (plc != null) yield return new KeyValuePair<DeviceItem, PlcSoftware>(item, plc);
            }
        }

        internal static KeyValuePair<DeviceItem, PlcSoftware> Plc(Project project, string name)
        {
            List<KeyValuePair<DeviceItem, PlcSoftware>> found = new List<KeyValuePair<DeviceItem, PlcSoftware>>();
            List<string> names = new List<string>();
            foreach (KeyValuePair<DeviceItem, PlcSoftware> pair in Plcs(project))
            {
                names.Add(pair.Value.Name);
                if (pair.Value.Name == name) found.Add(pair);
            }
            if (found.Count != 1) throw new ToolException(Exit.Usage, "the project has " + found.Count + " PLCs with the name " + name + "; it has: " + (names.Count == 0 ? "none" : string.Join(", ", names.ToArray())));
            return found[0];
        }

        internal static IEnumerable<DeviceItem> Items(Project project)
        {
            foreach (Device device in Devices(project))
                foreach (DeviceItem item in Deep(device.DeviceItems)) yield return item;
        }

        private static IEnumerable<DeviceItem> Deep(IEnumerable items)
        {
            foreach (DeviceItem item in items)
            {
                yield return item;
                foreach (DeviceItem inner in Deep(item.DeviceItems)) yield return inner;
            }
        }

        private static IEnumerable<Device> Devices(Project project)
        {
            foreach (Device device in project.Devices) yield return device;
            foreach (Device device in project.UngroupedDevicesGroup.Devices) yield return device;
            foreach (DeviceUserGroup group in project.DeviceGroups)
                foreach (Device device in InGroup(group)) yield return device;
        }

        private static IEnumerable<Device> InGroup(DeviceUserGroup group)
        {
            foreach (Device device in group.Devices) yield return device;
            foreach (DeviceUserGroup inner in group.Groups)
                foreach (Device device in InGroup(inner)) yield return device;
        }

        internal static void WriteLines(DirectoryInfo folder, string name, List<string> lines)
        {
            File.WriteAllText(Path.Combine(folder.FullName, name), string.Join("\r\n", lines.ToArray()) + "\r\n", new UTF8Encoding(false));
        }
    }
}
