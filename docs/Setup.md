# Development Setup Guide

This guide covers the requirements and steps to set up a local development environment for Lumina Media Server.

## Prerequisites

### 1. Rust Toolchain (Backend)
Lumina is built with Rust. You need the latest stable version.
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustc --version
```

### 2. Node.js & pnpm (Frontend)
The web client requires Node.js (LTS) and pnpm.
```bash
# Verify Node.js version (v18+ recommended)
node --version

# Install pnpm
npm install -g pnpm
```

### 3. FFmpeg (Transcoding)
FFmpeg is required for the transcoding engine.
*   **Debian/Ubuntu:** `sudo apt install ffmpeg libavcodec-dev libavformat-dev libavutil-dev`
*   **macOS:** `brew install ffmpeg`
*   **Windows:** Download build and add to `PATH`.

## Getting Started

1.  **Clone the repository:**
    ```bash
    git clone https://github.com/your-org/lumina.git
    cd lumina
    ```

2.  **Install Frontend Dependencies:**
    ```bash
    cd web-client
    pnpm install
    ```

3.  **Run Backend:**
    ```bash
    cargo run -p lumina-server
    ```
