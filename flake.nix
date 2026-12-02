{
  description = "Advent of Code 2026, written in Rust";

  inputs = {
    nixpkgs.url = "https://channels.nixos.org/nixpkgs-unstable/nixexprs.tar.zst";
    flake-utils.url = "github:numtide/flake-utils";
    naersk = {
      url = "github:nix-community/naersk";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    inputs:
    inputs.flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = inputs.nixpkgs.legacyPackages.${system};
        naersk = pkgs.callPackage inputs.naersk { };
        project = {
          name = "aoc2026";
          src = ./.;
        };
      in
      rec {
        packages = rec {
          default = aoc2026;
          aoc2026 = naersk.buildPackage project;
          test = naersk.buildPackage (project // { mode = "test"; });
        };

        checks.outPath = packages.${system}.test;

        devShells.default = pkgs.mkShell {
          buildInputs = [
            pkgs.cargo
            pkgs.rustc
            pkgs.rustfmt
            pkgs.clippy
            pkgs.rust-analyzer
          ];
        };
      }
    );
}
