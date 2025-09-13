struct Uniforms {
  mvp : mat4x4<f32>,
}

@group(0) @binding(0) var<uniform> uniforms : Uniforms;
@group(0) @binding(1) var tex_sampler : sampler;
@group(0) @binding(2) var tex : texture_2d<f32>;

struct VSIn {
  @location(0) pos : vec3<f32>,
  @location(1) uv  : vec2<f32>,
}

struct VSOut {
  @builtin(position) clip_pos : vec4<f32>,
  @location(0) uv : vec2<f32>,
}

@vertex
fn vs_main(inp: VSIn) -> VSOut {
  var out: VSOut;
  out.clip_pos = uniforms.mvp * vec4<f32>(inp.pos, 1.0);
  out.uv = inp.uv;
  return out;
}

@fragment
fn fs_main(inp: VSOut) -> @location(0) vec4<f32> {
  let color = textureSample(tex, tex_sampler, inp.uv);
  return vec4<f32>(color.rgb, 1.0);
}
