{ pkgs, ... }: {
  languages.rust = {
    enable = true;
    toolchainFile = ./rust-toolchain.toml;
  };

  languages.nix = {
    enable = true;
    lsp.enable = true;
  };

  git-hooks.hooks = {
    rustfmt = {
      enable = true;
      settings.check = true;
    };
    clippy = {
      enable = true;
      files = "\\.(rs|wgsl)$|^(Cargo\\.(toml|lock)|rust-toolchain\\.toml)$";
      settings = {
        extraArgs = "--locked --all-targets";
        denyWarnings = true;
      };
    };
    actionlint.enable = true;
    ci-checks = {
      enable = true;
      name = "Full CI checks";
      entry = "${pkgs.just}/bin/just check";
      stages = [ "manual" ];
      always_run = true;
      pass_filenames = false;
      formatter = false;
    };
  };

  packages = with pkgs; [
    just
    nixfmt
    nodejs
    python3
    typos
    wasm-pack
    wasm-bindgen-cli_0_2_130
  ];
}
