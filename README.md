# File Atlas

A desktop application for indexing and searching files across multiple storage sources including local filesystem and Google Drive.
Built with Tauri, Rust, and React.

## Features

### Storage Management
- **Multiple Storage Sources**: Index files from local filesystem and Google Drive
- **Unified Interface**: Search across all connected storage sources in one place
- **Path Exclusion**: Exclude specific paths using glob patterns (e.g., `**/node_modules/**`, `**/.git/**`)
- **Real-time Monitoring**: Watch local storage for file changes with automatic index updates
- **Storage Health Checks**: Monitor availability of storage units and handle disconnected sources gracefully

### Indexing & Search
- **Full-Text Search**: Fast search using SQLite FTS5 full-text index
- **Advanced Filtering**: Filter by storage unit, file extensions, and file size ranges
- **Metadata Extraction**: Index file size, MIME type, permissions, and timestamps
- **Pagination**: Cursor-based pagination for large result sets
- **Recent Files**: Quick access to recently indexed files
- **Folder Navigation**: Browse folder contents hierarchically

### Google Drive Integration
- **OAuth 2.0 Authentication**: Secure authentication with Google accounts
- **Multiple Accounts**: Connect and index multiple Google Drive accounts
- **Service Account Support**: Upload and use service account credentials
- **Encrypted Storage**: Credentials stored with AES-256-GCM encryption and Argon2 key derivation

### File Watching
- **Automatic Updates**: Real-time detection of file system changes
- **Smart Monitoring**: Health checks and availability monitoring for watched paths
- **Event Processing**: Handles file creation, modification, deletion, and moves
- **Graceful Degradation**: Continues working when some storage units become unavailable

## Architecture

File Atlas is built as a monorepo with two main applications:

```
file-atlas/
├── apps/
│   ├── backend/          # Rust + Tauri backend
│   │   ├── src/
│   │   │   ├── commands/       # Tauri IPC command handlers
│   │   │   ├── connectors/     # Storage adapter implementations
│   │   │   ├── db/             # Database models and queries
│   │   │   ├── indexing/       # File indexing engine
│   │   │   ├── search/         # Search functionality
│   │   │   ├── watcher/        # File system watcher
│   │   │   └── auth/           # Google OAuth authentication
│   │   ├── migrations/         # SQLite schema migrations
│   │   └── Cargo.toml
│   │
│   └── ui/               # React + TypeScript frontend
│       ├── src/
│       │   ├── components/     # UI components
│       │   ├── pages/          # Application pages
│       │   ├── hooks/          # Custom React hooks
│       │   ├── services/       # API service layer
│       │   └── types/          # TypeScript type definitions
│       └── package.json
│
├── Cargo.toml           # Rust workspace configuration
└── package.json         # Root monorepo configuration
```

## Prerequisites

- **Rust**: 1.70 or higher
- **Node.js**: 18 or higher
- **Yarn**: Package manager
- **SQLite**: For the database (bundled with sqlx)
- **Platform-specific dependencies**:
  - **Linux**: webkit2gtk, libappindicator, and other Tauri dependencies
  - **macOS**: Xcode Command Line Tools
  - **Windows**: Microsoft C++ Build Tools

## Installation

1. Clone the repository:
```bash
git clone <repository-url>
cd file-atlas
```

2. Install dependencies:
```bash
yarn install
```

3. Set up environment variables:
```bash
cp .env.example .env
```

4. Run database migrations:
```bash
cd apps/backend
cargo sqlx migrate run
```

## Usage

### Development

Run the application in development mode with hot reload:

```bash
yarn dev
```

This will:
- Start the Tauri backend with hot reload
- Launch the Vite dev server for the frontend
- Open the application window

### Building

Build the application for production:

```bash
yarn build
```

The built application will be available in `apps/backend/target/release/bundle/`.

### Preview

Preview the production build:

```bash
cd apps/ui
yarn preview
```

## How to Use

### Setting Up Storage

1. **Add Local Storage**:
   - Open Settings
   - Click "Add Storage"
   - Select "Local" as the connector type
   - Choose a folder to index
   - (Optional) Add exclusion patterns for paths you want to skip

2. **Connect Google Drive**:
   - Open Settings → Google Accounts
   - Click "Connect Google Account"
   - Complete OAuth flow in your browser
   - Select folders to index from your Google Drive

### Indexing Files

1. Navigate to Storage settings
2. Click "Start Indexing" on any storage unit
3. Monitor indexing progress in real-time
4. Once complete, files are searchable

### Searching Files

1. Use the search bar on the main page
2. Type your query (searches filenames and paths)
3. Apply filters:
   - **Storage**: Filter by specific storage units
   - **Extensions**: Filter by file type (e.g., `.pdf`, `.jpg`)
   - **Size**: Filter by file size range
4. Click on files to open them

### File Watching

1. Enable file watching for local storage units in Settings
2. The application will automatically:
   - Detect new files
   - Update modified files
   - Remove deleted files from the index
3. Monitor watcher status in the Settings panel

## Technology Stack

### Backend
- **Tauri 2.0**: Cross-platform desktop framework
- **Rust**: Systems programming language
- **SQLx**: Async SQL toolkit with compile-time query checking
- **SQLite**: Embedded database with FTS5 full-text search
- **Tokio**: Async runtime
- **Notify**: File system event monitoring
- **Google Drive API**: Drive integration via `drive-v3` and `yup-oauth2`
- **Encryption**: AES-256-GCM with Argon2 for credential storage

### Frontend
- **React 18**: UI library
- **TypeScript**: Type-safe JavaScript
- **Vite**: Build tool and dev server
- **Tailwind CSS**: Utility-first CSS framework
- **Radix UI**: Accessible component primitives
- **TanStack Query**: Data fetching and caching
- **Zustand**: State management
- **Lucide React**: Icon library

### Database Schema
- **storage_units**: Storage sources (local/Google Drive)
- **files**: File metadata and FTS5 index
- **google_accounts**: OAuth credentials (encrypted)
- **watcher_settings**: File watcher configuration

## Development

### Project Structure

```
apps/backend/src/
├── commands/           # Tauri commands exposed to frontend
│   ├── auth.rs        # Google OAuth operations
│   ├── indexing.rs    # File indexing operations
│   ├── search.rs      # Search and file retrieval
│   ├── storage.rs     # Storage unit management
│   └── watcher.rs     # File watcher control
│
├── connectors/        # Storage adapter pattern
│   ├── traits.rs      # StorageConnector trait definition
│   ├── local.rs       # Local filesystem implementation
│   ├── google_drive.rs # Google Drive implementation
│   └── factory.rs     # Connector factory
│
├── db/                # Database layer
│   ├── schema.rs      # Schema initialization
│   ├── models.rs      # Shared data models
│   └── *.rs           # Table-specific queries
│
├── indexing/          # Indexing engine
│   └── engine.rs      # Batch indexing with progress events
│
├── search/            # Search implementation
│   └── fuzzy.rs       # FTS5 search with filters
│
└── watcher/           # File system monitoring
    ├── manager.rs     # WatcherManager coordinator
    ├── processor.rs   # Event processing
    └── availability.rs # Storage availability checks
```

### Running Tests

```bash
cd apps/backend
cargo test
```

### Database Migrations

Create a new migration:

```bash
cd apps/backend
cargo sqlx migrate add <migration_name>
```

Run migrations:

```bash
cargo sqlx migrate run
```

### Adding a New Storage Connector

1. Implement the `StorageConnector` trait in `connectors/`
2. Add connector type to `ConnectorType` enum
3. Update `ConnectorFactory` in `factory.rs`
4. Add any required database fields
5. Implement UI components in `apps/ui/src/components/storage/`

## Version

Current version: **0.1.0**

## License


