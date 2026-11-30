# Unity Shaders — OpenIDEA plugin

ShaderLab과 HLSL을 OpenIDEA에서 쓰기 위한 플러그인입니다(`nk-studio.unity-shaders`). C#에서는 Unity 이벤트 함수 자동완성을 더합니다.
Unity 패키지 `com.openidea.ide.unity`에 들어 있고, OpenIDEA를 외부 에디터로 고르면 자동으로 연결됩니다.

## 기능
| 기능 | 내용 |
| --- | --- |
| 언어 인식 | `.shader` → ShaderLab, `.hlsl` `.hlsli` `.cginc` `.compute` `.raytrace` `.fx` `.fxh` → HLSL |
| 하이라이트 | ShaderLab 키워드·렌더 상태·값·속성 타입·`[HDR]` 같은 속성, `HLSLPROGRAM`/`CGPROGRAM` 블록 안의 HLSL(타입, 시맨틱, 내장 함수, Unity/URP 라이브러리 함수, 전처리기, `#pragma`) |
| 구조 보기·브레드크럼 | Shader › Properties › 각 속성, SubShader › Pass(이름·LightMode) › HLSL 블록 › 함수·구조체·필드·cbuffer·텍스처·매크로 |
| 접기 | 중괄호, `HLSLPROGRAM`…`ENDHLSL`, `#if`…`#endif`, 여러 줄 주석, 연속된 `#include` |
| 자동완성 | `Tags { }` 안의 키와 값(RenderType, Queue, RenderPipeline, LightMode 등, 셰이더의 파이프라인 값 먼저), 2D 텍스처 속성 기본값(`"white"` `"black"` `"gray"` `"bump"` 등), 짝 매크로·블록(`CBUFFER_START`…`CBUFFER_END`, `UNITY_INSTANCING_BUFFER_START`…, `UNITY_DOTS_INSTANCING_START`…, `HLSLPROGRAM`…`ENDHLSL`을 한 번에), ShaderLab 명령·값·속성 타입·속성 특성, HLSL 키워드·타입·내장 함수·시맨틱·`#pragma`·자주 쓰는 include 경로, 문서와 include한 파일의 선언 |
| 호버 | Tags 키·값과 기본 텍스처 설명, HLSL 내장 함수와 Unity/URP 함수 시그니처·설명, 선언된 위치 |
| 선언으로 이동 | 같은 파일, 그리고 `#include`를 따라간 파일(예: URP `Core.hlsl` → SRP Core `SpaceTransforms.hlsl`). include 경로 위에서는 그 파일로 이동 |
| 포맷팅 | Reformat Code·선택 영역·저장 시 포맷. 줄은 합치거나 나누지 않고 공백만 고침: `{ }`·괄호·`CBUFFER_START`…`CBUFFER_END` 기준 들여쓰기(`HLSLPROGRAM` 안쪽은 키워드와 같은 깊이, Unity 셰이더와 같음), 쉼표 뒤 한 칸, ShaderLab `=` 양옆 한 칸, 줄 끝 공백 제거, 빈 줄은 최대 2줄, 파일 끝 줄바꿈 하나. `#if`·`#else`·`#endif`는 쓴 자리를 그대로 두고 그 안쪽 코드는 더 들여쓰지 않음. `\`로 이어지는 매크로 줄은 건드리지 않음 |
| C# Unity 이벤트 함수 | `MonoBehaviour`·`ScriptableObject`·`EditorWindow`·`Editor`를 상속한 클래스 본문에서 `Awake` `Update` `OnTriggerEnter(Collider other)` 같은 이벤트 함수를 메서드 전체(`void 이름(매개변수) { }`)로 자동완성. 이미 선언한 함수는 빼고, `private void`까지 쳤으면 이름부터 넣음. 언어 서버(csharp-ls)의 목록에 더해짐. 다른 클래스(프로젝트의 베이스 클래스 등)를 상속하면 MonoBehaviour로 보고 제안 |
| C# 델리게이트 인자 | `renderer.RegisterUIReloadCallback(…)` 괄호 안과 `button.clicked +=` 뒤에서 람다(`(panelRenderer, rootElement) => { }`), 매개변수 개수가 같은 클래스의 메서드, 맞는 시그니처의 새 메서드(클래스 끝에 추가)를 맨 위에 제안. 언어 서버가 인자 타입을 플러그인에 알려 주지 않아서 Unity 패키지가 리플렉션으로 만든 `Library/OpenIDEA/delegates.json`(Unity·프로젝트 어셈블리의 델리게이트를 받는 메서드·이벤트)을 메서드 이름으로 찾음. `RegisterCallback<ClickEvent>(`처럼 쓴 타입 인자는 채워 넣음 |
| 스니펫·새 파일 | URP Unlit 셰이더, Pass, 속성, 구조체, vert/frag, compute 커널 등 |

`#include "Packages/<패키지>/..."`는 Unity가 쓰는 `Library/PackageManager/projectResolution.json`으로
실제 폴더(`Library/PackageCache/<패키지>@<해시>` 등)를 찾습니다. Unity가 프로젝트를 한 번 연 뒤부터 동작합니다.

포맷터는 OpenIDEA **Settings › Editor › Code Style › Formatter › Plugin Formatters**에서 ShaderLab과 HLSL에 Unity Shaders를 고르면 쓰입니다. Unity 패키지는 플러그인을 연결할 때 프로젝트의 `.openidea/settings.toml`에 이 선택을 한 번 넣어 줍니다(프로젝트를 다시 열면 적용).

## 권한
`project.read`(선택): include한 파일을 읽는 데 씁니다. 거부해도 파일 하나 안의 기능은 동작합니다.

## 빌드
```sh
rustup target add wasm32-wasip2
cargo test
cargo build --release --target wasm32-wasip2
cp target/wasm32-wasip2/release/openidea_unity_shaders.wasm dist/plugin.wasm
# 포맷터 검사: 폴더의 모든 셰이더를 포맷해 공백 외 변경이 없고 두 번 돌려도 같은지 확인
SHADER_DIR=<Library/PackageCache/com.unity.render-pipelines.universal@...> cargo test --release corpus -- --ignored --nocapture
```
SDK는 설치한 OpenIDEA와 같은 태그(`v0.1.55`)를 씁니다. 결과물 `dist/plugin.wasm`은 저장소에 포함되어 있어,
Unity 패키지만 받아도 바로 연결할 수 있습니다.

## 수동 연결
Unity 없이 쓰려면 이 폴더를 OpenIDEA 플러그인 디렉터리의 `links.json`(`{"paths": ["<이 폴더>"]}`)에 넣거나,
OpenIDEA **Settings › Plugins › ⚙ › Install Plugin from Disk…**로 이 폴더를 설치합니다.
