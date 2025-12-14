# System Architecture

## Overview
Lumina is a monolithic application with a clear separation between the Backend (Rust) and Frontend (React).

```mermaid
graph TD
    User[Web Client] -->|HTTP/REST| Server[Axum Server]
    Server -->|SeaORM| DB[(SQLite)]
    Server -->|Notify| FS[Filesystem]
    Server -->|Command| FFmpeg[Transcoder]
```

## detailed Layers

### 1. Frontend (`lumina-web`)
*   **Tech**: React, Vite, Tailwind CSS.
*   **Responsibility**: UI rendering, Auth state management, Media playback.
*   **Communication**: Fetch API to `/api/v1/*`.

### 2. Backend (`lumina-server`)
*   **Tech**: Rust, Axum.
*   **Responsibility**: HTTP Routing, JWT Verification, Request Validation.
*   **Modules**:
    *   `api/auth`: Login/Register logic.
    *   `api/media`: Library browsing logic.
    *   `api/stream`: HLS playlist generation and file serving.

### 3. Core Logic (`lumina-core`)
*   **Tech**: Rust.
*   **Responsibility**: Business logic, Database entities, Transcoding.
*   **Modules**:
    *   `scanner`: Recursive directory walking (`walkdir`) and `notify` events.
    *   `transcoder`: FFmpeg command builder (HLS segmentation).
    *   `auth`: Argon2 password hashing.

## Data Flow (Streaming)
1.  Frontend requests `master.m3u8`.
2.  Backend authenticates token.
3.  Backend returns playlist pointing to implementation variants.
4.  Frontend requests SEGMENTS (`.ts` files).
5.  Backend serves chunks from temp folder or transcode cache.
