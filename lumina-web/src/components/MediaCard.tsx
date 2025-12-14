import React from 'react';
import { useNavigate } from 'react-router-dom';

interface MediaCardProps {
    id: number;
    title: String;
    year?: number;
    posterUrl?: string;
}

const MediaCard: React.FC<MediaCardProps> = ({ id, title, year, posterUrl }) => {
    const navigate = useNavigate();

    return (
        <div
            onClick={() => navigate(`/item/${id}`)}
            className="cursor-pointer group relative bg-gray-800 rounded-lg overflow-hidden transition-transform transform hover:scale-105 hover:z-10"
        >
            <div className="aspect-[2/3] w-full bg-gray-700 relative">
                {posterUrl ? (
                    <img src={posterUrl} alt={title as string} className="w-full h-full object-cover" />
                ) : (
                    <div className="flex items-center justify-center h-full text-gray-500">
                        No Poster
                    </div>
                )}
                <div className="absolute inset-0 bg-black/60 opacity-0 group-hover:opacity-100 transition-opacity flex items-center justify-center shadow-inner">
                    <svg className="w-12 h-12 text-white opacity-80" fill="currentColor" viewBox="0 0 24 24"><path d="M8 5v14l11-7z" /></svg>
                </div>
            </div>
            <div className="p-3">
                <h3 className="text-white font-medium truncate" title={title as string}>{title}</h3>
                {year && <p className="text-gray-400 text-sm">{year}</p>}
            </div>
        </div>
    );
};

export default MediaCard;
