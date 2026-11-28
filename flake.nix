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

          web = pkgs.rustPlatform.buildRustPackage {
            pname = "imperial-web";
            version = "0.1.0";
            inherit src;
            cargoLock.lockFile = ./Cargo.lock;
            nativeBuildInputs = [ pkgs.wasm-bindgen-cli pkgs.lld ];
            buildPhase = ''
              runHook preBuild
              CARGO_OFFLINE=1 bash scripts/build-web.sh "$out" --release
              runHook postBuild
            '';
            installPhase = "runHook preInstall; runHook postInstall";
            doCheck = false;
          };

          server = pkgs.rustPlatform.buildRustPackage {
            pname = "imperial-server";
            version = "0.1.0";
            inherit src;
            cargoLock.lockFile = ./Cargo.lock;
            cargoBuildFlags = [ "-p" "imperial-server" ];
            nativeBuildInputs = [ pkgs.pkg-config ];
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
          inherit web server docker;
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
