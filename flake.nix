{
  description = "Reactivity lab: comparing backend-to-frontend reactivity patterns on a Tauri + p2panda project app";

  inputs = {
    # Same revs as dash-chat's flake.lock, so both shells share store paths.
    nixpkgs.url = "github:nixos/nixpkgs/7993f34ee47e28a3d607a525aadc6c94b73be728";
    rust-overlay.url = "github:oxalica/rust-overlay/8111d2b45adcbaeaff037f996643f1ac43f944e6";
    rust-overlay.inputs.nixpkgs.follows = "nixpkgs";
  };

  outputs =
    { nixpkgs, rust-overlay, ... }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "aarch64-darwin"
        "x86_64-darwin"
      ];
      forAllSystems =
        f:
        nixpkgs.lib.genAttrs systems (
          system:
          f (
            import nixpkgs {
              inherit system;
              overlays = [ (import rust-overlay) ];
            }
          )
        );
    in
    {
      devShells = forAllSystems (
        pkgs:
        let
          lib = pkgs.lib;
          nodeVersion = lib.versions.major (lib.strings.trim (builtins.readFile ./.node-version));
        in
        {
          default = pkgs.mkShell {
            packages = [
              (pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml)
              pkgs."nodejs_${nodeVersion}"
              pkgs.pnpm
              pkgs.just
              pkgs.pkg-config
              pkgs.perl
            ];
            buildInputs = [
              pkgs.openssl
            ]
            ++ lib.optionals pkgs.stdenv.isLinux (
              with pkgs;
              [
                webkitgtk_4_1
                gtk3
                libsoup_3
                glib
                gdk-pixbuf
                librsvg
                dbus
              ]
            );
            shellHook = lib.optionalString pkgs.stdenv.isLinux ''
              export GIO_EXTRA_MODULES="${pkgs.glib-networking}/lib/gio/modules"
              export XDG_DATA_DIRS="$GSETTINGS_SCHEMAS_PATH''${XDG_DATA_DIRS:+:$XDG_DATA_DIRS}"
            '';
          };
        }
      );
    };
}
