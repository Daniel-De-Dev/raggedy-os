#!/usr/bin/env bash
set -euo pipefail

# Build bootloader
cargo build -p bootloader --target x86_64-unknown-uefi

# Stage an ESP directory
mkdir -p esp/EFI/BOOT
cp target/x86_64-unknown-uefi/debug/bootloader.efi esp/EFI/BOOT/BOOTX64.EFI

# Run Qemu
qemu-system-x86_64 \
  -drive if=pflash,format=raw,readonly=on,file="$OVMF_CODE" \
  -drive if=pflash,format=raw,readonly=on,file="$OVMF_VARS" \
  -drive format=raw,file=fat:rw:esp \
  -serial stdio \
  -debugcon file:debug.log
