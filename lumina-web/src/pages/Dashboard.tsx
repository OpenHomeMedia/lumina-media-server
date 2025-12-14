import React, { useEffect, useState } from 'react';
import { useAuth } from '../contexts/AuthContext';
import MediaCard from '../components/MediaCard';
import client from '../api/client';

// Mock data type
interface MediaItem {
    id: number;
    title: string;
    year: number;
    poster_url?: string;
}

const Dashboard: React.FC = () => {
    const { logout } = useAuth();
    const [recentItems, setRecentItems] = useState<MediaItem[]>([]);
    const [loading, setLoading] = useState(true);

    useEffect(() => {
        const fetchRecent = async () => {
            try {
                const res = await client.get('/media/recent');
                setRecentItems(res.data);
            } catch (err) {
                console.error("Failed to fetch recent items", err);
            } finally {
                setLoading(false);
            }
        };
        fetchRecent();
    }, []);

    return (
        <div className="min-h-screen bg-gray-900 text-white">
            {/* Header */}
            <header className="bg-gray-800 shadow p-4 flex justify-between items-center sticky top-0 z-20">
                <h1 className="text-2xl font-bold bg-clip-text text-transparent bg-gradient-to-r from-purple-400 to-pink-600">
                    Lumina
                </h1>
                <button
                    onClick={logout}
                    className="text-gray-400 hover:text-white transition"
                >
                    Logout
                </button>
            </header>

            {/* Content */}
            <main className="p-8 max-w-7xl mx-auto">
                <section>
                    <h2 className="text-xl font-semibold mb-6 flex items-center">
                        <span className="bg-purple-600 w-2 h-6 rounded mr-3"></span>
                        Recently Added
                    </h2>

                    {loading ? (
                        <div className="text-gray-500">Loading...</div>
                    ) : (
                        <div className="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-5 gap-6">
                            {recentItems.map(item => (
                                <MediaCard
                                    key={item.id}
                                    id={item.id}
                                    title={item.title}
                                    year={item.year}
                                    posterUrl={item.poster_url}
                                />
                            ))}
                        </div>
                    )}
                </section>
            </main>
        </div>
    );
};


export default Dashboard;

