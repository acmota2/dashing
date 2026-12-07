# Dashing

A lightweight, self-hosted dashboard built with Rust and HTMX, designed for simplicity and speed.

![Homepage](./screenshots/homepage.png)
![Settings page](./screenshots/settings.png)

## Core Concepts

The goal of Dashing is to provide a fast and resource-efficient dashboard without the overhead of modern frontend frameworks. Simplicity is the key, and this is achieved with Rust for the backend and HTMX for the frontend, which results in a simple and fast application.

This approach also minimizes client-side JavaScript, resulting in a tiny payload and a snappy user experience.

## Features

* **Link Management:** A central place to organize and quickly access your most-used links.
* **Live Editing:** The configuration can be edited directly from the frontend, with server-side validation.
* **Server-Rendered UI:** All interactions are handled on the server, keeping the client lightweight.
* **Minimalist Stack:** Built on a robust and memory-safe Rust backend for reliability.
* **Self-Hosted:** Full control over your data and deployment.
* **Custom Backgrounds:** Upload images via Settings (up to 10 MiB); any browser-supported format. The previous image is kept as a fallback.

## Tech Stack

* **Backend:** Rust
    * **Web Framework:** [axum](https://github.com/tokio-rs/axum)
    * **Templating:** [minijinja](https://docs.rs/minijinja/latest/minijinja/)
    * **Serialization:** [serde](https://serde.rs/)
* **Frontend:** [HTMX](https://htmx.org/)
* **Data Persistence:** Configuration and background images are stored as files under `/var/lib/dashing`.

## Getting Started

### Prerequisites

* Rust toolchain (latest stable recommended)
* Git
* Optional: `bacon`, `nix`, `docker`

### Installation & Running

1.  **Clone the repository:**
    ```sh
    git clone https://github.com/acmota2/dashing.git
    cd dashing
    ```

2.  **Set up your configuration:**
    Since `config.json` is gitignored, copy the example:
    ```sh
    cp config.example.json config.json
    ```

3.  **Run the application:**
    ```sh
    CONFIG_PATH=./config.json cargo run
    ```

By default, the application should now be accessible at `http://localhost:8080`.

## Development

For a fast development workflow with live reloading, use `bacon`.

1.  **Setup your environment:**
    ```sh
    direnv allow        # or: nix develop
    cp config.example.json config.json
    ```

2.  **Run with live reloading:**
    ```sh
    CONFIG_PATH=./config.json bacon run
    ```

This will watch your project for changes and automatically recompile and restart the server.

## Configuration

Dashing uses a JSON configuration file. You can use [`config.example.json`](./config.example.json) as a template.

### Example
```json
{
  "server_name": "Home",
  "links": [
    {
      "name": "Dashing",
      "link": "https://github.com/acmota2/dashing",
      "icon": "/assets/dashing.svg"
    },
    {
      "name": "YouTube",
      "link": "https://youtube.com",
      "icon": "https://cdn.jsdelivr.net/gh/homarr-labs/dashboard-icons/svg/youtube.svg"
    }
  ],
  "sections": [
    {
      "name": "Management",
      "utils": [
        {
          "name": "Proxmox",
          "link": "https://pve.example.com",
          "icon": "https://cdn.jsdelivr.net/gh/homarr-labs/dashboard-icons/svg/proxmox.svg"
        }
      ]
    }
  ]
}
```

### Details
* **Icons:** The `icon` field is optional. If provided, the path can be a local asset (e.g., `/assets/dashing.svg`) or a remote URL. If an icon fails to load, it will automatically fall back to `/assets/fallback-icon.svg`.
* **Environment Variables:**
    * `CONFIG_PATH`: Path to the configuration file. Default: `/var/lib/dashing/config.json`.
    * `ASSETS_PATH`: Path to the assets directory. Default: `./assets`.
* **Network:** The server listens on port `8080`.

## Data & Backgrounds

Data is stored in `/var/lib/dashing/`:
* `config.json`: Application configuration.
* `background`: The currently active background image.
* `background.bak`: The previous background image (fallback).

**Background Uploads:**
* Maximum size: 10 MiB.
* Supported formats: Any image format supported by your browser.
* Cache-busting: The background URL is automatically appended with a timestamp-based token whenever the file changes.

## Docker

You can run Dashing using Docker.

1.  **Build the image:**
    ```sh
    docker build -t dashing .
    ```

2.  **Run the container:**
    ```sh
    mkdir -p data
    cp config.example.json data/config.json
    docker run -d -p 8080:8080 -v "$PWD/data:/var/lib/dashing" dashing
    ```

## Security

Dashing does not have built-in authentication. It is recommended to expose it only on a trusted local network or behind an authenticating reverse proxy.

## Roadmap

The core feature set is complete. Future work will focus on enhancements:

* [ ] **Dashboard Widgets:** Integrate configurable widgets for displaying real-time information (e.g., system stats, weather, API data).
* [ ] **Reactive Theming:** Introduce themes that adapt based on the user's background image.

## License

This project is licensed under the MIT License.
