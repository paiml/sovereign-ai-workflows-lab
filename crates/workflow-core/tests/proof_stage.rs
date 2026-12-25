//! The gate of this repo runs the tests of `workflow-core`. This file adds the tests of `proof-stage` to them.

#[path = "../../proof-stage/tests/drag.rs"]
mod drag;
#[path = "../../proof-stage/tests/light.rs"]
mod light;
#[path = "../../proof-stage/tests/math.rs"]
mod math;
#[path = "../../proof-stage/tests/record.rs"]
mod record;
#[path = "../../proof-stage/tests/scene.rs"]
mod scene;
