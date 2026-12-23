using System;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Threading;
using AccessDoodInstaller;

internal static class InstallerChecks
{
    private static int _failed;

    private static void Check(string name, bool passed)
    {
        Console.WriteLine((passed ? "ok      " : "FAILED  ") + name);
        if (!passed) _failed++;
    }

    private static string Error(Action action)
    {
        try { action(); return null; } catch (Exception error) { return error.Message; }
    }

    private static int Main(string[] args)
    {
        string root = Path.Combine(Path.GetTempPath(), "AccessDood-Checks-" + Guid.NewGuid().ToString("N"));
        string game = Path.Combine(root, "game");
        Directory.CreateDirectory(Path.Combine(game, "Data", "Script"));
        try
        {
            File.WriteAllText(Path.Combine(game, "disgaea5.exe"), "game");
            Check("an incomplete game folder is refused", !GameLocator.IsGame(game));
            File.WriteAllText(Path.Combine(game, "Data", "Script", "talk.dat"), "text");
            Check("a game folder is recognised", GameLocator.IsGame(game));
            string InGame(string path) => Path.Combine(game, path.Replace('/', '\\'));
            var token = CancellationToken.None;
            Func<bool> closed = () => false;
            var package = InstallEngine.StagePayload(Assembly.LoadFrom(Path.GetFullPath(args[0])), Path.Combine(root, "payload"), token);
            int backup = 0;
            string Backup() => Path.Combine(root, "backup" + ++backup);
            InstallResult Install(Action<string> beforeWrite = null, Func<bool> running = null) =>
                InstallEngine.Apply(package, game, Backup(), false, token, null, InstallEngine.Obsolete(game), beforeWrite, running ?? closed);

            Check("a running game is refused", Error(() => Install(null, () => true)) != null && !File.Exists(InGame("prism.dll")));
            File.WriteAllText(InGame("dinput8.dll"), "another mod");
            Check("another mod's dinput8.dll is refused and kept", Error(() => Install()) != null
                && File.ReadAllText(InGame("dinput8.dll")) == "another mod" && !File.Exists(InGame("prism.dll")));
            File.Delete(InGame("dinput8.dll"));

            int writes = 0;
            Check("a failed install leaves nothing behind", Error(() => Install(p => { if (++writes == 5) throw new IOException("test"); })) != null
                && Directory.GetFileSystemEntries(game).Length == 2);

            File.WriteAllText(InGame("Tolk.dll"), "not ours");
            var first = Install();
            Check("every file is installed", first.Changed == package.Count && package.All(f => InstallEngine.Hash(InGame(f.Relative)) == f.Hash));
            Check("an unknown Tolk.dll is kept", File.Exists(InGame("Tolk.dll")));
            Check("the installed version is read", GameLocator.InstalledVersion(game) == package.Select(f => f.Relative == "AccessDood/version.txt" ? File.ReadAllText(f.Source).Trim() : null).First(v => v != null));
            Check("a second install changes nothing", Install().Changed == 0);
            File.WriteAllText(InGame("prism.dll"), "damaged");
            Check("a damaged file is repaired", Install().Changed == 1);
            if (args.Length > 1)
            {
                foreach (string file in Directory.GetFiles(args[1], "*.dll")) File.Copy(file, InGame(Path.GetFileName(file)), true);
                Check("an early test version is updated and its speech files removed", Install().Removed == 3
                    && !File.Exists(InGame("Tolk.dll")) && !File.Exists(InGame("nvdaControllerClient64.dll")));
            }
            else File.Delete(InGame("Tolk.dll"));
            File.WriteAllText(InGame("save.txt"), "mine");
            var removed = InstallEngine.Remove(package, game, Backup(), token, null, closed);
            Check("uninstall removes only the mod", removed.Removed == package.Count && File.Exists(InGame("save.txt")) && Directory.GetFileSystemEntries(game).Length == 3);
        }
        finally { Directory.Delete(root, true); }
        return _failed;
    }
}
