// FSR 1.0 RCAS (Robust Contrast Adaptive Sharpening) Shader
// Based on AMD FidelityFX Super Resolution 1.0

#include "fsr1_common.hlsl"

Texture2D<float4> InputTexture;
SamplerState LinearClampSampler;

RWTexture2D<float4> OutputTexture;

cbuffer RCASConstants : register(b0)
{
    float Sharpness; // 0.0 to 1.0
};

[numthreads(16, 16, 1)]
void RCASMain(uint3 DispatchThreadID : SV_DispatchThreadID)
{
    uint2 outputSize;
    OutputTexture.GetDimensions(outputSize.x, outputSize.y);
    
    if (DispatchThreadID.x >= outputSize.x || DispatchThreadID.y >= outputSize.y)
        return;

    // RCAS implementation
    // Placeholder - actual implementation from FSR source
    
    float2 uv = (float2(DispatchThreadID.xy) + 0.5) / float2(outputSize.xy);
    float4 color = InputTexture.SampleLevel(LinearClampSampler, uv, 0);
    
    // Simple sharpening as placeholder
    float2 texelSize = 1.0 / float2(outputSize.xy);
    float4 n = InputTexture.SampleLevel(LinearClampSampler, uv + float2(0, -texelSize.y), 0);
    float4 s = InputTexture.SampleLevel(LinearClampSampler, uv + float2(0, texelSize.y), 0);
    float4 w = InputTexture.SampleLevel(LinearClampSampler, uv + float2(-texelSize.x, 0), 0);
    float4 e = InputTexture.SampleLevel(LinearClampSampler, uv + float2(texelSize.x, 0), 0);
    
    float4 avg = (n + s + w + e) * 0.25;
    float4 diff = color - avg;
    float4 sharpened = color + diff * Sharpness * 0.5;
    
    OutputTexture[DispatchThreadID.xy] = saturate(sharpened);
}