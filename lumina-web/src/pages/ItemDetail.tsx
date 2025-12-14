import React, { useEffect, useState } from 'react';
import { useParams, useNavigate } from 'react-router-dom';

interface MediaItem {
    id: number;
    title: string;
    year?: number;
    posterUrl?: string;
    plot?: string;
}

import client from '../api/client';

const ItemDetail: React.FC = () => {
    const { id } = useParams<{ id: string }>();
    const navigate = useNavigate();
    const [item, setItem] = useState<MediaItem | null>(null);

    useEffect(() => {
        const fetchDetail = async () => {
            if (!id) return;
            try {
                const res = await client.get(`/media/${id}`);
                setItem({
                    id: res.data.id,
                    title: res.data.title,
                    year: res.data.year,
                    posterUrl: res.data.poster_url,
                    plot: res.data.plot
                });
            } catch (err) {
                console.error("Failed to fetch detail", err);
            }
        };
        fetchDetail();
    }, [id]);


    if (!item) return <div className="text-white p-8">Loading...</div>;

    return (
        <div className="min-h-screen bg-gray-900 text-white">
            {/* Backdrop placeholder (could be blurred poster) */}
            <div
                className="absolute top-0 left-0 w-full h-96 bg-cover bg-center opacity-20 mask-image-gradient"
                style={{ backgroundImage: `url(${item.posterUrl})` }}
            ></div>
            <div className="absolute top-0 left-0 w-full h-96 bg-gradient-to-b from-transparent to-gray-900"></div>

            <div className="relative max-w-6xl mx-auto p-8 pt-32 flex flex-col md:flex-row gap-8">
                <button
                    onClick={() => navigate(-1)}
                    className="absolute top-4 left-4 z-50 text-gray-400 hover:text-white"
                >
                    &larr; Back
                </button>

                {/* Poster */}
                <div className="w-64 flex-shrink-0 shadow-2xl rounded-lg overflow-hidden bg-gray-800">
                    {item.posterUrl ? (
                        <img src={item.posterUrl} alt={item.title} className="w-full h-auto" />
                    ) : (
                        <div className="h-96 flex items-center justify-center text-gray-500">No Image</div>
                    )}
                </div>

                {/* Info */}
                <div className="flex-grow pt-4">
                    <h1 className="text-4xl font-bold mb-2">{item.title} <span className="text-gray-400 text-2xl">({item.year})</span></h1>
                    <div className="flex items-center space-x-4 mb-6">
                        <span className="px-2 py-1 bg-gray-700 rounded text-xs uppercase tracking-wider">Movie</span>
                        <span className="text-gray-400">1h 30m</span>
                    </div>

                    <p className="text-gray-300 text-lg leading-relaxed mb-8 max-w-2xl">
                        {item.plot}
                    </p>

                    <div className="flex space-x-4">
                        <button
                            onClick={() => navigate(`/play/${item.id}`)}
                            className="bg-purple-600 hover:bg-purple-700 text-white px-8 py-3 rounded-lg font-bold flex items-center shadow-lg transition transform hover:scale-105"
                        >
                            <svg className="w-5 h-5 mr-2" fill="currentColor" viewBox="0 0 24 24"><path d="M8 5v14l11-7z" /></svg>
                            Play Movie
                        </button>
                    </div>
                </div>
            </div>
        </div>
    );
};

export default ItemDetail;
