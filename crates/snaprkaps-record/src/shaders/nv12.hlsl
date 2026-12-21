// Turns a captured picture into the two planes of NV12, with the whole-number sums of nv12.rs.
// The .bin files are built from this one, in this folder, with fxc from the Windows SDK:
//   fxc /nologo /O3 /Qstrip_debug /Qstrip_reflect /T vs_5_0 /E whole   /Fo nv12_whole.bin  nv12.hlsl
//   fxc /nologo /O3 /Qstrip_debug /Qstrip_reflect /T ps_5_0 /E bright  /Fo nv12_bright.bin nv12.hlsl
//   fxc /nologo /O3 /Qstrip_debug /Qstrip_reflect /T ps_5_0 /E colour  /Fo nv12_colour.bin nv12.hlsl

Texture2D<float4> picture : register(t0);

// How much red, green and blue go into each value, in 1/256.
cbuffer Matrix : register(b0) {
    int4 to_y;
    int4 to_cb;
    int4 to_cr;
};

// One triangle that covers the whole target.
float4 whole(uint id : SV_VertexID) : SV_Position {
    return float4(id == 1 ? 3 : -1, id == 2 ? -3 : 1, 0, 1);
}

int3 pixel(int2 at) {
    return (int3)(picture.Load(int3(at, 0)).rgb * 255.0 + 0.5);
}

uint bright(float4 pos : SV_Position) : SV_Target {
    return (uint)(((dot(to_y.rgb, pixel((int2)pos.xy)) + 128) >> 8) + 16);
}

uint2 colour(float4 pos : SV_Position) : SV_Target {
    int2 at = (int2)pos.xy * 2;
    int3 four = pixel(at) + pixel(at + int2(1, 0)) + pixel(at + int2(0, 1)) + pixel(at + int2(1, 1));
    // 128 and a half, in 1/1024.
    const int middle = (128 << 10) + 512;
    return uint2((dot(to_cb.rgb, four) + middle) >> 10, (dot(to_cr.rgb, four) + middle) >> 10);
}
