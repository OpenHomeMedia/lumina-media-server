# Lumina Media Server

**Lumina** is a modern, self-hosted media server built for performance and simplicity. It allows you to organize your movie library, transcode media on-the-fly, and stream it to any device via a beautiful web interface.

![Status](https://img.shields.io/badge/status-alpha-orange)
![License](https://img.shields.io/badge/license-MIT-blue)

## Features

*   **Fast Backend**: Built with Rust, Axum, and SeaORM.
*   **Modern Frontend**: React, Vite, and Tailwind CSS.
*   **Transcoding**: Real-time HLS transcoding powered by FFmpeg.
*   **Metadata**: Automatic metadata fetching (TMDB integration planned).
*   **Secure**: JWT Authentication and Argon2 hashing.
*   **Import**: Fast recursive filesystem scanning with `notify` watching.

## Quick Start

### Prerequisites
*   Rust (1.70+)
*   Node.js (18+)
*   FFmpeg (installed and in PATH)

### Running Locally

1.  **Backend**
    ```bash
    cargo run -p lumina-server
    ```

2.  **Frontend**
    ```bash
    cd lumina-web
    npm install
    npm run dev
    ```

3.  **Access**
    Go to `http://localhost:5173`.
    Default Admin: `admin` / `admin`.

## Documentation
*   [Setup Guide](docs/Setup.md)
*   [API Documentation](docs/API.md)
*   [Architecture](docs/Architecture.md)

## License
MIT
