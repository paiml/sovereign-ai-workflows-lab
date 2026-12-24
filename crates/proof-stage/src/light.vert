#version 300 es
layout(location = 0) in vec3 place;
layout(location = 1) in vec3 direction;
layout(location = 2) in vec2 spot;
uniform mat4 model, view, sunView;
out vec3 at, facing;
out vec2 uv;
out vec4 shade;

void main() {
  vec4 world = model * vec4(place, 1.0);
  at = world.xyz;
  facing = mat3(model) * direction; // a model turns and moves, it does not stretch
  uv = spot;
  shade = sunView * world;
  gl_Position = view * world;
}
