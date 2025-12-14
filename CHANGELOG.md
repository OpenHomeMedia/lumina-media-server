# Changelog

## [v0.1.0] - Alpha Release

### Added
- **Core:** Rust-based backend with SeaORM and Axum.
- **Core:** FFmpeg transcoding engine for HLS streaming.
- **Core:** Recursive filesystem scanner with `notify` watching.
- **Web:** React + Vite + Tailwind CSS frontend.
- **Web:** Authentication (Login/Register) with JWT.
- **Web:** Video Player with HLS support and custom controls.
- **Web:** Dashboard for browsing recent media.
- **Security:** Argon2 password hashing.
- **Security:** Strict FFmpeg argument validation.
- **Security:** JWT Secret enforcement in release mode.
- **Ops:** Multi-stage Dockerfile for easy deployment.
- **Ops:** CI/CD Workflow for automated testing and building.

### Fixed
- Addressed initial architecture review feedback (Auth wiring, Frontend-Backend integration).
- Performance tuning for Scanner (Async `spawn_blocking`).
