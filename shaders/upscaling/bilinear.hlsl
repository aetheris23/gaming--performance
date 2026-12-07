// Bilinear Upscaling Shader

Texture2D<float4> InputTexture;
SamplerState LinearClampSampler;

RWTexture2D<float4> OutputTexture;

cbuffer BilinearConstants : register(b0)
{
    float2 InvOutputSize; // 1.0 / output dimensions
    float2 InputSize;     // Input dimensions
};

[numthreads(16, 16, 1)]
void BilinearMain(uint3 DispatchThreadID : SV_DispatchThreadID)
{
    uint2 outputSize;
    OutputTexture.GetDimensions(outputSize.x, outputSize.y);
    
    if (DispatchThreadID.x >= outputSize.x || DispatchThreadID.y >= outputSize.y)
        return;

    // Calculate UV coordinates
    float2 uv = (float2(DispatchThreadID.xy) + 0.5) * InvOutputSize;
    
    // Sample with bilinear filtering (hardware accelerated)
    float4 color = InputTexture.SampleLevel(LinearClampSampler, uv, 0);
    
    OutputTexture[DispatchThreadID.xy] = color;
}