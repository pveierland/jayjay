{
  jayjay,
  jujutsu,
  makeFontsConf,
  dejavu_fonts,
}:

jayjay.overrideAttrs {
  pname = "jayjay-gpui-tests";

  dontCargoBuild = true;
  doCheck = true;
  cargoCheckType = "debug";
  cargoTestFlags = [
    "--package"
    "jayjay-gpui"
  ];
  # Component tests build their fixture repositories with the jj CLI.
  nativeCheckInputs = [ jujutsu ];
  FONTCONFIG_FILE = makeFontsConf { fontDirectories = [ dejavu_fonts ]; };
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
