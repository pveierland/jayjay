{
  lib,
  jayjay,
  jujutsu,
  git,
  fontconfig,
  makeFontsConf,
  dejavu_fonts,
}:

jayjay.overrideAttrs {
  pname = "jayjay-gpui-tests";
  src = (import ./workspace.nix { inherit lib; }).testSrc;

  dontCargoBuild = true;
  doCheck = true;
  cargoCheckType = "debug";
  cargoTestFlags = [
    "--package"
    "jayjay-gpui"
  ];
  # Component tests build their fixture repositories with the jj CLI, which runs git for colocated workspaces.
  nativeCheckInputs = [
    jujutsu
    git
  ];
  # The sandbox has no /etc/fonts, so load fontconfig's own aliases that resolve generic families such as monospace.
  FONTCONFIG_FILE = makeFontsConf {
    fontDirectories = [ dejavu_fonts ];
    includes = [ "${fontconfig.out}/etc/fonts/conf.d" ];
  };
  preCheck = ''
    export HOME=$(mktemp -d)
  '';

  # Only the test run matters, so skip installing the app and drop its SSH helper dependency.
  installPhase = ''
    touch $out
  '';
  postInstall = "";
  dontFixup = true;
}
