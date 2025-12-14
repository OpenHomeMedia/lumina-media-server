# Troubleshooting Guide

## Common Issues

### 1. "JWT_SECRET must be set in release mode"
**Cause:** You are running the binary in release mode (`--release`) without setting the `JWT_SECRET` env var.
**Fix:**
```bash
export JWT_SECRET="your_secret_key"
./target/release/lumina-server
```

### 2. Video Playback Fails
**Cause:** FFmpeg missing or HLS segments not generating.
**Fix:**
1.  Verify FFmpeg is installed: `ffmpeg -version`.
2.  Check server logs for transcoding errors.
3.  Ensure the `token` is passed in the stream URL (Check DevTools Network tab).

### 3. Scanner Stuck
**Cause:** Library path contains symlink loops or unreadable files.
**Fix:**
*   Check file permissions.
*   Running `cargo run` with `RUST_LOG=debug` to see scanner progress.

### 4. Frontend "Network Error"
**Cause:** Backend not running or CORS issues (if running on different ports).
**Fix:**
*   Ensure backend is on port `3000`.
*   Ensure frontend proxy is configured in `vite.config.ts`.
