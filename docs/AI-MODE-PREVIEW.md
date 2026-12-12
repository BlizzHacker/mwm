# AI mode preview command

The desktop shared bridge and existing authenticated web API expose the
same nonmutating command: `ai_mode_plan`. On the web, use the existing
sign-in and send JSON to `POST /api/ai_mode_plan`. This works with the
existing read-only setting; it does not add a listener or alter TLS,
authentication, routing, permissions, or token handling.

Request: `{"mode":"hybrid"}`. Supported mode names are `programming`,
`designer`, and `hybrid`. The optional `example` is only one of
`idle_split` or `queued_design`. No other fields are accepted. Client
telemetry, paths, hosts, commands, unit names, and claimed readiness are
not accepted inputs.

- Without an example the current adapter reports `source: "unavailable"`,
  `status: "blocked"` and no operations. A trusted local telemetry
  collector is not part of this feature. Missing data are not
  evidence that a host is idle or that it is safe to move a workload.
- Examples are compile-time synthetic fixture results, produced from a
  shared dry-run planner with per-card capacity, scoped identities,
  rollback and known busy gates. They always report `source: "synthetic"`,
  including when blocked. Their timestamps are fixed and historical, not
  readings from this machine. “Ready” and “already active” in an example
  describe only that simulated snapshot.
- All responses have `schema: 1`, `mode`, `status`, `source`,
  `execution_enabled: false`, `blockers`, `operations`, and `rollback`.
  Synthetic non-blocked plans also have `observed_at`, `expires_at`,
  `inventory_id` and `plan_id`. Planning hashes are not approvals.
  There is no apply endpoint.

The examples model a hypothetical machine with separate capacity for
programming and design workloads. Service names are fixture labels,
not discovery or assertions about any real installation. The examples
do not benchmark hardware, restart services, or change modes. Any future live mode
preview needs a separately reviewed credential-free local collector,
trusted freshness, exact manager identities/profile pins, per-card
measured fit, and explicit operator review; any actual mode switch needs
a separate approval and guarded rollback design.

Tests: `cargo test --locked -p mwm-core ai_mode`.
