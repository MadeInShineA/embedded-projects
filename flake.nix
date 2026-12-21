{
  description = "Nix shells for rust-embedded projects";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";

    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    esp-rs-nix = {
      url = "github:leighleighleigh/esp-rs-nix";
      flake = false;
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
      rust-overlay,
      esp-rs-nix,
    }:

    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [ rust-overlay.overlays.default ];
        };

        rustExtensions = [
          "rust-src"
          "llvm-tools"
          "rustfmt"
          "clippy"
          "rust-analyzer"
        ];

        hostRust = pkgs.rust-bin.stable.latest.default.override {
          extensions = rustExtensions;
        };

        microbitRust = pkgs.rust-bin.stable.latest.default.override {
          targets = [ "thumbv7em-none-eabihf" ];
          extensions = rustExtensions;
        };

        espRust = pkgs.callPackage "${esp-rs-nix}/package.nix" { };
      in
      {
        devShells = {
          default = pkgs.mkShell {
            packages = with pkgs; [
              hostRust
              pkg-config
              SDL2
            ];
          };

          micro-bit = pkgs.mkShell {
            packages = with pkgs; [
              microbitRust

              gdb
              cargo-binutils
              probe-rs-tools
              minicom
            ];
          };

          esp32-s3-epaper = pkgs.mkShell {
            packages = with pkgs; [
              espRust
              rust-analyzer
              rustup
              espflash
              probe-rs-tools
              pkg-config
              stdenv.cc
            ];

          };
        };
      }
    );
}
