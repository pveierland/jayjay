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
      "gpui-0.2.2" = "sha256-3FtJA++1yvpAcWgjUrWkRnN/SirfAj66kjQ/iSdrNpQ=";
      "wgpu-30.0.0" = "sha256-OqPeK1cr3OSZgIl+F3GMuXWz31PxFoOO0u4INN9GmgM=";
      "jj-server-common-0.1.0" = "sha256-qiNcsUO8qS790KcaJHWMYTQ9XTlgeu2dmKvTk/bazx4=";
      "compiler-0.0.0" = "sha256-uijAQliGG84ix5D/+P2SmBrzBnRyAaSBnGvB08poMQ8=";
      "oo7-0.6.0" = "sha256-QXblWsnq+graWOSW0iA8pUzpwizDLi/kOSWDdSQVZ/0=";
      "wasm_thread-0.3.3" = "sha256-+lRLCIk0S6Y5ORYjDKsYYHia2FtoSoh+rWkQh7mnPBE=";
      "xim-ctext-0.3.0" = "sha256-pRT4Sz1JU9ros47/7pmIW9kosWOGMOItcnNd+VrvnpE=";
      "zed-font-kit-0.14.1-zed" = "sha256-KXygi0olNQi5yM8eaJVykNDtbPMDjT+cWPBF8UrtXR4=";
      "zed-scap-0.0.8-zed" = "sha256-WVcjceVESUhPKL9z/1y+l/vmtHRJS4EecaMOaVN686o=";
    };
  };
}
