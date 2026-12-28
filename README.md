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

## Download and run on Windows

Download `MagnetDownloadRust.exe` from
[Releases](https://github.com/sang959699/MagnetDownloaderRust/releases) and put it
next to your `Config` folder:

~~~text
D:\MagnetDownloader\
├── MagnetDownloadRust.exe
└── Config\
    ├── Config.json
    ├── DownloadedFile.json
    ├── FailedDownloadedFile.json
    └── VideoRegex.json
~~~

Double-click the exe or start it from Task Scheduler. It reads and writes the
`Config` folder next to the exe regardless of the working directory, so it can
be launched from anywhere. On first run it creates the `Config` folder and any
missing JSON files (`Config.json` gets default values). Set `CONFIG_DIR` only
if you want to use a different config folder.

The exe is a self-contained 64-bit Windows build (static C runtime); no
Docker, Rust toolchain, or extra DLLs are needed.

## JSON files

The production Config.json, DownloadedFile.json, FailedDownloadedFile.json, and
VideoRegex.json formats are unchanged. PathMapping is no longer used; a leftover
`PathMapping` key in an old Config.json is ignored.

Download paths in Config.json are Windows paths, such as
`D:\\[HttpSharing]\\Anime`, passed directly to aria2 as the `dir` option. A regex
rule with a `|||` subfolder sends `DownloadPathPrefix` plus that subfolder; a
rule without one sends no `dir`, so aria2 uses the `dir=` from its own config.

Set `AriaJsonRpcUrl` to your aria2 JSON-RPC endpoint. For aria2 running natively
on the same Windows machine:

~~~json
"AriaJsonRpcUrl": "http://127.0.0.1:6801/jsonrpc",
"AriaJsonRpcToken": "<same value as rpc-secret in aria2.conf>"
~~~

If your Config.json came from the Docker setup, change `host.docker.internal`
in `AriaJsonRpcUrl` to `127.0.0.1`. Example aria2 settings on Windows:

~~~ini
enable-rpc=true
rpc-listen-port=6801
rpc-listen-all=true
rpc-secret=YOUR_SECRET
dir=D:\[HttpSharing]\AnimeDL
~~~

Allow TCP port 6801 through Windows Firewall if needed.

## GitHub Actions

Every push to `main` runs the tests, builds the release exe, and publishes a
new [GitHub Release](https://github.com/sang959699/MagnetDownloaderRust/releases)
tagged `v<major>.<minor>.<run_number>` (currently `v0.1.<run_number>`) with
`MagnetDownloadRust.exe` attached. Pull requests run the same tests and build
without publishing a release.

## Building locally

~~~powershell
cargo test --release
cargo build --release
~~~

The output is `target\release\MagnetDownloadRust.exe`. `.cargo/config.toml`
enables the static C runtime for 64-bit MSVC builds. `config.example` contains
sample JSON files.
