// Helpers of siemens-sat-read.cs and siemens-sat-restore.cs: arguments, connection, login, exit codes.
// Built by siemens-sat.csproj. The source stands in siemens-sat-read.cs; page numbers are those of the SDK guide.
// Not run with the maker's software yet.

using System;
using System.Collections.Generic;
using System.IO;
using System.Net;
using System.Security.Cryptography;
using System.Text;
using Siemens.Automation.AutomationTool.API;

namespace OtcTools
{
    // 3 to 6 are read by otcenter-bridge; every other number except 0 is a plain failure there. 6: refused by this program.
    internal static class Exit
    {
        internal const int Ok = 0, Failed = 1, Usage = 2, Protected = 3, NoAnswer = 4, SignIn = 5, Refused = 6;
    }

    internal sealed class ToolException : Exception
    {
        internal readonly int Code;
        internal ToolException(int code, string message) : base(message) { Code = code; }
    }

    internal static class Sat
    {
        // What was done to the device. As soon as this is set every failure ends with 1 and tells it: the codes 3 to 6
        // promise that nothing was written.
        internal static string Done = null;

        // True in the program that restores: then a failure before the restore says that nothing was written.
        internal static bool Writes = false;
        private static bool signedIn;
        private static string warned = "";

        // body does the work and gives back the line that is shown at the end.
        internal static int Run(Func<string> body)
        {
            // Not Console.OutputEncoding: that needs a console, and a service has none.
            Console.SetOut(new StreamWriter(Console.OpenStandardOutput(), new UTF8Encoding(false)) { AutoFlush = true });
            Console.SetError(new StreamWriter(Console.OpenStandardError(), new UTF8Encoding(false)) { AutoFlush = true });
            try
            {
                Console.WriteLine(OneLine(body()) + warned);
                return Exit.Ok;
            }
            catch (Exception ex)
            {
                var own = ex as ToolException;
                string text = OneLine(own != null ? own.Message : ex.GetType().Name + ": " + ex.Message);
                // What was done stands first, because the bridge shows only the first 300 characters.
                Console.Error.WriteLine((Done != null ? Done + ": " : Writes ? "nothing was written: " : "") + text);
                if (Done != null) return Exit.Failed;
                int code = own != null ? own.Code : Exit.Failed;
                return Writes && (code == Exit.Failed || code == Exit.Usage) ? Exit.Refused : code;
            }
        }

        private static string OneLine(string text) => text.Replace("\r\n", " ").Replace('\r', ' ').Replace('\n', ' ').Trim();

        internal static Dictionary<string, string> Parse(string[] args, string[] values, string[] switches)
        {
            var found = new Dictionary<string, string>(StringComparer.Ordinal);
            for (int i = 1; i < args.Length; i++)
            {
                if (!args[i].StartsWith("--", StringComparison.Ordinal)) throw new ToolException(Exit.Usage, "unexpected argument: " + args[i]);
                string name = args[i].Substring(2);
                if (name.Contains("password", StringComparison.OrdinalIgnoreCase))
                    throw new ToolException(Exit.Usage, "a password is never taken from the command line: set OTC_USER and OTC_PASSWORD");
                if (found.ContainsKey(name)) throw new ToolException(Exit.Usage, "--" + name + " is given twice");
                if (Array.IndexOf(switches, name) >= 0) { found[name] = "yes"; continue; }
                if (Array.IndexOf(values, name) < 0) throw new ToolException(Exit.Usage, "unknown option: --" + name);
                if (i + 1 >= args.Length || args[i + 1].StartsWith("--", StringComparison.Ordinal)) throw new ToolException(Exit.Usage, "--" + name + " needs a value");
                found[name] = args[++i];
            }
            return found;
        }

        internal static string Need(Dictionary<string, string> o, string name) =>
            o.TryGetValue(name, out string value) && value.Trim().Length > 0 ? value : throw new ToolException(Exit.Usage, "--" + name + " is missing");

        internal static DirectoryInfo EmptyFolder(string path)
        {
            var folder = new DirectoryInfo(Path.GetFullPath(path));
            if (!folder.Exists) throw new ToolException(Exit.Usage, "the output folder does not exist: " + folder.FullName);
            if (folder.GetFileSystemInfos().Length > 0) throw new ToolException(Exit.Usage, "the output folder is not empty: " + folder.FullName);
            return folder;
        }

        // The SDK takes an IPv4 address as uint, first octet in the highest byte (guide: 192.168.0.1 = 0xC0A80001).
        // Only a complete address: "10.1" would be read as 10.0.0.1.
        internal static uint Ip(string text)
        {
            if (!IPAddress.TryParse(text, out IPAddress ip) || ip.ToString() != text || ip.GetAddressBytes().Length != 4) throw new ToolException(Exit.Usage, "not an IPv4 address: " + text);
            byte[] b = ip.GetAddressBytes();
            return ((uint)b[0] << 24) | ((uint)b[1] << 16) | ((uint)b[2] << 8) | b[3];
        }

        // What did not stop the work, the first one only. It goes into the last line, because people see only that.
        internal static void Remark(Result result, string what)
        {
            if (warned.Length > 0 || (result.Succeeded && !result.HasWarnings)) return;
            warned = "; the SDK also reports at the " + what + ": " + (result.Failed ? result.GetErrorDescription(Language.English) : "a warning");
        }

        internal static void Check(Result result, string what)
        {
            Remark(result, what);
            if (result.Succeeded) return;
            int code = result.Error switch
            {
                ErrorCode.AccessDenied or ErrorCode.InsufficientLegitimizationLevel => signedIn ? Exit.SignIn : Exit.Protected,
                ErrorCode.WriteProtected or ErrorCode.FailsafeAccessRequired => Exit.Protected,
                ErrorCode.InvalidPassword or ErrorCode.CouldNotValidatePassword => Exit.SignIn,
                _ => Silent(result.Error) ? Exit.NoAnswer : Exit.Failed
            };
            throw new ToolException(code, (code == Exit.Protected ? "protected: " : "") + what + ": " + result.GetErrorDescription(Language.English));
        }

        // Names of the enumeration ErrorCode, pages 202 to 207. Which one comes when nobody answers is not described.
        private static bool Silent(ErrorCode code) => code is ErrorCode.DeviceNotOnNetwork or ErrorCode.DeviceNotReachable or ErrorCode.IPNotReachable
            or ErrorCode.DeviceNotFound or ErrorCode.ScanNoDevicesFound or ErrorCode.FailedToConnect;

        internal static List<string> Cards(Network network)
        {
            Check(network.QueryNetworkInterfaceCards(out List<string> names), "list of the network cards");
            return names;
        }

        // InsertDeviceByIP (page 90) takes ip, routerIP, subnet, password. The example on page 42 writes the first two in
        // another order; the page of the method and its own example agree with the order used here.
        internal static IProfinetDevice Device(Dictionary<string, string> o)
        {
            string address = Need(o, "address");
            uint ip = Ip(address);
            uint subnet = Ip(o.TryGetValue("subnet", out string mask) ? mask : "255.255.255.0");
            uint router = o.TryGetValue("router", out string gateway) ? Ip(gateway) : 0;
            string card = Need(o, "interface");
            var network = new Network();
            if (!Cards(network).Contains(card)) throw new ToolException(Exit.Usage, "no network card '" + card + "'; siemens-sat-read.exe interfaces lists them");
            Check(network.SetCurrentNetworkInterface(card), "choice of the network card");
            IProfinetDeviceCollection devices = Network.GetEmptyCollection();
            IScanErrorCollection errors = devices.InsertDeviceByIP(ip, router, subnet, null, out IProfinetDevice device);
            if (!errors.Succeeded || device == null)
            {
                var codes = new List<ErrorCode>();
                foreach (IScanErrorEvent e in errors) codes.Add(e.Code);
                throw new ToolException(codes.Count > 0 && codes.TrueForAll(Silent) ? Exit.NoAnswer : Exit.Failed,
                    "no supported device was found at " + address + (codes.Count == 0 ? "" : ": " + string.Join(", ", codes)));
            }
            Authorize(device, o.TryGetValue("certificate", out string known) ? known : null);
            Check(device.RefreshStatus(), "status of the device");
            return device;
        }

        private static void Authorize(IProfinetDevice device, string known)
        {
            if (device is ICPU cpu)
            {
                if (cpu.CertificateStore.Count > 0)
                {
                    var seen = new List<string>();
                    foreach (ICertificate certificate in cpu.CertificateStore) seen.Add(Convert.ToHexString(SHA256.HashData(certificate.Data)));
                    if (known == null || !seen.Exists(s => string.Equals(s, known.Replace(":", ""), StringComparison.OrdinalIgnoreCase)))
                        throw new ToolException(Exit.Refused, "the certificate of the CPU is not known here; compare it with the CPU and give it with --certificate; SHA-256 seen: " + string.Join(", ", seen));
                    Check(cpu.SetTrustCertificateStore(TrustCertificateType.Always), "trust in the certificate");
                }
                // SetPassword on a CPU that is not protected is a "critical error exception": ask first (pages 39 and 163).
                if (cpu.Protected) Check(cpu.SetPassword(Login("the CPU")), "login at the CPU");
            }
            else if (device is IHMI hmi && hmi.Protected)
            {
                Check(hmi.SetPassword(Login("the panel")), "login at the panel");
            }
        }

        // With a user name: a user of the project in the CPU. Without: the password of an access level.
        internal static AuthorizationData Login(string who, string prefix = "OTC")
        {
            string password = Environment.GetEnvironmentVariable(prefix + "_PASSWORD");
            string user = Environment.GetEnvironmentVariable(prefix + "_USER");
            if (string.IsNullOrEmpty(password)) throw new ToolException(Exit.Protected, "protected: " + who + " asks for a password and " + prefix + "_PASSWORD is not set");
            if (prefix == "OTC") signedIn = true;
            return string.IsNullOrEmpty(user)
                ? new AuthorizationData(ConnectionType.AccessLevel, "", password)
                : new AuthorizationData(ConnectionType.LocalProjectUser, user, password);
        }

        // Unified Comfort Panels need Ethernet, the others PN_IE, which is the default (page 185).
        internal static void Channel(IHMI hmi, Dictionary<string, string> o)
        {
            if (!o.TryGetValue("channel", out string name)) return;
            if (name != "PN_IE" && name != "Ethernet") throw new ToolException(Exit.Usage, "--channel is PN_IE or Ethernet");
            Check(hmi.SetTransferChannel(name == "PN_IE" ? HMITransferChannel.PN_IE : HMITransferChannel.Ethernet), "transfer channel");
            Check(hmi.RefreshStatus(), "status of the panel");
        }

        // After a restore the device may start again. Asks for its status until it answers, 40 times at most: ten minutes,
        // or as OTC_SAT_WAIT_SECONDS says for each pause.
        internal static void WaitFor(IProfinetDevice device, string what)
        {
            int pause = int.TryParse(Environment.GetEnvironmentVariable("OTC_SAT_WAIT_SECONDS"), out int seconds) && seconds > 0 ? seconds : 15;
            Result last = device.RefreshStatus();
            for (int i = 0; i < 40 && last.Failed; i++) { System.Threading.Thread.Sleep(pause * 1000); last = device.RefreshStatus(); }
            if (last.Failed) Check(last, what);
        }
    }
}
