//! Static knowledge about ShaderLab, HLSL and Unity's shader libraries.

/// A documented function, macro or variable: name, signature and one line of help.
pub struct Entry {
    pub name: &'static str,
    pub signature: &'static str,
    pub doc: &'static str,
}

const fn e(name: &'static str, signature: &'static str, doc: &'static str) -> Entry {
    Entry { name, signature, doc }
}

// --- ShaderLab -----------------------------------------------------------------

/// Structure keywords and the HLSL block delimiters.
pub const SHADERLAB_KEYWORDS: &[&str] = &[
    "Shader", "Properties", "SubShader", "Pass", "UsePass", "GrabPass", "Tags", "LOD", "Name",
    "Fallback", "FallBack", "CustomEditor", "CustomEditorForRenderPipeline", "Dependency", "Category",
    "PackageRequirements", "HLSLPROGRAM", "ENDHLSL", "HLSLINCLUDE", "CGPROGRAM", "ENDCG", "CGINCLUDE",
    "GLSLPROGRAM", "ENDGLSL", "GLSLINCLUDE",
];

/// Render state and legacy fixed-function commands.
pub const SHADERLAB_COMMANDS: &[&str] = &[
    "Cull", "ZWrite", "ZTest", "ZClip", "Blend", "BlendOp", "ColorMask", "AlphaToMask", "Offset",
    "Stencil", "Ref", "ReadMask", "WriteMask", "Comp", "CompBack", "CompFront", "PassBack",
    "PassFront", "Fail", "FailBack", "FailFront", "ZFail", "ZFailBack", "ZFailFront", "Conservative",
    "Lighting", "SeparateSpecular", "Material", "Fog", "SetTexture", "Combine", "AlphaTest",
    "BindChannels", "ColorMaterial",
];

/// Values of render state commands.
pub const SHADERLAB_VALUES: &[&str] = &[
    "Off", "On", "Back", "Front", "Zero", "One", "SrcColor", "SrcAlpha", "SrcAlphaSaturate", "DstColor",
    "DstAlpha", "OneMinusSrcColor", "OneMinusSrcAlpha", "OneMinusDstColor", "OneMinusDstAlpha", "Less",
    "Greater", "LEqual", "GEqual", "Equal", "NotEqual", "Always", "Never", "Disabled", "Keep", "Replace",
    "IncrSat", "DecrSat", "Invert", "IncrWrap", "DecrWrap", "Add", "Sub", "RevSub", "Min", "Max",
    "LogicalClear", "Multiply", "Screen", "Overlay", "Darken", "Lighten", "True", "False",
];

/// Material property types (`2D`, `3D` and `2DArray` lex as numbers).
pub const PROPERTY_TYPES: &[&str] = &[
    "Range", "Float", "Int", "Integer", "Color", "Vector", "2D", "2DArray", "3D", "Cube", "CubeArray", "Any",
];

/// Property types whose default is a texture name: `= "white" {}`.
pub const TEXTURE_PROPERTY_TYPES: &[&str] = &["2D", "2DArray", "3D", "Cube", "CubeArray", "Any"];

/// Unity's built-in default textures, for a `2D` property's default value.
pub const DEFAULT_TEXTURES: &[Entry] = &[
    e("white", "RGBA 1, 1, 1, 1", "White: neutral for a texture multiplied in (albedo, masks)."),
    e("black", "RGB 0, 0, 0", "Black: neutral for a texture added in (emission, detail added)."),
    e("gray", "RGBA 0.5, 0.5, 0.5, 0.5", "Gray, 0.5 in sRGB."),
    e("grey", "RGBA 0.5, 0.5, 0.5, 0.5", "Same as `gray`."),
    e("linearGray", "linear 0.5", "Gray that is 0.5 in linear space (about 0.73 in sRGB): neutral for linear data."),
    e("linearGrey", "linear 0.5", "Same as `linearGray`."),
    e("bump", "RGBA 0.5, 0.5, 1, 0.5", "A flat normal map: the default for normal map properties (`[Normal]`)."),
    e("red", "RGBA 1, 0, 0, 1", "Red."),
];

/// Material property attributes (`[HDR]`, ...).
pub const PROPERTY_ATTRIBUTES: &[&str] = &[
    "HDR", "Gamma", "HideInInspector", "MainTexture", "MainColor", "NoScaleOffset", "Normal",
    "PerRendererData", "Toggle", "ToggleOff", "ToggleUI", "KeywordEnum", "Enum", "PowerSlider",
    "IntRange", "Space", "Header",
];

pub const SHADERLAB_DOCS: &[Entry] = &[
    e("Shader", "Shader \"Group/Name\" { ... }", "Declares a shader object and its name in the shader menu."),
    e("Properties", "Properties { _Name (\"Display\", Type) = default }", "Material properties shown in the inspector and set from scripts."),
    e("SubShader", "SubShader { Tags { ... } LOD 100 Pass { ... } }", "A set of passes; Unity uses the first SubShader the hardware and render pipeline support."),
    e("Pass", "Pass { Name \"...\" Tags { \"LightMode\" = \"...\" } HLSLPROGRAM ... ENDHLSL }", "One rendering of the object: render state plus shader programs."),
    e("UsePass", "UsePass \"Shader/PASSNAME\"", "Inserts a named pass from another shader."),
    e("GrabPass", "GrabPass { \"_GrabTexture\" }", "Built-in pipeline only: grabs the screen into a texture."),
    e("Tags", "Tags { \"Key\" = \"Value\" }", "SubShader tags (RenderType, Queue, RenderPipeline) or pass tags (LightMode)."),
    e("LOD", "LOD 300", "Level of detail; Shader.maximumLOD skips SubShaders above it."),
    e("Name", "Name \"PASSNAME\"", "Names a pass for UsePass and the frame debugger."),
    e("Fallback", "Fallback \"Shader/Name\" | Fallback Off", "Shader used when no SubShader runs."),
    e("CustomEditor", "CustomEditor \"Namespace.ClassName\"", "ShaderGUI class that draws the material inspector."),
    e("HLSLPROGRAM", "HLSLPROGRAM ... ENDHLSL", "HLSL shader program of a pass (no automatic UnityCG include)."),
    e("HLSLINCLUDE", "HLSLINCLUDE ... ENDHLSL", "HLSL shared by every HLSLPROGRAM of the shader."),
    e("CGPROGRAM", "CGPROGRAM ... ENDCG", "Built-in pipeline program; includes HLSLSupport and UnityShaderVariables automatically."),
    e("CGINCLUDE", "CGINCLUDE ... ENDCG", "Code shared by every CGPROGRAM of the shader."),
    e("Cull", "Cull Back | Front | Off", "Which polygon faces are culled."),
    e("ZWrite", "ZWrite On | Off", "Whether the pass writes the depth buffer."),
    e("ZTest", "ZTest Less | Greater | LEqual | GEqual | Equal | NotEqual | Always", "Depth comparison."),
    e("Blend", "Blend SrcFactor DstFactor [, SrcFactorA DstFactorA] | Blend Off", "Blending of the output with the render target."),
    e("BlendOp", "BlendOp Add | Sub | RevSub | Min | Max", "Blend operation."),
    e("ColorMask", "ColorMask RGB | A | 0 | RGBA", "Which channels are written."),
    e("AlphaToMask", "AlphaToMask On | Off", "Alpha-to-coverage when MSAA is on."),
    e("Offset", "Offset Factor, Units", "Depth bias."),
    e("Stencil", "Stencil { Ref 1 Comp Always Pass Replace }", "Stencil buffer test and operations."),
    e("ZClip", "ZClip True | False", "Depth clip mode."),
];

// --- HLSL ----------------------------------------------------------------------

pub const HLSL_KEYWORDS: &[&str] = &[
    "if", "else", "for", "while", "do", "switch", "case", "default", "break", "continue", "return",
    "discard", "struct", "cbuffer", "tbuffer", "typedef", "const", "static", "uniform", "extern",
    "inline", "volatile", "in", "out", "inout", "groupshared", "precise", "nointerpolation", "linear",
    "centroid", "noperspective", "sample", "row_major", "column_major", "register", "packoffset",
    "namespace", "class", "interface", "template", "true", "false", "unroll", "loop", "branch",
    "flatten", "fastopt", "point", "line", "triangle", "lineadj", "triangleadj", "numthreads",
    "maxvertexcount", "domain", "partitioning", "outputtopology", "outputcontrolpoints",
    "patchconstantfunc", "earlydepthstencil", "sizeof",
];

const SCALARS: &[&str] = &["float", "half", "int", "uint", "bool", "double", "min16float", "min10float", "min16int", "min12int", "min16uint", "real", "fixed"];

/// Texture, buffer and sampler object types.
pub const OBJECT_TYPES: &[&str] = &[
    "void", "matrix", "vector", "string", "sampler", "sampler1D", "sampler2D", "sampler3D", "samplerCUBE",
    "sampler2D_float", "sampler2D_half", "SamplerState", "SamplerComparisonState", "Texture1D",
    "Texture1DArray", "Texture2D", "Texture2DArray", "Texture2DMS", "Texture2DMSArray", "Texture3D",
    "TextureCube", "TextureCubeArray", "RWTexture1D", "RWTexture1DArray", "RWTexture2D",
    "RWTexture2DArray", "RWTexture3D", "Buffer", "RWBuffer", "StructuredBuffer", "RWStructuredBuffer",
    "AppendStructuredBuffer", "ConsumeStructuredBuffer", "ByteAddressBuffer", "RWByteAddressBuffer",
    "InputPatch", "OutputPatch", "PointStream", "LineStream", "TriangleStream", "ConstantBuffer",
    "RaytracingAccelerationStructure", "RayDesc",
];

/// `float`, `float3`, `half4x4`, `real2`, ...
pub fn is_type(word: &str) -> bool {
    if OBJECT_TYPES.contains(&word) {
        return true;
    }
    SCALARS.iter().any(|s| {
        let Some(rest) = word.strip_prefix(s) else { return false };
        let b = rest.as_bytes();
        match b.len() {
            0 => true,
            1 => (b'1'..=b'4').contains(&b[0]),
            3 => (b'1'..=b'4').contains(&b[0]) && b[1] == b'x' && (b'1'..=b'4').contains(&b[2]),
            _ => false,
        }
    })
}

/// Types offered by completion (scalars and their vectors / square matrices).
pub fn completion_types() -> Vec<String> {
    let mut out: Vec<String> = OBJECT_TYPES.iter().map(|s| s.to_string()).collect();
    for s in ["float", "half", "int", "uint", "bool", "real", "fixed", "double"] {
        out.push(s.to_string());
        for n in 2..=4 {
            out.push(format!("{s}{n}"));
            out.push(format!("{s}{n}x{n}"));
        }
    }
    out
}

pub const SEMANTICS: &[&str] = &[
    "POSITION", "NORMAL", "TANGENT", "COLOR", "COLOR0", "COLOR1", "TEXCOORD0", "TEXCOORD1", "TEXCOORD2",
    "TEXCOORD3", "TEXCOORD4", "TEXCOORD5", "TEXCOORD6", "TEXCOORD7", "TEXCOORD8", "TEXCOORD9", "BLENDWEIGHTS",
    "BLENDINDICES", "PSIZE", "FOG", "VFACE", "VPOS", "DEPTH", "SV_POSITION", "SV_Position", "SV_Target",
    "SV_Target0", "SV_Target1", "SV_Target2", "SV_Target3", "SV_Depth", "SV_VertexID", "SV_InstanceID",
    "SV_PrimitiveID", "SV_IsFrontFace", "SV_DispatchThreadID", "SV_GroupID", "SV_GroupThreadID",
    "SV_GroupIndex", "SV_RenderTargetArrayIndex", "SV_ViewportArrayIndex", "SV_ClipDistance",
    "SV_CullDistance", "SV_Coverage", "SV_SampleIndex", "SV_TessFactor", "SV_InsideTessFactor",
    "SV_DomainLocation", "SV_OutputControlPointID",
];

pub fn is_semantic(word: &str) -> bool {
    SEMANTICS.contains(&word)
        || word.strip_prefix("TEXCOORD").is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        || word.strip_prefix("SV_Target").is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit()))
}

pub const DIRECTIVES: &[&str] = &[
    "include", "include_with_pragmas", "define", "undef", "if", "ifdef", "ifndef", "elif", "else", "endif",
    "pragma", "error", "warning", "line",
];

pub const PRAGMAS: &[Entry] = &[
    e("vertex", "#pragma vertex vert", "Names the vertex shader function."),
    e("fragment", "#pragma fragment frag", "Names the fragment (pixel) shader function."),
    e("geometry", "#pragma geometry geom", "Names the geometry shader function (requires target 4.0)."),
    e("hull", "#pragma hull hull", "Names the hull (tessellation control) shader."),
    e("domain", "#pragma domain domain", "Names the domain (tessellation evaluation) shader."),
    e("kernel", "#pragma kernel CSMain [KEYWORD ...]", "Compute shader kernel to compile."),
    e("target", "#pragma target 4.5", "Shader model the program needs."),
    e("require", "#pragma require geometry tessellation", "GPU features the program needs."),
    e("multi_compile", "#pragma multi_compile _ KEYWORD_A KEYWORD_B", "Keyword variants always compiled into builds."),
    e("multi_compile_local", "#pragma multi_compile_local _ KEYWORD", "multi_compile with local keywords."),
    e("multi_compile_fragment", "#pragma multi_compile_fragment _ KEYWORD", "Variants for the fragment stage only."),
    e("multi_compile_vertex", "#pragma multi_compile_vertex _ KEYWORD", "Variants for the vertex stage only."),
    e("shader_feature", "#pragma shader_feature _ KEYWORD", "Keyword variants compiled only when a material uses them."),
    e("shader_feature_local", "#pragma shader_feature_local _ KEYWORD", "shader_feature with local keywords."),
    e("shader_feature_local_fragment", "#pragma shader_feature_local_fragment _ KEYWORD", "Local shader_feature for the fragment stage."),
    e("dynamic_branch", "#pragma dynamic_branch KEYWORD", "Keyword evaluated with a dynamic branch instead of variants."),
    e("multi_compile_instancing", "#pragma multi_compile_instancing", "GPU instancing variants."),
    e("multi_compile_fog", "#pragma multi_compile_fog", "Fog variants (FOG_LINEAR, FOG_EXP, FOG_EXP2)."),
    e("multi_compile_fwdbase", "#pragma multi_compile_fwdbase", "Built-in pipeline forward base variants."),
    e("multi_compile_shadowcaster", "#pragma multi_compile_shadowcaster", "Built-in pipeline shadow caster variants."),
    e("exclude_renderers", "#pragma exclude_renderers gles d3d11_9x", "Graphics APIs not to compile for."),
    e("only_renderers", "#pragma only_renderers d3d11 metal vulkan", "Compile only for these graphics APIs."),
    e("enable_d3d11_debug_symbols", "#pragma enable_d3d11_debug_symbols", "Keep debug information for GPU debuggers."),
    e("instancing_options", "#pragma instancing_options renderinglayer", "GPU instancing options."),
    e("editor_sync_compilation", "#pragma editor_sync_compilation", "Compile synchronously in the editor."),
    e("skip_variants", "#pragma skip_variants KEYWORD", "Skips variants with these keywords."),
    e("hlslcc_bytecode_disassembly", "#pragma hlslcc_bytecode_disassembly", "Embeds disassembly for cross-compiled shaders."),
    e("use_dxc", "#pragma use_dxc", "Compile with the DXC compiler."),
];

/// HLSL intrinsics and texture object methods.
pub const INTRINSICS: &[Entry] = &[
    e("abs", "T abs(T x)", "Absolute value, per component."),
    e("acos", "T acos(T x)", "Arccosine, per component."),
    e("all", "bool all(T x)", "True when every component is non-zero."),
    e("any", "bool any(T x)", "True when any component is non-zero."),
    e("asfloat", "float asfloat(T x)", "Reinterprets the bits as float."),
    e("asin", "T asin(T x)", "Arcsine, per component."),
    e("asint", "int asint(T x)", "Reinterprets the bits as int."),
    e("asuint", "uint asuint(T x)", "Reinterprets the bits as uint."),
    e("atan", "T atan(T x)", "Arctangent, per component."),
    e("atan2", "T atan2(T y, T x)", "Arctangent of y/x using the signs of both."),
    e("ceil", "T ceil(T x)", "Smallest integer not less than x."),
    e("clamp", "T clamp(T x, T min, T max)", "Clamps x to [min, max]."),
    e("clip", "void clip(T x)", "Discards the pixel when any component of x is negative."),
    e("cos", "T cos(T x)", "Cosine, per component."),
    e("cosh", "T cosh(T x)", "Hyperbolic cosine."),
    e("countbits", "uint countbits(uint x)", "Number of set bits."),
    e("cross", "float3 cross(float3 a, float3 b)", "Cross product."),
    e("ddx", "T ddx(T x)", "Screen-space partial derivative along x."),
    e("ddy", "T ddy(T x)", "Screen-space partial derivative along y."),
    e("ddx_fine", "T ddx_fine(T x)", "High-precision derivative along x."),
    e("ddy_fine", "T ddy_fine(T x)", "High-precision derivative along y."),
    e("degrees", "T degrees(T x)", "Radians to degrees."),
    e("determinant", "float determinant(floatNxN m)", "Determinant of a square matrix."),
    e("distance", "float distance(T a, T b)", "Distance between two points."),
    e("dot", "float dot(T a, T b)", "Dot product."),
    e("exp", "T exp(T x)", "e to the power x."),
    e("exp2", "T exp2(T x)", "2 to the power x."),
    e("f16tof32", "float f16tof32(uint x)", "Half-precision bits to float."),
    e("f32tof16", "uint f32tof16(float x)", "Float to half-precision bits."),
    e("faceforward", "T faceforward(T n, T i, T ng)", "Flips n to face the viewer."),
    e("firstbithigh", "int firstbithigh(int x)", "Position of the highest set bit."),
    e("firstbitlow", "int firstbitlow(uint x)", "Position of the lowest set bit."),
    e("floor", "T floor(T x)", "Largest integer not greater than x."),
    e("fma", "double fma(double a, double b, double c)", "Fused multiply-add."),
    e("fmod", "T fmod(T x, T y)", "Floating-point remainder of x/y."),
    e("frac", "T frac(T x)", "Fractional part, x - floor(x)."),
    e("frexp", "T frexp(T x, out T exp)", "Mantissa and exponent."),
    e("fwidth", "T fwidth(T x)", "abs(ddx(x)) + abs(ddy(x))."),
    e("isfinite", "bool isfinite(T x)", "True when x is finite."),
    e("isinf", "bool isinf(T x)", "True when x is infinite."),
    e("isnan", "bool isnan(T x)", "True when x is NaN."),
    e("ldexp", "T ldexp(T x, T exp)", "x * 2^exp."),
    e("length", "float length(T v)", "Length of a vector."),
    e("lerp", "T lerp(T a, T b, T t)", "Linear interpolation a + t * (b - a)."),
    e("lit", "float4 lit(float n_dot_l, float n_dot_h, float m)", "Legacy lighting coefficients."),
    e("log", "T log(T x)", "Natural logarithm."),
    e("log10", "T log10(T x)", "Base-10 logarithm."),
    e("log2", "T log2(T x)", "Base-2 logarithm."),
    e("mad", "T mad(T a, T b, T c)", "a * b + c."),
    e("max", "T max(T a, T b)", "Larger of a and b, per component."),
    e("min", "T min(T a, T b)", "Smaller of a and b, per component."),
    e("modf", "T modf(T x, out T ip)", "Splits x into fractional and integer parts."),
    e("mul", "T mul(A a, B b)", "Matrix multiplication (row vector on the left, column on the right)."),
    e("normalize", "T normalize(T v)", "Unit vector in the direction of v."),
    e("pow", "T pow(T x, T y)", "x to the power y."),
    e("radians", "T radians(T x)", "Degrees to radians."),
    e("rcp", "T rcp(T x)", "Fast approximate reciprocal."),
    e("reflect", "T reflect(T i, T n)", "Reflection of i about the normal n."),
    e("refract", "T refract(T i, T n, float eta)", "Refraction vector."),
    e("reversebits", "uint reversebits(uint x)", "Reverses the bit order."),
    e("round", "T round(T x)", "Nearest integer."),
    e("rsqrt", "T rsqrt(T x)", "1 / sqrt(x)."),
    e("saturate", "T saturate(T x)", "Clamps to [0, 1]."),
    e("sign", "int sign(T x)", "-1, 0 or 1."),
    e("sin", "T sin(T x)", "Sine, per component."),
    e("sincos", "void sincos(T x, out T s, out T c)", "Sine and cosine together."),
    e("sinh", "T sinh(T x)", "Hyperbolic sine."),
    e("smoothstep", "T smoothstep(T min, T max, T x)", "Hermite interpolation between 0 and 1."),
    e("sqrt", "T sqrt(T x)", "Square root."),
    e("step", "T step(T edge, T x)", "1 where x >= edge, otherwise 0."),
    e("tan", "T tan(T x)", "Tangent."),
    e("tanh", "T tanh(T x)", "Hyperbolic tangent."),
    e("transpose", "M transpose(M m)", "Transposed matrix."),
    e("trunc", "T trunc(T x)", "Integer part of x."),
    e("tex2D", "float4 tex2D(sampler2D s, float2 uv)", "Samples a 2D texture (built-in pipeline style)."),
    e("tex2Dlod", "float4 tex2Dlod(sampler2D s, float4 uv_lod)", "Samples a mip level given in .w."),
    e("tex2Dbias", "float4 tex2Dbias(sampler2D s, float4 uv_bias)", "Samples with a mip bias in .w."),
    e("tex2Dgrad", "float4 tex2Dgrad(sampler2D s, float2 uv, float2 dx, float2 dy)", "Samples with explicit gradients."),
    e("tex2Dproj", "float4 tex2Dproj(sampler2D s, float4 uv)", "Projective sample (uv.xy / uv.w)."),
    e("tex3D", "float4 tex3D(sampler3D s, float3 uvw)", "Samples a 3D texture."),
    e("texCUBE", "float4 texCUBE(samplerCUBE s, float3 dir)", "Samples a cubemap."),
    e("texCUBElod", "float4 texCUBElod(samplerCUBE s, float4 dir_lod)", "Samples a cubemap mip level in .w."),
    e("GroupMemoryBarrierWithGroupSync", "void GroupMemoryBarrierWithGroupSync()", "Waits for groupshared writes of the whole thread group."),
    e("GroupMemoryBarrier", "void GroupMemoryBarrier()", "Orders groupshared memory accesses."),
    e("AllMemoryBarrierWithGroupSync", "void AllMemoryBarrierWithGroupSync()", "Waits for all memory writes of the group."),
    e("DeviceMemoryBarrierWithGroupSync", "void DeviceMemoryBarrierWithGroupSync()", "Waits for device memory writes of the group."),
    e("InterlockedAdd", "void InterlockedAdd(inout uint dest, uint value [, out uint original])", "Atomic add."),
    e("InterlockedMin", "void InterlockedMin(inout uint dest, uint value [, out uint original])", "Atomic minimum."),
    e("InterlockedMax", "void InterlockedMax(inout uint dest, uint value [, out uint original])", "Atomic maximum."),
    e("InterlockedOr", "void InterlockedOr(inout uint dest, uint value [, out uint original])", "Atomic bitwise or."),
    e("InterlockedAnd", "void InterlockedAnd(inout uint dest, uint value [, out uint original])", "Atomic bitwise and."),
    e("InterlockedExchange", "void InterlockedExchange(inout uint dest, uint value, out uint original)", "Atomic exchange."),
    e("InterlockedCompareExchange", "void InterlockedCompareExchange(inout uint dest, uint compare, uint value, out uint original)", "Atomic compare and exchange."),
    e("WaveActiveSum", "T WaveActiveSum(T x)", "Sum over the active lanes of the wave."),
    e("WaveReadLaneFirst", "T WaveReadLaneFirst(T x)", "Value of the first active lane."),
    e("WaveGetLaneIndex", "uint WaveGetLaneIndex()", "Index of this lane in the wave."),
    e("Sample", "T Texture.Sample(SamplerState s, float2 uv [, int2 offset])", "Samples the texture (method)."),
    e("SampleLevel", "T Texture.SampleLevel(SamplerState s, float2 uv, float lod)", "Samples a mip level (method)."),
    e("SampleBias", "T Texture.SampleBias(SamplerState s, float2 uv, float bias)", "Samples with a mip bias (method)."),
    e("SampleGrad", "T Texture.SampleGrad(SamplerState s, float2 uv, float2 ddx, float2 ddy)", "Samples with gradients (method)."),
    e("SampleCmp", "float Texture.SampleCmp(SamplerComparisonState s, float2 uv, float cmp)", "Comparison sample (shadow maps)."),
    e("SampleCmpLevelZero", "float Texture.SampleCmpLevelZero(SamplerComparisonState s, float2 uv, float cmp)", "Comparison sample of mip 0."),
    e("Load", "T Texture.Load(int3 coord_mip)", "Reads one texel without filtering (method)."),
    e("Gather", "float4 Texture.Gather(SamplerState s, float2 uv)", "The four texels used by bilinear filtering (method)."),
    e("GetDimensions", "void Texture.GetDimensions(out uint width, out uint height)", "Texture or buffer size (method)."),
    e("Append", "void AppendStructuredBuffer.Append(T value)", "Appends to the buffer (method)."),
    e("Consume", "T ConsumeStructuredBuffer.Consume()", "Removes a value from the buffer (method)."),
    e("RestartStrip", "void Stream.RestartStrip()", "Ends the current strip of a geometry shader stream."),
];

/// Unity shader library: SRP Core / URP (`Packages/com.unity.render-pipelines.*`) and the built-in pipeline (`UnityCG.cginc`).
pub const UNITY: &[Entry] = &[
    // Space transforms (SRP Core SpaceTransforms.hlsl)
    e("TransformObjectToHClip", "float4 TransformObjectToHClip(float3 positionOS)", "SRP: object space position to homogeneous clip space."),
    e("TransformObjectToWorld", "float3 TransformObjectToWorld(float3 positionOS)", "SRP: object space position to world space."),
    e("TransformWorldToObject", "float3 TransformWorldToObject(float3 positionWS)", "SRP: world space position to object space."),
    e("TransformWorldToHClip", "float4 TransformWorldToHClip(float3 positionWS)", "SRP: world space position to clip space."),
    e("TransformWorldToView", "float3 TransformWorldToView(float3 positionWS)", "SRP: world space position to view space."),
    e("TransformWViewToHClip", "float4 TransformWViewToHClip(float3 positionVS)", "SRP: view space position to clip space."),
    e("TransformObjectToWorldNormal", "float3 TransformObjectToWorldNormal(float3 normalOS, bool doNormalize = true)", "SRP: object space normal to world space."),
    e("TransformObjectToWorldDir", "float3 TransformObjectToWorldDir(float3 dirOS, bool doNormalize = true)", "SRP: object space direction to world space."),
    e("TransformWorldToObjectNormal", "float3 TransformWorldToObjectNormal(float3 normalWS, bool doNormalize = true)", "SRP: world space normal to object space."),
    e("TransformTangentToWorld", "float3 TransformTangentToWorld(float3 dirTS, real3x3 tangentToWorld)", "SRP: tangent space direction to world space."),
    e("GetObjectToWorldMatrix", "float4x4 GetObjectToWorldMatrix()", "SRP: the model matrix."),
    e("GetWorldToObjectMatrix", "float4x4 GetWorldToObjectMatrix()", "SRP: the inverse model matrix."),
    e("GetWorldToHClipMatrix", "float4x4 GetWorldToHClipMatrix()", "SRP: the view-projection matrix."),
    // URP ShaderVariablesFunctions / Core
    e("GetVertexPositionInputs", "VertexPositionInputs GetVertexPositionInputs(float3 positionOS)", "URP: positionWS, positionVS, positionCS and positionNDC of a vertex."),
    e("GetVertexNormalInputs", "VertexNormalInputs GetVertexNormalInputs(float3 normalOS [, float4 tangentOS])", "URP: world space tangent, bitangent and normal."),
    e("GetCameraPositionWS", "float3 GetCameraPositionWS()", "URP: camera position in world space."),
    e("GetWorldSpaceViewDir", "float3 GetWorldSpaceViewDir(float3 positionWS)", "URP: un-normalized direction from the position to the camera."),
    e("GetWorldSpaceNormalizeViewDir", "float3 GetWorldSpaceNormalizeViewDir(float3 positionWS)", "URP: normalized direction to the camera."),
    e("GetNormalizedScreenSpaceUV", "float2 GetNormalizedScreenSpaceUV(float4 positionCS)", "URP: 0-1 screen UV from SV_POSITION."),
    e("ComputeScreenPos", "float4 ComputeScreenPos(float4 positionCS)", "Projected screen position; divide xy by w."),
    e("ComputeFogFactor", "real ComputeFogFactor(float z)", "URP: fog factor from clip space z (positionCS.z)."),
    e("MixFog", "real3 MixFog(real3 color, real fogFactor)", "URP: blends fog into a color."),
    e("LinearEyeDepth", "float LinearEyeDepth(float depth, float4 zBufferParam)", "Raw depth to view space distance."),
    e("Linear01Depth", "float Linear01Depth(float depth, float4 zBufferParam)", "Raw depth to 0-1 linear depth."),
    e("SampleSceneDepth", "float SampleSceneDepth(float2 uv)", "URP DeclareDepthTexture.hlsl: camera depth texture."),
    e("SampleSceneColor", "float3 SampleSceneColor(float2 uv)", "URP DeclareOpaqueTexture.hlsl: opaque texture."),
    e("SampleSceneNormals", "float3 SampleSceneNormals(float2 uv)", "URP DeclareNormalsTexture.hlsl: camera normals texture."),
    // URP lighting
    e("GetMainLight", "Light GetMainLight([float4 shadowCoord [, float3 positionWS, half4 shadowMask]])", "URP Lighting.hlsl: the main directional light."),
    e("GetAdditionalLight", "Light GetAdditionalLight(uint i, float3 positionWS [, half4 shadowMask])", "URP: an additional (point / spot) light."),
    e("GetAdditionalLightsCount", "int GetAdditionalLightsCount()", "URP: number of additional lights affecting the object."),
    e("TransformWorldToShadowCoord", "float4 TransformWorldToShadowCoord(float3 positionWS)", "URP Shadows.hlsl: shadow map coordinates."),
    e("MainLightRealtimeShadow", "half MainLightRealtimeShadow(float4 shadowCoord)", "URP: main light shadow attenuation."),
    e("SampleSH", "half3 SampleSH(half3 normalWS)", "URP: spherical harmonics ambient lighting."),
    e("LightingLambert", "half3 LightingLambert(half3 lightColor, half3 lightDir, half3 normal)", "URP: Lambert diffuse term."),
    e("LightingSpecular", "half3 LightingSpecular(half3 lightColor, half3 lightDir, half3 normal, half3 viewDir, half4 specular, half smoothness)", "URP: Blinn-Phong specular term."),
    e("UniversalFragmentPBR", "half4 UniversalFragmentPBR(InputData inputData, SurfaceData surfaceData)", "URP: full PBR lighting of a fragment."),
    e("UniversalFragmentBlinnPhong", "half4 UniversalFragmentBlinnPhong(InputData inputData, SurfaceData surfaceData)", "URP: Blinn-Phong lighting of a fragment."),
    e("UnpackNormal", "real3 UnpackNormal(real4 packedNormal)", "Unpacks a normal map sample."),
    e("UnpackNormalScale", "real3 UnpackNormalScale(real4 packedNormal, real bumpScale)", "Unpacks a normal map sample with a strength."),
    // Texture macros (SRP Core API/*.hlsl)
    e("TEXTURE2D", "TEXTURE2D(textureName)", "SRP: declares a Texture2D."),
    e("TEXTURE2D_ARRAY", "TEXTURE2D_ARRAY(textureName)", "SRP: declares a Texture2DArray."),
    e("TEXTURE2D_X", "TEXTURE2D_X(textureName)", "SRP: Texture2D or Texture2DArray depending on XR single-pass instancing."),
    e("TEXTURE3D", "TEXTURE3D(textureName)", "SRP: declares a Texture3D."),
    e("TEXTURECUBE", "TEXTURECUBE(textureName)", "SRP: declares a TextureCube."),
    e("SAMPLER", "SAMPLER(samplerName)", "SRP: declares a SamplerState (name it sampler_<Texture> to reuse the texture's settings)."),
    e("SAMPLER_CMP", "SAMPLER_CMP(samplerName)", "SRP: declares a comparison sampler."),
    e("SAMPLE_TEXTURE2D", "SAMPLE_TEXTURE2D(textureName, samplerName, coord2)", "SRP: samples a 2D texture."),
    e("SAMPLE_TEXTURE2D_LOD", "SAMPLE_TEXTURE2D_LOD(textureName, samplerName, coord2, lod)", "SRP: samples a mip level."),
    e("SAMPLE_TEXTURE2D_BIAS", "SAMPLE_TEXTURE2D_BIAS(textureName, samplerName, coord2, bias)", "SRP: samples with a mip bias."),
    e("SAMPLE_TEXTURE2D_GRAD", "SAMPLE_TEXTURE2D_GRAD(textureName, samplerName, coord2, dpdx, dpdy)", "SRP: samples with gradients."),
    e("SAMPLE_TEXTURE2D_ARRAY", "SAMPLE_TEXTURE2D_ARRAY(textureName, samplerName, coord2, index)", "SRP: samples a slice of a 2D array."),
    e("SAMPLE_TEXTURE2D_X", "SAMPLE_TEXTURE2D_X(textureName, samplerName, coord2)", "SRP: samples a TEXTURE2D_X."),
    e("SAMPLE_TEXTURE3D", "SAMPLE_TEXTURE3D(textureName, samplerName, coord3)", "SRP: samples a 3D texture."),
    e("SAMPLE_TEXTURECUBE", "SAMPLE_TEXTURECUBE(textureName, samplerName, coord3)", "SRP: samples a cubemap."),
    e("SAMPLE_TEXTURECUBE_LOD", "SAMPLE_TEXTURECUBE_LOD(textureName, samplerName, coord3, lod)", "SRP: samples a cubemap mip level."),
    e("SAMPLE_DEPTH_TEXTURE", "SAMPLE_DEPTH_TEXTURE(textureName, samplerName, coord2)", "Samples a depth texture (red channel)."),
    e("LOAD_TEXTURE2D", "LOAD_TEXTURE2D(textureName, unCoord2)", "SRP: reads a texel."),
    e("LOAD_TEXTURE2D_LOD", "LOAD_TEXTURE2D_LOD(textureName, unCoord2, lod)", "SRP: reads a texel of a mip level."),
    e("TRANSFORM_TEX", "TRANSFORM_TEX(uv, textureName)", "Applies the texture's _ST tiling and offset."),
    e("CBUFFER_START", "CBUFFER_START(UnityPerMaterial)", "SRP: starts a constant buffer (put material properties in UnityPerMaterial for the SRP Batcher)."),
    e("CBUFFER_END", "CBUFFER_END", "SRP: ends a constant buffer."),
    // Instancing / stereo
    e("UNITY_VERTEX_INPUT_INSTANCE_ID", "UNITY_VERTEX_INPUT_INSTANCE_ID", "Adds the instance ID to a vertex input / output struct."),
    e("UNITY_VERTEX_OUTPUT_STEREO", "UNITY_VERTEX_OUTPUT_STEREO", "Adds the stereo eye index to a vertex output struct."),
    e("UNITY_SETUP_INSTANCE_ID", "UNITY_SETUP_INSTANCE_ID(input)", "Makes the instance ID available to instanced properties."),
    e("UNITY_TRANSFER_INSTANCE_ID", "UNITY_TRANSFER_INSTANCE_ID(input, output)", "Copies the instance ID to the output."),
    e("UNITY_INITIALIZE_VERTEX_OUTPUT_STEREO", "UNITY_INITIALIZE_VERTEX_OUTPUT_STEREO(output)", "Initialises the stereo eye index."),
    e("UNITY_SETUP_STEREO_EYE_INDEX_POST_VERTEX", "UNITY_SETUP_STEREO_EYE_INDEX_POST_VERTEX(input)", "Sets the eye index in the fragment shader."),
    e("UNITY_INSTANCING_BUFFER_START", "UNITY_INSTANCING_BUFFER_START(Props)", "Starts a per-instance property buffer."),
    e("UNITY_INSTANCING_BUFFER_END", "UNITY_INSTANCING_BUFFER_END(Props)", "Ends a per-instance property buffer."),
    e("UNITY_DOTS_INSTANCING_START", "UNITY_DOTS_INSTANCING_START(MaterialPropertyMetadata)", "DOTS instancing (Entities Graphics, BatchRendererGroup): starts the per-instance property overrides; use inside `#ifdef UNITY_DOTS_INSTANCING_ENABLED`."),
    e("UNITY_DOTS_INSTANCING_END", "UNITY_DOTS_INSTANCING_END(MaterialPropertyMetadata)", "Ends the DOTS instanced property overrides."),
    e("UNITY_DOTS_INSTANCED_PROP", "UNITY_DOTS_INSTANCED_PROP(type, name)", "Declares a property that DOTS instancing can override per instance."),
    e("UNITY_ACCESS_DOTS_INSTANCED_PROP_WITH_DEFAULT", "UNITY_ACCESS_DOTS_INSTANCED_PROP_WITH_DEFAULT(type, var)", "Reads a DOTS instanced property: the per-instance override, else the material's value."),
    e("UNITY_DEFINE_INSTANCED_PROP", "UNITY_DEFINE_INSTANCED_PROP(type, name)", "Declares a per-instance property."),
    e("UNITY_ACCESS_INSTANCED_PROP", "UNITY_ACCESS_INSTANCED_PROP(Props, name)", "Reads a per-instance property."),
    e("UNITY_BRANCH", "UNITY_BRANCH", "[branch] attribute where supported."),
    e("UNITY_FLATTEN", "UNITY_FLATTEN", "[flatten] attribute where supported."),
    e("UNITY_UNROLL", "UNITY_UNROLL", "[unroll] attribute where supported."),
    e("UNITY_LOOP", "UNITY_LOOP", "[loop] attribute where supported."),
    // Built-in pipeline (UnityCG.cginc)
    e("UnityObjectToClipPos", "float4 UnityObjectToClipPos(float3 pos)", "Built-in: object space position to clip space."),
    e("UnityObjectToWorldNormal", "float3 UnityObjectToWorldNormal(float3 norm)", "Built-in: object space normal to world space."),
    e("UnityObjectToWorldDir", "float3 UnityObjectToWorldDir(float3 dir)", "Built-in: object space direction to world space."),
    e("UnityWorldSpaceViewDir", "float3 UnityWorldSpaceViewDir(float3 worldPos)", "Built-in: direction to the camera."),
    e("UnityWorldSpaceLightDir", "float3 UnityWorldSpaceLightDir(float3 worldPos)", "Built-in: direction to the main light."),
    e("WorldSpaceViewDir", "float3 WorldSpaceViewDir(float4 localPos)", "Built-in: world space direction to the camera."),
    e("ObjSpaceViewDir", "float3 ObjSpaceViewDir(float4 v)", "Built-in: object space direction to the camera."),
    e("ShadeSH9", "half3 ShadeSH9(half4 normal)", "Built-in: ambient light probes."),
    e("UNITY_FOG_COORDS", "UNITY_FOG_COORDS(idx)", "Built-in: fog coordinate in a v2f struct."),
    e("UNITY_TRANSFER_FOG", "UNITY_TRANSFER_FOG(o, outpos)", "Built-in: computes fog in the vertex shader."),
    e("UNITY_APPLY_FOG", "UNITY_APPLY_FOG(coord, col)", "Built-in: applies fog in the fragment shader."),
    e("UnpackScaleNormal", "half3 UnpackScaleNormal(half4 packednormal, half bumpScale)", "Built-in: unpacks a scaled normal map sample."),
    // Variables
    e("_Time", "float4 _Time", "Time since level load: (t/20, t, t*2, t*3)."),
    e("_SinTime", "float4 _SinTime", "Sine of time: (t/8, t/4, t/2, t)."),
    e("_CosTime", "float4 _CosTime", "Cosine of time: (t/8, t/4, t/2, t)."),
    e("unity_DeltaTime", "float4 unity_DeltaTime", "Delta time: (dt, 1/dt, smoothDt, 1/smoothDt)."),
    e("_WorldSpaceCameraPos", "float3 _WorldSpaceCameraPos", "Camera position in world space."),
    e("_ProjectionParams", "float4 _ProjectionParams", "(1 or -1 when flipped, near, far, 1/far)."),
    e("_ScreenParams", "float4 _ScreenParams", "(width, height, 1 + 1/width, 1 + 1/height)."),
    e("_ZBufferParams", "float4 _ZBufferParams", "Linearises the Z buffer."),
    e("_MainLightPosition", "float4 _MainLightPosition", "URP: main light direction (w = 0) or position."),
    e("_MainLightColor", "half4 _MainLightColor", "URP: main light color."),
    e("_WorldSpaceLightPos0", "float4 _WorldSpaceLightPos0", "Built-in: main light direction or position."),
    e("_LightColor0", "fixed4 _LightColor0", "Built-in: light color (needs Lighting.cginc)."),
    e("unity_ObjectToWorld", "float4x4 unity_ObjectToWorld", "Model matrix."),
    e("unity_WorldToObject", "float4x4 unity_WorldToObject", "Inverse model matrix."),
    e("UNITY_MATRIX_M", "UNITY_MATRIX_M", "Model matrix."),
    e("UNITY_MATRIX_I_M", "UNITY_MATRIX_I_M", "Inverse model matrix."),
    e("UNITY_MATRIX_V", "UNITY_MATRIX_V", "View matrix."),
    e("UNITY_MATRIX_I_V", "UNITY_MATRIX_I_V", "Inverse view matrix."),
    e("UNITY_MATRIX_P", "UNITY_MATRIX_P", "Projection matrix."),
    e("UNITY_MATRIX_VP", "UNITY_MATRIX_VP", "View-projection matrix."),
    e("UNITY_MATRIX_MV", "UNITY_MATRIX_MV", "Model-view matrix."),
    e("UNITY_MATRIX_MVP", "UNITY_MATRIX_MVP", "Model-view-projection matrix."),
    e("PI", "#define PI 3.14159265359", "Pi."),
    e("TWO_PI", "#define TWO_PI 6.28318530718", "2 * Pi."),
    e("HALF_PI", "#define HALF_PI 1.57079632679", "Pi / 2."),
    e("INV_PI", "#define INV_PI 0.31830988618", "1 / Pi."),
    e("FLT_EPSILON", "#define FLT_EPSILON 1.192092896e-07", "Smallest float such that 1.0 + FLT_EPSILON != 1.0."),
    e("HALF_MIN", "#define HALF_MIN 6.103515625e-5", "Smallest positive normal half."),
];

/// Common include paths offered after `#include "`.
pub const COMMON_INCLUDES: &[&str] = &[
    "Packages/com.unity.render-pipelines.universal/ShaderLibrary/Core.hlsl",
    "Packages/com.unity.render-pipelines.universal/ShaderLibrary/Lighting.hlsl",
    "Packages/com.unity.render-pipelines.universal/ShaderLibrary/Shadows.hlsl",
    "Packages/com.unity.render-pipelines.universal/ShaderLibrary/DeclareDepthTexture.hlsl",
    "Packages/com.unity.render-pipelines.universal/ShaderLibrary/DeclareOpaqueTexture.hlsl",
    "Packages/com.unity.render-pipelines.universal/ShaderLibrary/DeclareNormalsTexture.hlsl",
    "Packages/com.unity.render-pipelines.universal/ShaderLibrary/SurfaceInput.hlsl",
    "Packages/com.unity.render-pipelines.core/ShaderLibrary/Common.hlsl",
    "Packages/com.unity.render-pipelines.core/ShaderLibrary/Color.hlsl",
    "Packages/com.unity.render-pipelines.core/ShaderLibrary/UnityInstancing.hlsl",
    "UnityCG.cginc",
    "Lighting.cginc",
    "AutoLight.cginc",
    "UnityPBSLighting.cginc",
];

// --- ShaderLab tags -------------------------------------------------------------------

/// Where a tag belongs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TagScope {
    SubShader,
    Pass,
    /// Read on either (URP's `UniversalMaterialType`).
    Both,
}

/// A `Tags { "Key" = "Value" }` key and its known values. A value's `signature`
/// names the render pipelines that read it (`URP`, `Built-in`, `HDRP`).
pub struct TagDef {
    pub name: &'static str,
    pub scope: TagScope,
    pub doc: &'static str,
    pub values: &'static [Entry],
}

const BOOL_VALUES: &[Entry] = &[e("True", "", "Enabled."), e("False", "", "Disabled (the default).")];

pub const TAGS: &[TagDef] = &[
    TagDef {
        name: "RenderPipeline",
        scope: TagScope::SubShader,
        doc: "The render pipeline this SubShader is for. Unity skips a SubShader whose value does not match the active pipeline; without the tag it is compatible with every pipeline.",
        values: &[
            e("UniversalPipeline", "URP", "Universal Render Pipeline."),
            e("HDRenderPipeline", "HDRP", "High Definition Render Pipeline."),
        ],
    },
    TagDef {
        name: "Queue",
        scope: TagScope::SubShader,
        doc: "Render queue: the order objects are drawn in. Add an offset for finer control: `\"Geometry+1\"`, `\"Transparent-10\"`. A material's Render Queue overrides it.",
        values: &[
            e("Background", "1000", "Drawn first: skyboxes and backgrounds."),
            e("Geometry", "2000", "The default: opaque geometry."),
            e("AlphaTest", "2450", "Alpha-tested (cutout) geometry, after all opaque geometry so its early depth test helps."),
            e("GeometryLast", "2500", "The last queue treated as opaque; everything up to here is sorted front to back."),
            e("Transparent", "3000", "After opaque geometry, sorted back to front: alpha-blended materials that do not write depth."),
            e("Overlay", "4000", "Drawn last: overlays, lens flares."),
        ],
    },
    TagDef {
        name: "RenderType",
        scope: TagScope::SubShader,
        doc: "Classifies the shader for replacement shaders (`Camera.SetReplacementShader`) and the built-in camera depth-normals texture. It does not change how this shader renders.",
        values: &[
            e("Opaque", "", "Most shaders: opaque surfaces (normal, self-illuminated, reflective)."),
            e("Transparent", "", "Semi-transparent, alpha-blended shaders."),
            e("TransparentCutout", "", "Masked transparency: alpha-tested shaders such as foliage."),
            e("Background", "", "Skybox shaders."),
            e("Overlay", "", "GUI texture, halo and flare shaders."),
            e("TreeOpaque", "Terrain", "Terrain engine tree bark."),
            e("TreeTransparentCutout", "Terrain", "Terrain engine tree leaves."),
            e("TreeBillboard", "Terrain", "Terrain engine billboarded trees."),
            e("Grass", "Terrain", "Terrain engine grass."),
            e("GrassBillboard", "Terrain", "Terrain engine billboarded grass."),
        ],
    },
    TagDef {
        name: "LightMode",
        scope: TagScope::Pass,
        doc: "Which part of the render pipeline draws this pass. A pass without the tag is `SRPDefaultUnlit` in URP and `Always` in the built-in pipeline.",
        values: &[
            e("UniversalForward", "URP", "Forward rendering: the object's geometry and all lights. Also drawn by the Forward+ path; Deferred uses it for transparent objects."),
            e("UniversalGBuffer", "URP", "Deferred rendering: writes the geometry to the G-buffer without lighting."),
            e("UniversalForwardOnly", "URP", "Forward only: the object is drawn forward even when the renderer is Deferred (no G-buffer pass needed)."),
            e("Universal2D", "URP", "2D Renderer: draws the object with the 2D lights."),
            e("NormalsRendering", "URP", "2D Renderer: writes the sprite's normals for 2D lights."),
            e("ShadowCaster", "URP · Built-in · HDRP", "Renders the object into shadow maps (depth from the light)."),
            e("DepthOnly", "URP · HDRP", "Writes only depth, for the depth prepass and the camera depth texture."),
            e("DepthNormals", "URP", "Writes depth and normals, for the depth-normals prepass (SSAO, decals)."),
            e("DepthNormalsOnly", "URP", "Writes depth and normals in Deferred, for forward-only materials."),
            e("Meta", "URP · Built-in", "Not used at runtime: albedo and emission for lightmap baking."),
            e("MotionVectors", "URP · Built-in · HDRP", "Writes per-object motion vectors."),
            e("XRMotionVectors", "URP", "Writes motion vectors for XR space warp."),
            e("SRPDefaultUnlit", "URP", "The default for a pass without LightMode: drawn after UniversalForward, for an extra pass such as an outline."),
            e("Always", "Built-in", "Always rendered, with no lighting applied."),
            e("ForwardBase", "Built-in", "Forward rendering: ambient, the main directional light, vertex/SH lights and lightmaps."),
            e("ForwardAdd", "Built-in", "Forward rendering: additive per-pixel lights, one pass per light."),
            e("Deferred", "Built-in", "Deferred shading: renders the G-buffer."),
            e("PrepassBase", "Built-in", "Legacy deferred lighting: renders normals and the specular exponent."),
            e("PrepassFinal", "Built-in", "Legacy deferred lighting: combines textures, lighting and emission."),
            e("Vertex", "Built-in", "Legacy vertex lit, when the object is not lightmapped."),
            e("VertexLMRGBM", "Built-in", "Legacy vertex lit, when the object is lightmapped (RGBM-encoded lightmaps)."),
            e("VertexLM", "Built-in", "Legacy vertex lit, when the object is lightmapped (double-LDR lightmaps)."),
            e("Forward", "HDRP", "Forward rendering of the object, with lighting."),
            e("ForwardOnly", "HDRP", "Forward rendering, also when the camera renders deferred."),
            e("GBuffer", "HDRP", "Deferred rendering: writes the G-buffer."),
            e("DepthForwardOnly", "HDRP", "Depth (and normals) for forward-only materials."),
            e("TransparentDepthPrepass", "HDRP", "Depth of transparent objects before they are drawn."),
            e("TransparentDepthPostpass", "HDRP", "Depth of transparent objects after they are drawn."),
            e("TransparentBackface", "HDRP", "Back faces of transparent objects, before their front faces."),
            e("DistortionVectors", "HDRP", "Distortion vectors for refraction."),
            e("SceneSelectionPass", "Editor", "Scene view selection outline."),
            e("Picking", "Editor", "Scene view object picking."),
        ],
    },
    TagDef {
        name: "UniversalMaterialType",
        scope: TagScope::Both,
        doc: "URP Deferred: the lighting model the G-buffer pass's material uses. Without the tag, `Lit`.",
        values: &[
            e("Lit", "URP", "Physically based lighting (the default)."),
            e("SimpleLit", "URP", "Blinn-Phong lighting, like the Simple Lit shader."),
            e("Unlit", "URP", "No lighting."),
        ],
    },
    TagDef {
        name: "DisableBatching",
        scope: TagScope::SubShader,
        doc: "Stops dynamic batching for objects using this shader: needed when the vertex shader works in object space, which batching changes.",
        values: &[
            e("True", "", "Never batch."),
            e("False", "", "Batch as usual (the default)."),
            e("LODFading", "", "Do not batch while LOD fading is active (SpeedTree trees)."),
        ],
    },
    TagDef {
        name: "ForceNoShadowCasting",
        scope: TagScope::SubShader,
        doc: "`True`: objects using this SubShader never cast shadows, even with a ShadowCaster pass (for instance a transparent shader that falls back to an opaque one).",
        values: BOOL_VALUES,
    },
    TagDef {
        name: "IgnoreProjector",
        scope: TagScope::SubShader,
        doc: "Built-in pipeline: `True` keeps Projector components from projecting onto the object (usual for transparent shaders).",
        values: BOOL_VALUES,
    },
    TagDef {
        name: "CanUseSpriteAtlas",
        scope: TagScope::SubShader,
        doc: "`False` for a sprite shader that needs the sprite's own texture coordinates: Unity then warns when the sprite is packed into an atlas.",
        values: &[e("True", "", "The shader works with atlased sprites (the default)."), e("False", "", "The shader needs the sprite's own texture.")],
    },
    TagDef {
        name: "PreviewType",
        scope: TagScope::SubShader,
        doc: "The shape the material inspector previews the material on.",
        values: &[
            e("Sphere", "", "A sphere (the default)."),
            e("Plane", "", "A flat plane, for 2D, UI and particle materials."),
            e("Skybox", "", "A skybox."),
        ],
    },
    TagDef {
        name: "ShaderModel",
        scope: TagScope::SubShader,
        doc: "The shader model the SubShader targets, as URP's own shaders mark it; pair it with `#pragma target`.",
        values: &[
            e("2.0", "", "Shader model 2.0."),
            e("3.0", "", "Shader model 3.0."),
            e("3.5", "", "Shader model 3.5 (OpenGL ES 3.0)."),
            e("4.5", "", "Shader model 4.5 (compute shaders, SSBOs)."),
            e("5.0", "", "Shader model 5.0 (tessellation)."),
        ],
    },
    TagDef {
        name: "TerrainCompatible",
        scope: TagScope::SubShader,
        doc: "URP: marks a shader that can be used as a Terrain's material.",
        values: BOOL_VALUES,
    },
    TagDef {
        name: "PassFlags",
        scope: TagScope::Pass,
        doc: "Built-in pipeline: changes the data the pipeline passes to the pass.",
        values: &[e("OnlyDirectional", "Built-in", "ForwardBase: only the main directional light, ambient and light probes are passed; SH and vertex lights are not.")],
    },
    TagDef {
        name: "RequireOptions",
        scope: TagScope::Pass,
        doc: "Built-in pipeline: the pass is rendered only when these external conditions hold.",
        values: &[e("SoftVegetation", "Built-in", "Only when Soft Vegetation is on in the Quality settings.")],
    },
];

pub fn find_tag(name: &str) -> Option<&'static TagDef> {
    TAGS.iter().find(|t| t.name == name)
}

/// A keyword or macro that opens a block another one closes: completing the
/// opener inserts both.
pub struct BlockPair {
    pub open: &'static str,
    pub close: &'static str,
    /// The opener's argument (a placeholder); the closer repeats it when `close_arg`.
    pub arg: Option<&'static str>,
    pub close_arg: bool,
}

const fn pair(open: &'static str, close: &'static str, arg: Option<&'static str>, close_arg: bool) -> BlockPair {
    BlockPair { open, close, arg, close_arg }
}

/// HLSL macro pairs of Unity's shader libraries.
pub const HLSL_BLOCKS: &[BlockPair] = &[
    pair("CBUFFER_START", "CBUFFER_END", Some("UnityPerMaterial"), false),
    pair("UNITY_INSTANCING_BUFFER_START", "UNITY_INSTANCING_BUFFER_END", Some("Props"), true),
    pair("UNITY_DOTS_INSTANCING_START", "UNITY_DOTS_INSTANCING_END", Some("MaterialPropertyMetadata"), true),
];

/// ShaderLab program blocks.
pub const SHADERLAB_BLOCKS: &[BlockPair] = &[
    pair("HLSLPROGRAM", "ENDHLSL", None, false),
    pair("HLSLINCLUDE", "ENDHLSL", None, false),
    pair("CGPROGRAM", "ENDCG", None, false),
    pair("CGINCLUDE", "ENDCG", None, false),
];

impl BlockPair {
    /// The opener with its argument as a placeholder.
    pub fn opener_snippet(&self) -> String {
        match self.arg {
            Some(a) => format!("{}(${{1:{a}}})", self.open),
            None => self.open.to_string(),
        }
    }

    /// Opener, an indented line for the caret, closer.
    pub fn snippet(&self) -> String {
        let close = match (self.arg, self.close_arg) {
            (Some(a), true) => format!("{}(${{1:{a}}})", self.close),
            _ => self.close.to_string(),
        };
        format!("{}\n\t$0\n{close}", self.opener_snippet())
    }

    /// How the pair reads, for the completion detail.
    pub fn display(&self) -> String {
        let arg = |show: bool| self.arg.filter(|_| show).map(|a| format!("({a})")).unwrap_or_default();
        format!("{}{} \u{2026} {}{}", self.open, arg(true), self.close, arg(self.close_arg))
    }
}

/// Whether `name` (an `Entry` of `UNITY`) is used like a function: `NAME(...)`.
pub fn is_function_like(e: &Entry) -> bool {
    e.signature.strip_prefix(e.name).is_some_and(|rest| rest.starts_with('('))
}

pub fn find<'a>(table: &'a [Entry], name: &str) -> Option<&'a Entry> {
    table.iter().find(|e| e.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn types() {
        for t in ["float", "float3", "half4x4", "real2", "Texture2D", "uint3", "fixed4", "min16float2"] {
            assert!(is_type(t), "{t}");
        }
        for t in ["float5", "floaty", "float4x", "Float"] {
            assert!(!is_type(t), "{t}");
        }
    }

    #[test]
    fn semantics() {
        assert!(is_semantic("TEXCOORD12"));
        assert!(is_semantic("SV_Target"));
        assert!(!is_semantic("TEXCOORD"));
    }

    #[test]
    fn no_duplicate_entries() {
        for table in [INTRINSICS, UNITY, PRAGMAS, SHADERLAB_DOCS, DEFAULT_TEXTURES] {
            let mut names: Vec<_> = table.iter().map(|e| e.name).collect();
            names.sort_unstable();
            let before = names.len();
            names.dedup();
            assert_eq!(before, names.len());
        }
    }

    #[test]
    fn no_duplicate_tags() {
        let mut keys: Vec<_> = TAGS.iter().map(|t| t.name).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), TAGS.len());
        for t in TAGS {
            let mut values: Vec<_> = t.values.iter().map(|v| v.name).collect();
            values.sort_unstable();
            values.dedup();
            assert_eq!(values.len(), t.values.len(), "{}", t.name);
        }
    }
}
