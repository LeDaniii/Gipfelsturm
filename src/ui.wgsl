@group(0) @binding(0) var filtering: sampler;
@group(0) @binding(1) var atlas: texture_2d<f32>;
struct Glyph {
    @builtin(position) pos: vec4f,
    @location(0) uv: vec2f,
    @location(1) color: vec4f,
}
@vertex fn vs(@location(0) pos:vec2f,@location(1) uv:vec2f,@location(2) col:vec4f)->Glyph {
    return Glyph(vec4f(pos,0.,1.),uv,col);
}
@fragment fn fs(i:Glyph)->@location(0) vec4f {
    let v=textureSampleLevel(atlas,filtering,i.uv,0.).a;
    return vec4f(i.color.rgb,i.color.a*v);
}
