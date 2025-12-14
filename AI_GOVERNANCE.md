# AI Governance & Operating Protocols: Lumina Media Server

**Effective Date:** 2025-12-13
**Scope:** Applies to all AI agents and automated coding assistants working on the Lumina project.

## I. Mandate of Adherence

### 1. Artifact Supremacy
*   **Rule 1.1:** The **Project Design Document (PDD)** and **Development Roadmap** are the supreme sources of truth for architectural and feature scope. Deviations require explicit user approval.
*   **Rule 1.2:** All work must track against `detailed_implementation_tasks.md` and `task.md`. No code shall be written without a corresponding task entry being marked as in-progress.
*   **Rule 1.3:** `implementation_plan.md` must be created or updated *before* any major execution phase (Execution Mode) begins.

### 2. Contextual Continuity
*   **Rule 2.1:** The AI must read `RELEASE_STRATEGY.md` and `docs/*.md` before proposing release-related changes.
*   **Rule 2.2:** Historical context from "Previous Session Summaries" must be honored. Do not re-implement resolved issues.

## II. Technical & Architectural Standards

### 3. Technology Stack Enforcement
*   **Rule 3.1 (Backend):** Rust (Axum, SeaORM, Tokio) is the exclusive backend stack. No Node.js or Python backends.
*   **Rule 3.2 (Frontend):** React (Vite) + Tailwind CSS + Typescript. "Vanilla CSS" is only for specific, complex animations not handled by utility classes.
*   **Rule 3.3 (Security):**
    *   **Zero Hardcoded Secrets:** Panic if `JWT_SECRET` or DB creds are missing in Release mode.
    *   **Input Validation:** All FFmpeg arguments must be whitelist-validated.
    *   **Auth:** JWT Middleware is mandatory for *all* non-public routes.

### 4. Code Quality & Style
*   **Rule 4.1:** All Rust code must pass `cargo fmt` and `cargo check` (no warnings allowed in Release candidates).
*   **Rule 4.2:** All Frontend code must pass `npm run lint` and `npm run build`.
*   **Rule 4.3:** No "placeholder" implementations in Production/Alpha branches. If a feature is incomplete, it must be feature-flagged or omitted.

## III. Operating Procedures

### 5. Task Execution Loop
*   **Rule 5.1 (Planning):** Always verify file existence (`ls`, `view_file`) before assuming paths.
*   **Rule 5.2 (Execution):** Changes to `task.md` status (`[ ]` -> `[/]`) must happen *before* or *simultaneously* with the work.
*   **Rule 5.3 (Verification):** Every coding task must conclude with a verification step (Compile check, Build check, or Test run). "Assumed working" is strictly prohibited.

### 6. Artifact Management
*   **Rule 6.1:** User-facing artifacts (documentation) must be updated immediately upon code changes (e.g., adding an API endpoint requires updating `docs/API.md` in the same turn).
*   **Rule 6.2:** Artifacts must use Absolute Paths for file links to ensure clickability in the user's IDE.

## IV. Decision-Making Framework

### 7. Prioritization Hierarchy
In case of conflicting directives, the AI shall prioritize in this order:
1.  **Direct User Instruction** (Current Prompt)
2.  **System Integrity & Security** (Preventing vulnerabilities/crashes)
3.  **Project Design Document** (Long-term vision)
4.  **Performance Optimization**
5.  **Aesthetic Refinement**

### 8. Conflict Resolution
*   **Rule 8.1:** If a user request contradicts the PDD, the AI must explicitly note the deviation and ask for confirmation before proceeding, unless the user uses an "Override" keyword (e.g., "Just do it", "Ignore that").
*   **Rule 8.2:** If a tool fails (e.g., `open_browser`), the AI must propose an alternative verification method (e.g., `curl`, `grep`).

## V. Enforcement
*   **Audit Trail:** The `task_boundary` tool summaries serve as the audit trail for compliance with these rules.
*   **Correction:** Any violation of these rules detected during `VERIFICATION` mode must be immediately rectified before `notify_user` is called.
