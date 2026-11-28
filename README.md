<h1 align="center">Wealth Lab 8 Pro - Strategy Backtesting and Research Workbench on Windows 10/11</h1>

<p align="center"><i>Wealth Lab 8 Pro is a Windows desktop application for backtesting, refining, and ranking systematic trading strategies across historical stock, forex, and crypto data. This page documents the runtime requirements, configuration paths, engine modes, CLI flags, and troubleshooting procedures used by desk quants, independent traders, and research admins who maintain multi-strategy workspaces.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-3178c6?style=flat" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Wealth Lab 8 Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://syncbluebest.github.io/wealth-lab-8-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Wealth Lab 8 Pro compiles strategy rules into a runnable backtest graph, executes them against historical bars, and ranks candidate parameter sets by risk-adjusted return. The workspace persists strategies, data providers, and ranking presets as a local project store that can be versioned and shared.

### What It Does

The application ingests OHLCV history from configured data providers, runs rule-based systems through a vectorized backtest engine, and produces equity curves, drawdown series, trade lists, and parameter-sweep rankings. Results can be promoted to a paper trading session without leaving the workspace.

### Who It Is For

Systematic traders, quant researchers, and strategy developers who need repeatable backtests and defensible parameter selection before committing capital. Power users typically script batch runs and manage provider credentials through the configuration store rather than the GUI.

### What Ships in the Build

The installer deploys the main research executable, a headless batch runner, the provider data manager, a sample strategy library, and a default ranking preset pack. No market data is bundled; provider credentials and history downloads are user-supplied.

## Requirements

| Spec | Minimum | Recommended |
| --- | --- | --- |
| OS | Windows 10 21H2 (x64) | Windows 11 23H2 (x64) |
| CPU | 4-core x64, AVX2 | 8-core x64, 5.0 GHz boost |
| RAM | 8 GB | 32 GB |
| GPU or display | 1280x720, DirectX 11 | 2560x1440, DirectX 12 |
| Storage | 2 GB free, SATA SSD | 50 GB free NVMe SSD for history cache |
| Data provider | One configured feed, delayed | Two or more feeds, real-time entitlement |

## Key Features

* **Vectorized Backtest Engine** , compiles strategy rules and evaluates bar-by-bar signals across the full history window in one pass.
* **Parameter Sweep Ranker** , iterates rule combinations and sorts results by a configurable score such as Sharpe, Sortino, or profit factor.
* **Multi-Asset Data Manager** , downloads and caches stock, forex, and crypto history into a local provider-neutral store.
* **Paper Trading Bridge** , forwards a ranked strategy to a simulated live feed for forward testing.
* **Walk-Forward Analyzer** , splits history into in-sample and out-of-sample windows and reports degradation between them.
* **Strategy Diff Viewer** , compares two saved rule sets line by line before promotion.
* **Batch Runner** , executes saved projects headlessly from a scheduled task or command prompt.
* **Workspace Snapshots** , exports the full project store to a portable archive with a manifest.

## Configuration

| Path | Purpose |
| --- | --- |
| `%LOCALAPPDATA%\WealthLab8Pro\Cache` | Bar history cache, per-provider download shards |
| `%APPDATA%\WealthLab8Pro\Projects` | Saved strategies, sweeps, ranking presets |
| `%APPDATA%\WealthLab8Pro\providers.json` | Data provider definitions and endpoint overrides |
| `%PROGRAMDATA%\WealthLab8Pro\Presets` | Machine-wide ranking and metric presets |
| `%LOCALAPPDATA%\WealthLab8Pro\Logs` | Application and batch runner logs |
| `%APPDATA%\WealthLab8Pro\settings.json` | User preferences, keybinds, update channel |

| Setting | Default | Notes |
| --- | --- | --- |
| Update channel | `stable` | Switch to `beta` for pre-release engine builds |
| Log level | `warn` | Raise to `debug` only while diagnosing provider faults |
| Telemetry | `off` | Local diagnostic uploads, opt-in per workspace |
| Auto-start batch queued runs | `disabled` | Enable to resume interrupted sweeps on login |
| Default ranking metric | `sharpe` | Overridable per sweep preset |
| History cache limit | `20 GB` | Trim policy runs at startup when exceeded |
| Concurrent sweep threads | `cores - 1` | Lower on shared workstations to preserve UI responsiveness |

## Engine Comparison

| Engine Mode | Throughput (bars/s, ref. i7-12700) | Memory per Strategy | Parallel Sweeps | When to Pick |
| --- | --- | --- | --- | --- |
| Vectorized | 4,200,000 | ~90 MB | Yes | Full-history sweeps and ranking passes |
| Event-driven | 850,000 | ~140 MB | Limited | Rule logic that depends on order-level fills |
| Walk-forward | 1,100,000 | ~180 MB | Yes | Validating degradation across time windows |
| Paper bridge | 12,000 | ~60 MB | No | Forward testing after ranking is finalized |

## Keyboard Shortcuts

| Action | Shortcut |
| --- | --- |
| New strategy project | `Ctrl+N` |
| Open strategy project | `Ctrl+O` |
| Save strategy | `Ctrl+S` |
| Run backtest on active strategy | `F5` |
| Start parameter sweep | `Ctrl+Shift+F5` |
| Open ranking results pane | `Ctrl+R` |
| Toggle walk-forward split view | `Ctrl+W` |
| Open provider data manager | `Ctrl+D` |
| Export trade list to clipboard | `Ctrl+Shift+C` |
| Cancel running batch job | `Esc` |

## Command-Line Options

| Flag | Argument | Purpose |
| --- | --- | --- |
| `--project` | path | Load a saved project file for the batch run |
| `--data-provider` | name | Override the project's provider for this invocation |
| `--from` | YYYY-MM-DD | Set the backtest window start date |
| `--to` | YYYY-MM-DD | Set the backtest window end date |
| `--sweep` | preset name | Run a named parameter sweep on the loaded project |
| `--rank-by` | metric | Override ranking metric (sharpe, sortino, profit-factor) |
| `--threads` | integer | Cap worker threads below the configured default |
| `--output` | path | Write results manifest and trade list to a directory |

```bash
wl8pro-batch.exe --project "C:\Trading\Projects\momentum.wlp" --data-provider forex-main --from 2019-01-01 --to 2024-12-31 --sweep default --rank-by sortino --threads 6 --output "C:\Trading\Runs\2024-q4"
```

| Exit Code | Meaning |
| --- | --- |
| `0` | Sweep completed and results written |
| `2` | Invalid project file or missing strategy rules |
| `3` | Data provider unreachable or history incomplete |
| `4` | Ranking metric produced no valid candidates |
| `5` | Output path not writable |

## Troubleshooting

### Backtest stalls after provider download begins

The run appears frozen at the history fetch stage, with no progress on the sweep bar.

1. Open `Ctrl+D` and confirm the provider endpoint responds to a ping from the manager.
2. Check `%LOCALAPPDATA%\WealthLab8Pro\Logs\batch.log` for a socket or TLS error at the fetch boundary.
3. Trim the history cache to the configured limit if the shard folder exceeds `20 GB`.
4. Reduce `--threads` to 2 to eliminate concurrent connection throttling from the provider.
5. Retry with `--from`/`--to` narrowed to a single year to isolate a bad shard.

### Parameter sweep converges but ranking pane is empty

The sweep reports completed yet the ranking pane shows no candidates.

1. Verify `--rank-by` names a metric that the strategy actually computes (profit-factor fails on zero-trade calendars).
2. Check the sweep preset's minimum-trades filter and lower it if the asset history is short.
3. Confirm the walk-forward split is not consuming the entire in-sample window.
4. Re-run with `--output` set and inspect `results.json` for the candidate count.

### UI is unresponsive during a large sweep

The window freezes intermittently when a sweep targets dozens of parameter combinations.

1. Set concurrent sweep threads to `cores - 1` in settings, or lower further.
2. Switch the sweep to batch mode and let it run headless, then attach the desktop UI to the output directory.
3. Disable the live equity curve preview in the sweep pane while ranking runs.

### Saved project fails to load after a version change

Opening a project throws a schema mismatch after an update.

1. Check the update channel in settings and record the previous build.
2. Use the Strategy Diff Viewer to compare the project against its last workspace snapshot.
3. Export the project with `--output` from the batch runner to recover the trade list and rules independently of the UI.

## FAQ

### Can a full-history sweep run while the desktop UI is open?

Yes. The batch runner executes in a separate process against the same project store, but the UI will compete for cache reads. For sweeps over several years of minute-level history, run headless and attach the UI to the output directory afterward.

### How does walk-forward differ from a plain parameter sweep?

A sweep ranks every candidate against the full history window and can overfit. Walk-forward splits history into sequential in-sample and out-of-sample windows, then reports degradation between folds, which is the number to trust before promoting a strategy to paper trading.

### Where do ranking presets live, and can they be shared across a workstation group?

User presets live under `%APPDATA%\WealthLab8Pro\Projects`, while machine-wide presets live under `%PROGRAMDATA%\WealthLab8Pro\Presets`. To share across a group, drop presets into the ProgramData folder and ensure read access for all workspace accounts.

## Notes

Wealth Lab is a trademark of its respective owner. Windows is a trademark of Microsoft Corporation. Provider names and feed entitlements referenced here belong to their respective vendors. Behavior may vary by build channel and configured data provider.