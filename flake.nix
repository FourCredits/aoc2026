{
  description = "Advent of Code 2026, written in Rust";

  inputs = {
    nixpkgs.url = "https://channels.nixos.org/nixpkgs-unstable/nixexprs.tar.zst";
    naersk = {
      url = "github:nix-community/naersk";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = inputs: {
    packages = builtins.mapAttrs (
      system: pkgs:
      let
        naersk' = pkgs.callPackage inputs.naersk { };
      in
      {
        default = inputs.self.packages.${system}.aoc2026;
        aoc2026 = naersk'.buildPackage {
          name = "aoc2026";
          src = ./.;
        };
        test = naersk'.buildPackage {
          name = "aoc2026";
          src = ./.;
          mode = "test";
        };
      }
    ) inputs.nixpkgs.legacyPackages;

    checks = builtins.mapAttrs (system: pkgs: {
      outPath = inputs.self.packages.${system}.test;
    }) inputs.nixpkgs.legacyPackages;

    devShells = builtins.mapAttrs (system: pkgs: {
      default = pkgs.mkShell {
        buildInputs = [
          pkgs.cargo
          pkgs.rustc
          pkgs.rustfmt
          pkgs.clippy
          pkgs.rust-analyzer
        ];
        env.RUST_SRC_PATH = "${pkgs.rust.packages.stable.rustPlatform.rustLibSrc}";
      };
    }) inputs.nixpkgs.legacyPackages;
  };
}
