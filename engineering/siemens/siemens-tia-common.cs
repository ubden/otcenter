// Helpers of siemens-tia-read.cs and siemens-tia-download.cs that name no Siemens type.
// They must work before the Siemens assemblies are found; the folder of those is written into
// BuildInfo by siemens-tia-build.ps1. C# 5, so the compiler that Windows brings along can build it.
// Not run with the maker's software yet.

using System;
using System.Collections;
using System.Collections.Generic;
using System.IO;
using System.Net;
using System.Reflection;
using System.Security;
using System.Text;
using System.Threading;

namespace OtcTools
{
    // 3 to 6 are read by otcenter-bridge; every other number except 0 is a plain failure there.
    internal static class Exit
    {
        internal const int Ok = 0;
        internal const int Failed = 1;
        internal const int Usage = 2;
        internal const int Protected = 3;
        internal const int NoAnswer = 4;
        internal const int SignIn = 5;
        internal const int Refused = 6;             // by this tool
    }

    internal sealed class ToolException : Exception
    {
        internal readonly int Code;
        internal ToolException(int code, string message) : base(message) { Code = code; }
    }

    internal static class Tool
    {
        // Why a callback stopped the action. TIA Portal wraps the exception of a callback, and nothing says that it
        // passes on the one of an event, so the reason is kept here and wins over everything else.
        internal static ToolException Pending;

        // What was done to the CPU so far. As soon as this is set every failure ends with 1 and tells it: the codes
        // 3 to 6 promise that nothing was written.
        internal static string Done;

        // True in the program that loads: then a failure before the load says that nothing was written.
        internal static bool Writes = false;

        // True while a project is closed: then a question about saving is answered with No.
        internal static bool Closing;

        // Loading: the call that loads is running. InQuestion: it asks something before it loads; an exception there is
        // documented to cancel the load. Every other refusal during that call may come from the middle of it.
        internal static bool Loading = false, InQuestion = false;

        private static DirectoryInfo scratch;

        internal static void InstallResolver()
        {
            AppDomain.CurrentDomain.AssemblyResolve += delegate(object sender, ResolveEventArgs e)
            {
                AssemblyName wanted = new AssemblyName(e.Name);
                if (!wanted.Name.StartsWith("Siemens.Engineering", StringComparison.OrdinalIgnoreCase)) return null;
                string file = Path.Combine(BuildInfo.PublicApi, wanted.Name + ".dll");
                return File.Exists(file) ? Assembly.LoadFrom(file) : null;
            };
        }

        // body does the work and gives back the line that is shown at the end.
        internal static int Run(Func<DirectoryInfo, string> body)
        {
            // Not Console.OutputEncoding: that needs a console, and a service has none.
            Console.SetOut(Utf8(Console.OpenStandardOutput()));
            Console.SetError(Utf8(Console.OpenStandardError()));
            try
            {
                string last;
                scratch = Directory.CreateDirectory(Path.Combine(Path.GetTempPath(), "otc-tia-" + Guid.NewGuid().ToString("N")));
                try { last = body(scratch); }
                finally { RemoveScratch(); }
                Check();
                Console.WriteLine(OneLine(last));
                return Exit.Ok;
            }
            catch (Exception ex)
            {
                if (Pending != null) return Report(Pending.Code, Pending.Message);
                for (Exception e = ex; e != null; e = e.InnerException)
                {
                    ToolException own = e as ToolException;
                    if (own != null) return Report(own.Code, own.Message);
                }
                string kind = ex.GetType().Name;
                if (kind == "EngineeringSecurityException")
                    return Report(Exit.Failed, "TIA Portal refused this program: is this Windows user in the group 'Siemens TIA Openness' and was the exe allowed? " + ex.Message);
                if (kind == "LicenseNotFoundException")
                    return Report(Exit.Failed, "TIA Portal found no licence: " + ex.Message);
                return Report(Exit.Failed, kind + ": " + ex.Message);
            }
        }

        private static StreamWriter Utf8(Stream stream)
        {
            StreamWriter writer = new StreamWriter(stream, new UTF8Encoding(false));
            writer.AutoFlush = true;
            return writer;
        }

        // One line on stderr. What was done stands first, because the bridge shows only the first 300 characters.
        private static int Report(int code, string message)
        {
            string before = Done != null ? Done + ": " : Writes ? "nothing was written: " : "";
            Console.Error.WriteLine(before + OneLine(message));
            if (Done != null) return Exit.Failed;
            return Writes && (code == Exit.Failed || code == Exit.Usage) ? Exit.Refused : code;
        }

        internal static ToolException Stop(int code, string message)
        {
            if (Pending == null) Pending = new ToolException(code, message);     // the first reason is the real one
            if (Loading && !InQuestion && Done == null) Done = "the load may have begun, look at the CPU";
            return Pending;
        }

        // After every call that may have asked something: a refusal counts even when no exception came back.
        internal static void Check()
        {
            if (Pending != null) throw Pending;
        }

        internal static string OneLine(string text)
        {
            if (text == null) return "";
            return text.Replace("\r\n", " | ").Replace('\n', ' ').Replace('\r', ' ').Trim();
        }

        // Ends this program when TIA Portal does not open: its firewall asks on the screen, and nobody may sit there.
        // Ten minutes, or OTC_TIA_OPEN_SECONDS.
        internal static IDisposable WatchOpening()
        {
            string text = Variable("OTC_TIA_OPEN_SECONDS");
            int seconds;
            if (text == null || !int.TryParse(text, out seconds) || seconds < 1) seconds = 600;
            return new Timer(delegate
            {
                Console.Error.WriteLine("TIA Portal did not open within " + seconds + " seconds. Its firewall may be asking on the screen: start this exe once by hand and answer there");
                RemoveScratch();
                System.Environment.Exit(Writes && Done == null ? Exit.Refused : Exit.Failed);
            }, null, seconds * 1000L, Timeout.Infinite);
        }

        // --name value and --switch. What is not listed is refused, and so is a password on the command line.
        internal static Dictionary<string, string> Parse(string[] args, int first, string[] values, string[] switches)
        {
            Dictionary<string, string> found = new Dictionary<string, string>(StringComparer.Ordinal);
            for (int i = first; i < args.Length; i++)
            {
                if (!args[i].StartsWith("--", StringComparison.Ordinal)) throw new ToolException(Exit.Usage, "unexpected argument: " + args[i]);
                string name = args[i].Substring(2);
                if (name.IndexOf("password", StringComparison.OrdinalIgnoreCase) >= 0)
                    throw new ToolException(Exit.Usage, "a password is never taken from the command line: set OTC_USER and OTC_PASSWORD");
                if (found.ContainsKey(name)) throw new ToolException(Exit.Usage, "--" + name + " is given twice");
                if (Array.IndexOf(switches, name) >= 0) { found[name] = "yes"; continue; }
                if (Array.IndexOf(values, name) < 0) throw new ToolException(Exit.Usage, "unknown option: --" + name);
                if (i + 1 >= args.Length || args[i + 1].StartsWith("--", StringComparison.Ordinal)) throw new ToolException(Exit.Usage, "--" + name + " needs a value");
                found[name] = args[++i];
            }
            return found;
        }

        internal static string Need(Dictionary<string, string> options, string name)
        {
            string value;
            if (!options.TryGetValue(name, out value) || value.Trim().Length == 0) throw new ToolException(Exit.Usage, "--" + name + " is missing");
            return value;
        }

        internal static string Get(Dictionary<string, string> options, string name, string otherwise)
        {
            string value;
            return options.TryGetValue(name, out value) ? value : otherwise;
        }

        // Only a complete IPv4 address: "10.1" would be read as 10.0.0.1.
        internal static string Address(Dictionary<string, string> options)
        {
            string text = Need(options, "address");
            IPAddress address;
            if (!IPAddress.TryParse(text, out address) || address.ToString() != text || address.GetAddressBytes().Length != 4)
                throw new ToolException(Exit.Usage, "not an IPv4 address: " + text);
            return text;
        }

        internal static DirectoryInfo EmptyFolder(string path)
        {
            DirectoryInfo folder = new DirectoryInfo(Path.GetFullPath(path));
            if (!folder.Exists) throw new ToolException(Exit.Usage, "the output folder does not exist: " + folder.FullName);
            if (folder.GetFileSystemInfos().Length > 0) throw new ToolException(Exit.Usage, "the output folder is not empty: " + folder.FullName);
            return folder;
        }

        // A project is given as its file or as the folder that holds it.
        internal static FileInfo Project(string path)
        {
            string full = Path.GetFullPath(path);
            if (File.Exists(full))
            {
                if (!IsProject(new FileInfo(full))) throw new ToolException(Exit.Usage, "not a project of TIA Portal (.apNN, .zapNN): " + full);
                return new FileInfo(full);
            }
            if (!Directory.Exists(full)) throw new ToolException(Exit.Usage, "no such project: " + full);
            List<FileInfo> found = new List<FileInfo>();
            foreach (FileInfo file in new DirectoryInfo(full).GetFiles())
                if (IsProject(file)) found.Add(file);
            if (found.Count != 1) throw new ToolException(Exit.Usage, "the folder holds " + found.Count + " projects of TIA Portal (.apNN, .zapNN), exactly one is needed: " + full);
            return found[0];
        }

        private static bool IsProject(FileInfo file)
        {
            return System.Text.RegularExpressions.Regex.IsMatch(file.Extension, @"^\.z?ap[0-9_]+$", System.Text.RegularExpressions.RegexOptions.IgnoreCase);
        }

        private static void RemoveScratch()
        {
            try { if (scratch != null && Directory.Exists(scratch.FullName)) scratch.Delete(true); }
            catch (Exception ex) { Console.WriteLine("note: the working folder could not be removed: " + scratch.FullName + " (" + OneLine(ex.Message) + ")"); }
        }

        internal static string Variable(string name)
        {
            string value = System.Environment.GetEnvironmentVariable(name);
            return string.IsNullOrEmpty(value) ? null : value;
        }

        internal static SecureString Secure(string text)
        {
            SecureString secret = new SecureString();
            foreach (char c in text) secret.AppendChar(c);
            secret.MakeReadOnly();
            return secret;
        }

        private static readonly HashSet<string> Reserved = new HashSet<string>(StringComparer.OrdinalIgnoreCase)
        {
            "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8", "COM9",
            "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9"
        };

        // A block may have a name that Windows forbids for a file, or that means a device there, such as AUX.
        internal static string SafeName(string name)
        {
            StringBuilder safe = new StringBuilder();
            char[] forbidden = Path.GetInvalidFileNameChars();
            foreach (char c in name)
            {
                if (Array.IndexOf(forbidden, c) >= 0 || c == '%') safe.Append('%').Append(((int)c).ToString("X2"));
                else safe.Append(c);
            }
            string text = safe.ToString().TrimEnd('.', ' ');
            if (text.Length == 0 || Reserved.Contains(text.Split('.')[0].Trim())) text = "_" + text;
            return text;
        }

        // ---- questions of TIA Portal; their types differ between its versions, so they are told apart by name ----

        internal static bool Is(object item, string typeName)
        {
            for (Type t = item.GetType(); t != null; t = t.BaseType)
                if (t.Name == typeName) return true;
            return false;
        }

        internal static string Message(object item)
        {
            PropertyInfo p = item.GetType().GetProperty("Message");
            object value = p == null ? null : p.GetValue(item, null);
            return value == null ? "" : OneLine(value.ToString());
        }

        internal static void Select(object item, string choice)
        {
            PropertyInfo p = item.GetType().GetProperty("CurrentSelection");
            if (p == null) throw Stop(Exit.Failed, item.GetType().Name + " has no CurrentSelection in this version of TIA Portal");
            foreach (string name in Enum.GetNames(p.PropertyType))
                if (string.Equals(name, choice, StringComparison.OrdinalIgnoreCase))
                {
                    p.SetValue(item, Enum.Parse(p.PropertyType, name), null);
                    return;
                }
            throw Stop(Exit.Failed, item.GetType().Name + " has no choice " + choice + " in this version of TIA Portal");
        }

        // A dialog of TIA Portal, which would wait for ever: takes the choice that does nothing and keeps the reason.
        internal static void Dismiss(object dialog, string text)
        {
            object choices = dialog.GetType().GetProperty("Choices").GetValue(dialog, null);
            List<string> offered = new List<string>();
            IEnumerable list = choices as IEnumerable;
            if (list != null && !(choices is string)) foreach (object c in list) offered.Add(Convert.ToString(c));
            else foreach (string c in Convert.ToString(choices).Split(',')) offered.Add(c.Trim());

            ToolException reason = Closing ? null : Stop(Exit.Refused, "TIA Portal asked something this tool does not answer: " + text);
            PropertyInfo result = dialog.GetType().GetProperty("Result");
            foreach (string quiet in Closing ? new string[] { "No" } : new string[] { "Abort", "Cancel", "No" })
                if (offered.Contains(quiet) && Enum.IsDefined(result.PropertyType, quiet))
                {
                    result.SetValue(dialog, Enum.Parse(result.PropertyType, quiet), null);
                    PropertyInfo handled = dialog.GetType().GetProperty("IsHandled");
                    if (handled != null && handled.CanWrite) handled.SetValue(dialog, true, null);
                    return;
                }
            throw reason ?? new ToolException(Exit.Refused, "TIA Portal asked something this tool does not answer: " + text);
        }

        private static readonly HashSet<string> asked = new HashSet<string>();

        // Each new connection to the CPU asks again.
        internal static void NewConnection() { asked.Clear(); }

        // Hands over the password of the owner, once for each kind of question of one connection. A second question of
        // the same kind counts as "not accepted", so a wrong password is tried once and no more.
        internal static void GivePassword(object item)
        {
            string kind = item.GetType().Name;
            string password = Variable("OTC_PASSWORD");
            if (password == null) throw Stop(Exit.Protected, "protected: the device asks for a password (" + kind + ") and OTC_PASSWORD is not set");
            if (!asked.Add(kind)) throw Stop(Exit.SignIn, "the device did not accept the password (" + kind + ")");
            MethodInfo set = item.GetType().GetMethod("SetPassword", new Type[] { typeof(SecureString) });
            if (set == null) throw Stop(Exit.Failed, kind + " has no SetPassword in this version of TIA Portal");
            set.Invoke(item, new object[] { Secure(password) });
        }

        // ---- TLS certificate and user of the CPU (event OnlineLegitimation) ----

        internal static bool TrustCertificate;
        internal static string UserKind = "ProjectUser";

        internal static void SubscribeLegitimation(object connectionConfiguration)
        {
            EventInfo legitimation = connectionConfiguration.GetType().GetEvent("OnlineLegitimation");
            if (legitimation == null) return;        // not there in V16, which knows no TLS connection to a CPU
            MethodInfo handler = typeof(Tool).GetMethod("OnLegitimation", BindingFlags.Static | BindingFlags.NonPublic);
            legitimation.AddEventHandler(connectionConfiguration, Delegate.CreateDelegate(legitimation.EventHandlerType, handler));
        }

        internal static void OnLegitimation(object item)
        {
            if (Is(item, "TlsVerificationConfiguration"))
            {
                object plc = item.GetType().GetProperty("PlcName").GetValue(item, null);
                object info = item.GetType().GetProperty("VerificationInfo").GetValue(item, null);
                string text = OneLine(plc + ": " + info);
                // TIA Portal gives a text and no hash, so there is nothing to compare: the owner trusts or not.
                if (!TrustCertificate)
                    throw Stop(Exit.Refused, "the certificate of the CPU is not trusted (" + text + "); check it once in TIA Portal and add --trust-certificate");
                Console.WriteLine("certificate accepted by --trust-certificate: " + text);
                Select(item, "Trusted");
                return;
            }
            if (Is(item, "OnlineAuthenticationConfiguration"))
            {
                object credentials = item.GetType().GetProperty("OnlineCredentials").GetValue(item, null);
                PropertyInfo type = credentials.GetType().GetProperty("Type");
                if (!Enum.IsDefined(type.PropertyType, UserKind)) throw Stop(Exit.Usage, "--user-kind is one of " + string.Join(", ", Enum.GetNames(type.PropertyType)));
                type.SetValue(credentials, Enum.Parse(type.PropertyType, UserKind), null);
                if (UserKind == "AnonymousUser") return;
                if (UserKind != "PasswordOnly")
                {
                    string user = Variable("OTC_USER");
                    if (user == null) throw Stop(Exit.Protected, "protected: the CPU asks for a user and OTC_USER is not set");
                    credentials.GetType().GetProperty("Name").SetValue(credentials, user, null);
                }
                GivePassword(credentials);
                return;
            }
            if (Is(item, "OnlinePasswordConfiguration") || Is(item, "OnlineReadAccessPassword"))
            {
                GivePassword(item);
                return;
            }
            throw Stop(Exit.Refused, "unknown question of TIA Portal: " + item.GetType().Name + " " + Message(item));
        }
    }
}
