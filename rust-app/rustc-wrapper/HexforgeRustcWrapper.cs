using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;

internal static class Program
{
    private static string Quote(string value)
    {
        if (string.IsNullOrEmpty(value)) return "\"\"";
        if (value.IndexOfAny(new[] { ' ', '\t', '"' }) < 0) return value;
        return "\"" + value.Replace("\\", "\\\\").Replace("\"", "\\\"") + "\"";
    }

    private static string FindTool(string envName, string fallback)
    {
        var value = Environment.GetEnvironmentVariable(envName);
        if (!string.IsNullOrWhiteSpace(value) && File.Exists(value)) return value;
        return fallback;
    }

    private static void SignFile(string file)
    {
        if (!File.Exists(file)) return;
        var signTool = FindTool(
            "HEXFORGE_SIGNTOOL",
            @"C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\x64\signtool.exe"
        );
        var pfx = FindTool("HEXFORGE_PFX", Path.Combine(Path.GetTempPath(), "hexforge-local.pfx"));
        var password = Environment.GetEnvironmentVariable("HEXFORGE_PFX_PASS") ?? "hexforge";
        if (!File.Exists(signTool) || !File.Exists(pfx)) return;

        var info = new ProcessStartInfo
        {
            FileName = signTool,
            Arguments = "sign /f " + Quote(pfx) + " /p " + Quote(password) + " /fd SHA256 " + Quote(file),
            UseShellExecute = false,
            CreateNoWindow = true,
            RedirectStandardOutput = true,
            RedirectStandardError = true
        };
        using (var process = Process.Start(info))
        {
            process.WaitForExit();
            if (process.ExitCode != 0)
            {
                Console.Error.WriteLine("hexforge-sign: no se pudo firmar " + file);
                Console.Error.WriteLine(process.StandardError.ReadToEnd());
            }
        }
    }

    public static int Main(string[] args)
    {
        if (args.Length < 2)
        {
            Console.Error.WriteLine("hexforge-rustc-wrapper: faltan argumentos");
            return 1;
        }

        var rustc = args[0];
        var rustcArgs = args.Skip(1).ToArray();
        var commandLine = string.Join(" ", rustcArgs.Select(Quote));

        var info = new ProcessStartInfo
        {
            FileName = rustc,
            Arguments = commandLine,
            UseShellExecute = false,
            CreateNoWindow = true,
            RedirectStandardOutput = true,
            RedirectStandardError = true
        };
        using (var process = Process.Start(info))
        {
            // Drain both pipes concurrently: reading one to completion first can
            // deadlock when the other pipe buffer fills (rustc warnings/errors).
            var stdoutTask = process.StandardOutput.ReadToEndAsync();
            var stderrTask = process.StandardError.ReadToEndAsync();
            process.WaitForExit();
            Console.Out.Write(stdoutTask.Result);
            Console.Error.Write(stderrTask.Result);
            if (process.ExitCode != 0) return process.ExitCode;
        }

        string outDir = null;
        string crateName = null;
        var procMacro = false;
        for (var i = 0; i < rustcArgs.Length; i++)
        {
            if (rustcArgs[i] == "--out-dir" && i + 1 < rustcArgs.Length) outDir = rustcArgs[++i];
            else if (rustcArgs[i] == "--crate-name" && i + 1 < rustcArgs.Length) crateName = rustcArgs[++i];
            else if (rustcArgs[i] == "--crate-type" && i + 1 < rustcArgs.Length)
            {
                var crateType = rustcArgs[i + 1];
                if (crateType.IndexOf("proc-macro", StringComparison.OrdinalIgnoreCase) >= 0 ||
                    crateType.IndexOf("cdylib", StringComparison.OrdinalIgnoreCase) >= 0)
                    procMacro = true;
            }
        }

        if (string.IsNullOrEmpty(outDir) || string.IsNullOrEmpty(crateName) || !Directory.Exists(outDir))
            return 0;

        var exact = Path.Combine(outDir, crateName + ".exe");
        if (File.Exists(exact)) SignFile(exact);

        var buildScript = Path.Combine(outDir, "build_script_build.exe");
        if (File.Exists(buildScript)) SignFile(buildScript);

        if (procMacro)
        {
            foreach (var dll in Directory.GetFiles(outDir, "*.dll"))
            {
                if (Path.GetFileNameWithoutExtension(dll)
                    .StartsWith(crateName, StringComparison.OrdinalIgnoreCase))
                    SignFile(dll);
            }
        }

        return 0;
    }
}
