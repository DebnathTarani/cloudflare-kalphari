#!/usr/bin/env python3
"""Assemble a valid multi-size favicon.ico from rendered PNGs.

Modern .ico files may embed PNG-compressed images (Vista+). The container is
an ICONDIR header, one ICONDIRENTRY per size, then the raw PNG payloads.
"""
import struct
import sys


def build_ico(png_paths, out_path):
    entries = []
    blobs = []
    # ICONDIR: reserved(2)=0, type(2)=1, count(2) -> 6 bytes, then 16-byte entries.
    offset = 6 + 16 * len(png_paths)
    directory = struct.pack("<HHH", 0, 1, len(png_paths))
    for path in png_paths:
        with open(path, "rb") as handle:
            blob = handle.read()
        assert blob[:8] == b"\x89PNG\r\n\x1a\n", f"{path} is not a valid PNG"
        # Validate PNG IEND so we never ship a truncated artifact.
        assert blob[-8:-4] == b"IEND", f"{path} missing IEND chunk"
        width = height = 0
        assert blob[12:16] == b"IHDR"
        width, height = struct.unpack(">II", blob[16:24])
        # ICONDIRENTRY: width, height (0 means >=256), colors, reserved,
        # planes, bitcount, bytes-in-resort, image offset.
        dimension = 0 if width >= 256 else width
        directory += struct.pack(
            "<BBBBHHII",
            dimension,
            0 if height >= 256 else height,
            0,
            0,
            1,
            32,
            len(blob),
            offset,
        )
        blobs.append(blob)
        offset += len(blob)

    with open(out_path, "wb") as out:
        out.write(directory)
        for blob in blobs:
            out.write(blob)
    print(f"wrote {out_path}: {len(png_paths)} images, {offset} bytes total")


if __name__ == "__main__":
    build_ico(sys.argv[2:], sys.argv[1])