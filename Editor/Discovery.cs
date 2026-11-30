using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Text.RegularExpressions;
using Packages.OpenIdea.Editor.Util;
using Unity.CodeEditor;
using UnityEngine;
using Debug = UnityEngine.Debug;

namespace Packages.OpenIdea.Editor
{
  internal interface IDiscovery
  {
    CodeEditor.Installation[] PathCallback();
  }

  /// <summary>
  /// 이 PC에 설치된 OpenIDEA를 찾는다.
  /// macOS에서는 .app 번들 경로, Windows/Linux에서는 실행 파일 경로를 설치 경로로 쓴다.
  /// </summary>
  internal class Discovery : IDiscovery
  {
    internal const string BundleIdentifier = "ai.l0ng.openidea";
    private const string ProductName = "OpenIDEA";

    private static CodeEditor.Installation[] s_Cached;

    public CodeEditor.Installation[] PathCallback()
    {
      // Preferences 창을 열 때마다 호출되므로 매번 새로 찾는다(목록이 짧아 비용이 작다).
      var result = FindInstallations().ToList();

      var current = OpenIdeaScriptEditor.CurrentEditor;
      if (IsOpenIdeaInstallation(current) && FileSystemUtil.EditorPathExists(current) &&
          result.All(a => !SamePath(a.Path, current)))
      {
        // Browse... 로 직접 지정한 위치
        result.Add(new CodeEditor.Installation { Path = current, Name = GetPresentation(current, true) });
      }

      s_Cached = result.ToArray();
      return s_Cached;
    }

    internal static CodeEditor.Installation[] CachedInstallations => s_Cached ?? (s_Cached = FindInstallations().ToArray());

    internal static IEnumerable<CodeEditor.Installation> FindInstallations()
    {
      var seen = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
      foreach (var path in CandidatePaths())
      {
        string full;
        try
        {
          if (!FileSystemUtil.EditorPathExists(path)) continue;
          full = Path.GetFullPath(path).TrimEnd('/', '\\');
        }
        catch (Exception)
        {
          continue;
        }

        if (!seen.Add(full)) continue;
        yield return new CodeEditor.Installation { Path = full, Name = GetPresentation(full, false) };
      }
    }

    private static IEnumerable<string> CandidatePaths()
    {
      var home = Environment.GetFolderPath(Environment.SpecialFolder.Personal);
      switch (SystemInfo.operatingSystemFamily)
      {
        case OperatingSystemFamily.MacOSX:
          foreach (var dir in new[] { "/Applications", Path.Combine(home, "Applications") })
          {
            if (!Directory.Exists(dir)) continue;
            string[] apps;
            try { apps = Directory.GetDirectories(dir, ProductName + "*.app"); }
            catch (Exception) { continue; }
            foreach (var app in apps.OrderBy(a => a, StringComparer.OrdinalIgnoreCase))
              yield return app;
          }

          foreach (var app in SpotlightLookup())
            yield return app;
          break;

        case OperatingSystemFamily.Windows:
          var localAppData = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
          var programFiles = Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles);
          foreach (var root in new[]
                   {
                     Path.Combine(localAppData, ProductName),
                     Path.Combine(localAppData, "Programs", ProductName),
                     Path.Combine(programFiles, ProductName),
                   })
          {
            yield return Path.Combine(root, "OpenIDEA.exe");
            yield return Path.Combine(root, "openidea.exe");
          }

          foreach (var exe in SearchPath("openidea.exe"))
            yield return exe;
          break;

        default:
          yield return "/usr/bin/openidea";
          yield return "/usr/local/bin/openidea";
          yield return "/opt/OpenIDEA/openidea";
          yield return Path.Combine(home, ".local/bin/openidea");
          foreach (var exe in SearchPath("openidea"))
            yield return exe;
          break;
      }
    }

    private static IEnumerable<string> SearchPath(string fileName)
    {
      var pathEnv = Environment.GetEnvironmentVariable("PATH");
      if (string.IsNullOrEmpty(pathEnv)) yield break;
      foreach (var dir in pathEnv.Split(Path.PathSeparator))
      {
        if (string.IsNullOrWhiteSpace(dir)) continue;
        string candidate;
        try { candidate = Path.Combine(dir.Trim(), fileName); }
        catch (Exception) { continue; }
        if (File.Exists(candidate)) yield return candidate;
      }
    }

    /// <summary>표준 위치 밖(예: 다운로드 폴더)에 둔 OpenIDEA.app을 Spotlight로 찾는다.</summary>
    private static IEnumerable<string> SpotlightLookup()
    {
      var output = "";
      try
      {
        using (var process = new Process())
        {
          process.StartInfo = new ProcessStartInfo
          {
            FileName = "/usr/bin/mdfind",
            Arguments = $"\"kMDItemCFBundleIdentifier == '{BundleIdentifier}'\"",
            UseShellExecute = false,
            RedirectStandardOutput = true,
            RedirectStandardError = true,
            CreateNoWindow = true,
          };
          process.Start();
          var read = process.StandardOutput.ReadToEndAsync();
          if (!process.WaitForExit(2000))
          {
            try { process.Kill(); } catch (Exception) { /* ignore */ }
          }
          else
          {
            output = read.Result;
          }
        }
      }
      catch (Exception)
      {
        // mdfind이 없거나 Spotlight가 꺼져 있으면 표준 위치만 쓴다.
      }

      return output.Split(new[] { '\n' }, StringSplitOptions.RemoveEmptyEntries)
        .Select(a => a.Trim())
        .Where(a => a.EndsWith(".app", StringComparison.OrdinalIgnoreCase));
    }

    internal static bool IsOpenIdeaInstallation(string path)
    {
      if (string.IsNullOrEmpty(path))
        return false;
      if (UnityEditor.AssetDatabase.IsAssetImportWorkerProcess())
        return false;
      if (UnityEditor.MPE.ProcessService.level == UnityEditor.MPE.ProcessLevel.Secondary)
        return false;

      string name;
      try { name = Path.GetFileName(path.TrimEnd('/', '\\')); }
      catch (Exception) { return false; }
      return name.StartsWith("openidea", StringComparison.OrdinalIgnoreCase);
    }

    /// <summary>설치 경로에서 실제로 실행할 바이너리를 구한다.</summary>
    internal static string GetExecutablePath(string installationPath)
    {
      var path = installationPath.TrimEnd('/', '\\');
      if (path.EndsWith(".app", StringComparison.OrdinalIgnoreCase))
      {
        var executable = ReadPlistValue(path, "CFBundleExecutable") ?? "openidea";
        return Path.Combine(path, "Contents", "MacOS", executable);
      }

      return path;
    }

    internal static string GetPresentation(string installationPath, bool custom)
    {
      var name = ProductName;
      var version = GetVersion(installationPath);
      if (!string.IsNullOrEmpty(version))
        name += " " + version;
      if (custom)
        name += " (custom location)";
      return name;
    }

    private static string GetVersion(string installationPath)
    {
      try
      {
        if (installationPath.EndsWith(".app", StringComparison.OrdinalIgnoreCase))
          return ReadPlistValue(installationPath, "CFBundleShortVersionString");
        var info = FileVersionInfo.GetVersionInfo(installationPath);
        return string.IsNullOrEmpty(info.ProductVersion) ? null : info.ProductVersion;
      }
      catch (Exception)
      {
        return null;
      }
    }

    private static string ReadPlistValue(string appPath, string key)
    {
      try
      {
        var plist = Path.Combine(appPath, "Contents", "Info.plist");
        if (!File.Exists(plist)) return null;
        var text = File.ReadAllText(plist);
        var match = Regex.Match(text, "<key>" + Regex.Escape(key) + @"</key>\s*<string>([^<]*)</string>");
        return match.Success ? match.Groups[1].Value.Trim() : null;
      }
      catch (Exception e)
      {
        Debug.LogException(e);
        return null;
      }
    }

    internal static bool SamePath(string a, string b)
    {
      if (string.IsNullOrEmpty(a) || string.IsNullOrEmpty(b)) return false;
      try
      {
        return string.Equals(Path.GetFullPath(a).TrimEnd('/', '\\'), Path.GetFullPath(b).TrimEnd('/', '\\'),
          StringComparison.OrdinalIgnoreCase);
      }
      catch (Exception)
      {
        return false;
      }
    }
  }
}
