// A folded veil of light. This layer has no children or application data.
// The two edges meet at the folds. Derivatives soften the fine silk threads
// at crossings and on low-DPI displays.
fn fold(y: f32, top: f32, bottom: f32, tint: vec3<f32>, pixel: f32) -> vec3<f32> {
    let width = bottom - top;
    let side = select(-1.0, 1.0, width >= 0.0);
    let u = (y - top) * side / max(abs(width), 0.001);
    let edge = abs(y - top);
    let aa = max(pixel, fwidth(y - top));
    let inside = smoothstep(-aa, aa, (y - top) * side) *
                 smoothstep(-aa, aa, (bottom - y) * side);
    let phase = u * 93.0;
    let threads = (0.5 + 0.5 * cos(phase)) * (1.0 - smoothstep(1.0, 4.0, fwidth(phase)));
    let silk = (0.28 + 0.3 * threads) * (1.0 - smoothstep(0.0, 1.0, u));
    let halo = 0.23 * exp(-edge * 9.0) + 0.28 * exp(-edge * 46.0);
    let rim = 1.0 - smoothstep(0.0, 1.4 * aa, edge);
    return tint * (inside * silk + halo) + mix(tint, vec3<f32>(1.0), 0.48) * 0.54 * rim;
}

@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let uv = in.uv;
    let x = uv.x;
    let y = uv.y;
    let t = u_rune.time * 0.36 * rune_param(1u);
    let pixel = 1.0 / max(1.0, u_rune.pixel_size.y);
    let base = vec3<f32>(11.0, 15.0, 26.0) / 255.0;
    let cyan = vec3<f32>(0.12, 0.89, 0.95);
    let violet = vec3<f32>(0.61, 0.32, 1.0);
    let blue = vec3<f32>(0.12, 0.43, 1.0);
    let warp = 0.31 * sin(13.0 * x + 0.62 * cos(t)) + 0.21 * sin(7.0 * x - t);
    let a = 0.48 + 0.29 * sin(10.0 * x - 2.45 + 0.53 * sin(t) + warp);
    let b = 0.45 + 0.34 * sin(12.0 * x - 5.4 - 0.61 * sin(t + 0.8) - warp * 0.68);
    let c = 0.46 + 0.32 * sin(9.0 * x - 0.5 + 0.82 * cos(t * 0.78) + warp);
    let shine = 0.5 + 0.5 * cos(14.0 * x - t * 1.7);
    var light = fold(y, a, b + 0.11, mix(blue, cyan, shine), pixel);
    light += fold(y, c, a - 0.12, mix(blue, violet, 0.88), pixel) * 0.82;
    light += fold(y, b, c + 0.08, mix(blue, cyan, 1.0 - shine), pixel) * 0.56;
    // Keep the left edge dark enough for labels, including at the minimum width.
    let start = clamp(180.0 / max(u_rune.size.x, 1.0), 0.16, 0.54);
    let fade = smoothstep(start, start + 0.34, x) * (1.0 - smoothstep(0.70, 1.0, y));
    let sky = (0.11 * blue + 0.04 * violet) * (1.0 - y);
    let color = base + sky + light * fade * rune_param(0u);
    return rune_from_srgb(vec4<f32>(color, 1.0));
}
