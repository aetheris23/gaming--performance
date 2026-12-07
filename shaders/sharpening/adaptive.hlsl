// Adaptive Sharpening Shader
// Content-aware sharpening that varies per region

Texture2D<float4> InputTexture;
SamplerState LinearClampSampler;

RWTexture2D<float4> OutputTexture;

cbuffer AdaptiveConstants : register(b0)
{
    float BaseIntensity;     // Base sharpening intensity
    float EdgeThreshold;     // Edge detection threshold
    float FlatThreshold;     // Flat region threshold
    float NoiseThreshold;    // Noise suppression threshold
    float2 InvTextureSize;
};

float3 RGBToLuma(float3 rgb)
{
    return dot(rgb, float3(0.299, 0.587, 0.114));
}

float ComputeEdgeStrength(float2 uv, float2 texelSize)
{
    // Sobel-like edge detection
    float3 c = InputTexture.SampleLevel(LinearClampSampler, uv, 0).rgb;
    float3 n = InputTexture.SampleLevel(LinearClampSampler, uv + float2(0, -texelSize.y), 0).rgb;
    float3 s = InputTexture.SampleLevel(LinearClampSampler, uv + float2(0, texelSize.y), 0).rgb;
    float3 w = InputTexture.SampleLevel(LinearClampSampler, uv + float2(-texelSize.x, 0), 0).rgb;
    float3 e = InputTexture.SampleLevel(LinearClampSampler, uv + float2(texelSize.x, 0), 0).rgb;
    float3 nw = InputTexture.SampleLevel(LinearClampSampler, uv + float2(-texelSize.x, -texelSize.y), 0).rgb;
    float3 ne = InputTexture.SampleLevel(LinearClampSampler, uv + float2(texelSize.x, -texelSize.y), 0).rgb;
    float3 sw = InputTexture.SampleLevel(LinearClampSampler, uv + float2(-texelSize.x, texelSize.y), 0).rgb;
    float3 se = InputTexture.SampleLevel(LinearClampSampler, uv + float2(texelSize.x, texelSize.y), 0).rgb;
    
    float lumaC = RGBToLuma(c);
    float lumaN = RGBToLuma(n);
    float lumaS = RGBToLuma(s);
    float lumaW = RGBToLuma(w);
    float lumaE = RGBToLuma(e);
    
    // Sobel operators
    float gx = (lumaNE + 2*lumaE + lumaSE) - (lumaNW + 2*lumaW + lumaSW);
    float gy = (lumaSW + 2*lumaS + lumaSE) - (lumaNW + 2*lumaN + lumaNE);
    
    return sqrt(gx*gx + gy*gy);
}

float ComputeLocalVariance(float2 uv, float2 texelSize)
{
    // Compute variance in 3x3 neighborhood
    float sum = 0;
    float sumSq = 0;
    int count = 0;
    
    for (int y = -1; y <= 1; y++)
    {
        for (int x = -1; x <= 1; x++)
        {
            float3 sample = InputTexture.SampleLevel(LinearClampSampler, uv + texelSize * float2(x, y), 0).rgb;
            float luma = RGBToLuma(sample);
            sum += luma;
            sumSq += luma * luma;
            count++;
        }
    }
    
    float mean = sum / count;
    float variance = (sumSq / count) - (mean * mean);
    return variance;
}

[numthreads(16, 16, 1)]
void AdaptiveMain(uint3 DispatchThreadID : SV_DispatchThreadID)
{
    uint2 textureSize;
    OutputTexture.GetDimensions(textureSize.x, textureSize.y);
    
    if (DispatchThreadID.x >= textureSize.x || DispatchThreadID.y >= textureSize.y)
        return;

    float2 uv = (float2(DispatchThreadID.xy) + 0.5) * InvTextureSize;
    float2 texelSize = InvTextureSize;
    
    float4 center = InputTexture.SampleLevel(LinearClampSampler, uv, 0);
    
    // Analyze local region
    float edgeStrength = ComputeEdgeStrength(uv, texelSize);
    float localVariance = ComputeLocalVariance(uv, texelSize);
    
    // Determine sharpening intensity
    float intensity = BaseIntensity;
    
    if (edgeStrength > EdgeThreshold)
    {
        // Strong edge - increase sharpening
        intensity *= 1.5;
    }
    else if (localVariance < FlatThreshold)
    {
        // Flat region - reduce sharpening to avoid artifacts
        intensity *= 0.3;
    }
    else if (localVariance > NoiseThreshold)
    {
        // Noisy region - reduce sharpening
        intensity *= 0.5;
    }
    
    // Sample neighbors for sharpening
    float4 n = InputTexture.SampleLevel(LinearClampSampler, uv + float2(0, -texelSize.y), 0);
    float4 s = InputTexture.SampleLevel(LinearClampSampler, uv + float2(0, texelSize.y), 0);
    float4 w = InputTexture.SampleLevel(LinearClampSampler, uv + float2(-texelSize.x, 0), 0);
    float4 e = InputTexture.SampleLevel(LinearClampSampler, uv + float2(texelSize.x, 0), 0);
    
    float4 avg = (n + s + w + e) * 0.25;
    float4 diff = center - avg;
    float4 sharpened = center + diff * intensity;
    
    OutputTexture[DispatchThreadID.xy] = saturate(sharpened);
}