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
    rustfmt.enable = true;
    clippy.enable = true;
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
