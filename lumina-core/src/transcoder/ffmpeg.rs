use std::process::Command;


pub struct FfmpegBuilder {
    input: String,
    video_codec: Option<String>,
    audio_codec: Option<String>,
    video_bitrate: Option<String>,
    hls_time: Option<u32>,
    hls_list_size: Option<u32>,
    output_path: String,
}

impl FfmpegBuilder {
    pub fn new(input: &str, output_path: &str) -> Self {
        Self {
            input: input.to_string(),
            video_codec: None,
            audio_codec: None,
            video_bitrate: None,
            hls_time: None,
            hls_list_size: None,
            output_path: output_path.to_string(),
        }
    }

    fn validate_arg(arg: &str) {
        if !arg.chars().all(|c| c.is_alphanumeric() || c == '_') {
            panic!("Invalid FFmpeg argument: {}", arg);
        }
    }

    pub fn video_codec(mut self, codec: &str) -> Self {
        Self::validate_arg(codec);
        self.video_codec = Some(codec.to_string());
        self
    }

    pub fn audio_codec(mut self, codec: &str) -> Self {
        Self::validate_arg(codec);
        self.audio_codec = Some(codec.to_string());
        self
    }

    pub fn video_bitrate(mut self, bitrate: &str) -> Self {
        // Bitrate might allow 'k' or 'M' suffix, e.g. "500k"
        if !bitrate.chars().all(|c| c.is_alphanumeric()) {
             panic!("Invalid bitrate: {}", bitrate);
        }
        self.video_bitrate = Some(bitrate.to_string());
        self
    }

    pub fn hls_segmentation(mut self, time: u32, list_size: u32) -> Self {
        self.hls_time = Some(time);
        self.hls_list_size = Some(list_size);
        self
    }


    pub fn build(self) -> Command {
        let mut cmd = Command::new("ffmpeg");

        // Input
        cmd.arg("-i").arg(&self.input);

        // Video Codec
        if let Some(vc) = &self.video_codec {
            cmd.arg("-c:v").arg(vc);
        } else {
            cmd.arg("-c:v").arg("copy");
        }

        // Video Bitrate
        if let Some(vb) = self.video_codec.as_ref().filter(|c| *c != "copy").and(self.video_bitrate) {
             cmd.arg("-b:v").arg(vb);
        }

        // Audio Codec
        if let Some(ac) = self.audio_codec {
            cmd.arg("-c:a").arg(ac);
        } else {
            cmd.arg("-c:a").arg("copy");
        }

        // HLS Options
        if let (Some(time), Some(list_size)) = (self.hls_time, self.hls_list_size) {
            cmd.arg("-f").arg("hls")
               .arg("-hls_time").arg(time.to_string())
               .arg("-hls_list_size").arg(list_size.to_string())
               .arg("-hls_segment_filename").arg(format!("{}/segment_%03d.ts", self.output_path));
        }

        // Output (Playlist file)
        cmd.arg(format!("{}/playlist.m3u8", self.output_path));
        
        // Non-interactive
        cmd.arg("-y"); // Overwrite output files
        cmd.arg("-hide_banner");

        cmd
    }
}
