# OpenIDEA Editor for Unity (`com.openidea.ide.unity`)

Unity에서 OpenIDEA를 외부 스크립트 에디터로 쓰게 해 주는 패키지입니다.
`com.unity.ide.rider` 3.0.40의 프로젝트 생성 코드(MIT)를 포크했습니다.

## 하는 일
- OpenIDEA 설치를 찾아 **Preferences > External Tools > External Script Editor** 목록에 올립니다.
  - macOS: `/Applications/OpenIDEA*.app`, `~/Applications/OpenIDEA*.app`, Spotlight(`ai.l0ng.openidea`)
  - Windows: `%LOCALAPPDATA%\OpenIDEA`, `%LOCALAPPDATA%\Programs\OpenIDEA`, `%ProgramFiles%\OpenIDEA`, `PATH`
  - Linux: `/usr/bin`, `/usr/local/bin`, `/opt/OpenIDEA`, `~/.local/bin`, `PATH`
  - 다른 위치는 목록의 **Browse...**로 지정합니다.
- OpenIDEA가 선택되어 있으면 `.sln` / `.csproj`를 생성·갱신합니다(Rider 패키지와 같은 옵션).
- 스크립트 더블클릭, 콘솔 로그 클릭, **Assets > Open C# Project**를 OpenIDEA CLI로 전달합니다.
  `openidea --cli <프로젝트 폴더> --line <n> --column <n> <파일>`
- 프로젝트의 `.openidea/settings.toml`에 **"Unity Assets"** Scope(Assets·Packages만, `.meta` 제외)를 한 번 넣습니다.
  OpenIDEA의 기본 "Unity" 보기는 프로젝트 루트 전체를 보여 주므로, Rider의 Unity Explorer처럼 보려면
  프로젝트 창 왼쪽 위 보기 선택에서 **Unity Assets**를 고릅니다. OpenIDEA는 이 파일을 실행 중에 다시 읽지 않으니
  처음 추가된 뒤에는 OpenIDEA에서 프로젝트를 다시 열어야 목록에 나옵니다.
  OpenIDEA에서 지운 뒤에는 다시 넣지 않으며, Preferences > External Tools의 **Add 'Unity Assets' scope** 버튼으로 다시 넣을 수 있습니다.

## 설치
Unity **Window > Package Manager > + > Install package from git URL...**에 아래 주소를 넣거나,
`Packages/manifest.json`의 `dependencies`에 직접 추가합니다.

```json
"com.openidea.ide.unity": "https://github.com/NK-Studio/OpenIDEA-Unity.git"
```

특정 버전에 고정하려면 주소 끝에 `#v0.2.0`처럼 태그를 붙입니다. 로컬에서 고쳐 쓰려면 `file:<경로>`로 지정합니다.

그다음 **Preferences > External Tools > External Script Editor**에서 `OpenIDEA x.y.z`를 고릅니다.

## 요구 사항
- Unity 2021.3 이상(Unity 6000.0에서 확인)
- OpenIDEA. C# 코드 인사이트에는 OpenIDEA가 쓰는 csharp-ls가 필요합니다: `dotnet tool install --global csharp-ls`

## 디버깅
디버깅은 OpenIDEA 쪽 기능입니다. OpenIDEA **Settings > Language Servers**에서 Unity Debugger를 설치하고,
Unity에서 Editor Attaching과 Debug Mode를 켠 뒤 OpenIDEA에서 Unity Editor 프로세스에 붙입니다.

## 배치 모드에서 솔루션 생성
```
Unity -batchmode -quit -projectPath <path> -executeMethod Packages.OpenIdea.Editor.OpenIdeaScriptEditor.SyncSolution
```

## 라이선스
MIT. 프로젝트 생성 코드(`Editor/ProjectGeneration`)는 Unity Technologies와 JetBrains의
`com.unity.ide.rider`(MIT)에서 가져왔습니다. 원본 저작권 표시는 [LICENSE.md](LICENSE.md)에 있습니다.
