# HTTP API Contract v1

All `/api/projects`, `/api/activities`, `/api/marks`, and authenticated `/api/auth` endpoints require a valid `lifeflow_session` HttpOnly cookie. The public endpoints are `GET /health` and `POST /api/auth/login`. The login response sets the session cookie; the browser must use credentialed requests (`credentials: include`). The API validates the exact configured frontend `Origin` on state-changing requests.

## Success envelopes

Single resource:
```json
{ "data": { "id": "uuid", "name": "LifeFlow" } }
```

List:
```json
{
  "data": [],
  "pagination": { "limit": 50, "offset": 0 }
}
```

Errors:
```json
{
  "error": {
    "code": "invalid_time_range",
    "message": "end_at must not be earlier than start_at"
  }
}
```

## Pagination

All list endpoints accept:
- `limit`: defaults to 50; valid range 1–100.
- `offset`: defaults to 0; must be non-negative.

## Endpoints

### Projects
- `GET /api/projects?limit=50&offset=0`
- Historical views may pass `include_archived=true` to include archived projects; the default remains active projects only.
- `GET /api/projects/{id}`
- `POST /api/projects`
- `PUT /api/projects/{id}` (active projects only)
- `POST /api/projects/{id}/archive`
- `POST /api/projects/{id}/restore`

Create body:
```json
{ "name": "LifeFlow", "description": null, "outline": null }
```

### Project management

- Every Project has a stable, unique `management_id`; it is generated automatically for new Projects and backfilled for existing Projects by migration.
- `GET /api/management/managements/{management_id}/projects/{project_id}/days/{date}` reads one day's management record. A missing record returns `data: null`.
- `GET /api/management/managements/{management_id}/projects/{project_id}/days?limit=50&offset=0` lists saved days, newest first.
- `PUT /api/management/managements/{management_id}/projects/{project_id}/days/{date}` creates or updates that day's record.

Save body:
```json
{
  "expected_updated_at": null,
  "note": "Plan and notes for the day",
  "elements": ["First item", "Second item"],
  "summary": "What actually happened"
}
```

The first save for a day uses `expected_updated_at: null`. Updates must send the exact `updated_at` returned by the last read/save; stale writes return `409 management_record_conflict`. Archived Projects retain read-only management history and reject writes. Restoring a Project restores management editing without changing its `management_id`.

### Activities
- `GET /api/activities?project_id=<uuid>&from=<RFC3339>&to=<RFC3339>&limit=50&offset=0`
- `GET /api/activities?include_deleted=true` (recycle bin; returns only soft-deleted activities)
- `GET /api/activities/{id}`
- `PUT /api/activities/{id}`
- `DELETE /api/activities/{id}` (soft delete)
- `POST /api/activities/{id}/restore`
- `POST /api/activities`

Create body:
```json
{
  "project_id": "<uuid>",
  "title": "Initial backend scaffold",
  "content": null,
  "note": null,
  "start_at": "2026-12-10T14:00:00+08:00",
  "end_at": null
}
```


### Timeline sticky tags
- `GET /api/timeline-tags?from=<RFC3339>&to=<RFC3339>&limit=50&offset=0`
- `POST /api/timeline-tags`
- `PUT /api/timeline-tags/{id}`
- `DELETE /api/timeline-tags/{id}`

Create/update body:
```json
{
  "title": "Remember this",
  "content": "A note attached to one exact moment.",
  "tagged_at": "2026-12-26T14:30:00+08:00"
}
```

Timeline sticky tags are independent notes pinned to a single timestamp. They are not Project Marks or Project tags, and they do not require a Project or Activity association.

### Marks
- `GET /api/marks?project_id=<uuid>&limit=50&offset=0`
- `POST /api/marks`

Create body:
```json
{
  "project_id": "<uuid>",
  "activity_id": null,
  "title": "First backend foundation",
  "content": null,
  "marked_at": null
}
```

## Notes

- Activity `note` is an optional independent free-text field, separate from the main `content`; it is returned by activity read/list APIs and accepted by create/update requests.
- Timestamps use RFC 3339 input and PostgreSQL `TIMESTAMPTZ`.
- List endpoints return newest relevant records first.
- Activity date filters apply to `start_at`; `from` is inclusive and `to` is exclusive.
- The daily timeline converts the browser's local-day start and next-day boundaries to RFC 3339 timestamps before querying (`from` inclusive, `to` exclusive), and follows pagination until all records for that day are loaded.
- `description`, `outline`, Activity `content`, Activity `note`, and Mark `content` may be null.
- Project updates and archive/restore are supported. Project deletion is intentionally not exposed; archiving preserves the project and all associated historical records.
- Activity deletion sets `deleted_at`; it never physically deletes the row. Normal Activity list/detail queries exclude deleted rows. The recycle-bin query returns deleted rows only, and restore clears `deleted_at`.
- A deleted Activity cannot be restored while its owning Project is archived. Archiving a Project does not delete or detach its Activities.
