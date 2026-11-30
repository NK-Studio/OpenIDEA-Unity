# Unity Shaders — OpenIDEA plugin

ShaderLab과 HLSL을 OpenIDEA에서 쓰기 위한 플러그인입니다(`nk-studio.unity-shaders`).
Unity 패키지 `com.openidea.ide.unity`에 들어 있고, OpenIDEA를 외부 에디터로 고르면 자동으로 연결됩니다.

## 기능
| 기능 | 내용 |
| --- | --- |
| 언어 인식 | `.shader` → ShaderLab, `.hlsl` `.hlsli` `.cginc` `.compute` `.raytrace` `.fx` `.fxh` → HLSL |
| 하이라이트 | ShaderLab 키워드·렌더 상태·값·속성 타입·`[HDR]` 같은 속성, `HLSLPROGRAM`/`CGPROGRAM` 블록 안의 HLSL(타입, 시맨틱, 내장 함수, Unity/URP 라이브러리 함수, 전처리기, `#pragma`) |
| 구조 보기·브레드크럼 | Shader › Properties › 각 속성, SubShader › Pass(이름·LightMode) › HLSL 블록 › 함수·구조체·필드·cbuffer·텍스처·매크로 |
| 접기 | 중괄호, `HLSLPROGRAM`…`ENDHLSL`, `#if`…`#endif`, 여러 줄 주석, 연속된 `#include` |
| 자동완성 | ShaderLab 명령·값·속성 타입·속성 특성, HLSL 키워드·타입·내장 함수·시맨틱·`#pragma`·자주 쓰는 include 경로, 문서와 include한 파일의 선언 |
| 호버 | HLSL 내장 함수와 Unity/URP 함수 시그니처·설명, 선언된 위치 |
| 선언으로 이동 | 같은 파일, 그리고 `#include`를 따라간 파일(예: URP `Core.hlsl` → SRP Core `SpaceTransforms.hlsl`). include 경로 위에서는 그 파일로 이동 |
| 스니펫·새 파일 | URP Unlit 셰이더, Pass, 속성, 구조체, vert/frag, compute 커널 등 |

`#include "Packages/<패키지>/..."`는 Unity가 쓰는 `Library/PackageManager/projectResolution.json`으로
실제 폴더(`Library/PackageCache/<패키지>@<해시>` 등)를 찾습니다. Unity가 프로젝트를 한 번 연 뒤부터 동작합니다.

## 권한
`project.read`(선택): include한 파일을 읽는 데 씁니다. 거부해도 파일 하나 안의 기능은 동작합니다.

## 빌드
```sh
rustup target add wasm32-wasip2
cargo test
cargo build --release --target wasm32-wasip2
cp target/wasm32-wasip2/release/openidea_unity_shaders.wasm dist/plugin.wasm
```
SDK는 설치한 OpenIDEA와 같은 태그(`v0.1.55`)를 씁니다. 결과물 `dist/plugin.wasm`은 저장소에 포함되어 있어,
Unity 패키지만 받아도 바로 연결할 수 있습니다.

## 수동 연결
Unity 없이 쓰려면 이 폴더를 OpenIDEA 플러그인 디렉터리의 `links.json`(`{"paths": ["<이 폴더>"]}`)에 넣거나,
OpenIDEA **Settings › Plugins › ⚙ › Install Plugin from Disk…**로 이 폴더를 설치합니다.
