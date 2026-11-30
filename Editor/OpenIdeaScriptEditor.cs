using System;
using System.IO;
using System.Linq;
using JetBrains.Annotations;
using Packages.OpenIdea.Editor.ProjectGeneration;
using Unity.CodeEditor;
using UnityEditor;
using UnityEngine;

namespace Packages.OpenIdea.Editor
{
  /// <summary>
  /// Unity의 External Script Editor 목록에 OpenIDEA를 등록한다.
  /// Rider 패키지(com.unity.ide.rider)의 RiderScriptEditor를 바탕으로, Rider 전용 EditorPlugin 연동은 빼고
  /// OpenIDEA CLI로 파일을 여는 부분만 남겼다.
  /// </summary>
  [InitializeOnLoad]
  internal class OpenIdeaScriptEditor : IExternalCodeEditor
  {
    private static readonly IGenerator s_ProjectGeneration;
    private readonly IDiscovery m_Discovery;

    static OpenIdeaScriptEditor()
    {
      try
      {
        s_ProjectGeneration = new ProjectGeneration.ProjectGeneration();
        var editor = new OpenIdeaScriptEditor(new Discovery());
        CodeEditor.Register(editor);

        if (Discovery.IsOpenIdeaInstallation(CurrentEditor))
          editor.InitializeInternal();
      }
      catch (Exception e)
      {
        Debug.LogException(e);
      }
    }

    private OpenIdeaScriptEditor(IDiscovery discovery)
    {
      m_Discovery = discovery;
    }

    /// <summary>EditorPrefs에 저장된 현재 외부 에디터 경로(존재 여부는 확인하지 않음).</summary>
    internal static string CurrentEditor => EditorPrefs.GetString("kScriptsDefaultApp");

    public CodeEditor.Installation[] Installations => m_Discovery.PathCallback();

    public bool TryGetInstallationForPath(string editorPath, out CodeEditor.Installation installation)
    {
      installation = default;
      if (!Discovery.IsOpenIdeaInstallation(editorPath))
        return false;

      var known = Discovery.CachedInstallations.FirstOrDefault(a => Discovery.SamePath(a.Path, editorPath));
      if (known.Path != null)
      {
        installation = known;
        return true;
      }

      installation = new CodeEditor.Installation
      {
        Path = editorPath,
        Name = Discovery.GetPresentation(editorPath, true),
      };
      return true;
    }

    /// <summary>외부 에디터를 OpenIDEA로 바꿨을 때, 그리고 2021.x+에서는 도메인 리로드마다 호출된다.</summary>
    public void Initialize(string editorInstallationPath)
    {
      InitializeInternal();
    }

    private bool m_Initialized;

    private void InitializeInternal()
    {
      if (!m_Initialized)
      {
        // 공개되지 않은 BuildPipeline 프로세서 대신 deprecated 이벤트를 쓴다(Rider 패키지와 동일).
#pragma warning disable 618
        EditorUserBuildSettings.activeBuildTargetChanged += () => OpenIdeaScriptEditorData.instance.hasChanges = true;
#pragma warning restore 618
        m_Initialized = true;
      }

      if (!s_ProjectGeneration.HasSolutionBeenGenerated())
        s_ProjectGeneration.Sync();

      OpenIdeaProjectSettings.EnsureUnityAssetsScopeOnce(ProjectDirectory);
      OpenIdeaShaderPlugin.EnsureLinked();
      OpenIdeaProjectSettings.EnsurePluginFormattersOnce(ProjectDirectory);
      OpenIdeaDelegateIndex.Refresh(ProjectDirectory);
    }

    private static string ProjectDirectory => ((ProjectGeneration.ProjectGeneration)s_ProjectGeneration).ProjectDirectory;

    public void OnGUI()
    {
      GUILayout.BeginHorizontal();
      var style = GUI.skin.label;
      const string text = "Customize handled extensions in";
      EditorGUILayout.LabelField(text, style, GUILayout.Width(style.CalcSize(new GUIContent(text)).x));
      if (EditorGUILayout.LinkButton("Project Settings | Editor | Additional extensions to include"))
        SettingsService.OpenProjectSettings("Project/Editor");
      GUILayout.EndHorizontal();

      EditorGUILayout.LabelField("Generate .csproj files for:");
      EditorGUI.indentLevel++;
      SettingsButton(ProjectGenerationFlag.Embedded, "Embedded packages", "");
      SettingsButton(ProjectGenerationFlag.Local, "Local packages", "");
      SettingsButton(ProjectGenerationFlag.Registry, "Registry packages", "");
      SettingsButton(ProjectGenerationFlag.Git, "Git packages", "");
      SettingsButton(ProjectGenerationFlag.BuiltIn, "Built-in packages", "");
      SettingsButton(ProjectGenerationFlag.LocalTarBall, "Local tarball", "");
      SettingsButton(ProjectGenerationFlag.Unknown, "Packages from unknown sources", "");
      SettingsButton(ProjectGenerationFlag.PlayerAssemblies, "Player projects",
        "For each player project generate an additional csproj with the name 'project-player.csproj'");

      var rect = EditorGUI.IndentedRect(EditorGUILayout.GetControlRect());
      rect.width = 252;
      if (GUI.Button(rect, "Regenerate project files"))
        s_ProjectGeneration.Sync();
      EditorGUI.indentLevel--;

      EditorGUILayout.Space();
      EditorGUILayout.LabelField("OpenIDEA project view:");
      EditorGUI.indentLevel++;
      var scopeRect = EditorGUI.IndentedRect(EditorGUILayout.GetControlRect());
      scopeRect.width = 252;
      if (GUI.Button(scopeRect, new GUIContent($"Add '{OpenIdeaProjectSettings.ScopeName}' scope",
            "Adds a scope that shows only Assets and Packages to .openidea/settings.toml. " +
            "Reopen the project in OpenIDEA, then pick it in the Project view selector.")))
      {
        var added = OpenIdeaProjectSettings.AddUnityAssetsScope(ProjectDirectory);
        Debug.Log(added
          ? $"[OpenIDEA] '{OpenIdeaProjectSettings.ScopeName}' scope added to .openidea/settings.toml. Reopen the project in OpenIDEA to see it."
          : $"[OpenIDEA] '{OpenIdeaProjectSettings.ScopeName}' scope already exists in .openidea/settings.toml.");
      }
      EditorGUI.indentLevel--;

      EditorGUILayout.Space();
      OpenIdeaShaderPlugin.OnGUI();

      EditorGUI.indentLevel++;
      var formatterRect = EditorGUI.IndentedRect(EditorGUILayout.GetControlRect());
      formatterRect.width = 252;
      if (GUI.Button(formatterRect, new GUIContent("Use it as the shader formatter",
            "Picks Unity Shaders for ShaderLab and HLSL in .openidea/settings.toml (languages.pluginFormatters), " +
            "so Reformat Code works on shaders. Languages that already have a formatter keep it. Reopen the project in OpenIDEA afterwards.")))
      {
        var added = OpenIdeaProjectSettings.AddPluginFormatters(ProjectDirectory);
        Debug.Log(added
          ? "[OpenIDEA] Unity Shaders is now the ShaderLab / HLSL formatter in .openidea/settings.toml. Reopen the project in OpenIDEA to use it."
          : "[OpenIDEA] .openidea/settings.toml already names a formatter for ShaderLab and HLSL (or writes languages in a form this button does not edit).");
      }
      EditorGUI.indentLevel--;
    }

    private static void SettingsButton(ProjectGenerationFlag preference, string guiMessage, string toolTip)
    {
      var prevValue = s_ProjectGeneration.AssemblyNameProvider.ProjectGenerationFlag.HasFlag(preference);
      var newValue = EditorGUILayout.Toggle(new GUIContent(guiMessage, toolTip), prevValue);
      if (newValue != prevValue)
        s_ProjectGeneration.AssemblyNameProvider.ToggleProjectGeneration(preference);
    }

    public void SyncIfNeeded(string[] addedFiles, string[] deletedFiles, string[] movedFiles, string[] movedFromFiles,
      string[] importedFiles)
    {
      s_ProjectGeneration.SyncIfNeeded(addedFiles.Union(deletedFiles).Union(movedFiles).Union(movedFromFiles),
        importedFiles);
    }

    public void SyncAll()
    {
      s_ProjectGeneration.Sync();
    }

    /// <summary>배치 모드/CI에서 솔루션만 만들 때: -executeMethod Packages.OpenIdea.Editor.OpenIdeaScriptEditor.SyncSolution</summary>
    [UsedImplicitly]
    public static void SyncSolution()
    {
      s_ProjectGeneration.Sync();
    }

    public bool OpenProject(string filePath, int line, int column)
    {
      var generation = (ProjectGeneration.ProjectGeneration)s_ProjectGeneration;

      // Assets > Open C# Project 는 빈 경로로 호출된다.
      // 지원하지 않는 확장자면 false를 돌려 Unity가 OS 기본 앱으로 열게 한다.
      if (!string.IsNullOrEmpty(filePath) && !generation.HasValidExtension(filePath))
        return false;

      s_ProjectGeneration.SyncIfNeeded(Array.Empty<string>(), Array.Empty<string>());
      OpenIdeaProjectSettings.EnsureUnityAssetsScopeOnce(generation.ProjectDirectory);

      var installation = CodeEditor.CurrentEditorInstallation;
      if (!Discovery.IsOpenIdeaInstallation(installation))
        installation = CurrentEditor;

      return OpenIdeaLauncher.Open(installation, generation.ProjectDirectory,
        string.IsNullOrEmpty(filePath) ? null : Path.GetFullPath(filePath), line, column);
    }
  }
}
