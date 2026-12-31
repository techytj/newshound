//! Paper, wood and shadow.
use macroquad::prelude::*;

const VS: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying highp vec2 uv;
varying lowp vec4 tint;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    uv = texcoord;
    tint = color0 / 255.0;
}"#;

const NOISE: &str = r#"#version 100
precision highp float;
varying highp vec2 uv;
varying lowp vec4 tint;
uniform vec2 Res;
uniform float Seed;
float hash(vec2 p) {
    vec3 q = fract(vec3(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
float noise(vec2 p) {
    vec2 i = floor(p), f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y);
}
float fbm(vec2 p) { return noise(p) * 0.5 + noise(p * 2.03 + 7.1) * 0.28 + noise(p * 4.1 + 3.7) * 0.22; }
"#;

/// The ink and pencil layers are multiplied onto the paper.
const PAPER: &str = r#"
uniform sampler2D Texture;
uniform sampler2D Marks;
void main() {
    vec2 p = uv * Res, s = p + Seed * 91.7;
    float fine = noise(s * 0.9), grain = fbm(s * 0.35);
    float fibre = noise(vec2(s.x * 0.05 + s.y * 0.02, s.y * 0.9)) * 0.5 + noise(vec2(s.x * 0.8 - s.y * 0.1, s.y * 0.06)) * 0.5;
    float cloud = fbm(s * 0.006);
    vec3 paper = vec3(0.925, 0.893, 0.815);
    paper *= 0.955 + 0.045 * grain + 0.035 * fibre + 0.05 * (cloud - 0.5);
    paper *= 1.0 - 0.16 * smoothstep(0.93, 1.0, noise(s * 0.31 + 40.0));

    // years of light and handling have browned the edges
    vec2 e2 = min(p, Res - p);
    float e = min(e2.x, e2.y);
    float age = exp(-e / 34.0) * (0.55 + 0.9 * fbm(s * 0.02));
    age += 0.5 * exp(-length(e2) / 60.0);
    paper = mix(paper, paper * vec3(0.86, 0.74, 0.56), clamp(age, 0.0, 0.85));

    // it was folded once each way
    float cy = p.y - Res.y * 0.5 - 1.5 * noise(vec2(p.x * 0.02, Seed));
    float cx = p.x - Res.x * 0.5 - 1.5 * noise(vec2(p.y * 0.02, Seed + 4.0));
    float fold = 0.0;
    fold += exp(-abs(cy) * 0.9) * -0.07 + exp(-abs(cy + 3.0) * 0.45) * 0.035 + (cy > 0.0 ? -0.030 : 0.008) * exp(-abs(cy) / 70.0);
    fold += exp(-abs(cx) * 0.9) * -0.05 + exp(-abs(cx + 3.0) * 0.45) * 0.030 + (cx > 0.0 ? -0.022 : 0.008) * exp(-abs(cx) / 70.0);
    paper *= 1.0 + fold;

    // ink: never perfectly even, a little thin along the folds
    // (render targets are stored bottom row first)
    vec2 tv = vec2(uv.x, 1.0 - uv.y);
    vec3 ink = texture2D(Texture, tv).rgb;
    float wear = 0.90 + 0.10 * smoothstep(0.25, 0.6, fbm(s * 0.23)) - 0.06 * fine;
    wear *= 1.0 - 0.35 * exp(-min(abs(cx), abs(cy)) * 1.3) * fine;
    ink = mix(vec3(1.0), ink, wear);
    // a ghost of the other side of the sheet
    float back = texture2D(Texture, vec2(1.0 - tv.x, tv.y) + vec2(0.003, 0.004)).g;
    paper *= 0.972 + 0.028 * back;

    // wax pencil catches on the tooth of the paper
    vec3 m = texture2D(Marks, tv).rgb;
    float tooth = 0.62 + 0.38 * smoothstep(0.22, 0.62, noise(s * 0.75) * 0.6 + noise(s * 1.7) * 0.4);
    m = mix(vec3(1.0), m, tooth);

    vec3 c = paper * ink * m;
    c *= 1.045 - 0.11 * length(uv - vec2(0.30, 0.22));
    float edge = e - 2.2 * noise(p * 0.16 + Seed) - 0.9 * fine;
    gl_FragColor = vec4(c, smoothstep(-0.2, 1.0, edge)) * tint;
}"#;

const DESK: &str = r#"
void main() {
    vec2 p = uv * Res;
    float plank = floor(p.y / 210.0);
    float py = fract(p.y / 210.0);
    vec2 q = vec2(p.x + plank * 731.0, p.y + plank * 57.0);
    float warp = fbm(q * vec2(0.0016, 0.007)) * 9.0;
    float ring = 0.5 + 0.5 * sin((warp + q.y * 0.030) * 6.2832);
    float grain = fbm(q * vec2(0.012, 0.55)) * 0.6 + fbm(q * vec2(0.05, 1.7)) * 0.4;
    float pore = smoothstep(0.70, 0.90, noise(q * vec2(0.035, 1.1)));
    vec3 c = mix(vec3(0.115, 0.060, 0.034), vec3(0.265, 0.145, 0.078), ring * 0.45 + grain * 0.55);
    c *= 1.0 - 0.38 * pore;
    c *= 0.90 + 0.18 * hash(vec2(plank, 3.0));
    c *= 1.0 - 0.75 * smoothstep(0.010, 0.0, min(py, 1.0 - py));
    float d = length((uv - vec2(0.26, 0.16)) * vec2(Res.x / Res.y, 1.0));
    c *= 1.35 - 0.85 * smoothstep(0.0, 1.5, d);
    gl_FragColor = vec4(c + (hash(gl_FragCoord.xy) - 0.5) / 255.0, 1.0);
}"#;

/// Res is the sheet, Seed the softness; the quad is the sheet grown by that on every side.
const SHADOW: &str = r#"
void main() {
    vec2 p = (uv - 0.5) * (Res + 2.0 * Seed);
    vec2 q = abs(p) - Res * 0.5 + Seed * 0.5;
    float d = length(max(q, 0.0)) + min(max(q.x, q.y), 0.0);
    float a = 1.0 - smoothstep(-Seed * 0.5, Seed * 1.4, d);
    gl_FragColor = vec4(0.02, 0.008, 0.0, a * a * tint.a);
}"#;

/// Res is the screen, Seed the time; the tint's alpha is how far it has opened.
const BURST: &str = r#"
void main() {
    vec2 p = (uv - vec2(0.5, 0.42)) * Res;
    float size = length(Res) * 0.62;
    float r = length(p) / size;
    float a = atan(p.y, p.x) + Seed * 0.10;
    float saw = abs(fract(a * 14.0 / 6.2831853) - 0.5) * 2.0;
    float ray = smoothstep(-0.02, 0.02, (saw - 0.5) * r);
    vec3 c = mix(vec3(0.235, 0.030, 0.034), vec3(0.500, 0.068, 0.056), ray);
    // printed like a poster: the light in the middle is made of dots
    vec2 q = mat2(0.866, 0.5, -0.5, 0.866) * p / 9.0;
    float dot_ = length(fract(q) - 0.5);
    float glow = exp(-r * 2.6);
    c = mix(c, vec3(0.90, 0.60, 0.20), 0.85 * smoothstep(dot_ - 0.06, dot_ + 0.06, glow * 0.92 - 0.10));
    c += vec3(0.95, 0.62, 0.22) * glow * glow * (0.42 + 0.05 * sin(Seed * 2.2));
    c *= 1.0 - 0.55 * smoothstep(0.45, 1.05, r);
    c *= 0.95 + 0.10 * noise(uv * Res * 0.7);
    float open = tint.a * 1.75;
    float rim = smoothstep(open, open - 0.02, r);
    c = mix(c, vec3(0.97, 0.80, 0.42), (1.0 - smoothstep(0.0, 0.035, open - r)) * step(tint.a, 0.995));
    gl_FragColor = vec4(c, rim);
}"#;

pub struct Shaders {
    pub paper: Material,
    pub desk: Material,
    pub shadow: Material,
    pub burst: Material,
}

impl Shaders {
    pub fn load() -> Self {
        use miniquad::{BlendFactor, BlendState, BlendValue, Equation, PipelineParams};
        let make = |body: &str, textures: Vec<String>, mix: bool| {
            let blend = BlendState::new(Equation::Add, BlendFactor::Value(BlendValue::SourceAlpha), BlendFactor::OneMinusValue(BlendValue::SourceAlpha));
            load_material(
                ShaderSource::Glsl { vertex: VS, fragment: &format!("{NOISE}{body}") },
                MaterialParams {
                    pipeline_params: PipelineParams { color_blend: mix.then_some(blend), ..Default::default() },
                    uniforms: vec![UniformDesc::new("Res", UniformType::Float2), UniformDesc::new("Seed", UniformType::Float1)],
                    textures,
                },
            )
            .expect("shader")
        };
        Shaders { paper: make(PAPER, vec!["Marks".into()], false), desk: make(DESK, vec![], false), shadow: make(SHADOW, vec![], true), burst: make(BURST, vec![], true) }
    }
}
