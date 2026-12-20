//! `workflow-sim-wasm`: Pure-Rust/WASM interactive WebGPU + WebGL2 + Canvas2D visualizer
//! for the 3 AI engineering workflow tracks (`aprender-cli`, `databricks-delta`, `antigravity-cli`)
//! plus the 3D Antigravity Neon + Helium Parallel Test-Fix Fan-Out simulation (`fanout3d`).

#[cfg(target_arch = "wasm32")]
pub mod fanout3d;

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

        // Truthfully report the active drawing backend (Canvas2D) while keeping GPU capability
        // probe separate in `data-gpu-probe` (fixes A31: never claim WebGPU on a 2D canvas).
        let probe_tier = if let Ok(probe_el) = doc.create_element("canvas") {
            probe_el
                .dyn_into::<HtmlCanvasElement>()
                .map_or("Canvas2D", |c| detect_renderer_tier(&c))
        } else {
            "Canvas2D"
        };
        let active_renderer = "Canvas2D";

        let _ = canvas.set_attribute("data-build-commit", BUILD_COMMIT);
        let _ = canvas.set_attribute("data-renderer-tier", active_renderer);
        let _ = canvas.set_attribute("data-gpu-probe", probe_tier);
        if let Some(root) = doc.document_element() {
            let _ = root.set_attribute("data-build-commit", BUILD_COMMIT);
        }

        let sim = Self {
            canvas,
            renderer_tier: active_renderer.to_string(),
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

        let pad_x = (w * 0.03).clamp(20.0, 64.0);
        let title_px = (h * 0.048).clamp(18.0, 44.0).round();
        let sub_px = (h * 0.032).clamp(13.0, 28.0).round();
        let label_px = (h * 0.034).clamp(13.0, 30.0).round();

        // Header line (responsive to full canvas height)
        ctx.set_fill_style_str("#38bdf8");
        ctx.set_font(&format!("800 {title_px}px system-ui, sans-serif"));
        let _ = ctx.fill_text(&report.title, pad_x, h * 0.10);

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
        ctx.set_font(&format!("700 {sub_px}px ui-monospace, monospace"));
        let _ = ctx.fill_text(&badge, pad_x, h * 0.17);

        // Responsive stage bars filling full available width & height
        let max_ms = f64::from(report.budget_ms.max(report.total_ms).max(1));
        let label_w = (w * 0.22).clamp(150.0, 380.0);
        let bar_x = pad_x + label_w;
        let bar_area_w = (w - bar_x - pad_x).max(120.0);
        let stage_count = report.stages.len().max(1) as f64;
        let top_y = h * 0.25;
        let usable_h = (h - top_y - h * 0.08).max(120.0);
        let row_step = usable_h / stage_count;
        let track_h = (row_step * 0.62).clamp(36.0, 128.0);
        let fill_h = track_h * 0.86;

        // Vertical budget ceiling reference line
        let budget_x = bar_x + (f64::from(report.budget_ms) / max_ms).clamp(0.05, 1.0) * bar_area_w;
        ctx.set_fill_style_str("rgba(251, 191, 36, 0.45)");
        ctx.fill_rect(budget_x, top_y - 12.0, 3.0, usable_h + 12.0);

        for (i, st) in report.stages.iter().enumerate() {
            let y = top_y + (i as f64) * row_step;
            let frac = (f64::from(st.latency_ms) / max_ms).clamp(0.05, 1.0);
            let bar_w = frac * bar_area_w;
            let is_bn = st.name == report.bottleneck_stage;

            // Track background
            ctx.set_fill_style_str("#0f172a");
            ctx.fill_rect(bar_x, y, bar_area_w, track_h);

            // Animated latency bar
            let pulse = (self.phase + (i as f64) * 1.1).sin() * 3.0;
            ctx.set_fill_style_str(if is_bn && !report.within_budget {
                "#ef4444"
            } else if report.within_budget {
                "#22c55e"
            } else {
                "#38bdf8"
            });
            ctx.fill_rect(bar_x, y + pulse * 0.4, bar_w, fill_h);

            // Flowing packet dot (confined to bar interior, leaving right label clear)
            let dot_sz = (track_h * 0.22).clamp(8.0, 20.0);
            let travel_w = (bar_w - dot_sz - 16.0).max(0.0);
            if travel_w > 4.0 {
                let dot_x = bar_x + 8.0 + ((self.phase * 0.5 + (i as f64) * 0.33) % 1.0) * travel_w;
                ctx.set_fill_style_str("#ffffff");
                ctx.fill_rect(dot_x, y + (fill_h - dot_sz) * 0.5, dot_sz, dot_sz);
            }

            // Stage label + high-contrast ms value drawn LAST in a dedicated right-aligned pill
            // so the animated marker never overlaps the latency value (fixes A31).
            ctx.set_fill_style_str("#f8fafc");
            ctx.set_font(&format!("700 {label_px}px ui-monospace, monospace"));
            let text_y = y + fill_h * 0.64;
            let _ = ctx.fill_text(&st.name, pad_x, text_y);
            let val_txt = format!("{} ms", st.latency_ms);
            let pill_w = (val_txt.len() as f64) * label_px * 0.64 + 20.0;
            let pill_x = bar_x + bar_area_w - pill_w - 6.0;
            let pill_y = y + 4.0;
            let pill_h = (fill_h - 8.0).max(16.0);
            ctx.set_fill_style_str("#1e293b");
            ctx.fill_rect(pill_x, pill_y, pill_w, pill_h);
            ctx.set_stroke_style_str("#475569");
            ctx.set_line_width(1.5);
            ctx.stroke_rect(pill_x, pill_y, pill_w, pill_h);
            ctx.set_fill_style_str("#f8fafc");
            ctx.set_text_align("right");
            let _ = ctx.fill_text(&val_txt, bar_x + bar_area_w - 15.0, text_y);
            ctx.set_text_align("left");
        }
    }
}
