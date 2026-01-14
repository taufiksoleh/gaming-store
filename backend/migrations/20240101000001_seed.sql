-- Seed popular games
INSERT OR IGNORE INTO games (id, name, slug, category, image_url, description, publisher, is_popular) VALUES
('mobile-legends', 'Mobile Legends', 'mobile-legends', 'moba', 'https://images.unsplash.com/photo-1511512578047-dfb367046420?w=400', 'Popular MOBA game on mobile', 'Moonton', 1),
('pubg-mobile', 'PUBG Mobile', 'pubg-mobile', 'battle-royale', 'https://images.unsplash.com/photo-1538481199705-c710c4e965fc?w=400', 'Battle royale shooter game', 'Tencent', 1),
('free-fire', 'Free Fire', 'free-fire', 'battle-royale', 'https://images.unsplash.com/photo-1542751371-adc38448a05e?w=400', 'Fast-paced battle royale', 'Garena', 1),
('genshin-impact', 'Genshin Impact', 'genshin-impact', 'mmorpg', 'https://images.unsplash.com/photo-1580234797602-22009200f1e8?w=400', 'Open-world action RPG', 'miHoYo', 1),
('valorant', 'Valorant', 'valorant', 'fps', 'https://images.unsplash.com/photo-1552820728-8b83bb6b773f?w=400', 'Tactical FPS shooter', 'Riot Games', 1),
('codm', 'Call of Duty Mobile', 'codm', 'fps', 'https://images.unsplash.com/photo-1509198397868-475647b2a1e5?w=400', 'Mobile FPS experience', 'Activision', 1),
('arena-of-valor', 'Arena of Valor', 'arena-of-valor', 'moba', 'https://images.unsplash.com/photo-1552820728-8b83bb6b773f?w=400', 'Global MOBA game', 'Tencent', 0),
('ragnarok-m', 'Ragnarok M', 'ragnarok-m', 'mmorpg', 'https://images.unsplash.com/photo-1566576721346-d4a3b4eaeb55?w=400', 'Classic MMORPG on mobile', 'Gravity', 0);

-- Seed Mobile Legends products
INSERT OR IGNORE INTO products (id, game_id, game_name, name, description, price, original_price, stock, category, image_url, is_featured) VALUES
('ml-diamonds-100', 'mobile-legends', 'Mobile Legends', '100 Diamonds', 'Top up 100 diamonds instantly', 15000, 18000, 999, 'diamonds', 'https://images.unsplash.com/photo-1511512578047-dfb367046420?w=400', 1),
('ml-diamonds-250', 'mobile-legends', 'Mobile Legends', '250 Diamonds', 'Top up 250 diamonds instantly', 35000, 42000, 999, 'diamonds', 'https://images.unsplash.com/photo-1511512578047-dfb367046420?w=400', 0),
('ml-diamonds-500', 'mobile-legends', 'Mobile Legends', '500 Diamonds', 'Top up 500 diamonds instantly', 65000, 78000, 999, 'diamonds', 'https://images.unsplash.com/photo-1511512578047-dfb367046420?w=400', 1),
('ml-diamonds-1000', 'mobile-legends', 'Mobile Legends', '1000 Diamonds', 'Top up 1000 diamonds instantly', 125000, 150000, 999, 'diamonds', 'https://images.unsplash.com/photo-1511512578047-dfb367046420?w=400', 0),
('ml-weekly-pass', 'mobile-legends', 'Mobile Legends', 'Weekly Diamond Pass', 'Get daily diamonds for 7 days', 28000, NULL, 999, 'pass', 'https://images.unsplash.com/photo-1511512578047-dfb367046420?w=400', 1);

-- Seed PUBG Mobile products
INSERT OR IGNORE INTO products (id, game_id, game_name, name, description, price, original_price, stock, category, image_url, is_featured) VALUES
('pubg-uc-60', 'pubg-mobile', 'PUBG Mobile', '60 UC', 'Top up 60 Unknown Cash', 12000, 15000, 999, 'uc', 'https://images.unsplash.com/photo-1538481199705-c710c4e965fc?w=400', 1),
('pubg-uc-325', 'pubg-mobile', 'PUBG Mobile', '325 UC', 'Top up 325 Unknown Cash', 60000, 72000, 999, 'uc', 'https://images.unsplash.com/photo-1538481199705-c710c4e965fc?w=400', 1),
('pubg-uc-660', 'pubg-mobile', 'PUBG Mobile', '660 UC', 'Top up 660 Unknown Cash', 120000, 144000, 999, 'uc', 'https://images.unsplash.com/photo-1538481199705-c710c4e965fc?w=400', 0),
('pubg-royale-pass', 'pubg-mobile', 'PUBG Mobile', 'Royale Pass', 'Season Royale Pass', 145000, NULL, 999, 'pass', 'https://images.unsplash.com/photo-1538481199705-c710c4e965fc?w=400', 1);

-- Seed Free Fire products
INSERT OR IGNORE INTO products (id, game_id, game_name, name, description, price, original_price, stock, category, image_url, is_featured) VALUES
('ff-diamonds-50', 'free-fire', 'Free Fire', '50 Diamonds', 'Top up 50 diamonds', 7000, 9000, 999, 'diamonds', 'https://images.unsplash.com/photo-1542751371-adc38448a05e?w=400', 1),
('ff-diamonds-100', 'free-fire', 'Free Fire', '100 Diamonds', 'Top up 100 diamonds', 14000, 18000, 999, 'diamonds', 'https://images.unsplash.com/photo-1542751371-adc38448a05e?w=400', 0),
('ff-diamonds-500', 'free-fire', 'Free Fire', '500 Diamonds', 'Top up 500 diamonds', 65000, 80000, 999, 'diamonds', 'https://images.unsplash.com/photo-1542751371-adc38448a05e?w=400', 1),
('ff-diamonds-1000', 'free-fire', 'Free Fire', '1000 Diamonds', 'Top up 1000 diamonds', 125000, 155000, 999, 'diamonds', 'https://images.unsplash.com/photo-1542751371-adc38448a05e?w=400', 0),
('ff-monthly-pass', 'free-fire', 'Free Fire', 'Monthly Membership', 'Monthly membership benefits', 55000, NULL, 999, 'pass', 'https://images.unsplash.com/photo-1542751371-adc38448a05e?w=400', 1);

-- Seed Genshin Impact products
INSERT OR IGNORE INTO products (id, game_id, game_name, name, description, price, original_price, stock, category, image_url, is_featured) VALUES
('gi-genesis-60', 'genshin-impact', 'Genshin Impact', '60 Genesis Crystals', 'Top up 60 Genesis Crystals', 15000, NULL, 999, 'crystals', 'https://images.unsplash.com/photo-1580234797602-22009200f1e8?w=400', 1),
('gi-genesis-300', 'genshin-impact', 'Genshin Impact', '300 Genesis Crystals', 'Top up 300 Genesis Crystals + bonus', 75000, 90000, 999, 'crystals', 'https://images.unsplash.com/photo-1580234797602-22009200f1e8?w=400', 1),
('gi-genesis-980', 'genshin-impact', 'Genshin Impact', '980 Genesis Crystals', 'Top up 980 Genesis Crystals + bonus', 240000, 288000, 999, 'crystals', 'https://images.unsplash.com/photo-1580234797602-22009200f1e8?w=400', 0),
('gi-welkin', 'genshin-impact', 'Genshin Impact', 'Blessing of Welkin Moon', '30 days of daily primogems', 70000, NULL, 999, 'pass', 'https://images.unsplash.com/photo-1580234797602-22009200f1e8?w=400', 1);

-- Seed Valorant products
INSERT OR IGNORE INTO products (id, game_id, game_name, name, description, price, original_price, stock, category, image_url, is_featured) VALUES
('val-vp-475', 'valorant', 'Valorant', '475 VP', 'Top up 475 Valorant Points', 50000, 60000, 999, 'vp', 'https://images.unsplash.com/photo-1552820728-8b83bb6b773f?w=400', 1),
('val-vp-1000', 'valorant', 'Valorant', '1000 VP', 'Top up 1000 Valorant Points', 100000, 120000, 999, 'vp', 'https://images.unsplash.com/photo-1552820728-8b83bb6b773f?w=400', 1),
('val-vp-2050', 'valorant', 'Valorant', '2050 VP', 'Top up 2050 Valorant Points', 200000, 240000, 999, 'vp', 'https://images.unsplash.com/photo-1552820728-8b83bb6b773f?w=400', 0),
('val-battlepass', 'valorant', 'Valorant', 'Battle Pass', 'Current season battle pass', 145000, NULL, 999, 'pass', 'https://images.unsplash.com/photo-1552820728-8b83bb6b773f?w=400', 1);
