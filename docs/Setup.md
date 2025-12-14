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
The web client requires Node.js (v18+) and npm (or pnpm).
```bash
node --version
npm --version
```

### 3. FFmpeg (Transcoding)
FFmpeg is required for the transcoding engine.
*   **Debian/Ubuntu:** `sudo apt install ffmpeg`
*   **macOS:** `brew install ffmpeg`

### 4. Database Tools
Install `sea-orm-cli` for managing database migrations.
```bash
cargo install sea-orm-cli
```

## Getting Started

### 1. Backend Setup

1.  **Environment Variables:**
    Create a `.env` file (optional, defaults provided for dev) or export variables:
    ```bash
    export DATABASE_URL="sqlite://lumina.db?mode=rwc"
    export JWT_SECRET="your_secret_key_here"  # Required in Release mode
    ```

2.  **Run Migrations:**
    ```bash
    sea-orm-cli migrate up
    ```

3.  **Start Server:**
    ```bash
    cargo run -p lumina-server
    # Server starts at http://0.0.0.0:3000
    # Auto-seeds 'admin' / 'admin' user if empty.
    ```

### 2. Frontend Setup

1.  **Install Dependencies:**
    ```bash
    cd lumina-web
    npm install
    ```

2.  **Start Development Server:**
    ```bash
    npm run dev
    # Client starts at http://localhost:5173
    ```

3.  **Login:**
    Use `admin` / `admin` to log in initially.

