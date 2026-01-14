# GameStore - Gaming Voucher Store

A fullstack gaming voucher store built with Rust, featuring Axum backend and Yew frontend. Inspired by lapakgaming Indonesia.

## Features

- 🎮 Browse popular games and categories
- 💎 Purchase gaming vouchers and in-game currency
- 🛒 Shopping cart with local storage
- 💳 Multiple payment methods (Bank Transfer, E-Wallet, QRIS)
- ⚡ Fast and secure with Rust
- 📱 Responsive design with Tailwind CSS
- 🔄 Real-time product updates

## Tech Stack

### Backend
- **Axum** - Fast, ergonomic web framework
- **SQLx** - Async SQL toolkit with compile-time checked queries
- **SQLite** - Lightweight database
- **Tokio** - Async runtime
- **Tower** - Middleware and service abstractions
- **Serde** - Serialization/deserialization

### Frontend
- **Yew** - Modern Rust framework for creating web apps with WebAssembly
- **Yew Router** - Client-side routing
- **Trunk** - WASM web application bundler
- **Gloo** - Toolkit for web development
- **Tailwind CSS** - Utility-first CSS framework

### Shared
- Common types and models shared between frontend and backend

## Project Structure

```
gaming-store/
├── backend/           # Axum backend API
│   ├── src/
│   │   ├── main.rs    # Application entry point
│   │   ├── api.rs     # External API client
│   │   ├── db.rs      # Database operations
│   │   ├── handlers.rs # Route handlers
│   │   └── state.rs   # Application state
│   ├── migrations/    # SQLite migrations
│   └── Cargo.toml
├── frontend/          # Yew frontend
│   ├── src/
│   │   ├── main.rs    # Frontend entry point
│   │   ├── components/ # Reusable UI components
│   │   ├── pages/     # Page components
│   │   └── services/  # API and cart services
│   ├── index.html
│   ├── Trunk.toml
│   └── Cargo.toml
├── shared/            # Shared types
│   ├── src/
│   │   └── lib.rs     # Common models
│   └── Cargo.toml
└── Cargo.toml         # Workspace configuration
```

## Prerequisites

- Rust 1.70+ (with cargo)
- Trunk (for frontend): `cargo install trunk`
- wasm32 target: `rustup target add wasm32-unknown-unknown`

## Getting Started

### 1. Clone the repository

```bash
git clone <repository-url>
cd gaming-store
```

### 2. Set up Backend

```bash
cd backend

# Create .env file
cp .env.example .env

# The database will be created automatically on first run
# Run the backend
cargo run
```

The backend API will be available at `http://localhost:3000`

### 3. Set up Frontend

In a new terminal:

```bash
cd frontend

# Run the frontend with Trunk
trunk serve
```

The frontend will be available at `http://localhost:8080`

## Environment Variables

### Backend (.env)

```env
DATABASE_URL=sqlite:./gaming_store.db
PORT=3000
API_BASE_URL=https://api.example.com
```

## API Endpoints

### Games
- `GET /api/games` - Get all games
- `GET /api/games/:id` - Get game by ID
- `GET /api/games?category=:category` - Filter games by category

### Categories
- `GET /api/categories` - Get all categories

### Products
- `GET /api/products` - Get all products
- `GET /api/products/:id` - Get product by ID
- `GET /api/products?game_id=:game_id` - Filter products by game

### Orders
- `POST /api/orders` - Create new order
- `GET /api/orders/:id` - Get order by ID

## Database Schema

The application uses SQLite with the following main tables:

- **games** - Game information
- **products** - Gaming vouchers and products
- **orders** - Customer orders

Migrations are automatically run on startup.

## Development

### Backend Development

```bash
cd backend
cargo watch -x run
```

### Frontend Development

```bash
cd frontend
trunk serve --open
```

### Building for Production

#### Backend
```bash
cd backend
cargo build --release
```

#### Frontend
```bash
cd frontend
trunk build --release
```

The built files will be in `frontend/dist/`

## Sample Data

The application comes pre-seeded with sample data including:

- Popular games: Mobile Legends, PUBG Mobile, Free Fire, Genshin Impact, Valorant, etc.
- Various product types: Diamonds, UC, Genesis Crystals, Battle Passes
- Categories: MOBA, Battle Royale, MMORPG, FPS, Card Game

## Payment Methods

The application supports multiple payment methods:

- 🏦 Bank Transfer (BCA, Mandiri, BNI)
- 💰 E-Wallet (GoPay, OVO, Dana)
- 📱 QRIS (Scan & Pay)

## Features Roadmap

- [ ] User authentication
- [ ] Order history tracking
- [ ] Admin dashboard
- [ ] Real payment gateway integration
- [ ] Email notifications
- [ ] WhatsApp integration for order updates
- [ ] Promo codes and discounts
- [ ] Review and rating system

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## License

This project is licensed under the MIT License.

## Support

For support, email support@gamestore.com or join our WhatsApp community.

---

Built with ❤️ using Rust
