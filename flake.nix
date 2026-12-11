{
  description = "Rust + Cargo dev env";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { self, nixpkgs, rust-overlay }:
    let
      supportedSystems = [
        "x86_64-linux"
        "aarch64-linux"
        "x86_64-darwin"
        "aarch64-darwin"
      ];

      forEachSystem = fn:
        nixpkgs.lib.genAttrs supportedSystems (system:
          fn (import nixpkgs {
            inherit system;
            overlays = [ (import rust-overlay) ];
          }));

      rustToolchain = pkgs:
        pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
    in {

      devShells = forEachSystem (pkgs: {
        default = pkgs.mkShell {
          name = "rust-cargo";
          packages = [
            (rustToolchain pkgs)
          ];
          nativeBuildInputs = [
            pkgs.pkg-config
          ];
          buildInputs = [
            pkgs.openssl
          ];
        };
      });

      formatter = forEachSystem (pkgs: pkgs.nixfmt-rfc-style);

      packages = forEachSystem (pkgs:
        let
          # rootCargoToml = builtins.fromTOML (builtins.readFile ./Cargo.toml);
          eddeCargoToml = builtins.fromTOML (builtins.readFile ./edde/Cargo.toml);

          rustPlatform = pkgs.makeRustPlatform {
            cargo = rustToolchain pkgs;
            rustc = rustToolchain pkgs;
          };
        in {
          default = rustPlatform.buildRustPackage {
            pname = "edde";
            version = eddeCargoToml.package.edde.varsion;

            src = ./.;
            cargoLock.lockFile = ./Cargo.lock;

            doCheck = true;
          };
        });
    };

}
