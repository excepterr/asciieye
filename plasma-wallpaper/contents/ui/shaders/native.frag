#version 440

layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;

layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    vec2 viewSize;
    float time;
    vec2 pointer;
    vec2 glyphSize;
    float glyphCount;
    vec4 accentColor;
    vec4 backgroundColor;
    vec4 scleraColor;
};

layout(binding = 1) uniform sampler2D atlas;

float hash21(vec2 p) {
    p = fract(p * vec2(123.34, 456.21));
    p += dot(p, p + 45.32);
    return fract(p.x * p.y);
}

float noise(vec2 p) {
    vec2 i = floor(p), f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash21(i), hash21(i + vec2(1.0, 0.0)), f.x),
               mix(hash21(i + vec2(0.0, 1.0)), hash21(i + vec2(1.0)), f.x), f.y);
}

float eyeMask(vec2 p) {
    float arch = pow(max(0.0, 1.0 - pow(p.x / 1.28, 2.0)), 0.62);
    float upper = -0.42 * arch + 0.12;
    float lower =  0.38 * arch - 0.05;
    return step(upper, p.y) * step(p.y, lower) * step(abs(p.x), 1.28);
}

vec3 eyeColor(vec2 p) {
    float r = length(vec2(p.x * 0.84, p.y));
    float iris = smoothstep(0.52, 0.12, r);
    float pupil = smoothstep(0.15, 0.045, r);
    float angle = atan(p.y, p.x);
    float rays = pow(abs(sin(angle * 8.0 + r * 18.0)), 5.0);
    float rings = pow(abs(sin(r * 42.0 - angle * 2.0)), 4.0);
    float grain = noise(p * 8.0 + time * 0.08);
    vec3 irisColor = accentColor.rgb * (0.72 + rays * 0.28) + vec3(0.02, 0.01, 0.01) * grain;
    vec3 sclera = scleraColor.rgb * (0.72 + 0.28 * noise(p * 13.0));
    vec3 color = mix(sclera, irisColor, iris);
    color = mix(color, vec3(0.008, 0.003, 0.004), pupil);
    float glint = exp(-dot(p - vec2(-0.18, -0.16), p - vec2(-0.18, -0.16)) * 90.0);
    return color + glint * accentColor.rgb;
}

void main() {
    vec2 uv = qt_TexCoord0;
    vec2 p = uv * 2.0 - 1.0;
    float aspect = viewSize.x / max(viewSize.y, 1.0);
    p.x *= aspect;

    vec2 gaze = (pointer - vec2(0.5)) * vec2(0.24, -0.18);
    p -= gaze;

    float eye = eyeMask(p);
    vec3 color = backgroundColor.rgb;
    if (eye > 0.0) {
        vec3 shaded = eyeColor(p);
        float brightness = clamp(dot(shaded, vec3(0.299, 0.587, 0.114)) * 1.7, 0.0, 1.0);
        float idx = floor(brightness * (glyphCount - 1.0));
        vec2 cell = fract(uv * viewSize / glyphSize);
        vec2 atlasUv = vec2((idx + cell.x) / glyphCount, cell.y);
        float ink = texture(atlas, atlasUv).a;
        color = mix(backgroundColor.rgb, shaded, ink);
    }

    float vignette = 1.0 - 0.26 * dot(uv - 0.5, uv - 0.5);
    fragColor = vec4(color * vignette, qt_Opacity);
}
