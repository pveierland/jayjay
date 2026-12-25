{
  description = "JayJay, a native desktop client for Jujutsu version control";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    # Test fixtures need the jj CLI matching the jj-lib version in Cargo.toml; bump this tag with it.
    jj = {
      url = "github:jj-vcs/jj/v0.48.0";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    # The workspace moves to new Rust releases before nixos-unstable packages them.
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      jj,
      rust-overlay,
    }:
    let
      inherit (nixpkgs) lib;
      # The GPUI shell is the Linux client; the macOS app builds with Xcode.
      forAllSystems =
        f:
        lib.genAttrs [ "x86_64-linux" "aarch64-linux" ] (
          system:
          f (
            import nixpkgs {
              inherit system;
              overlays = [ self.overlays.default ];
              # JayJay is BUSL-1.1, which nixpkgs classifies as unfree.
              config.allowUnfreePredicate =
                pkg:
                builtins.elem (lib.getName pkg) [
                  "jayjay"
                  "jayjay-gpui-tests"
                ];
            }
          )
        );
      jujutsuFor =
        pkgs:
        let
          jujutsu = jj.packages.${pkgs.stdenv.hostPlatform.system}.jujutsu;
          jjLib = (lib.importTOML ./Cargo.toml).workspace.dependencies.jj-lib.version;
        in
        assert lib.assertMsg (lib.hasPrefix jjLib jujutsu.version)
          "The jj flake input is ${jujutsu.version} but Cargo.toml pins jj-lib ${jjLib}; update the input's tag.";
        jujutsu;
      rustToolchainFor =
        pkgs: components:
        (rust-overlay.lib.mkRustBin { } pkgs.buildPackages).fromRustupToolchain (
          (lib.importTOML ./rust-toolchain.toml).toolchain
          // {
            profile = "minimal";
            inherit components;
            targets = [ pkgs.stdenv.hostPlatform.rust.rustcTarget ];
          }
        );
      rustPlatformFor =
        pkgs:
        let
          toolchain = rustToolchainFor pkgs [ ];
        in
        pkgs.makeRustPlatform {
          cargo = toolchain;
          rustc = toolchain;
        };
    in
    {
      overlays.default = final: _prev: {
        jayjay = final.callPackage ./dist/nix/package.nix { rustPlatform = rustPlatformFor final; };
        # Remote hosts run the helper, so it must not depend on the Nix store.
        jayjay-ssh = final.pkgsStatic.callPackage ./dist/nix/jayjay-ssh.nix {
          rustPlatform = rustPlatformFor final.pkgsStatic;
        };
      };

      packages = forAllSystems (pkgs: {
        inherit (pkgs) jayjay jayjay-ssh;
        default = pkgs.jayjay;
      });

      checks = forAllSystems (pkgs: {
        inherit (pkgs) jayjay;
        gpui-tests = pkgs.callPackage ./dist/nix/gpui-tests.nix { jujutsu = jujutsuFor pkgs; };
        desktop-metadata =
          pkgs.runCommand "jayjay-desktop-metadata"
            {
              nativeBuildInputs = [
                pkgs.appstream
                pkgs.desktop-file-utils
              ];
            }
            ''
              desktop-file-validate ${./shell/gpui/linux}/dev.hewig.JayJay.desktop
              appstreamcli validate --no-net ${./shell/gpui/linux}/dev.hewig.JayJay.metainfo.xml
              touch $out
            '';
        formatting = pkgs.runCommand "jayjay-nix-formatting" { nativeBuildInputs = [ pkgs.nixfmt ]; } ''
          nixfmt --check ${./flake.nix} ${./dist/nix}/*.nix
          touch $out
        '';
      });

      devShells = forAllSystems (pkgs: {
        default = pkgs.mkShell {
          inputsFrom = [ pkgs.jayjay ];
          packages = [
            (jujutsuFor pkgs)
            (rustToolchainFor pkgs [
              "clippy"
              "rustfmt"
            ])
            pkgs.just
            pkgs.rust-analyzer
          ];
          LD_LIBRARY_PATH = lib.makeLibraryPath pkgs.jayjay.runtimeLibraries;
        };
      });

      formatter = forAllSystems (pkgs: pkgs.nixfmt-tree);
    };
}
