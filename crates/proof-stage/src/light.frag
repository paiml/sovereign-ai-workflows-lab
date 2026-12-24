#version 300 es
precision highp float;
precision highp sampler2DShadow;
in vec3 at, facing;
in vec2 uv;
in vec4 shade;
uniform vec3 eye, sun, color, back; // sun has the length 1
uniform float rough, metal, glow, clear;
uniform bool isFloor, hasPicture;
uniform sampler2D picture;
uniform sampler2DShadow dark;
uniform vec3 lampAt[4], lampColor[4];
out vec4 result;

// How much of a light of this strength a surface sends to the eye. The small numbers keep it from dividing by zero.
vec3 shine(vec3 n, vec3 v, vec3 l, vec3 base, vec3 light) {
  vec3 h = normalize(v + l + 1e-5 * n);
  float nl = max(dot(n, l), 0.0), nv = max(dot(n, v), 1e-3), nh = max(dot(n, h), 0.0);
  float a = max(rough * rough, 0.002), a2 = a * a, d = nh * nh * (a2 - 1.0) + 1.0, k = a * 0.5;
  vec3 f0 = mix(vec3(0.04), base, metal);
  vec3 f = f0 + (1.0 - f0) * pow(1.0 - clamp(dot(h, v), 0.0, 1.0), 5.0);
  float spread = a2 / (3.14159 * d * d);
  float hidden = 0.25 / ((nl * (1.0 - k) + k) * (nv * (1.0 - k) + k));
  vec3 matte = (1.0 - f) * (1.0 - metal) * base / 3.14159;
  return (matte + f * spread * hidden) * light * nl;
}

// 1.0 in the open, 0.0 in the shadow of the sun.
float open() {
  vec3 p = shade.xyz / shade.w * 0.5 + 0.5;
  float sum = 0.0;
  for (int x = -2; x <= 2; x++)
    for (int y = -2; y <= 2; y++)
      sum += texture(dark, vec3(p.xy + vec2(x, y) * 1.3 / 2048.0, p.z - 0.002));
  return sum / 25.0;
}

// Lines on the floor, one for each step of the grid, never thinner than a pixel.
float grid(float size, float wide) {
  vec2 p = at.xz / size, w = fwidth(p) * 0.8 + wide;
  vec2 line = 1.0 - smoothstep(vec2(0.0), w, abs(fract(p - 0.5) - 0.5));
  return max(line.x, line.y);
}

void main() {
  vec3 n = normalize(facing), v = normalize(eye - at), base = color;
  if (!gl_FrontFacing) n = -n;
  if (hasPicture) {
    vec4 ink = texture(picture, uv);
    base = mix(base, pow(ink.rgb, vec3(2.2)), ink.a);
  }
  if (isFloor) base += vec3(0.055, 0.05, 0.04) * grid(1.0, 0.004) + vec3(0.09, 0.055, 0.0) * grid(5.0, 0.002);
  vec3 seen = shine(n, v, sun, base, vec3(2.7, 2.5, 2.25)) * open();
  seen += shine(n, v, normalize(vec3(-0.6, 0.35, -0.5)), base, vec3(0.45, 0.55, 0.75));
  seen += base * mix(vec3(0.035, 0.032, 0.03), vec3(0.16, 0.18, 0.22), n.y * 0.5 + 0.5) * (1.0 - 0.5 * metal);
  for (int i = 0; i < 4; i++) {
    vec3 way = lampAt[i] - at;
    float far = max(dot(way, way), 1e-6);
    seen += shine(n, v, way / sqrt(far), base, lampColor[i] / (1.0 + far));
  }
  seen += base * glow;
  seen = clamp(seen * (2.51 * seen + 0.03) / (seen * (2.43 * seen + 0.59) + 0.14), 0.0, 1.0);
  seen = pow(seen, vec3(1.0 / 2.2));
  if (isFloor) seen = mix(seen, back, smoothstep(9.0, 26.0, length(at.xz)));
  result = vec4(seen * clear, clear);
}
