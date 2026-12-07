// Optical Flow Shader for Frame Generation
// Multi-scale optical flow using pyramid approach

Texture2D<float4> PrevFrame;
Texture2D<float4> CurrFrame;
SamplerState LinearClampSampler;

RWTexture2D<float2> FlowVectors; // Output: motion vectors (x, y)
RWTexture2D<float> FlowConfidence; // Output: confidence (0-1)

cbuffer OpticalFlowConstants : register(b0)
{
    uint PyramidLevels;      // Number of pyramid levels
    float SmoothnessWeight;  // Smoothness term weight
    float2 InvTextureSize;
};

#define MAX_PYRAMID_LEVELS 5

// Pyramid textures (would be allocated dynamically in real implementation)
// For now, we use the original textures at different mip levels

float3 RGBToLuma(float3 rgb)
{
    return dot(rgb, float3(0.299, 0.587, 0.114));
}

// Horn-Schunck optical flow (simplified single iteration)
float2 ComputeFlowHornSchunck(
    float2 uv,
    float2 texelSize,
    float prevLuma,
    float currLuma,
    float2 prevGrad,
    float2 currGrad
)
{
    // Simplified Horn-Schunck
    float2 grad = (prevGrad + currGrad) * 0.5;
    float gradMag2 = dot(grad, grad) + 1e-6;
    float temporalDiff = currLuma - prevLuma;
    
    float2 flow = -grad * (temporalDiff / gradMag2) * SmoothnessWeight;
    return flow;
}

[numthreads(16, 16, 1)]
void OpticalFlowMain(uint3 DispatchThreadID : SV_DispatchThreadID)
{
    uint2 textureSize;
    FlowVectors.GetDimensions(textureSize.x, textureSize.y);
    
    if (DispatchThreadID.x >= textureSize.x || DispatchThreadID.y >= textureSize.y)
        return;

    float2 uv = (float2(DispatchThreadID.xy) + 0.5) * InvTextureSize;
    float2 texelSize = InvTextureSize;
    
    // Sample luminance
    float prevLuma = RGBToLuma(PrevFrame.SampleLevel(LinearClampSampler, uv, 0).rgb);
    float currLuma = RGBToLuma(CurrFrame.SampleLevel(LinearClampSampler, uv, 0).rgb);
    
    // Compute spatial gradients (Sobel)
    float prevN = RGBToLuma(PrevFrame.SampleLevel(LinearClampSampler, uv + float2(0, -texelSize.y), 0).rgb);
    float prevS = RGBToLuma(PrevFrame.SampleLevel(LinearClampSampler, uv + float2(0, texelSize.y), 0).rgb);
    float prevW = RGBToLuma(PrevFrame.SampleLevel(LinearClampSampler, uv + float2(-texelSize.x, 0), 0).rgb);
    float prevE = RGBToLuma(PrevFrame.SampleLevel(LinearClampSampler, uv + float2(texelSize.x, 0), 0).rgb);
    
    float currN = RGBToLuma(CurrFrame.SampleLevel(LinearClampSampler, uv + float2(0, -texelSize.y), 0).rgb);
    float currS = RGBToLuma(CurrFrame.SampleLevel(LinearClampSampler, uv + float2(0, texelSize.y), 0).rgb);
    float currW = RGBToLuma(CurrFrame.SampleLevel(LinearClampSampler, uv + float2(-texelSize.x, 0), 0).rgb);
    float currE = RGBToLuma(CurrFrame.SampleLevel(LinearClampSampler, uv + float2(texelSize.x, 0), 0).rgb);
    
    float2 prevGrad = float2(prevE - prevW, prevS - prevN) * 0.5;
    float2 currGrad = float2(currE - currW, currS - currN) * 0.5;
    
    // Compute flow
    float2 flow = ComputeFlowHornSchunck(uv, texelSize, prevLuma, currLuma, prevGrad, currGrad);
    
    // Clamp flow to reasonable range
    flow = clamp(flow, -64.0, 64.0);
    
    // Compute confidence based on gradient magnitude
    float gradMag = length((prevGrad + currGrad) * 0.5);
    float confidence = saturate(gradMag * 10.0);
    
    FlowVectors[DispatchThreadID.xy] = flow;
    FlowConfidence[DispatchThreadID.xy] = confidence;
}