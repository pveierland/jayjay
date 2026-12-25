{ lib }:

let
  root = ../..;
  source =
    extra:
    lib.fileset.toSource {
      inherit root;
      fileset = lib.fileset.unions (
        [
          (root + "/Cargo.toml")
          (root + "/Cargo.lock")
          (root + "/crates")
          (root + "/shell/gpui")
          (root + "/web/review/wasm")
          (root + "/infra/worker")
          (root + "/assets")
          (root + "/skills/jayjay/SKILL.md")
          (root + "/shell/mac/Resources/HelpFeatures.json")
          (root + "/shell/mac/Resources/ToolbarIcons.xcassets")
          (root + "/docs/icon.svg")
        ]
        ++ extra
      );
    };
in
{
  inherit ((lib.importTOML (root + "/Cargo.toml")).workspace.package) version;

  src = source [ ];

  # Test fixtures stay out of the app's source so editing one does not rebuild the release binary.
  testSrc = source [
    (root + "/tests/fixtures")
    (root + "/docs/apple-touch-icon.png")
    (root + "/docs/imgs/home.png")
  ];

  cargoLock = {
    lockFile = root + "/Cargo.lock";
    # One crate per git source in Cargo.lock; refresh a hash when its source's rev changes.
    outputHashes = {
      "compiler-0.0.0" = "sha256-uijAQliGG84ix5D/+P2SmBrzBnRyAaSBnGvB08poMQ8=";
    };
  };
}
