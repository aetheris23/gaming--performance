// FSR 1.0 Common Definitions

#ifndef FSR1_COMMON_HLSL
#define FSR1_COMMON_HLSL

// Constants
#define FSR1_EASU_THREAD_GROUP_SIZE 16
#define FSR1_RCAS_THREAD_GROUP_SIZE 16

// Helper functions
float3 RGBToYCoCg(float3 rgb)
{
    float3 ycocg;
    ycocg.x = dot(rgb, float3(0.25, 0.5, 0.25));      // Y
    ycocg.y = dot(rgb, float3(-0.25, 0.5, -0.25));     // Co
    ycocg.z = dot(rgb, float3(0.5, 0, -0.5));          // Cg
    return ycocg;
}

float3 YCoCgToRGB(float3 ycocg)
{
    float3 rgb;
    rgb.x = ycocg.x + ycocg.z - ycocg.y;
    rgb.y = ycocg.x - ycocg.z;
    rgb.z = ycocg.x - ycocg.y - ycocg.z;
    return rgb;
}

// Luminance calculation
float Luminance(float3 rgb)
{
    return dot(rgb, float3(0.2126, 0.7152, 0.0722));
}

// Edge detection
float EdgeDetect(float2 uv, Texture2D<float4> tex, SamplerState samp, float2 texelSize)
{
    float3 c = tex.SampleLevel(samp, uv, 0).rgb;
    float3 n = tex.SampleLevel(samp, uv + float2(0, -texelSize.y), 0).rgb;
    float3 s = tex.SampleLevel(samp, uv + float2(0, texelSize.y), 0).rgb;
    float3 w = tex.SampleLevel(samp, uv + float2(-texelSize.x, 0), 0).rgb;
    float3 e = tex.SampleLevel(samp, uv + float2(texelSize.x, 0), 0).rgb;
    
    float lumaC = Luminance(c);
    float lumaN = Luminance(n);
    float lumaS = Luminance(s);
    float lumaW = Luminance(w);
    float lumaE = Luminance(e);
    
    float maxLuma = max(max(max(lumaN, lumaS), lumaW), lumaE);
    float minLuma = min(min(min(lumaN, lumaS), lumaW), lumaE);
    
    return maxLuma - minLuma;
}

#endif // FSR1_COMMON_HLSL