// Lanczos Upscaling Shader (High Quality)

// Lanczos kernel radius (2 or 3 typically)
#define LANCZOS_RADIUS 3

Texture2D<float4> InputTexture;
SamplerState PointClampSampler;

RWTexture2D<float4> OutputTexture;

cbuffer LanczosConstants : register(b0)
{
    float2 InvOutputSize; // 1.0 / output dimensions
    float2 InputSize;     // Input dimensions
    float ScaleFactor;    // Scale factor
    uint KernelRadius;    // Lanczos kernel radius
};

float LanczosWeight(float x, float radius)
{
    if (abs(x) < 1e-6)
        return 1.0;
    if (abs(x) >= radius)
        return 0.0;
    
    float pi_x = 3.14159265359 * x;
    float pi_x_r = pi_x / radius;
    return (sin(pi_x) / pi_x) * (sin(pi_x_r) / pi_x_r);
}

[numthreads(16, 16, 1)]
void LanczosMain(uint3 DispatchThreadID : SV_DispatchThreadID)
{
    uint2 outputSize;
    OutputTexture.GetDimensions(outputSize.x, outputSize.y);
    
    if (DispatchThreadID.x >= outputSize.x || DispatchThreadID.y >= outputSize.y)
        return;

    // Calculate source coordinate
    float2 srcPos = (float2(DispatchThreadID.xy) + 0.5) * InvOutputSize * ScaleFactor - 0.5;
    
    int2 srcBase = int2(floor(srcPos));
    float2 frac = srcPos - float2(srcBase);
    
    float4 result = 0;
    float weightSum = 0;
    
    // Lanczos convolution
    for (int y = -int(KernelRadius) + 1; y <= int(KernelRadius); y++)
    {
        float wy = LanczosWeight(frac.y - float(y), KernelRadius);
        if (abs(wy) < 1e-6) continue;
        
        for (int x = -int(KernelRadius) + 1; x <= int(KernelRadius); x++)
        {
            float wx = LanczosWeight(frac.x - float(x), KernelRadius);
            if (abs(wx) < 1e-6) continue;
            
            int2 samplePos = srcBase + int2(x, y);
            
            // Clamp to texture bounds
            samplePos.x = clamp(samplePos.x, 0, int(InputSize.x) - 1);
            samplePos.y = clamp(samplePos.y, 0, int(InputSize.y) - 1);
            
            float4 sample = InputTexture.Load(int3(samplePos, 0));
            float weight = wx * wy;
            
            result += sample * weight;
            weightSum += weight;
        }
    }
    
    if (weightSum > 0)
        result /= weightSum;
    
    OutputTexture[DispatchThreadID.xy] = result;
}