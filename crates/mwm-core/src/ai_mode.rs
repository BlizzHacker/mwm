//! Bounded read-only mode contracts. No telemetry from the caller is trusted.
//! Until a verified inventory producer exists, only bundled synthetic examples can plan.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum Mode {
    Programming,
    Designer,
    Hybrid,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Example {
    IdleSplit,
    QueuedDesign,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    mode: Mode,
    example: Option<Example>,
}

fn bundled_example(mode: Mode, example: Example) -> &'static str {
    match (mode, example) {
        (Mode::Programming, Example::IdleSplit) =>
            include_str!("ai_examples/programming_idle_split.json"),
        (Mode::Programming, Example::QueuedDesign) =>
            include_str!("ai_examples/programming_queued_design.json"),
        (Mode::Designer, Example::IdleSplit) =>
            include_str!("ai_examples/designer_idle_split.json"),
        (Mode::Designer, Example::QueuedDesign) =>
            include_str!("ai_examples/designer_queued_design.json"),
        (Mode::Hybrid, Example::IdleSplit) =>
            include_str!("ai_examples/hybrid_idle_split.json"),
        (Mode::Hybrid, Example::QueuedDesign) =>
            include_str!("ai_examples/hybrid_queued_design.json"),
    }
}

/// Preview only: read no local files, fetch no URL, and start or stop nothing.
pub(crate) fn plan(args: &Value) -> Result<Value, String> {
    let request = Request::deserialize(args)
        .map_err(|_| "invalid AI mode preview: expected mode and optional bundled example".to_string())?;
    if let Some(example) = request.example {
        let mut response: Value = serde_json::from_str(bundled_example(request.mode, example))
            .map_err(|_| "invalid bundled AI preview".to_string())?;
        if !response.is_object()
            || response["schema"] != 1
            || response["mode"] != json!(request.mode)
            || response["execution_enabled"] != false
        {
            return Err("invalid bundled AI preview".into());
        }
        // Even blocked fixtures from the planner have explicit synthetic provenance here.
        response["source"] = json!("synthetic");
        return Ok(response);
    }
    Ok(json!({
        "schema": 1,
        "mode": request.mode,
        "source": "unavailable",
        "status": "blocked",
        "execution_enabled": false,
        "blockers": [{
            "code": "telemetry_unavailable",
            "detail": "No verified host telemetry provider is connected. Nothing was changed.",
        }],
        "operations": [],
        "rollback": [],
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api;

    #[test]
    fn real_command_has_safe_unavailable_default() {
        for mode in ["programming", "designer", "hybrid"] {
            let req = json!({"mode": mode});
            let result = api::call("ai_mode_plan", &req).unwrap();
            assert_eq!(result["mode"], mode);
            assert_eq!(result["source"], "unavailable");
            assert_eq!(result["status"], "blocked");
            assert_eq!(result["execution_enabled"], false);
            assert_eq!(result["operations"], json!([]));
            assert_eq!(result["rollback"], json!([]));
            assert_eq!(result["blockers"][0]["code"], "telemetry_unavailable");
            assert!(!api::is_mutating_call("ai_mode_plan", &req));
        }
        assert!(api::call("ai_mode_apply", &json!({"mode": "hybrid"})).is_err());
    }

    #[test]
    fn synthetic_previews_never_claim_live_or_mutating_authority() {
        let allowed = ["strata.service", "comfyui.service", "arcforge-worker.service", "mw-audio.service"];
        for mode in ["programming", "designer", "hybrid"] {
            for example in ["idle_split", "queued_design"] {
                let row = api::call("ai_mode_plan", &json!({"mode": mode, "example": example})).unwrap();
                assert_eq!(row["source"], "synthetic");
                assert_eq!(row["execution_enabled"], false);
                for group in ["operations", "rollback"] {
                    for action in row[group].as_array().unwrap() {
                        assert!(allowed.contains(&action["unit"].as_str().unwrap()));
                        assert!(matches!(action["action"].as_str(), Some("stop" | "start")));
                    }
                }
            }
        }
        let busy = api::call("ai_mode_plan", &json!({"mode": "programming", "example": "queued_design"})).unwrap();
        assert_eq!((busy["status"].as_str(), busy["blockers"][0]["code"].as_str()),
                   (Some("blocked"), Some("queued_or_admission_unknown")));
        let idle = api::call("ai_mode_plan", &json!({"mode": "hybrid", "example": "idle_split"})).unwrap();
        assert_eq!(idle["status"], "already_active");
        assert_eq!(idle["expires_at"], 1700000030.0);
    }

    #[test]
    fn rejects_caller_telemetry_claims_paths_and_ops() {
        for args in [json!(null), json!({"mode": "apply"}), json!({"mode": "hybrid", "example": "live"}),
                     json!({"mode": "hybrid", "status": "ready", "execution_enabled":true}),
                     json!({"mode": "programming", "source": "trusted_local", "inventory": {}}),
                     json!({"mode": "designer", "url": "http://localhost"}), json!({"mode": "hybrid", "path": "/etc/passwd"}),
                     json!({"mode": "hybrid", "operations": [{"unit":"ollama.service","action":"stop"}]})] {
            let error = api::call("ai_mode_plan", &args).unwrap_err();
            assert!(!error.contains("/etc/passwd"));
            assert!(!error.contains("localhost"));
        }
    }
}
