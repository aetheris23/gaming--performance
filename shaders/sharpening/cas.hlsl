// Contrast Adaptive Sharpening (CAS) Shader
// Based on AMD FidelityFX Contrast Adaptive Sharpening

Texture2D<float4> InputTexture;
SamplerState LinearClampSampler;
SamplerState PointClampSampler;

RWTexture2D<float4> OutputTexture;

cbuffer CASConstants : register(b0)
{
    float Sharpness; // 0.0 to 1.0
    float2 InvTextureSize;
};

float3 RGBToLuma(float3 rgb)
{
    return dot(rgb, float3(0.299, 0.587, 0.114));
}

float CASFilter(float4 a, float4 b, float4 c, float4 d, float sharpness)
{
    float3 aL = RGBToLuma(a.rgb);
    float3 bL = RGBToLuma(b.rgb);
    float3 cL = RGBToLuma(c.rgb);
    float3 dL = RGBToLuma(d.rgb);
    
    // Simple contrast adaptive sharpening
    float minVal = min(min(min(aL.x, bL.x), cL.x), dL.x);
    float maxVal = max(max(max(aL.x, bL.x), cL.x), dL.x);
    float range = maxVal - minVal;
    
    float weight = range * sharpness;
    return weight;
}

[numthreads(16, 16, 1)]
void CASMain(uint3 DispatchThreadID : SV_DispatchThreadID)
{
    uint2 textureSize;
    OutputTexture.GetDimensions(textureSize.x, textureSize.y);
    
    if (DispatchThreadID.x >= textureSize.x || DispatchThreadID.y >= textureSize.y)
        return;

    float2 uv = (float2(DispatchThreadID.xy) + 0.5) * InvTextureSize;
    float2 texelSize = InvTextureSize;
    
    // Sample 4 neighbors
    float4 center = InputTexture.SampleLevel(LinearClampSampler, uv, 0);
    float4 n = InputTexture.SampleLevel(LinearClampSampler, uv + float2(0, -texelSize.y), 0);
    float4 s = InputTexture.SampleLevel(LinearClampSampler, uv + float2(0, texelSize.y), 0);
    float4 w = InputTexture.SampleLevel(LinearClampSampler, uv + float2(-texelSize.x, 0), 0);
    float4 e = InputTexture.SampleLevel(LinearClampSampler, uv + float2(texelSize.x, 0), 0);
    
    // Diagonal samples
    float4 nw = InputTexture.SampleLevel(LinearClampSampler, uv + float2(-texelSize.x, -texelSize.y), 0);
    float4 ne = InputTexture.SampleLevel(LinearClampSampler, uv + float2(texelSize.x, -texelSize.y), 0);
    float4 sw = InputTexture.SampleLevel(LinearClampSampler, uv + float2(-texelSize.x, texelSize.y), 0);
    float4 se = InputTexture.SampleLevel(LinearClampSampler, uv + float2(texelSize.x, texelSize.y), 0);
    
    // Simplified CAS - compute sharpening weight
    float weight = CASFilter(n, s, w, e, Sharpness);
    
    // Apply sharpening
    float4 avg = (n + s + w + e) * 0.25;
    float4 diff = center - avg;
    float4 sharpened = center + diff * weight;
    
    OutputTexture[DispatchThreadID.xy] = saturate(sharpened);
}