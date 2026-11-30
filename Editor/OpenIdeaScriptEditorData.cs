using System;
using System.Linq;
using UnityEditor;
using UnityEngine;

namespace Packages.OpenIdea.Editor
{
  /// <summary>도메인 리로드를 넘어 유지되는 세션 상태.</summary>
  internal class OpenIdeaScriptEditorData : ScriptableSingleton<OpenIdeaScriptEditorData>
  {
    // activeBuildTargetChanged 이후 다시 생성해야 하는지 여부
    [SerializeField] internal bool hasChanges;
    [SerializeField] internal string[] activeScriptCompilationDefines;

    public void InvalidateSavedCompilationDefines()
    {
      activeScriptCompilationDefines = EditorUserBuildSettings.activeScriptCompilationDefines;
    }

    public bool HasChangesInCompilationDefines()
    {
      if (activeScriptCompilationDefines == null)
        return false;

      return !EditorUserBuildSettings.activeScriptCompilationDefines.SequenceEqual(activeScriptCompilationDefines);
    }
  }

  /// <summary>Library 폴더에 저장되어 에디터 재시작 후에도 남는 상태.</summary>
  [FilePath("Library/com.openidea.ide.unity/PersistedState.asset", FilePathAttribute.Location.ProjectFolder)]
  internal class OpenIdeaScriptEditorPersistedState : ScriptableSingleton<OpenIdeaScriptEditorPersistedState>
  {
    [SerializeField] private long lastWriteTicks;
    [SerializeField] private long manifestJsonLastWriteTicks;
    [SerializeField] private bool unityAssetsScopeAdded;
    [SerializeField] private bool pluginFormattersAdded;

    /// <summary>.openidea/settings.toml에 "Unity Assets" Scope를 넣은 적이 있는지.</summary>
    public bool UnityAssetsScopeAdded
    {
      get => unityAssetsScopeAdded;
      set
      {
        unityAssetsScopeAdded = value;
        Save(true);
      }
    }

    /// <summary>.openidea/settings.toml에 ShaderLab·HLSL 플러그인 포맷터를 넣은 적이 있는지.</summary>
    public bool PluginFormattersAdded
    {
      get => pluginFormattersAdded;
      set
      {
        pluginFormattersAdded = value;
        Save(true);
      }
    }

    public DateTime? LastWrite
    {
      get => DateTime.FromBinary(lastWriteTicks);
      set
      {
        if (!value.HasValue) return;
        lastWriteTicks = value.Value.ToBinary();
        Save(true);
      }
    }

    public DateTime? ManifestJsonLastWrite
    {
      get => DateTime.FromBinary(manifestJsonLastWriteTicks);
      set
      {
        if (!value.HasValue) return;
        manifestJsonLastWriteTicks = value.Value.ToBinary();
        Save(true);
      }
    }
  }
}
