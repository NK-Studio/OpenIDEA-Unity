using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Text;
using Debug = UnityEngine.Debug;

namespace Packages.OpenIdea.Editor
{
  /// <summary>
  /// OpenIDEA CLI를 호출한다.
  /// 형식: openidea --cli [path] [--line n] [--column n] [file]
  /// 폴더는 프로젝트로 열리고, 파일은 그 프로젝트 창의 에디터에서 열린다. 줄·열은 1부터 센다.
  /// </summary>
  internal static class OpenIdeaLauncher
  {
    public static bool Open(string installationPath, string projectDirectory, string filePath, int line, int column)
    {
      var executable = Discovery.GetExecutablePath(installationPath);
      if (!File.Exists(executable))
      {
        Debug.LogError($"[OpenIDEA] 실행 파일을 찾을 수 없습니다: {executable}. Preferences > External Tools에서 External Script Editor를 다시 선택하세요.");
        return false;
      }

      var args = BuildArguments(projectDirectory, filePath, line, column);
      try
      {
        var startInfo = new ProcessStartInfo
        {
          FileName = executable,
          Arguments = string.Join(" ", args.Select(Quote)),
          UseShellExecute = false,
          CreateNoWindow = true,
          WorkingDirectory = projectDirectory,
        };
        using (Process.Start(startInfo))
        {
        }

        return true;
      }
      catch (Exception e)
      {
        Debug.LogError($"[OpenIDEA] 실행에 실패했습니다: {executable} {FormatArguments(args)}\n{e}");
        return false;
      }
    }

    internal static List<string> BuildArguments(string projectDirectory, string filePath, int line, int column)
    {
      var args = new List<string> { "--cli", projectDirectory };
      if (!string.IsNullOrEmpty(filePath))
      {
        if (line > 0)
        {
          args.Add("--line");
          args.Add(line.ToString());
          if (column > 0)
          {
            args.Add("--column");
            args.Add(column.ToString());
          }
        }

        args.Add(Path.GetFullPath(filePath));
      }

      return args;
    }

    private static string FormatArguments(IEnumerable<string> args) => string.Join(" ", args.Select(Quote));

    /// <summary>Windows CommandLineToArgvW 규칙과 POSIX(Mono) 파서 모두에서 안전한 인용.</summary>
    internal static string Quote(string arg)
    {
      if (arg.Length > 0 && arg.IndexOfAny(new[] { ' ', '\t', '"', '\'' }) < 0)
        return arg;

      var sb = new StringBuilder("\"");
      var backslashes = 0;
      foreach (var c in arg)
      {
        if (c == '\\')
        {
          backslashes++;
          continue;
        }

        if (c == '"')
        {
          sb.Append('\\', backslashes * 2 + 1);
          sb.Append('"');
        }
        else
        {
          sb.Append('\\', backslashes);
          sb.Append(c);
        }

        backslashes = 0;
      }

      sb.Append('\\', backslashes * 2);
      sb.Append('"');
      return sb.ToString();
    }
  }
}
