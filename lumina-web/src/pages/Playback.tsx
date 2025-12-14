import React, { useRef } from 'react';
import { useParams, useNavigate } from 'react-router-dom';
import VideoPlayer from '../components/Player';
import videojs from 'video.js';
import { useAuth } from '../contexts/AuthContext';


type Player = any;



const Playback: React.FC = () => {
    const { id } = useParams<{ id: string }>();
    const navigate = useNavigate();
    const playerRef = useRef<Player | null>(null);
    const [isPlaying, setIsPlaying] = React.useState(false);
    const [currentTime, setCurrentTime] = React.useState(0);
    const [duration, setDuration] = React.useState(0);

    const handlePlayerReady = (player: Player) => {
        playerRef.current = player;

        player.on('play', () => setIsPlaying(true));
        player.on('pause', () => setIsPlaying(false));
        player.on('timeupdate', () => setCurrentTime(player.currentTime() || 0));
        player.on('durationchange', () => setDuration(player.duration() || 0));
        player.on('loadedmetadata', () => setDuration(player.duration() || 0));

        // Handle player events here, e.g.:
        player.on('waiting', () => {
            videojs.log('player is waiting');
        });

        player.on('dispose', () => {
            videojs.log('player will dispose');
        });
    };

    const togglePlay = () => {
        const player = playerRef.current;
        if (player) {
            if (player.paused()) {
                player.play();
            } else {
                player.pause();
            }
        }
    };

    const handleSeek = (e: React.ChangeEvent<HTMLInputElement>) => {
        const player = playerRef.current;
        const time = parseFloat(e.target.value);
        if (player) {
            player.currentTime(time);
            setCurrentTime(time);
        }
    };

    const formatTime = (seconds: number) => {
        const date = new Date(seconds * 1000);
        return date.toISOString().substr(14, 5);
    };

    const { token } = useAuth(); // Assuming useAuth exposes token

    const videoJsOptions = {
        autoplay: true,
        controls: false, // Custom controls
        responsive: true,
        fluid: true,
        sources: [{
            src: `/api/v1/stream/${id}/master.m3u8?token=${token}`,
            type: 'application/x-mpegURL'
        }]
    };


    return (
        <div className="min-h-screen bg-black flex flex-col items-center justify-center relative group">
            <button
                onClick={() => navigate(-1)}
                className="absolute top-4 left-4 z-50 text-white bg-black/50 px-4 py-2 rounded hover:bg-black/80"
            >
                Back
            </button>

            <div className="w-full max-w-6xl relative">
                <VideoPlayer options={videoJsOptions} onReady={handlePlayerReady} />

                {/* Custom Overlay */}
                <div className="absolute bottom-0 left-0 right-0 bg-gradient-to-t from-black/90 to-transparent p-4 opacity-0 group-hover:opacity-100 transition-opacity duration-300">
                    <div className="flex flex-col space-y-2">
                        {/* Seek Bar */}
                        <input
                            type="range"
                            min="0"
                            max={duration}
                            value={currentTime}
                            onChange={handleSeek}
                            className="w-full h-1 bg-gray-600 rounded-lg appearance-none cursor-pointer"
                        />

                        <div className="flex items-center justify-between text-white">
                            <div className="flex items-center space-x-4">
                                <button onClick={togglePlay} className="focus:outline-none hover:text-purple-400">
                                    {isPlaying ? (
                                        <svg className="w-8 h-8" fill="currentColor" viewBox="0 0 24 24"><path d="M6 4h4v16H6V4zm8 0h4v16h-4V4z" /></svg>
                                    ) : (
                                        <svg className="w-8 h-8" fill="currentColor" viewBox="0 0 24 24"><path d="M8 5v14l11-7z" /></svg>
                                    )}
                                </button>
                                <span className="text-sm font-mono">{formatTime(currentTime)} / {formatTime(duration)}</span>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </div>
    );
};

export default Playback;

