// FSR RCAS (Robust Contrast Adaptive Sharpening) Shader
// Based on AMD FidelityFX Super Resolution RCAS

Texture2D<float4> InputTexture;
SamplerState LinearClampSampler;

RWTexture2D<float4> OutputTexture;

cbuffer RCASConstants : register(b0)
{
    float Sharpness; // 0.0 to 1.0
    float2 InvTextureSize;
};

// RCAS constants from FSR source
#define RCAS_SHARPNESS_SCALE 2.0

[numthreads(16, 16, 1)]
void RCASMain(uint3 DispatchThreadID : SV_DispatchThreadID)
{
    uint2 textureSize;
    OutputTexture.GetDimensions(textureSize.x, textureSize.y);
    
    if (DispatchThreadID.x >= textureSize.x || DispatchThreadID.y >= textureSize.y)
        return;

    float2 uv = (float2(DispatchThreadID.xy) + 0.5) * InvTextureSize;
    float2 texelSize = InvTextureSize;
    
    // Sample 5x5 neighborhood
    float4 s00 = InputTexture.SampleLevel(LinearClampSampler, uv + texelSize * float2(-2, -2), 0);
    float4 s01 = InputTexture.SampleLevel(LinearClampSampler, uv + texelSize * float2(-1, -2), 0);
    float4 s02 = InputTexture.SampleLevel(LinearClampSampler, uv + texelSize * float2(0, -2), 0);
    float4 s03 = InputTexture.SampleLevel(LinearClampSampler, uv + texelSize * float2(1, -2), 0);
    float4 s04 = InputTexture.SampleLevel(LinearClampSampler, uv + texelSize * float2(2, -2), 0);
    
    float4 s10 = InputTexture.SampleLevel(LinearClampSampler, uv + texelSize * float2(-2, -1), 0);
    float4 s11 = InputTexture.SampleLevel(LinearClampSampler, uv + texelSize * float2(-1, -1), 0);
    float4 s12 = InputTexture.SampleLevel(LinearClampSampler, uv + texelSize * float2(0, -1), 0);
    float4 s13 = InputTexture.SampleLevel(LinearClampSampler, uv + texelSize * float2(1, -1), 0);
    float4 s14 = InputTexture.SampleLevel(LinearClampSampler, uv + texelSize * float2(2, -1), 0);
    
    float4 s20 = InputTexture.SampleLevel(LinearClampSampler, uv + texelSize * float2(-2, 0), 0);
    float4 s21 = InputTexture.SampleLevel(LinearClampSampler, uv + texelSize * float2(-1, 0), 0);
    float4 s22 = InputTexture.SampleLevel(LinearClampSampler, uv, 0); // Center
    float4 s23 = InputTexture.SampleLevel(LinearClampSampler, uv + texelSize * float2(1, 0), 0);
    float4 s24 = InputTexture.SampleLevel(LinearClampSampler, uv + texelSize * float2(2, 0), 0);
    
    float4 s30 = InputTexture.SampleLevel(LinearClampSampler, uv + texelSize * float2(-2, 1), 0);
    float4 s31 = InputTexture.SampleLevel(LinearClampSampler, uv + texelSize * float2(-1, 1), 0);
    float4 s32 = InputTexture.SampleLevel(LinearClampSampler, uv + texelSize * float2(0, 1), 0);
    float4 s33 = InputTexture.SampleLevel(LinearClampSampler, uv + texelSize * float2(1, 1), 0);
    float4 s34 = InputTexture.SampleLevel(LinearClampSampler, uv + texelSize * float2(2, 1), 0);
    
    float4 s40 = InputTexture.SampleLevel(LinearClampSampler, uv + texelSize * float2(-2, 2), 0);
    float4 s41 = InputTexture.SampleLevel(LinearClampSampler, uv + texelSize * float2(-1, 2), 0);
    float4 s42 = InputTexture.SampleLevel(LinearClampSampler, uv + texelSize * float2(0, 2), 0);
    float4 s43 = InputTexture.SampleLevel(LinearClampSampler, uv + texelSize * float2(1, 2), 0);
    float4 s44 = InputTexture.SampleLevel(LinearClampSampler, uv + texelSize * float2(2, 2), 0);
    
    // RCAS algorithm (simplified)
    // Compute gradients
    float4 h1 = s12 - s21;
    float4 h2 = s23 - s22;
    float4 h3 = s32 - s23;
    float4 h4 = s22 - s31;
    
    float4 v1 = s21 - s12;
    float4 v2 = s32 - s21;
    float4 v3 = s22 - s13;
    float4 v4 = s12 - s02;
    
    // Find dominant direction
    float4 hMax = max(max(abs(h1), abs(h2)), max(abs(h3), abs(h4)));
    float4 vMax = max(max(abs(v1), abs(v2)), max(abs(v3), abs(v4)));
    
    // Apply sharpening in dominant direction
    float4 sharpness = Sharpness * RCAS_SHARPNESS_SCALE;
    float4 sharpened = s22 + (hMax - vMax) * sharpness * 0.25;
    
    OutputTexture[DispatchThreadID.xy] = saturate(sharpened);
}