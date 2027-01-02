struct CameraUniform {
    view_proj: mat4x4<f32>,
}

@group(0) @binding(0)
var<uniform> camera: CameraUniform;

@group(1) @binding(0)
var<uniform> section_origin: vec4<f32>;

struct VertexInput {
    @location(0) local_position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec4<f32>,
    @location(3) ambient_occlusion: f32,
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) color: vec4<f32>,
}

@vertex
fn vs_main(model: VertexInput) -> VertexOutput {
    var out: VertexOutput;

    let light_dir = normalize(vec3<f32>(-0.5, 1.0, -0.5));
    let normal = normalize(model.normal);

    let ambient = 0.3;
    let diffuse = max(dot(normal, light_dir), 0.0);

    let occlusion = mix(0.55, 1.0, model.ambient_occlusion);
    let lighting = (ambient + (1.0 - ambient) * diffuse) * occlusion;

    out.color = vec4<f32>(model.color.rgb * lighting, model.color.a);

    let world_position = model.local_position + section_origin.xyz;
    out.clip_position = camera.view_proj * vec4<f32>(world_position, 1.0);

    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    return in.color;
}
