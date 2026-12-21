//! Real 3D Simulation: Antigravity Neon (Coordinator) + Helium (6 Parallel Workers)
//! fanning out across 12 failing Rust tests in 3D space until all tests converge to GREEN.
//!
//! Powered by pure `aprender-present` (`presentar_core::scene3d` + `aprender_present_lib::browser::scene3d`)
//! cascading **WebGPU (WGSL) → WebGL2 (GLSL 300 es) → Canvas2D**.

use aprender_present_lib::browser::scene3d::{
    draw_hud_labels_3d, HudLabel3d, Scene3dBackend, Scene3dRenderEdge, Scene3dRenderNode,
};
use presentar_core::scene3d::{project_scene, LayoutNode3d, OrbitCamera, Vec3};
use std::f32::consts::TAU;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

// 12 REAL Rust unit tests from paiml/sovereign-ai-workflows-lab & paiml/rmedia (VID-G01)
const TEST_NAMES: [&str; 12] = [
    "workflow_core::all_three_tracks_tune",
    "workflow_core::cli_args_cover_help",
    "app_state::mvu_state_dirty_regions",
    "provenance_mvu::peek_and_url_laws",
    "outline_mvu::fail_closed_save_gate",
    "productions_mvu::url_roundtrip",
    "ui_node::format_unix_utc_iso_dates",
    "ui_node::tree_invariant_disclosure",
    "theme::wcag_contrast_and_targets",
    "tests::dom_escaping_armed_confirm",
    "tests::dailies_approve_gate_restore",
    "tests::graph3d_cone_tree_picking",
];

// Deterministic staggered fix completion times (seconds in 18s cycle)
const FIX_TIMES: [f32; 12] = [
    6.2, 7.4, 6.8, 8.6, 7.1, 9.5, 8.0, 10.2, 8.9, 11.1, 9.8, 12.2,
];

#[wasm_bindgen]
pub struct Fanout3dSim {
    backend: Scene3dBackend,
    hud_ctx: CanvasRenderingContext2d,
    width: f32,
    height: f32,
    layout: Vec<LayoutNode3d>,
    time_s: f32,
}

fn build_fanout_layout() -> Vec<LayoutNode3d> {
    let mut nodes = Vec::with_capacity(19);
    // 0: Antigravity Neon Coordinator hub (top center)
    nodes.push(LayoutNode3d {
        idx: 0,
        pos: Vec3::new(0.0, 145.0, 0.0),
        base_radius: 22.0,
    });
    // 1..=6: 6 Helium parallel worker agents in 3D orbital ring
    for w in 0..6usize {
        let ang = TAU * (w as f32) / 6.0;
        let r = 185.0;
        nodes.push(LayoutNode3d {
            idx: 1 + w,
            pos: Vec3::new(
                r * ang.cos(),
                18.0 + ((w % 2) as f32 - 0.5) * 26.0,
                r * ang.sin(),
            ),
            base_radius: 14.5,
        });
    }
    // 7..=18: 12 Rust test nodes in lower 3D constellation (2 per Helium worker)
    for t in 0..12usize {
        let ang = TAU * (t as f32) / 12.0 + 0.14;
        let r = if t % 2 == 0 { 255.0 } else { 210.0 };
        let y = -112.0 + ((t % 3) as f32 - 1.0) * 24.0;
        nodes.push(LayoutNode3d {
            idx: 7 + t,
            pos: Vec3::new(r * ang.cos(), y, r * ang.sin()),
            base_radius: 10.5,
        });
    }
    nodes
}

#[wasm_bindgen]
impl Fanout3dSim {
    /// Initialize pure `aprender-present` 3D simulation (`WebGPU → WebGL2 → Canvas2D`).
    pub async fn create(canvas_id: &str, hud_id: &str) -> Result<Fanout3dSim, JsValue> {
        let win = web_sys::window().ok_or_else(|| JsValue::from_str("no window"))?;
        let doc = win
            .document()
            .ok_or_else(|| JsValue::from_str("no document"))?;
        let canvas: HtmlCanvasElement = doc
            .get_element_by_id(canvas_id)
            .ok_or_else(|| JsValue::from_str("missing 3d canvas"))?
            .dyn_into()?;
        let hud_canvas: HtmlCanvasElement = doc
            .get_element_by_id(hud_id)
            .ok_or_else(|| JsValue::from_str("missing hud canvas"))?
            .dyn_into()?;
        let hud_ctx: CanvasRenderingContext2d = hud_canvas
            .get_context("2d")?
            .ok_or_else(|| JsValue::from_str("no 2d ctx"))?
            .dyn_into()?;
        let backend = Scene3dBackend::init_best(&canvas)
            .await
            .ok_or_else(|| JsValue::from_str("no 3d backend"))?;

        let _ = canvas.set_attribute("data-renderer-tier", backend.tier().pill_label());
        let width = canvas.width().max(1) as f32;
        let height = canvas.height().max(1) as f32;
        let sim = Self {
            backend,
            hud_ctx,
            width,
            height,
            layout: build_fanout_layout(),
            time_s: 0.0,
        };
        sim.draw();
        Ok(sim)
    }

    pub fn tier_label(&self) -> String {
        self.backend.tier().pill_label().to_string()
    }

    /// JSON telemetry snapshot driving the interactive.paiml.com cockpit panels (VID-G01).
    pub fn telemetry_json(&self) -> String {
        let t = self.time_s;
        let passed = FIX_TIMES.iter().filter(|&&ft| t >= ft).count();
        let active_workers = if t < 2.5 {
            0
        } else {
            (0..6usize)
                .filter(|&w| !(t >= FIX_TIMES[w * 2] && t >= FIX_TIMES[w * 2 + 1]))
                .count()
        };
        let seq_s = 69.6_f32;
        let par_s = t.min(12.2).max(0.1);
        let speedup = if passed == 0 {
            1.0
        } else {
            (seq_s * (passed as f32 / 12.0) / par_s).clamp(1.0, 5.7)
        };
        let mut tests_json = String::from("[");
        for (i, name) in TEST_NAMES.iter().enumerate() {
            let ft = FIX_TIMES[i];
            let st = if t >= ft {
                "PASS"
            } else if t >= ft - 1.8 {
                "FIXING"
            } else {
                "FAIL"
            };
            if i > 0 {
                tests_json.push(',');
            }
            tests_json.push_str(&format!(
                r#"{{"name":"{name}","worker":"H{}","status":"{st}","ft":{ft:.1}}}"#,
                (i / 2) + 1
            ));
        }
        tests_json.push(']');
        format!(
            r#"{{"time_s":{t:.1},"tier":"{}","phase":"{}","passed":{passed},"total":12,"active_workers":{active_workers},"speedup":{speedup:.1},"seq_s":{seq_s:.1},"par_s":{par_s:.1},"tests":{tests_json}}}"#,
            self.backend.tier().pill_label(),
            phase_banner(t, passed)
        )
    }

    pub fn tick(&mut self, dt_s: f32) {
        self.time_s = (self.time_s + dt_s.clamp(0.0, 0.25)) % 18.0;
        self.draw();
    }

    pub fn draw(&self) {
        let t = self.time_s;
        let cam = OrbitCamera {
            target: Vec3::new(0.0, 8.0, 0.0),
            yaw: 0.45 + t * 0.28,
            pitch: 0.28 + (t * 0.35).sin() * 0.08,
            distance: 640.0 - (t * 0.35).cos() * 35.0,
            fov_y_rad: 0.78,
        };
        let proj = project_scene(&self.layout, &cam, self.width, self.height);
        let passed = FIX_TIMES.iter().filter(|&&ft| t >= ft).count();
        let fanout_active = t >= 2.5;
        let converged = passed == 12 && t >= 12.5;

        let nodes = build_render_nodes(t, fanout_active, converged);
        let edges = build_render_edges(t, fanout_active, converged);
        self.backend
            .draw_frame(self.width, self.height, &proj, &nodes, &edges);

        let labels = build_hud_labels(t, passed, converged);
        // Pass empty bottom hint so nothing draws in the bottom HUD margin (VID-C02 / VID-G01)
        draw_hud_labels_3d(&self.hud_ctx, self.width, self.height, &proj, &labels, "");
    }
}

fn build_render_nodes(t: f32, fanout_active: bool, converged: bool) -> Vec<Scene3dRenderNode> {
    let mut nodes = Vec::with_capacity(19);
    let neon_rgb = if converged {
        (0.42, 0.85, 0.41)
    } else {
        (1.00, 0.69, 0.00)
    };
    nodes.push(Scene3dRenderNode {
        rgb: neon_rgb,
        selected: true,
        highlighted: true,
        dimmed: false,
    });
    for w in 0..6usize {
        let worker_done = t >= FIX_TIMES[w * 2] && t >= FIX_TIMES[w * 2 + 1];
        let rgb = if worker_done {
            (0.42, 0.85, 0.41)
        } else if fanout_active {
            (0.49, 0.77, 1.00)
        } else {
            (0.55, 0.54, 0.50)
        };
        nodes.push(Scene3dRenderNode {
            rgb,
            selected: false,
            highlighted: fanout_active,
            dimmed: !fanout_active,
        });
    }
    for &ft in &FIX_TIMES {
        let rgb = if t >= ft {
            (0.42, 0.85, 0.41)
        } else if t >= ft - 1.6 {
            (1.00, 0.69, 0.00)
        } else {
            (1.00, 0.36, 0.23)
        };
        nodes.push(Scene3dRenderNode {
            rgb,
            selected: t >= ft - 1.6 && t < ft,
            highlighted: t >= ft,
            dimmed: false,
        });
    }
    nodes
}

fn test_edge_rgba(t: f32, ft: f32, fanout_active: bool) -> (f32, f32, f32, f32) {
    if t >= ft {
        (0.42, 0.85, 0.41, 0.82)
    } else if t >= ft - 1.8 {
        (1.00, 0.69, 0.00, 0.92)
    } else if fanout_active {
        (1.00, 0.36, 0.23, 0.48)
    } else {
        (0.49, 0.77, 1.00, 0.16)
    }
}

fn build_render_edges(t: f32, fanout_active: bool, converged: bool) -> Vec<Scene3dRenderEdge> {
    let mut edges = Vec::with_capacity(18);
    let neon_rgba = if converged {
        (0.42, 0.85, 0.41, 0.90)
    } else if fanout_active {
        (1.00, 0.69, 0.00, 0.85)
    } else {
        (0.49, 0.77, 1.00, 0.22)
    };
    for w in 0..6usize {
        edges.push(Scene3dRenderEdge {
            from_idx: 0,
            to_idx: 1 + w,
            rgba: neon_rgba,
        });
        for k in 0..2usize {
            let ti = w * 2 + k;
            edges.push(Scene3dRenderEdge {
                from_idx: 1 + w,
                to_idx: 7 + ti,
                rgba: test_edge_rgba(t, FIX_TIMES[ti], fanout_active),
            });
        }
    }
    edges
}

fn build_hud_labels(t: f32, passed: usize, converged: bool) -> Vec<HudLabel3d> {
    let mut labels = Vec::with_capacity(19);
    labels.push(HudLabel3d {
        idx: 0,
        text: if converged {
            "NEON · ALL 12/12 PASS".to_string()
        } else {
            format!("NEON · FAN-OUT ({passed}/12)")
        },
        bg_css: if converged {
            "rgba(107, 217, 104, 0.24)"
        } else {
            "rgba(255, 176, 0, 0.22)"
        },
        fg_css: if converged { "#6bd968" } else { "#ffb000" },
        priority: true,
    });
    for w in 0..6usize {
        let done = t >= FIX_TIMES[w * 2] && t >= FIX_TIMES[w * 2 + 1];
        labels.push(HudLabel3d {
            idx: 1 + w,
            text: format!("HELIUM-{}", w + 1),
            bg_css: if done {
                "rgba(107, 217, 104, 0.20)"
            } else {
                "rgba(124, 196, 255, 0.20)"
            },
            fg_css: if done { "#6bd968" } else { "#7cc4ff" },
            priority: false,
        });
    }
    for (i, name) in TEST_NAMES.iter().enumerate() {
        let ft = FIX_TIMES[i];
        let (bg, fg, tag) = if t >= ft {
            ("rgba(107, 217, 104, 0.20)", "#6bd968", "PASS")
        } else if t >= ft - 1.6 {
            ("rgba(255, 176, 0, 0.22)", "#ffb000", "FIX")
        } else {
            ("rgba(255, 93, 59, 0.22)", "#ff5d3b", "FAIL")
        };
        labels.push(HudLabel3d {
            idx: 7 + i,
            text: format!("[{tag}] {name}"),
            bg_css: bg,
            fg_css: fg,
            priority: false,
        });
    }
    labels
}

fn phase_banner(t: f32, passed: usize) -> &'static str {
    if t < 2.5 {
        "PHASE 1/4: NEON TRIAGE — 12 FAILING TESTS DETECTED"
    } else if t < 6.0 {
        "PHASE 2/4: FAN-OUT — NEON DISPATCHES 6 HELIUM WORKERS IN PARALLEL"
    } else if passed < 12 {
        "PHASE 3/4: PARALLEL REPAIR — HELIUM AGENTS PATCHING & VERIFYING TESTS"
    } else {
        "PHASE 4/4: CONVERGED — 12/12 PASS (5.9x PARALLEL SPEEDUP)"
    }
}
