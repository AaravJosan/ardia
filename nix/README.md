# Ardia on NixOS

On x86_64 Linux with flakes enabled, try the latest packaged stable release:

```sh
nix run github:ardia-browser/ardia
nix build github:ardia-browser/ardia#ardia
./result/bin/ardia-cli --version
```

From a checkout, use `nix run .` or `nix build .`. The package uses the official
Linux tarball, including the GPUI host, Chromium, uBlock Origin and CLI.
Building it does not compile Chromium or require a checkout of the engine.

## Install with a flake

Add this input alongside your existing nixpkgs input:

```nix
inputs.ardia = {
  url = "github:ardia-browser/ardia";
  inputs.nixpkgs.follows = "nixpkgs";
};
```

Bind `ardia` in your outputs function, e.g. `outputs = { nixpkgs, ardia, ... }: ...`.
Add one of these inline modules to the corresponding `modules` list there.

For NixOS:

```nix
({ pkgs, ... }: {
  environment.systemPackages = [ ardia.packages.${pkgs.stdenv.hostPlatform.system}.default ];
})
```

For Home Manager:

```nix
({ pkgs, ... }: {
  home.packages = [ ardia.packages.${pkgs.stdenv.hostPlatform.system}.default ];
})
```

Rebuild your configuration. Ardia registers as a handler for HTML and HTTP(S).
It leaves your default browser unchanged.

## Runtime

- Run `ardia` to open the browser. The launcher selects Wayland in a Wayland
  session. Use `ardia --ozone-platform=x11` for X11 or XWayland after quitting Ardia.
- Chromium uses the unprivileged user namespace sandbox. The launcher refuses
  to start when it cannot set up a sandbox. No setuid helper is installed.
- GPUI requires a Vulkan driver. On NixOS enable `hardware.graphics.enable`
  and install the appropriate drivers for your GPU. VA-API support depends
  on the driver, codec and Chromium. Check the driver with `vainfo`.
- Run a Secret Service provider such as GNOME Keyring in your desktop session
  and unlock it before using the browser.
- Use `ardia-cli --help` or `ardia tabs`. Commands that control the browser
  require a running instance with CLI control enabled. Use `ardia plugins list`
  to inspect plugins. Plugins that ship their own native binaries may need
  separate Nix packaging.

## Updates and checks

The flake tracks stable releases only. Ardia may announce a release before
the [pin](release.json) advances. Choosing Nightly in Settings lets Ardia
check for nightly releases, but the flake still installs stable builds.
Nix manages the read-only browser and CLI together, so you can ignore any
suggestion to download a Linux installer.

- For NixOS or Home Manager, run `nix flake update ardia` in your configuration
  directory, using your input name if it differs. Rebuild your configuration.
  To roll back, revert the lock change and rebuild.
- If you use `nix run github:ardia-browser/ardia`, quit Ardia and run
  `nix run --refresh github:ardia-browser/ardia` to fetch the latest package.

For maintainers, the post-publish command
`.agents/skills/release/scripts/site-version.mjs <version>` updates
`nix/release.json` from the published Linux x64 tarball's SHA-256.
Nightlies and releases without that tarball leave the pin unchanged.
Run `nix flake check`, then launch with a fresh profile to check the native UI:

```sh
profile=$(mktemp -d)
ARDIA_DATA_DIR="$profile" nix run . -- --user-data-dir="$profile/Chromium"
```
