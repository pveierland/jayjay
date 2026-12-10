{
  lib,
  stdenv,
  rustPlatform,
  pkg-config,
  fontconfig,
  libxcb,
  libxkbcommon,
  wayland,
  libGL,
  vulkan-loader,
  jayjay-ssh,
}:

let
  workspace = import ./workspace.nix { inherit lib; };
  # gpui dlopens its GPU and Wayland client libraries, so they never appear in the binary's NEEDED entries.
  runtimeLibraries = [
    libGL
    vulkan-loader
    wayland
  ];
  # The app names a Linux remote's helper `<uname -m>-unknown-linux-musl` and looks for it beside the executable.
  sshHelperTarget = "${stdenv.hostPlatform.uname.processor}-unknown-linux-musl";
in
rustPlatform.buildRustPackage {
  pname = "jayjay";
  inherit (workspace) version src cargoLock;

  cargoBuildFlags = [
    "--package"
    "jayjay-gpui"
  ];

  nativeBuildInputs = [ pkg-config ];

  buildInputs = [
    fontconfig
    libxcb
    libxkbcommon
    wayland
  ];

  # The suite needs a jj CLI matching jj-lib and rebuilds gpui with test-support; the flake's gpui-tests check runs it.
  doCheck = false;

  postInstall = ''
    ln -s jayjay-gpui $out/bin/jayjay
    install -Dm755 ${lib.getExe jayjay-ssh} $out/share/jayjay/ssh-helpers/${sshHelperTarget}/jayjay-ssh
    install -Dm644 -t $out/share/applications shell/gpui/linux/dev.hewig.JayJay.desktop
    install -Dm644 -t $out/share/metainfo shell/gpui/linux/dev.hewig.JayJay.metainfo.xml
    install -Dm644 docs/icon.svg $out/share/icons/hicolor/scalable/apps/dev.hewig.JayJay.svg
  '';

  # nixpkgs disables cargo's stripping and keeps symbol tables by default; match the release profile's `strip = "symbols"`.
  stripAllList = [ "bin" ];

  postFixup = ''
    patchelf --add-rpath ${lib.makeLibraryPath runtimeLibraries} $out/bin/jayjay-gpui
  '';

  passthru = { inherit runtimeLibraries; };

  meta = {
    description = "Native desktop client for Jujutsu version control";
    homepage = "https://jayjay.hewig.dev/";
    license = lib.licenses.bsl11;
    mainProgram = "jayjay";
    platforms = lib.platforms.linux;
  };
}
