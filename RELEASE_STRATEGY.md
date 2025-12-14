# Release Strategy & Guidelines

**Version:** 1.0.0
**Status:** Active

---

## 1. Versioning Scheme
Lumina Media Server strict adheres to **[Semantic Versioning 2.0.0](https://semver.org/)** (`Major.Minor.Patch`).

*   **Major (x.0.0):** Incompatible API changes.
*   **Minor (0.x.0):** Functionality added in a backwards compatible manner.
*   **Patch (0.0.x):** Backwards compatible bug fixes.

### Pre-release Labels
*   `alpha`: Internal testing, feature incomplete (e.g., `0.1.0-alpha.1`).
*   `beta`: Feature complete, testing for bugs (e.g., `0.1.0-beta.1`).
*   `rc`: Release Candidate, identical to release unless critical bugs found.

---

## 2. Branching Model
We typically follow the **Git Flow** methodology:

*   **`main`**: The stable branch. Contains code that is production-ready.
*   **`develop`**: The integration branch. Features are merged here.
*   **Feature Branches** (`feat/name`): Created from `develop`, merged back to `develop` via PR.
*   **Release Branches** (`release/v1.0.0`): Created from `develop` for final polishing, merged to `main` and `develop`.
*   **Hotfix Branches** (`hotfix/issue`): Created from `main`, merged to `main` and `develop`.

---

## 3. Definition of Done (DoD)
No feature is considered "complete" until it meets the following criteria:

- [ ] **Code Complete:** Functionality implemented as per requirements.
- [ ] **Tests Passed:** Unit tests written and passing. CI green.
- [ ] **Documentation:**
    - Code comments (rustdoc/JSDoc) updated.
    - Wiki (Setup/Architecture) updated if applicable.
    - `CHANGELOG` entry present (via Conventional Commits).
- [ ] **Review:** Code review approved by at least one maintainer.

---

## 4. Release Process
1.  Create a `release/x.y.z` branch from `develop`.
2.  Bump version numbers in `Cargo.toml` and `package.json`.
3.  Generate CHANGELOG using automation tool.
4.  Merge `release` into `main`.
5.  Tag `main` with `vx.y.z`.
6.  Merge `release` into `develop`.
