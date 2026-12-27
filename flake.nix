{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.05";

    flake-parts.url = "github:hercules-ci/flake-parts";

    systems.url = "github:nix-systems/default";

    git-hooks = {
      url = "github:cachix/git-hooks.nix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = {
    flake-parts,
    systems,
    git-hooks,
    ...
  } @ inputs:
    flake-parts.lib.mkFlake {inherit inputs;} {
      imports = [git-hooks.flakeModule];

      systems = import systems;

      perSystem = {
        pkgs,
        config,
        self',
        ...
      }: {
        packages = {
          cli = pkgs.callPackage ./crates/tau-cli/default.nix {};
          lib = pkgs.callPackage ./crates/tau/default.nix {};

          default = self'.packages.cli;
        };

        pre-commit.settings = {
          hooks = {
            alejandra.enable = true;

            deadnix.enable = true;

            statix.enable = true;

            mdformat.enable = true;

            yamlfmt.enable = true;

            taplo.enable = true;

            rustfmt.enable = true;

            clippy = {
              enable = true;

              settings = {
                extraArgs = "--all-targets";
              };
            };

            tests = {
              enable = true;
              entry = "${pkgs.cargo}/bin/cargo test";
              pass_filenames = false;
            };
          };
        };

        devShells.default = pkgs.mkShell {
          packages = with pkgs; [gdb rust-analyzer rust-analyzer-unwrapped rustc cargo cargo-llvm-cov] ++ config.pre-commit.settings.enabledPackages;

          LLVM_COV = "${pkgs.llvm}/bin/llvm-cov";
          LLVM_PROFDATA = "${pkgs.llvm}/bin/llvm-profdata";

          inherit (config.pre-commit) shellHook;
        };
      };
    };
}
