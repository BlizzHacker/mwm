# GPU workload mode previews

Open **Workload Modes** in Move Weight Manager. Select **Programming**, **Designer**, or
**Hybrid** to ask the host running MWM for a read-only preview. The app does not send
this request to a saved remote machine or change any service. Without a trusted telemetry
collector, MWM explains that the preview is blocked. The static demo shows policy only.

As an optional fallback, to inspect a dry-run preview produced by the mode planner, choose its local JSON
file. MWM checks the schema, mode, age and supported service names. A saved file is
unverified, even if marked as locally observed by its producer, and expired or synthetic
plans are identified. The panel shows proposed steps, blockers and rollback information;
it never executes them or treats a saved snapshot as the current state.

An eventual service transition requires a separately authenticated, allowlisted executor,
fresh host inventory, serial execution and rollback, and separate explicit approval for
any affected workload downtime. No such executor is added by this UI.
