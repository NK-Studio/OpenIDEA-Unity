using System;
using System.IO;
using System.Text;
using System.Text.RegularExpressions;
using UnityEngine;

namespace Packages.OpenIdea.Editor
{
  /// <summary>
  /// OpenIDEA 프로젝트 설정(.openidea/settings.toml)에 "Unity Assets" Scope를 넣는다.
  /// OpenIDEA의 기본 "Unity" 보기는 프로젝트 루트 전체를 보여 주므로, Rider의 Unity Explorer처럼
  /// Assets / Packages만 보고 싶을 때 프로젝트 창 보기 선택에서 이 Scope를 고르면 된다.
  /// 프로젝트마다 한 번만 넣는다. 사용자가 OpenIDEA에서 지우면 다시 넣지 않는다.
  /// </summary>
  internal static class OpenIdeaProjectSettings
  {
    internal const string ScopeName = "Unity Assets";

    internal const string ScopePattern =
      "(file:Assets//*||file:Packages//*)&&!file:Assets//*.meta&&!file:Packages//*.meta";

    internal static string SettingsPath(string projectDirectory) =>
      Path.Combine(projectDirectory, ".openidea", "settings.toml");

    /// <summary>아직 넣은 적이 없을 때만 Scope를 넣는다.</summary>
    public static void EnsureUnityAssetsScopeOnce(string projectDirectory)
    {
      var state = OpenIdeaScriptEditorPersistedState.instance;
      if (state.UnityAssetsScopeAdded)
        return;

      try
      {
        AddUnityAssetsScope(projectDirectory);
        state.UnityAssetsScopeAdded = true;
      }
      catch (Exception e)
      {
        Debug.LogWarning($"[OpenIDEA] .openidea/settings.toml에 '{ScopeName}' Scope를 넣지 못했습니다: {e.Message}");
      }
    }

    /// <summary>Scope가 없으면 넣는다. 넣었으면 true.</summary>
    public static bool AddUnityAssetsScope(string projectDirectory)
    {
      var path = SettingsPath(projectDirectory);
      var original = File.Exists(path) ? File.ReadAllText(path) : null;
      var updated = AddScope(original);
      if (updated == null)
        return false;

      Directory.CreateDirectory(Path.GetDirectoryName(path));
      File.WriteAllText(path, updated, new UTF8Encoding(false));
      return true;
    }

    /// <summary>
    /// 설정 파일 내용에 Scope를 더한 결과를 돌려준다. 이미 같은 이름의 Scope가 있으면 null.
    /// OpenIDEA가 쓰는 인라인 배열(<c>scopes = [ ... ]</c>)이면 배열 맨 앞에 넣고,
    /// 그 밖의 경우에는 파일 끝에 <c>[[scopes]]</c> 테이블을 덧붙인다(TOML에서 항상 유효한 위치).
    /// </summary>
    internal static string AddScope(string toml)
    {
      var name = Quote(ScopeName);
      var pattern = Quote(ScopePattern);

      if (string.IsNullOrEmpty(toml))
        return $"[[scopes]]\nname = {name}\npattern = {pattern}\n";

      if (Regex.IsMatch(toml, @"name\s*=\s*""" + Regex.Escape(ScopeName) + @""""))
        return null;

      var inline = Regex.Match(toml, @"^[ \t]*scopes[ \t]*=[ \t]*\[", RegexOptions.Multiline);
      if (inline.Success)
      {
        var insertAt = inline.Index + inline.Length;
        var rest = toml.Substring(insertAt);
        var isEmpty = Regex.IsMatch(rest, @"^\s*\]");
        var entry = $"{{ name = {name}, pattern = {pattern} }}" + (isEmpty ? "" : ", ");
        return toml.Substring(0, insertAt) + entry + rest;
      }

      var sb = new StringBuilder(toml);
      if (!toml.EndsWith("\n"))
        sb.Append('\n');
      sb.Append("\n[[scopes]]\n");
      sb.Append("name = ").Append(name).Append('\n');
      sb.Append("pattern = ").Append(pattern).Append('\n');
      return sb.ToString();
    }

    private static string Quote(string value) => "\"" + value.Replace("\\", "\\\\").Replace("\"", "\\\"") + "\"";
  }
}
