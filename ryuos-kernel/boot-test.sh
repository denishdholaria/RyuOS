#!/bin/bash
# RyuOS Boot Test Script
# Run this from: /mnt/c/Users/Jobs/Documents/RyuOS/ryuos-kernel

echo "=== RyuOS 64-bit Kernel Boot Test ==="
echo ""
echo "Starting QEMU with RyuOS ISO..."
echo "Press Ctrl+A then X to exit QEMU"
echo "Or Ctrl+C to force quit"
echo ""

# Boot the ISO in QEMU
qemu-system-x86_64 \
  -cdrom ryuos.iso \
  -serial stdio \
  -m 128M

echo ""
echo "=== QEMU session ended ==="
