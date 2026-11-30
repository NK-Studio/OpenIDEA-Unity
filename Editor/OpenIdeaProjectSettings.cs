using System;
using System.IO;
using System.Text;
using System.Text.RegularExpressions;
using UnityEngine;

namespace Packages.OpenIdea.Editor
{
  /// <summary>
  /// OpenIDEA 프로젝트 설정(.openidea/settings.toml)에 "Unity Assets" Scope와 셰이더 포맷터를 넣는다.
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

    // --- 플러그인 포맷터 -----------------------------------------------------------------

    /// <summary>Unity Shaders 플러그인이 포맷하는 OpenIDEA 언어 id.</summary>
    internal static readonly string[] ShaderLanguages = { "shaderlab", "hlsl" };

    private const string FormattersHeader = "[languages.pluginFormatters]";

    /// <summary>
    /// 아직 넣은 적이 없으면 ShaderLab·HLSL의 포맷터로 Unity Shaders 플러그인을 고른다.
    /// OpenIDEA는 언어별로 플러그인 포맷터를 골라 둬야만 그것을 쓰고(Settings › Editor › Code Style ›
    /// Formatter › Plugin Formatters), 셰이더 언어에는 언어 서버가 없어서 고르지 않으면 Reformat Code가 실패한다.
    /// 플러그인이 연결된 경우에만 넣고, 사용자가 OpenIDEA에서 바꾸거나 지우면 다시 넣지 않는다.
    /// </summary>
    public static void EnsurePluginFormattersOnce(string projectDirectory)
    {
      var state = OpenIdeaScriptEditorPersistedState.instance;
      if (state.PluginFormattersAdded || !OpenIdeaShaderPlugin.IsLinked)
        return;

      try
      {
        if (AddPluginFormatters(projectDirectory))
          Debug.Log("[OpenIDEA] Set Unity Shaders as the ShaderLab / HLSL formatter in .openidea/settings.toml. " +
                    "OpenIDEA reads it when the project is opened, so reopen the project in OpenIDEA if it is open.");
        state.PluginFormattersAdded = true;
      }
      catch (Exception e)
      {
        Debug.LogWarning($"[OpenIDEA] .openidea/settings.toml에 셰이더 포맷터를 넣지 못했습니다: {e.Message}");
      }
    }

    /// <summary>빠진 언어에 포맷터를 넣는다. 바꿨으면 true.</summary>
    public static bool AddPluginFormatters(string projectDirectory)
    {
      var path = SettingsPath(projectDirectory);
      var original = File.Exists(path) ? File.ReadAllText(path) : null;
      var updated = AddFormatters(original);
      if (updated == null)
        return false;

      Directory.CreateDirectory(Path.GetDirectoryName(path));
      File.WriteAllText(path, updated, new UTF8Encoding(false));
      return true;
    }

    /// <summary>
    /// 설정 파일 내용에 <c>[languages.pluginFormatters]</c>의 빠진 언어를 더한 결과. 바꿀 것이 없으면 null.
    /// 이미 있는 값(빈 값 = 자동 포함)은 사용자의 선택이므로 그대로 둔다. 그 테이블이 있으면 헤더 바로 아래에,
    /// 없으면 파일 끝에 테이블을 덧붙인다. <c>languages</c>나 <c>pluginFormatters</c>가 인라인 테이블·점 표기처럼
    /// 다른 형태로 쓰여 있으면 TOML을 깨뜨리지 않도록 손대지 않는다.
    /// </summary>
    internal static string AddFormatters(string toml)
    {
      var value = Quote(OpenIdeaShaderPlugin.PluginId);
      if (string.IsNullOrEmpty(toml))
      {
        var sb0 = new StringBuilder(FormattersHeader).Append('\n');
        foreach (var language in ShaderLanguages)
          sb0.Append(language).Append(" = ").Append(value).Append('\n');
        return sb0.ToString();
      }

      var header = Regex.Match(toml, @"^[ \t]*\[[ \t]*languages[ \t]*\.[ \t]*pluginFormatters[ \t]*\][ \t]*\r?$", RegexOptions.Multiline);
      if (!header.Success)
      {
        // 다른 형태로 이미 쓰여 있거나, languages가 인라인 테이블이면 손대지 않는다.
        if (toml.Contains("pluginFormatters") || Regex.IsMatch(toml, @"^[ \t]*languages[ \t]*=", RegexOptions.Multiline))
          return null;
        var sb = new StringBuilder(toml);
        if (!toml.EndsWith("\n"))
          sb.Append('\n');
        sb.Append('\n').Append(FormattersHeader).Append('\n');
        foreach (var language in ShaderLanguages)
          sb.Append(language).Append(" = ").Append(value).Append('\n');
        return sb.ToString();
      }

      // 테이블 본문: 헤더 다음 줄부터 다음 테이블 헤더 전까지.
      var bodyStart = toml.IndexOf('\n', header.Index);
      bodyStart = bodyStart < 0 ? toml.Length : bodyStart + 1;
      var next = Regex.Match(toml.Substring(bodyStart), @"^[ \t]*\[", RegexOptions.Multiline);
      var body = next.Success ? toml.Substring(bodyStart, next.Index) : toml.Substring(bodyStart);
      var missing = new StringBuilder();
      foreach (var language in ShaderLanguages)
      {
        if (!Regex.IsMatch(body, @"^[ \t]*""?" + Regex.Escape(language) + @"""?[ \t]*=", RegexOptions.Multiline))
          missing.Append(language).Append(" = ").Append(value).Append('\n');
      }

      if (missing.Length == 0)
        return null;
      // 헤더가 마지막 줄이면 줄바꿈을 붙인 뒤에 넣는다.
      if (bodyStart >= toml.Length)
        return (toml.EndsWith("\n") ? toml : toml + "\n") + missing;
      return toml.Substring(0, bodyStart) + missing + toml.Substring(bodyStart);
    }

    private static string Quote(string value) => "\"" + value.Replace("\\", "\\\\").Replace("\"", "\\\"") + "\"";
  }
}
