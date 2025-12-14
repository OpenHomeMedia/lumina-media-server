use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientCapabilities {
    pub supported_containers: Vec<String>, // e.g., ["mp4", "mkv", "hls"]
    pub supported_video_codecs: Vec<String>, // e.g., ["h264", "hevc", "vp9"]
    pub supported_audio_codecs: Vec<String>, // e.g., ["aac", "mp3", "opus"]
    pub max_bitrate_kbps: u32,
    pub max_height: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub enum TranscodeDecision {
    DirectPlay,
    Remux,
    Transcode {
        video_codec: String,
        audio_codec: String,
        bitrate: String,
        height: u32,
    },
}

#[derive(Debug, Clone)]
pub struct MediaInfo {
    pub container: String,
    pub video_codec: String,
    pub audio_codec: String,
    pub bitrate_kbps: u32,
    pub height: u32,
}

pub fn decide_transcode(client: &ClientCapabilities, media: &MediaInfo) -> TranscodeDecision {
    let container_supported = client.supported_containers.contains(&media.container.to_lowercase());
    let video_supported = client.supported_video_codecs.contains(&media.video_codec.to_lowercase());
    let audio_supported = client.supported_audio_codecs.contains(&media.audio_codec.to_lowercase());
    let bitrate_ok = media.bitrate_kbps <= client.max_bitrate_kbps;
    let res_ok = media.height <= client.max_height;

    if container_supported && video_supported && audio_supported && bitrate_ok && res_ok {
        return TranscodeDecision::DirectPlay;
    }

    if !video_supported || !bitrate_ok || !res_ok {
        // Must transcode video
        let target_video_codec = if client.supported_video_codecs.contains(&"h264".to_string()) {
            "libx264".to_string()
        } else {
            "libvpx-vp9".to_string() // Fallback
        };

        let target_audio_codec = if audio_supported {
            "copy".to_string()
        } else {
            "aac".to_string() // Default fallback
        };
        
        // Calculate target bitrate (clamp to max)
        let target_bitrate = std::cmp::min(media.bitrate_kbps, client.max_bitrate_kbps);
        let target_height = std::cmp::min(media.height, client.max_height);

        return TranscodeDecision::Transcode {
            video_codec: target_video_codec,
            audio_codec: target_audio_codec,
            bitrate: format!("{}k", target_bitrate),
            height: target_height,
        };
    }
    
    // If we're here: video supported, bitrate/res ok, but maybe container or audio is not.
    if !container_supported || !audio_supported {
         let target_audio_codec = if audio_supported {
            "copy".to_string()
        } else {
            "aac".to_string() 
        };
        
        // If container not supported, we generally remux to HLS (which implies mpegts/fmp4).
        // Since we are likely using HLS for streaming, "Remux" usually just means "copy video, convert container".
        // If capability negotiation implies "I want HLS", then we check if we can copy streams.
        
        // For simplicity in this engine:
        return TranscodeDecision::Transcode {
            video_codec: "copy".to_string(), // Copy video
            audio_codec: target_audio_codec,
            bitrate: format!("{}k", media.bitrate_kbps), // Keep bitrate
            height: media.height,
        };
    }

    TranscodeDecision::DirectPlay
}
