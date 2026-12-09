# LifeFlow

A lightweight personal record system for projects, activities, and meaningful milestones.

The first version focuses on three facts-first resources:

- **Project** — a long-running project with a living description and outline.
- **Activity** — a record of something that actually happened, optionally linked to a project.
- **Mark** — an important event in a project's history, optionally linked to an activity.

The API is built with Rust, Axum, and PostgreSQL. The interaction protocol (`W`, `R`, `Review`, `Mark`) is documented separately from the HTTP transport.

> Early development scaffold. Do not expose a deployment publicly until its API token and database are configured.
