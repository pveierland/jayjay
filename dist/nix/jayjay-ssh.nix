{
  lib,
  rustPlatform,
}:

let
  workspace = import ./workspace.nix { inherit lib; };
in
rustPlatform.buildRustPackage {
  pname = "jayjay-ssh";
  inherit (workspace) version src cargoLock;

  cargoBuildFlags = [
    "--package"
    "jayjay-core"
    "--bin"
    "jayjay-ssh"
  ];

  # The workspace suite runs in CI; this derivation only produces the helper binary.
  doCheck = false;

  # nixpkgs disables cargo's stripping and keeps symbol tables by default; match the release profile's `strip = "symbols"`.
  stripAllList = [ "bin" ];

  meta = {
    description = "Remote repository helper that JayJay deploys over SSH";
    homepage = "https://jayjay.hewig.dev/";
    license = lib.licenses.asl20;
    mainProgram = "jayjay-ssh";
    platforms = lib.platforms.linux;
  };
}
