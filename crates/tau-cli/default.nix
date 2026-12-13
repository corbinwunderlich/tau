{
  rustPlatform,
  cargo-toml ? fromTOML (builtins.readFile ./Cargo.toml),
  workspace-cargo-toml ? fromTOML (builtins.readFile ../../Cargo.toml),
}: let
  cargoFlags = ["-p" cargo-toml.package.name];
in
  rustPlatform.buildRustPackage {
    pname = cargo-toml.package.name;
    inherit (workspace-cargo-toml.workspace.package) version;

    src = ../../.;

    cargoLock.lockFile = ../../Cargo.lock;

    cargoBuildFlags = cargoFlags;
    cargoTestFlags = cargoFlags;
  }
