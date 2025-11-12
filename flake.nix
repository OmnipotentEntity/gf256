{
  inputs = {
    flakeUtils.url = "github:numtide/flake-utils";
    rust-overlay.url = "github:oxalica/rust-overlay";
    nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";
  };
  outputs = { self, ... } @ inputs:
    inputs.flakeUtils.lib.eachSystem [ "x86_64-linux" ] (system:
      let
        pkgs = import inputs.nixpkgs {
          inherit system;
          overlays = [ inputs.rust-overlay.overlays.default ];
          config.allowUnfree = true;
        };

      in rec {
        devShells = {
          # The activation script can be used as dev-shell
          default = pkgs.mkShell {
            nativeBuildInputs = with pkgs; [
              rust-bin.stable.latest.default
            ];

            buildInputs = with pkgs; [
            ];

            propagatedBuildInputs = with pkgs; [
            ];
          };
        };

        devShell = devShells.default;
      }
    );
}
