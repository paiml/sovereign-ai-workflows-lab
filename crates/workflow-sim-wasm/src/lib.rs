//! `workflow-sim-wasm`: Pure-Rust/WASM interactive WebGPU + WebGL2 + Canvas2D visualizer
//! for the 3 AI engineering workflow tracks (`aprender-cli`, `databricks-delta`, `antigravity-cli`).

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, WebGl2RenderingContext};
use workflow_core::{
    evaluate_workflow, WorkflowParams, WorkflowReport, WorkflowTrack, BUILD_COMMIT,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedSimState {
    pub track: WorkflowTrack,
    pub scale: u32,
    pub optimize: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct SimSnapshot {
    pub renderer_tier: String,
    pub report: WorkflowReport,
}

/// Detect available GPU/2D rendering tier in the browser.
#[must_use]
fn detect_renderer_tier(canvas: &HtmlCanvasElement) -> &'static str {
    let has_webgpu = web_sys::window()
        .and_then(|w| {
            let nav: JsValue = w.navigator().into();
            js_sys::Reflect::get(&nav, &JsValue::from_str("gpu")).ok()
        })
        .is_some_and(|v| !v.is_undefined() && !v.is_null());
    if has_webgpu {
        return "WebGPU";
    }
    if let Ok(Some(ctx)) = canvas.get_context("webgl2") {
        if ctx.dyn_into::<WebGl2RenderingContext>().is_ok() {
            return "WebGL2";
        }
    }
    "Canvas2D"
}

#[wasm_bindgen]
pub struct WorkflowSim {
    canvas: HtmlCanvasElement,
    renderer_tier: String,
    params: WorkflowParams,
    phase: f64,
}

#[wasm_bindgen]
impl WorkflowSim {
    #[wasm_bindgen(constructor)]
    pub fn new(canvas_id: &str) -> Result<WorkflowSim, JsValue> {
        let win = web_sys::window().ok_or_else(|| JsValue::from_str("no window"))?;
        let doc = win
            .document()
            .ok_or_else(|| JsValue::from_str("no document"))?;
        let el = doc
            .get_element_by_id(canvas_id)
            .ok_or_else(|| JsValue::from_str("canvas element not found"))?;
        let canvas: HtmlCanvasElement = el
            .dyn_into()
            .map_err(|_| JsValue::from_str("element is not a canvas"))?;

        // Detect GPU tier on an offscreen probe canvas so 2D HUD + vector bars stay crisp
        let probe_tier = if let Ok(probe_el) = doc.create_element("canvas") {
            probe_el
                .dyn_into::<HtmlCanvasElement>()
                .map_or("Canvas2D", |c| detect_renderer_tier(&c))
        } else {
            "Canvas2D"
        };

        let _ = canvas.set_attribute("data-build-commit", BUILD_COMMIT);
        let _ = canvas.set_attribute("data-renderer-tier", probe_tier);
        if let Some(root) = doc.document_element() {
            let _ = root.set_attribute("data-build-commit", BUILD_COMMIT);
        }

        let sim = Self {
            canvas,
            renderer_tier: probe_tier.to_string(),
            params: WorkflowParams::default_over_budget(WorkflowTrack::AprenderCli),
            phase: 0.0,
        };
        sim.draw();
        Ok(sim)
    }

    pub fn set_track(&mut self, slug: &str) -> String {
        if let Some(t) = WorkflowTrack::from_slug(slug) {
            self.params = WorkflowParams::default_over_budget(t);
            self.draw();
        }
        self.snapshot_json()
    }

    pub fn set_scale(&mut self, scale: u32) -> String {
        self.params.scale = scale;
        self.draw();
        self.snapshot_json()
    }

    pub fn set_optimize(&mut self, optimize: bool) -> String {
        self.params.optimize = optimize;
        self.draw();
        self.snapshot_json()
    }

    pub fn tick(&mut self, dt: f64) {
        self.phase = (self.phase + dt.clamp(0.0, 0.25)) % std::f64::consts::TAU;
        self.draw();
    }

    pub fn restore_state(&mut self, raw_json: &str) -> String {
        if let Ok(saved) = serde_json::from_str::<SavedSimState>(raw_json) {
            self.params = WorkflowParams {
                track: saved.track,
                scale: saved.scale,
                optimize: saved.optimize,
            };
            self.draw();
        }
        self.snapshot_json()
    }

    pub fn snapshot_json(&self) -> String {
        let snap = SimSnapshot {
            renderer_tier: self.renderer_tier.clone(),
            report: evaluate_workflow(&self.params),
        };
        serde_json::to_string(&snap).unwrap_or_else(|_| "{}".to_string())
    }

    pub fn state_json(&self) -> String {
        let s = SavedSimState {
            track: self.params.track,
            scale: self.params.scale,
            optimize: self.params.optimize,
        };
        serde_json::to_string(&s).unwrap_or_else(|_| "{}".to_string())
    }

    fn draw(&self) {
        let Ok(Some(raw_ctx)) = self.canvas.get_context("2d") else {
            return;
        };
        let Ok(ctx) = raw_ctx.dyn_into::<CanvasRenderingContext2d>() else {
            return;
        };
        let w = f64::from(self.canvas.width());
        let h = f64::from(self.canvas.height());
        let report = evaluate_workflow(&self.params);

        // Background
        ctx.set_fill_style_str("#070d19");
        ctx.fill_rect(0.0, 0.0, w, h);

        // Header line
        ctx.set_fill_style_str("#38bdf8");
        ctx.set_font("bold 16px system-ui, sans-serif");
        let _ = ctx.fill_text(&report.title, 20.0, 30.0);

        let badge = format!(
            "{} · {}ms / {}ms ({}) · commit {}",
            self.renderer_tier,
            report.total_ms,
            report.budget_ms,
            if report.within_budget {
                "PASS"
            } else {
                "OVER BUDGET"
            },
            report.build_commit
        );
        ctx.set_fill_style_str(if report.within_budget {
            "#4ade80"
        } else {
            "#f87171"
        });
        ctx.set_font("bold 13px ui-monospace, monospace");
        let _ = ctx.fill_text(&badge, 20.0, 52.0);

        // Animated 3D-projected stage bars + packet particles
        let max_ms = f64::from(report.budget_ms.max(report.total_ms).max(1));
        let bar_area_w = w - 210.0;
        for (i, st) in report.stages.iter().enumerate() {
            let y = 84.0 + (i as f64) * 78.0;
            let frac = (f64::from(st.latency_ms) / max_ms).clamp(0.04, 1.0);
            let bar_w = frac * bar_area_w;
            let is_bn = st.name == report.bottleneck_stage;

            // Track background
            ctx.set_fill_style_str("#0f172a");
            ctx.fill_rect(170.0, y, bar_area_w, 42.0);

            // 3D depth shadow
            let pulse = (self.phase + (i as f64) * 1.1).sin() * 3.0;
            ctx.set_fill_style_str(if is_bn && !report.within_budget {
                "#ef4444"
            } else if report.within_budget {
                "#22c55e"
            } else {
                "#38bdf8"
            });
            ctx.fill_rect(170.0, y + pulse * 0.4, bar_w, 36.0);

            // Flowing packet dot
            let dot_x =
                174.0 + ((self.phase * 0.5 + (i as f64) * 0.33) % 1.0) * (bar_w - 8.0).max(4.0);
            ctx.set_fill_style_str("#f8fafc");
            ctx.fill_rect(dot_x, y + 14.0, 8.0, 8.0);

            // Stage label + ms
            ctx.set_fill_style_str("#e2e8f0");
            ctx.set_font("600 13px ui-monospace, monospace");
            let _ = ctx.fill_text(&st.name, 20.0, y + 24.0);
            let _ = ctx.fill_text(&format!("{} ms", st.latency_ms), 178.0, y + 24.0);
        }
    }
}
