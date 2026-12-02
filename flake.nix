{
  description = "Infinity Ultra Imperial (RT8801A) cross-platform BLE controller & Leptos web app";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  };

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" "aarch64-darwin" "x86_64-darwin" ];
      forAllSystems = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
    in
    {
      packages = forAllSystems (pkgs:
        let
          lib = pkgs.lib;
          src = lib.fileset.toSource {
            root = ./.;
            fileset = lib.fileset.unions [
              ./Cargo.toml
              ./Cargo.lock
              ./crates
              ./packaging
              ./scripts
            ];
          };

          cargoDeps = pkgs.rustPlatform.importCargoLock { lockFile = ./Cargo.lock; };
          persistentCargo = name: cargoArgs: ''
            runHook preBuild
            workDir=$TMPDIR/cargo-nix
            if [ -w /var/tmp/cargo-nix ]; then
              workDir=/var/tmp/cargo-nix/${name}
            fi
            # The store vendor copy only changes with Cargo.lock; the per-build
            # copy gets new mtimes, which would rebuild every dependency.
            # A fixed path for the vendored crates (a symlink, set under the lock
            # below): cargo fingerprints each dependency by its path, so a new
            # vendor folder in the store (any Cargo.lock change) rebuilt them all.
            sed -i "s|^directory = .*|directory = \"$workDir/vendor\"|" "$NIX_BUILD_TOP/.cargo/config.toml"
            (
              # Writable by everyone: each build may run as a different nixbld
              # user. Kept to this subshell so the outputs get normal modes.
              umask 000
              mkdir -p "$workDir/src" "$workDir/target"
              touch "$workDir"
              # One build at a time in this directory: devloop's builds of the
              # working tree (home-services devloop/nix-dev-build) run these
              # same steps, and two syncs into src/ would mix their files.
              exec {lock}>>"$workDir/.lock"
              flock "$lock"
              ln -sfn ${cargoDeps} "$workDir/vendor.new" && mv -fT "$workDir/vendor.new" "$workDir/vendor"
              # Nix seeds GCC with the output's hash (-frandom-seed), which
              # differs per commit and in devloop's builds; bindgen reruns on
              # any change to its clang flags, and everything above it with
              # it. A fixed seed keeps builds deterministic and reusable.
              for v in $(env | sed -n 's/^\([A-Za-z_][A-Za-z0-9_]*\)=.*-frandom-seed=.*/\1/p'); do
                case ''${!v} in *-frandom-seed=*)
                  export "$v=$(sed 's/-frandom-seed=[^ ]*/-frandom-seed=${name}/g' <<<"''${!v}")" ;;
                esac
              done
              # Only rewrite files whose content changed (cargo checks mtimes).
              rsync -rc --no-times --no-perms --chmod=a+rwX --delete ./ "$workDir/src/"
              # mold links several times faster than the default linker.
              # (Not for the web app: wasm has its own linker.)
              case "${cargoArgs}" in *wasm32*) ;; *)
                export RUSTFLAGS="''${RUSTFLAGS:-} -C link-arg=-fuse-ld=mold" ;;
              esac
              # The linker wrapper rejects output paths outside the build dir.
              export NIX_ENFORCE_PURITY=0
              cd "$workDir/src"
              # cxx-qt copies its QML exports with fs::copy, which also
              # chmods the destination: that fails on a file left by another
              # nixbld user. The exports are regenerated every build anyway.
              rm -rf "$workDir/target/cxxqt"
              # Build scripts that copy files out of the read-only store
              # (fs::copy keeps the mode): libsqlite3-sys its bindings,
              # libssh2-sys and lzfse-sys their headers. A copy left by
              # another nixbld user is read-only to this one and the script
              # panics (lzfse.h, 2026-11-25). Any build-script run whose out/
              # holds a file this user can't write goes, fingerprint
              # included: with only out/ removed cargo still thinks the
              # script ran and the crate then fails to find its outputs.
              for d in "$workDir"/target/*/build/*; do
                [ -d "$d/out" ] || continue
                if [ -n "$(find "$d/out" -type f ! -writable -print -quit 2>/dev/null)" ]; then
                  rm -rf "$d" "$(dirname "$(dirname "$d")")/.fingerprint/$(basename "$d")"
                  continue
                fi
              done
              # fs::copy also chmods its destination, which only the owner
              # may: a writable file another nixbld user left in a build
              # script's out/ still fails (tree-sitter's stdlib-symbols.txt,
              # 2026-11-30). Copy such files over themselves (mode and times
              # kept) so this user owns them; cheaper than rerunning scripts.
              find "$workDir"/target -path '*/build/*/out/*' -type f ! -user "$(id -u)" -print0 2>/dev/null |
                while IFS= read -r -d "" f; do
                  cp -p "$f" "$f.own" 2>/dev/null && mv -f "$f.own" "$f" || rm -f "$f.own"
                done
              # A build script that copies a read-only file out of the store
              # (libsqlite3-sys's bindgen.rs) leaves a read-only copy, and its next
              # run can't copy over it: make such files writable first.
              find "$workDir"/target -path '*/build/*/out/*' -type f -user "$(id -u)" ! -perm -u+w \
                -exec chmod a+rwX {} + 2>/dev/null || true
              # The dev profile for incremental builds, but optimized as for
              # everyday use (it's the installed app): -O3, no debug info, no
              # debug assertions or overflow checks, whatever Cargo.toml's
              # dev profile says (it's for quick test builds).
              CARGO_PROFILE_DEV_OPT_LEVEL=3 CARGO_PROFILE_DEV_DEBUG=false \
              CARGO_PROFILE_DEV_DEBUG_ASSERTIONS=false CARGO_PROFILE_DEV_OVERFLOW_CHECKS=false \
              CARGO_HOME="$NIX_BUILD_TOP/.cargo" CARGO_TARGET_DIR="$workDir/target" \
                cargo build ${cargoArgs} --offline --locked -j "$NIX_BUILD_CORES"
              find "$workDir/target" -mindepth 1 -user "$(id -u)" ! -perm -o+w -exec chmod a+rwX {} + 2>/dev/null || true
            )
            ln -sfn "$workDir/target" target
            runHook postBuild
          '';
          # wasm-bindgen-cli at the version Cargo.lock's wasm-bindgen is (they must
          # match; the system's nixpkgs has an older one).
          wasmBindgenCli = pkgs.buildWasmBindgenCli rec {
            src = pkgs.fetchCrate { pname = "wasm-bindgen-cli"; version = "0.2.130"; hash = "sha256-9Og1O/6/VC3sc5hBjoIWBErmLW2UHGMsTQO+6+m/dng="; };
            cargoDeps = pkgs.rustPlatform.fetchCargoVendor { inherit src; inherit (src) pname version; hash = "sha256-j81sUf1m5yXU4FJfGj7GV+hdqVCV8mRmNb0QIsMCjqw="; };
          };
          web = pkgs.rustPlatform.buildRustPackage {
            pname = "imperial-web";
            version = "0.1.0";
            inherit src;
            inherit cargoDeps;
            nativeBuildInputs = [ wasmBindgenCli pkgs.lld pkgs.rsync pkgs.flock ];
            # As scripts/build-web.sh --release, in a persistent build folder
            # (devloop runs these same steps on the working tree).
            buildPhase = persistentCargo "imperial-chair-web" "--profile release --target wasm32-unknown-unknown -p imperial-web";
            installPhase = ''
              runHook preInstall
              mkdir -p "$out"
              wasm-bindgen --target web --no-typescript --out-name imperial_web --out-dir "$out" target/wasm32-unknown-unknown/release/imperial-web.wasm
              cp crates/web/index.html crates/web/style.css crates/web/manifest.json packaging/imperial.svg packaging/apple-touch-icon.png packaging/icon-192.png packaging/icon-512.png "$out/"
              hash=$(sha256sum "$out/imperial_web_bg.wasm" "$out/imperial_web.js" "$out/style.css" | sha256sum | cut -c1-12)
              sed -i "s/__BUILD_HASH__/$hash/g" "$out/index.html"
              runHook postInstall
            '';
            doCheck = false;
          };

          server = pkgs.rustPlatform.buildRustPackage {
            pname = "imperial-server";
            version = "0.1.0";
            inherit src;
            inherit cargoDeps;
            nativeBuildInputs = [ pkgs.pkg-config pkgs.rsync pkgs.mold pkgs.flock ];
            # The dev profile, optimized (persistentCargo); devloop runs these
            # same steps on the working tree, so this compiles nothing new.
            buildPhase = persistentCargo "imperial-chair" "--profile dev -p imperial-server";
            installPhase = ''
              runHook preInstall
              install -Dm755 target/debug/imperial-server $out/bin/imperial-server
              runHook postInstall
            '';
            buildInputs = lib.optionals pkgs.stdenv.hostPlatform.isLinux [ pkgs.dbus ];
            doCheck = false;
            postInstall = ''
              mkdir -p $out/share/imperial-chair
              ln -s ${web} $out/share/imperial-chair/web
              install -Dm644 packaging/imperial.svg $out/share/icons/hicolor/scalable/apps/imperial.svg
            '';
            meta = {
              description = "Warranty-safe BLE controller and custom routine sequencer for Infinity Ultra Imperial (RT8801A)";
              license = lib.licenses.mit;
              mainProgram = "imperial-server";
            };
          };

          # Command-line measurements on the chair (unattended recordings of the built-in
          # programs); drives the server like the web app does.
          probe = pkgs.rustPlatform.buildRustPackage {
            pname = "imperial-probe";
            version = "0.1.0";
            inherit src;
            inherit cargoDeps;
            nativeBuildInputs = [ pkgs.pkg-config pkgs.rsync pkgs.mold pkgs.flock ];
            buildPhase = persistentCargo "imperial-chair" "--profile dev -p imperial-probe";
            installPhase = ''
              runHook preInstall
              install -Dm755 target/debug/imperial-probe $out/bin/imperial-probe
              runHook postInstall
            '';
            doCheck = false;
            meta = {
              description = "Measurements on the Infinity Ultra Imperial, driven through imperial-server";
              license = lib.licenses.mit;
              mainProgram = "imperial-probe";
            };
          };

          docker = pkgs.dockerTools.buildLayeredImage {
            name = "imperial";
            tag = "latest";
            contents = [ pkgs.cacert pkgs.tzdata ];
            extraCommands = "mkdir -p data tmp && chmod 1777 tmp";
            config = {
              Entrypoint = [ "${pkgs.tini}/bin/tini" "--" ];
              Cmd = [ "${server}/bin/imperial-server" ];
              Env = [
                "IMPERIAL_BIND=0.0.0.0"
                "IMPERIAL_PORT=8792"
                "IMPERIAL_WEB_DIR=${web}"
                "IMPERIAL_DATA_DIR=/data"
                "IMPERIAL_READ_ONLY=true"
                "DBUS_SYSTEM_BUS_ADDRESS=unix:path=/run/dbus/system_bus_socket"
                "SSL_CERT_FILE=${pkgs.cacert}/etc/ssl/certs/ca-bundle.crt"
                "TZDIR=${pkgs.tzdata}/share/zoneinfo"
                "HOME=/tmp"
              ];
              ExposedPorts."8792/tcp" = { };
              Volumes."/data" = { };
            };
          };
        in
        {
          inherit web server docker probe;
          default = server;
        });

      devShells = forAllSystems (pkgs: {
        default = pkgs.mkShell {
          nativeBuildInputs = with pkgs; [
            pkg-config
            wasm-bindgen-cli
            lld
          ];
          buildInputs = with pkgs; pkgs.lib.optionals pkgs.stdenv.hostPlatform.isLinux [
            dbus
          ];
        };
      });
    };
}
