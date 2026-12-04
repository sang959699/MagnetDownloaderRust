# MagnetDownloader (Rust)

A Rust rewrite of the C# [MagnetDownloader](https://github.com/sang959699/MagnetDownloader).
It periodically scans configured RSS feeds, matches item titles against regex
rules, and pushes matching magnet links to aria2 over its JSON-RPC API.

Behaviour is a faithful port of the original:

- Runs every 15 minutes, or immediately when RunImmediately is set (then cleared).
- SearchAll controls whether it scans every feed item or only items newer than LatestSuccessfulRunDt.
- Skips titles already present in DownloadedFile.json.
- Records failed aria2.addUri calls and retries them on later runs.
- Saves LatestSuccessfulRunDt only when at least one RSS URL was reached.

## JSON files

The production Config.json, DownloadedFile.json, FailedDownloadedFile.json, and
VideoRegex.json formats are unchanged. Config.json also supports an optional
PathMapping for deployments where aria2 runs in a container.

Download paths in Config.json are Windows paths, such as
D:\\[HttpSharing]\\Anime. With Windows-native aria2, leave PathMapping out so the
original Windows path is passed through. PathMapping is only needed when aria2
expects a container path.

## Docker Desktop on Windows

This Compose project runs only MagnetDownloader. Run aria2 natively on Windows.
The sample Config.json points to:

~~~text
http://host.docker.internal:6801/jsonrpc
~~~

Docker Desktop resolves host.docker.internal to the Windows host from inside
the MagnetDownloader container. Port 6801 matches the existing IIS upstream
port; the public IIS endpoint can continue using port 6800.

Configure native aria2 to listen on port 6801 and accept the Docker Desktop
connection. Its configuration should include:

~~~ini
enable-rpc=true
rpc-listen-port=6801
rpc-listen-all=true
rpc-secret=YOUR_SECRET
dir=D:\[HttpSharing]\AnimeDL
~~~

Set AriaJsonRpcToken in Config.json to the same secret. Allow the connection to
TCP port 6801 through Windows Firewall if needed. Keep PathMapping absent so
aria2 receives Windows paths rather than container paths.

Only the config directory is mounted into MagnetDownloader; the Windows aria2
process accesses the download directory directly.

If the old Compose-managed aria2 container is still running, stop it first:

~~~powershell
docker stop aria2
~~~

Then rebuild and start MagnetDownloader:

~~~powershell
docker compose up -d --build
~~~

## Building and running locally

~~~bash
cargo build --release
CONFIG_DIR=/path/to/Config ./target/release/magnetdownloader
~~~

The Dockerfile produces a static scratch-based image. CONFIG_DIR defaults to
/app/config in the container.
