#[cfg(test)]
mod tests {
    use crate::transcoder::decision::{decide_transcode, ClientCapabilities, MediaInfo, TranscodeDecision};

    #[test]
    fn test_direct_play() {
        let client = ClientCapabilities {
            supported_containers: vec!["mp4".to_string()],
            supported_video_codecs: vec!["h264".to_string()],
            supported_audio_codecs: vec!["aac".to_string()],
            max_bitrate_kbps: 5000,
            max_height: 1080,
        };
        let media = MediaInfo {
            container: "mp4".to_string(),
            video_codec: "h264".to_string(),
            audio_codec: "aac".to_string(),
            bitrate_kbps: 2000,
            height: 1080,
        };

        match decide_transcode(&client, &media) {
            TranscodeDecision::DirectPlay => (),
            _ => panic!("Expected DirectPlay"),
        }
    }

    #[test]
    fn test_transcode_bitrate_exceeded() {
        let client = ClientCapabilities {
            supported_containers: vec!["mp4".to_string()],
            supported_video_codecs: vec!["h264".to_string()],
            supported_audio_codecs: vec!["aac".to_string()],
            max_bitrate_kbps: 1000,
            max_height: 1080,
        };
        let media = MediaInfo {
            container: "mp4".to_string(),
            video_codec: "h264".to_string(),
            audio_codec: "aac".to_string(),
            bitrate_kbps: 5000, // Too high
            height: 1080,
        };

        let decision = decide_transcode(&client, &media);
        if let TranscodeDecision::Transcode { bitrate, .. } = decision {
            assert_eq!(bitrate, "1000k");
        } else {
            panic!("Expected Transcode");
        }
    }
}
