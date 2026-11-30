using System.IO;
using UnityEngine;

namespace Packages.OpenIdea.Editor.Util
{
  internal static class FileSystemUtil
  {
    /// <summary>
    /// 사용자 홈 폴더. <c>SpecialFolder.Personal</c>은 Mono에서는 홈이지만 CoreCLR(.NET 8+, Unity 7000)에서는
    /// macOS/Linux의 <c>~/Documents</c>이므로 쓰지 않는다.
    /// </summary>
    public static string HomeDirectory
    {
      get
      {
        var home = System.Environment.GetEnvironmentVariable("HOME");
        return string.IsNullOrEmpty(home)
          ? System.Environment.GetFolderPath(System.Environment.SpecialFolder.UserProfile)
          : home;
      }
    }

    public static string FileNameWithoutExtension(string path)
    {
      if (string.IsNullOrEmpty(path))
      {
        return "";
      }

      var indexOfDot = -1;
      var indexOfSlash = 0;
      for (var i = path.Length - 1; i >= 0; i--)
      {
        if (indexOfDot == -1 && path[i] == '.')
        {
          indexOfDot = i;
        }

        if (indexOfSlash == 0 && path[i] == '/' || path[i] == '\\')
        {
          indexOfSlash = i + 1;
          break;
        }
      }

      if (indexOfDot == -1)
      {
        indexOfDot = path.Length;
      }

      return path.Substring(indexOfSlash, indexOfDot - indexOfSlash);
    }

    /// <summary>macOS에서는 .app 번들(디렉터리), 그 외 OS에서는 실행 파일이 있어야 한다.</summary>
    public static bool EditorPathExists(string editorPath)
    {
      if (string.IsNullOrEmpty(editorPath))
        return false;
      return SystemInfo.operatingSystemFamily == OperatingSystemFamily.MacOSX && Directory.Exists(editorPath)
             || SystemInfo.operatingSystemFamily != OperatingSystemFamily.MacOSX && File.Exists(editorPath);
    }
  }
}
