# LifeFlow Interaction Protocol v1.0

This protocol defines the user-facing command semantics independently of the transport.

## Commands
- W (case-insensitive): structured key-value write to Project, Activity, or Mark. Missing optional values remain empty. Raw natural-language input is not persisted.
- R (case-insensitive): natural-language read request; read-only.
- Review: natural-language review; relevant records are read and analyzed, with no automatic write.
- Mark: create a milestone for the explicitly selected project. Preserve supplied fields and values. Content may be empty initially.

## Contextual write targeting
1. If the current project/record is unambiguous, use it when the user says write, append, or fill in.
2. If multiple targets are plausible or the target is unclear, ask before writing.
3. After every successful write, report object type, project, record, field, operation, and record ID.

## Facts and content
- Project description and outline, Activity content, and Mark content are nullable and may start empty.
- Assistant may draft or summarize content, but persists it only after an explicit write request.
- Never invent facts, timestamps, or durations.
- start_at and end_at are independently optional user-provided timestamps.
- Reviews are read-only. Historical updates/deletions require an unambiguous target.
- No Task or Plan entity exists in v1.0.

## HTTP mapping
- GET/POST /api/projects
- GET/POST /api/activities
- GET/POST /api/marks
- GET /health

Use ISO 8601 timestamps with offsets, e.g. 2026-12-10T14:00:00+08:00. PostgreSQL stores TIMESTAMPTZ.
