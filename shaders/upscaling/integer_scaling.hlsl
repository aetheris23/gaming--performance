// Integer Scaling Shader (Pixel-Perfect Scaling)

Texture2D<float4> InputTexture;
SamplerState PointClampSampler;

RWTexture2D<float4> OutputTexture;

cbuffer IntegerScalingConstants : register(b0)
{
    uint ScaleFactor; // Integer scale factor (2x, 3x, 4x, etc.)
};

[numthreads(16, 16, 1)]
void IntegerScalingMain(uint3 DispatchThreadID : SV_DispatchThreadID)
{
    uint2 outputSize;
    OutputTexture.GetDimensions(outputSize.x, outputSize.y);
    
    if (DispatchThreadID.x >= outputSize.x || DispatchThreadID.y >= outputSize.y)
        return;

    // Calculate source pixel
    uint2 srcPos = DispatchThreadID.xy / ScaleFactor;
    
    // Sample with point filtering (no interpolation)
    float4 color = InputTexture.Load(int3(srcPos, 0));
    
    OutputTexture[DispatchThreadID.xy] = color;
}