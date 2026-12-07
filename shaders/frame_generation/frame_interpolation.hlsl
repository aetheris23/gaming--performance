// Frame Interpolation Shader
// Warps and blends frames using optical flow

Texture2D<float4> PrevFrame;
Texture2D<float4> CurrFrame;
Texture2D<float2> FlowVectors;    // From optical flow
Texture2D<float> FlowConfidence;  // From optical flow
SamplerState LinearClampSampler;

RWTexture2D<float4> OutputFrame;

cbuffer InterpolationConstants : register(b0)
{
    float InterpFactor;     // 0.0 = prev, 1.0 = curr, 0.5 = middle
    float2 InvTextureSize;
};

[numthreads(16, 16, 1)]
void InterpolationMain(uint3 DispatchThreadID : SV_DispatchThreadID)
{
    uint2 textureSize;
    OutputFrame.GetDimensions(textureSize.x, textureSize.y);
    
    if (DispatchThreadID.x >= textureSize.x || DispatchThreadID.y >= textureSize.y)
        return;

    float2 uv = (float2(DispatchThreadID.xy) + 0.5) * InvTextureSize;
    
    // Read flow vector at this position
    float2 flow = FlowVectors.Load(int3(DispatchThreadID.xy, 0)).xy;
    float confidence = FlowConfidence.Load(int3(DispatchThreadID.xy, 0));
    
    // Scale flow by interpolation factor
    // For intermediate frame at factor t:
    // - Warp prev frame forward by t * flow
    // - Warp curr frame backward by (1-t) * flow
    float2 flowPrev = flow * InterpFactor;
    float2 flowCurr = -flow * (1.0 - InterpFactor);
    
    // Warp coordinates
    float2 uvPrev = uv + flowPrev;
    float2 uvCurr = uv + flowCurr;
    
    // Clamp to texture bounds
    uvPrev = clamp(uvPrev, 0.0, 1.0);
    uvCurr = clamp(uvCurr, 0.0, 1.0);
    
    // Sample warped frames
    float4 colorPrev = PrevFrame.SampleLevel(LinearClampSampler, uvPrev, 0);
    float4 colorCurr = CurrFrame.SampleLevel(LinearClampSampler, uvCurr, 0);
    
    // Blend based on confidence and occlusion handling
    // Low confidence -> favor temporal blend
    // High confidence -> use flow-warped blend
    
    float temporalWeight = 1.0 - confidence;
    float flowWeight = confidence;
    
    // Temporal blend (simple average)
    float4 temporalBlend = lerp(colorPrev, colorCurr, InterpFactor);
    
    // Flow-based blend
    float4 flowBlend = lerp(colorPrev, colorCurr, InterpFactor);
    
    // Combine
    float4 result = lerp(temporalBlend, flowBlend, flowWeight);
    
    // Occlusion handling (simplified)
    // Check for forward-backward consistency
    float2 uvCheck = uv + flow;
    if (uvCheck.x >= 0 && uvCheck.x < 1 && uvCheck.y >= 0 && uvCheck.y < 1)
    {
        float2 flowBack = FlowVectors.Load(int3(uint2(uvCheck * float2(textureSize)), 0)).xy;
        float2 diff = flow + flowBack;
        float consistency = 1.0 - saturate(length(diff) * 0.1);
        result = lerp(temporalBlend, flowBlend, flowWeight * consistency);
    }
    
    OutputFrame[DispatchThreadID.xy] = saturate(result);
}