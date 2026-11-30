# Changelog

## [Unreleased]
- CoreCLR(Unity 7000)에서 홈 폴더를 `~/Documents`로 잘못 잡아 Unity Shaders 플러그인이 OpenIDEA에 연결되지 않던 문제 수정(`~/Applications`의 OpenIDEA 탐색도 같은 원인).
- Unity Shaders 0.2.0: `Tags { }` 안에서 키와 값 자동완성·호버(RenderType, Queue, RenderPipeline, LightMode, UniversalMaterialType 등). 셰이더가 선언한 파이프라인의 값이 먼저 나옴.
- Unity Shaders: `CBUFFER_START`·`UNITY_INSTANCING_BUFFER_START`·`UNITY_DOTS_INSTANCING_START`와 `HLSLPROGRAM`·`HLSLINCLUDE`·`CGPROGRAM`·`CGINCLUDE`를 고르면 짝이 되는 END까지 함께 넣음(이미 뒤에 END가 있으면 여는 쪽만). DOTS 인스턴싱 매크로 추가.
- Unity Shaders: 2D 텍스처 속성의 기본값(`white` `black` `gray` `grey` `linearGray` `linearGrey` `bump` `red`) 자동완성·호버. `{}`가 없으면 함께 넣음.
- 플러그인이 연결되면 `.openidea/settings.toml`의 `languages.pluginFormatters`에 ShaderLab·HLSL 포맷터로 Unity Shaders를 한 번 넣음(이미 고른 언어는 그대로). External Tools에 수동 버튼.
- Unity Shaders: ShaderLab·HLSL 포맷터(Reformat Code). 줄 구조는 그대로 두고 들여쓰기·쉼표와 `=` 공백·빈 줄·줄 끝 공백만 고침. `#if`/`#else`/`#endif`는 쓴 자리 유지. OpenIDEA Settings › Editor › Code Style › Formatter › Plugin Formatters에서 선택.
- Unity Shaders: `CBUFFER_END`·`UNITY_MATRIX_M`·`PI`처럼 괄호 없는 매크로 뒤에 OpenIDEA가 `()`를 붙이던 문제 수정.

## [0.3.0] - 2026-11-30
- OpenIDEA 플러그인 Unity Shaders(`OpenIDEAPlugin~`) 추가: ShaderLab·HLSL 인식, 하이라이트, 구조 보기, 접기, 자동완성, 호버, `#include`를 따라가는 선언 이동, 스니펫·템플릿.
- OpenIDEA가 외부 에디터일 때 플러그인을 OpenIDEA에 자동 연결(External Tools에 연결/해제 버튼).
- `.hlsli` 파일도 OpenIDEA로 열도록 추가.

## [0.2.0] - 2026-11-30
- `.openidea/settings.toml`에 "Unity Assets" Scope를 프로젝트마다 한 번 추가(Assets·Packages만 보이는 프로젝트 보기). External Tools에 수동 추가 버튼.

## [0.1.0] - 2026-11-30
- 첫 버전: OpenIDEA 설치 탐색, External Script Editor 등록, .sln/.csproj 생성(com.unity.ide.rider 3.0.40 기반), CLI로 파일·줄 열기.
