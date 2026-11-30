using Unity.CodeEditor;
using UnityEditor;

namespace Packages.OpenIdea.Editor.PostProcessors
{
  internal class OpenIdeaAssetPostprocessor : AssetPostprocessor
  {
    // OpenIDEA가 현재 외부 에디터일 때, Unity 내장/다른 패키지의 csproj 생성 대신 이 패키지가 생성하도록 한다.
    public static bool OnPreGeneratingCSProjectFiles()
    {
      if (Discovery.IsOpenIdeaInstallation(CodeEditor.CurrentEditorInstallation))
        return !ProjectGeneration.ProjectGeneration.isOpenIdeaProjectGeneration;
      return false;
    }
  }
}
