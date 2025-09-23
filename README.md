# tm-asset-manager
> Create re-useable configuration files to sync items and blocks for Trackmania mapping 

## Installation

You need to first install cargo, the rust toolchain manager before installing tm-asset-manager.

Then it's as simple as running this command to install and update.

```bash
cargo install tm_asset_manager
```

## Usage

The `sync` command can be used to fetch and redownload everything present in a yaml file to their respective folders.

```bash
tm_asset_manager sync --config path_to_your_config.yaml
```

Your yaml file might be something like:

```yaml
subdir_name: scenery
tm_path: C:/Users/user/Documents/Trackmania/

blocks:

macroblocks:
  - 12042 # Modular scenery

items:
  - 252 # Custom Waypoints
  - 11077 # Black road light stripes
  - 12050 # Pole covers
```