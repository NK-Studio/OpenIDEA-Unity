using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using UnityEditor;
using UnityEngine;
using Packages.OpenIdea.Editor.Util;
using PackageInfo = UnityEditor.PackageManager.PackageInfo;

namespace Packages.OpenIdea.Editor
{
  /// <summary>
  /// Links the OpenIDEA plugin shipped in this package (<c>OpenIDEAPlugin~</c>: ShaderLab / HLSL support)
  /// into OpenIDEA, the way <c>openidea-plugin link</c> does: its folder is added to <c>links.json</c>
  /// in OpenIDEA's plugins directory. OpenIDEA then lists it under Settings › Plugins ›
  /// Linked for development, where the user allows it once.
  /// </summary>
  internal static class OpenIdeaShaderPlugin
  {
    internal const string PluginId = "nk-studio.unity-shaders";
    private const string PluginFolderName = "OpenIDEAPlugin~";
    private const string AutoLinkPref = "OpenIdea.UnityShadersPlugin.AutoLink";

    [Serializable]
    private class Links
    {
      public List<string> paths = new List<string>();
    }

    /// <summary>The plugin folder inside this package, or null when it is missing.</summary>
    internal static string PluginFolder
    {
      get
      {
        var package = PackageInfo.FindForAssembly(typeof(OpenIdeaShaderPlugin).Assembly);
        if (package == null || string.IsNullOrEmpty(package.resolvedPath))
          return null;
        var folder = Path.GetFullPath(Path.Combine(package.resolvedPath, PluginFolderName));
        return File.Exists(Path.Combine(folder, "plugin.toml")) ? folder : null;
      }
    }

    /// <summary>OpenIDEA's plugins directory (<c>$OPENIDEA_PLUGINS_DIR</c>, or <c>ai.l0ng.openidea/plugins</c> in the app data directory).</summary>
    internal static string PluginsDirectory
    {
      get
      {
        var custom = Environment.GetEnvironmentVariable("OPENIDEA_PLUGINS_DIR");
        if (!string.IsNullOrEmpty(custom))
          return custom;

        var home = FileSystemUtil.HomeDirectory;
        string dataDir;
        switch (SystemInfo.operatingSystemFamily)
        {
          case OperatingSystemFamily.MacOSX:
            dataDir = Path.Combine(home, "Library", "Application Support");
            break;
          case OperatingSystemFamily.Windows:
            dataDir = Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData);
            break;
          default:
            var xdg = Environment.GetEnvironmentVariable("XDG_DATA_HOME");
            dataDir = string.IsNullOrEmpty(xdg) ? Path.Combine(home, ".local", "share") : xdg;
            break;
        }

        return Path.Combine(dataDir, Discovery.BundleIdentifier, "plugins");
      }
    }

    private static string LinksFile => Path.Combine(PluginsDirectory, "links.json");

    private static Links ReadLinks()
    {
      try
      {
        if (File.Exists(LinksFile))
          return JsonUtility.FromJson<Links>(File.ReadAllText(LinksFile)) ?? new Links();
      }
      catch (Exception e)
      {
        Debug.LogWarning($"[OpenIDEA] Could not read {LinksFile}: {e.Message}");
      }

      return new Links();
    }

    private static void WriteLinks(Links links)
    {
      Directory.CreateDirectory(PluginsDirectory);
      var tmp = LinksFile + ".tmp";
      File.WriteAllText(tmp, JsonUtility.ToJson(links, true));
      if (File.Exists(LinksFile))
        File.Replace(tmp, LinksFile, null);
      else
        File.Move(tmp, LinksFile);
    }

    /// <summary>Whether a linked folder is this plugin (any version of this package).</summary>
    private static bool IsOurs(string folder)
    {
      try
      {
        var manifest = Path.Combine(folder, "plugin.toml");
        if (File.Exists(manifest))
          return File.ReadLines(manifest).Any(l => l.Trim() == $"id = \"{PluginId}\"");
      }
      catch (Exception)
      {
        // unreadable: decide by the path below
      }

      return folder.Replace('\\', '/').Contains("com.openidea.ide.unity") && folder.TrimEnd('/', '\\').EndsWith(PluginFolderName);
    }

    internal static bool IsLinked
    {
      get
      {
        var folder = PluginFolder;
        return folder != null && ReadLinks().paths.Any(p => Discovery.SamePath(p, folder));
      }
    }

    /// <summary>Links this package's plugin folder, replacing links to older copies of it.</summary>
    internal static bool Link(bool quiet = false)
    {
      var folder = PluginFolder;
      if (folder == null)
      {
        if (!quiet)
          Debug.LogWarning($"[OpenIDEA] The package has no {PluginFolderName} folder; the ShaderLab / HLSL plugin cannot be linked.");
        return false;
      }

      try
      {
        var links = ReadLinks();
        var present = links.paths.Any(p => Discovery.SamePath(p, folder));
        var stale = links.paths.Where(p => !Discovery.SamePath(p, folder) && IsOurs(p)).ToList();
        if (present && stale.Count == 0)
          return true;

        links.paths.RemoveAll(stale.Contains);
        if (!present)
          links.paths.Add(folder);
        WriteLinks(links);
        Debug.Log("[OpenIDEA] Linked the Unity Shaders plugin (ShaderLab / HLSL) into OpenIDEA. " +
                  "In OpenIDEA open Settings › Plugins › Installed, select Unity Shaders and allow it " +
                  "(or run Reload Plugins if it is already allowed).\n" + folder);
        return true;
      }
      catch (Exception e)
      {
        Debug.LogWarning($"[OpenIDEA] Could not link the Unity Shaders plugin: {e.Message}");
        return false;
      }
    }

    internal static void Unlink()
    {
      try
      {
        var links = ReadLinks();
        if (links.paths.RemoveAll(IsOurs) > 0)
          WriteLinks(links);
        EditorPrefs.SetBool(AutoLinkPref, false);
        Debug.Log("[OpenIDEA] Unlinked the Unity Shaders plugin. It is no longer linked automatically; use the Link button to link it again.");
      }
      catch (Exception e)
      {
        Debug.LogWarning($"[OpenIDEA] Could not unlink the Unity Shaders plugin: {e.Message}");
      }
    }

    /// <summary>
    /// Called while OpenIDEA is the external editor: links the plugin, or moves the link to this
    /// package version, unless the user unlinked it. Only when OpenIDEA has run on this machine.
    /// </summary>
    internal static void EnsureLinked()
    {
      if (!EditorPrefs.GetBool(AutoLinkPref, true))
        return;
      if (!Directory.Exists(Path.GetDirectoryName(PluginsDirectory)))
        return;
      Link(quiet: true);
    }

    internal static void OnGUI()
    {
      EditorGUILayout.LabelField("OpenIDEA plugin (ShaderLab / HLSL):");
      EditorGUI.indentLevel++;
      var linked = IsLinked;
      EditorGUILayout.LabelField(linked ? "Unity Shaders: linked" : "Unity Shaders: not linked", EditorStyles.miniLabel);
      var rect = EditorGUI.IndentedRect(EditorGUILayout.GetControlRect());
      rect.width = 252;
      if (linked)
      {
        if (GUI.Button(rect, "Unlink plugin from OpenIDEA"))
          Unlink();
      }
      else if (GUI.Button(rect, new GUIContent("Link plugin into OpenIDEA", "Adds the plugin folder to OpenIDEA's links.json; allow it in OpenIDEA Settings › Plugins.")))
      {
        EditorPrefs.SetBool(AutoLinkPref, true);
        Link();
      }

      EditorGUI.indentLevel--;
    }
  }
}
