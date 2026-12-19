//! `workflow-core`: Deterministic compute, lakehouse, and multi-agent workflow models
//! for `paiml/sovereign-ai-workflows-lab`.
//!
//! Covers three AI engineering tracks:
//! 1. **Aprender CLI (`aprender-cli`)** — Inference & KV-cache throughput roofline
//! 2. **Databricks Delta (`databricks-delta`)** — Lakehouse DAG & shuffle bottleneck
//! 3. **Google Antigravity CLI (`antigravity-cli`)** — Multi-agent tool-calling & context budget

use serde::{Deserialize, Serialize};

/// Semantic version of the workflow contract.
pub const SPEC_VERSION: &str = "1.0.0";

/// Git commit embedded at compile time via `build.rs`.
pub const BUILD_COMMIT: &str = env!("WORKFLOW_BUILD_COMMIT");

/// The three supported AI engineering workflow tracks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WorkflowTrack {
    AprenderCli,
    DatabricksDelta,
    AntigravityCli,
}

impl WorkflowTrack {
    /// Parse a CLI or UI track slug.
    #[must_use]
    pub fn from_slug(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "aprender-cli" | "apr" => Some(Self::AprenderCli),
            "databricks-delta" | "databricks" => Some(Self::DatabricksDelta),
            "antigravity-cli" | "agy" => Some(Self::AntigravityCli),
            _ => None,
        }
    }

    /// Canonical kebab-case slug.
    #[must_use]
    pub fn slug(self) -> &'static str {
        match self {
            Self::AprenderCli => "aprender-cli",
            Self::DatabricksDelta => "databricks-delta",
            Self::AntigravityCli => "antigravity-cli",
        }
    }

    /// Human-readable track title.
    #[must_use]
    pub fn title(self) -> &'static str {
        match self {
            Self::AprenderCli => "Aprender CLI — Inference & KV-Cache Roofline",
            Self::DatabricksDelta => "Databricks — Delta Lakehouse DAG & Shuffle",
            Self::AntigravityCli => "Google Antigravity CLI — Multi-Agent Context Budget",
        }
    }
}

/// Tunable parameters for any workflow track.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkflowParams {
    pub track: WorkflowTrack,
    /// Track-specific scale knob (batch size / partition count / parallel workers).
    pub scale: u32,
    /// Track-specific optimization toggle (KV cache / broadcast join / pruned context).
    pub optimize: bool,
}

impl WorkflowParams {
    /// Default unsolved scenario (guaranteed over-budget so learners must diagnose & tune).
    #[must_use]
    pub fn default_over_budget(track: WorkflowTrack) -> Self {
        match track {
            WorkflowTrack::AprenderCli => Self {
                track,
                scale: 16,
                optimize: false,
            },
            WorkflowTrack::DatabricksDelta => Self {
                track,
                scale: 96,
                optimize: false,
            },
            WorkflowTrack::AntigravityCli => Self {
                track,
                scale: 1,
                optimize: false,
            },
        }
    }

    /// Tuned reference scenario (guaranteed within-budget).
    #[must_use]
    pub fn tuned_within_budget(track: WorkflowTrack) -> Self {
        match track {
            WorkflowTrack::AprenderCli => Self {
                track,
                scale: 4,
                optimize: true,
            },
            WorkflowTrack::DatabricksDelta => Self {
                track,
                scale: 16,
                optimize: true,
            },
            WorkflowTrack::AntigravityCli => Self {
                track,
                scale: 4,
                optimize: true,
            },
        }
    }
}

/// One deterministic pipeline stage metric.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageMetric {
    pub name: String,
    pub latency_ms: u32,
}

/// Complete deterministic evaluation report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkflowReport {
    pub spec_version: String,
    pub build_commit: String,
    pub track: WorkflowTrack,
    pub title: String,
    pub stages: Vec<StageMetric>,
    pub total_ms: u32,
    pub budget_ms: u32,
    pub within_budget: bool,
    pub bottleneck_stage: String,
    pub throughput_ops_s: u32,
}

fn stages_for(params: &WorkflowParams) -> (Vec<StageMetric>, u32) {
    match params.track {
        WorkflowTrack::AprenderCli => {
            let batch = params.scale.clamp(1, 32);
            let tokenize = 8 + batch;
            let prefill = if params.optimize {
                24 + batch * 3
            } else {
                60 + batch * 6
            };
            let decode = if params.optimize {
                18 + batch * 2
            } else {
                55 + batch * 5
            };
            (
                vec![
                    StageMetric {
                        name: "Tokenize".into(),
                        latency_ms: tokenize,
                    },
                    StageMetric {
                        name: "PrefillMatmul".into(),
                        latency_ms: prefill,
                    },
                    StageMetric {
                        name: "DecodeAttention".into(),
                        latency_ms: decode,
                    },
                ],
                120,
            )
        }
        WorkflowTrack::DatabricksDelta => {
            let parts = params.scale.clamp(1, 128);
            let ingest = 20 + parts / 4;
            let shuffle = if params.optimize {
                15 + parts / 2
            } else {
                80 + parts * 2
            };
            let delta_write = 25 + parts / 4;
            (
                vec![
                    StageMetric {
                        name: "BronzeIngest".into(),
                        latency_ms: ingest,
                    },
                    StageMetric {
                        name: "SilverShuffle".into(),
                        latency_ms: shuffle,
                    },
                    StageMetric {
                        name: "GoldDeltaWrite".into(),
                        latency_ms: delta_write,
                    },
                ],
                130,
            )
        }
        WorkflowTrack::AntigravityCli => {
            let workers = params.scale.clamp(1, 8);
            let ctx_load = if params.optimize { 18 } else { 72 };
            let parallel_tools = (160 / workers).max(20);
            let verify_gate = 22;
            (
                vec![
                    StageMetric {
                        name: "ContextLoad".into(),
                        latency_ms: ctx_load,
                    },
                    StageMetric {
                        name: "ParallelTools".into(),
                        latency_ms: parallel_tools,
                    },
                    StageMetric {
                        name: "VerifierGate".into(),
                        latency_ms: verify_gate,
                    },
                ],
                110,
            )
        }
    }
}

/// Evaluate a deterministic workflow scenario and return its latency/budget report.
#[must_use]
pub fn evaluate_workflow(params: &WorkflowParams) -> WorkflowReport {
    let (stages, budget_ms) = stages_for(params);
    let total_ms: u32 = stages.iter().map(|s| s.latency_ms).sum();
    let bottleneck_stage = stages
        .iter()
        .max_by_key(|s| s.latency_ms)
        .map(|s| s.name.clone())
        .unwrap_or_default();
    let within_budget = total_ms <= budget_ms;
    let throughput_ops_s = 10_000 / total_ms.max(1);

    WorkflowReport {
        spec_version: SPEC_VERSION.to_string(),
        build_commit: BUILD_COMMIT.to_string(),
        track: params.track,
        title: params.track.title().to_string(),
        stages,
        total_ms,
        budget_ms,
        within_budget,
        bottleneck_stage,
        throughput_ops_s,
    }
}

/// Execute CLI arguments and return formatted output or an error message.
pub fn run_cli_args(args: &[String]) -> Result<String, String> {
    if args.is_empty() || args[0] == "--help" || args[0] == "-h" {
        return Ok(
            "Usage: sovereign-workflows [--version | <track> [scale] [optimize]]\nTracks: aprender-cli | databricks-delta | antigravity-cli"
                .to_string(),
        );
    }
    if args[0] == "--version" {
        return Ok(format!(
            "sovereign-workflows {SPEC_VERSION} ({BUILD_COMMIT})"
        ));
    }
    let track =
        WorkflowTrack::from_slug(&args[0]).ok_or_else(|| format!("unknown track '{}'", args[0]))?;
    let mut params = WorkflowParams::default_over_budget(track);
    if let Some(raw_scale) = args.get(1) {
        params.scale = raw_scale
            .parse::<u32>()
            .map_err(|_| format!("invalid scale '{raw_scale}'"))?;
    }
    if let Some(raw_opt) = args.get(2) {
        params.optimize = match raw_opt.as_str() {
            "true" | "1" | "on" => true,
            "false" | "0" | "off" => false,
            _ => return Err(format!("invalid optimize flag '{raw_opt}'")),
        };
    }
    let report = evaluate_workflow(&params);
    Ok(serde_json::to_string_pretty(&report).unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_three_tracks_start_over_budget_and_tune_within_budget() {
        for track in [
            WorkflowTrack::AprenderCli,
            WorkflowTrack::DatabricksDelta,
            WorkflowTrack::AntigravityCli,
        ] {
            assert_eq!(WorkflowTrack::from_slug(track.slug()), Some(track));
            let def = evaluate_workflow(&WorkflowParams::default_over_budget(track));
            assert!(!def.within_budget);
            let sum_def: u32 = def.stages.iter().map(|s| s.latency_ms).sum();
            assert_eq!(def.total_ms, sum_def);
            assert!(!def.bottleneck_stage.is_empty());

            let tuned = evaluate_workflow(&WorkflowParams::tuned_within_budget(track));
            assert!(tuned.within_budget);
            let sum_tuned: u32 = tuned.stages.iter().map(|s| s.latency_ms).sum();
            assert_eq!(tuned.total_ms, sum_tuned);
            assert!(tuned.throughput_ops_s > def.throughput_ops_s);
        }
    }

    #[test]
    fn cli_args_cover_help_version_eval_and_errors() {
        assert!(run_cli_args(&[]).unwrap().contains("Usage:"));
        assert!(run_cli_args(&["--help".into()])
            .unwrap()
            .contains("Tracks:"));
        assert!(run_cli_args(&["--version".into()])
            .unwrap()
            .contains(SPEC_VERSION));
        let def_cli = run_cli_args(&["apr".into()]).unwrap();
        assert!(def_cli.contains("\"within_budget\": false"));
        let ok = run_cli_args(&["apr".into(), "4".into(), "true".into()]).unwrap();
        assert!(ok.contains("\"within_budget\": true"));
        let off = run_cli_args(&["databricks".into(), "96".into(), "off".into()]).unwrap();
        assert!(off.contains("\"within_budget\": false"));
        let agy = run_cli_args(&["agy".into(), "4".into(), "1".into()]).unwrap();
        assert!(agy.contains("\"within_budget\": true"));
        let parsed_rep: WorkflowReport = serde_json::from_str(&agy).unwrap();
        assert_eq!(parsed_rep.track, WorkflowTrack::AntigravityCli);
        let p = WorkflowParams::tuned_within_budget(WorkflowTrack::AprenderCli);
        let p_rt: WorkflowParams =
            serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert_eq!(p, p_rt);
        assert!(run_cli_args(&["unknown".into()]).is_err());
        assert!(run_cli_args(&["apr".into(), "bad".into()]).is_err());
        assert!(run_cli_args(&["apr".into(), "4".into(), "maybe".into()]).is_err());
    }
}
