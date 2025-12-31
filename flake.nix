{
  description = "Rust x86_64 UEFI OS";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    treefmt-nix = {
      url = "github:numtide/treefmt-nix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      nixpkgs,
      fenix,
      treefmt-nix,
      ...
    }:
    let
      systems = [ "x86_64-linux" ];
      forAllSystems = nixpkgs.lib.genAttrs systems;
    in
    {
      devShells = forAllSystems (
        system:
        let
          pkgs = import nixpkgs { inherit system; };
          fenixLib = fenix.packages.${system};
          rustToolchain = fenixLib.combine [
            fenixLib.latest.rust-src
            fenixLib.latest.toolchain
          ];
        in
        {
          default = pkgs.mkShell {
            packages = with pkgs; [
              qemu
              OVMF
              rustToolchain
            ];

            shellHook = ''
              export OVMF_CODE="${pkgs.OVMF.fd}/FV/OVMF_CODE.fd"
              export OVMF_VARS="${pkgs.OVMF.fd}/FV/OVMF_VARS.fd"
            '';
          };
        }
      );

      formatter = forAllSystems (
        system:
        let
          pkgs = import nixpkgs { inherit system; };
        in
        (treefmt-nix.lib.evalModule pkgs {
          projectRootFile = "flake.nix";
          programs = {
            # Nix
            nixfmt = {
              enable = true;
              includes = [
                "*.nix"
              ];
            };

            # Markdown
            mdformat = {
              enable = true;
              includes = [ "*.md" ];

              settings = {
                wrap = 80;
              };
            };

            # Shell / Bash
            shfmt = {
              enable = true;
              indent_size = 2;
            };

            # Rust
            rustfmt = {
              enable = true;
              package = fenix.packages.${system}.latest.rustfmt;
            };

            # Spelling
            typos.enable = true;
          };
        }).config.build.wrapper
      );
    };
}
