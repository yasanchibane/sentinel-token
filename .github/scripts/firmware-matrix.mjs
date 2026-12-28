// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

import { pathToFileURL } from "node:url";
import { SAFE_VARIANTS } from "./publish-preview.mjs";

const variants = [
  { name: "default" },
  { name: "pqc", args: "--features advertise-pqc" },
  { name: "composite", args: "--features composite-pqc" },
  { name: "composite-pqc", args: "--features advertise-pqc,composite-pqc" },
  { name: "fips", args: "--features fips-profile" },
  { name: "fips-pqc", args: "--features fips-profile,advertise-pqc" },
  { name: "strong-pin", args: "--features strong-pin" },
  { name: "strong-pin-pqc", args: "--features strong-pin,advertise-pqc" },
  { name: "pinplus", args: "--features pinplus" },
  { name: "always-uv", args: "--features always-uv" },
  { name: "always-uv-pqc", args: "--features always-uv,advertise-pqc" },
  { name: "strict-up", args: "--features strict-up" },
  { name: "strict-up-pqc", args: "--features strict-up,advertise-pqc" },
  { name: "no-touch", args: "--features no-touch" },
  { name: "no-touch-pqc", args: "--features no-touch,advertise-pqc" },
  { name: "no-touch-fips", args: "--features no-touch,fips-profile" },
  { name: "no-touch-fips-pqc", args: "--features no-touch,fips-profile,advertise-pqc" },
  { name: "display", args: "--features display", env: "LED_KIND=none FLASH_SIZE=16M" },
  { name: "display-v2", args: "--features display", env: "LED_KIND=none FLASH_SIZE=16M DISPLAY_TP_CHIP=cst3530" },
  { name: "2mb", env: "FLASH_SIZE=2M KVMAIN=896K" },
  { name: "16mb", env: "FLASH_SIZE=16M" },
  { name: "board-waveshare-one", env: "BOARD=waveshare-one" },
  { name: "board-tenstar-usb", env: "BOARD=tenstar-usb" },
  { name: "board-token2-pico", env: "BOARD=token2-pico", package: "token2-pico" },
  { name: "board-seeed-xiao", env: "BOARD=seeed-xiao" },
  { name: "board-romu", env: "BOARD=romu", package: "romu" },
  { name: "board-waveshare-touch-lcd", args: "--features display", env: "BOARD=waveshare-touch-lcd" },
  { name: "board-abrobot-4m", env: "BOARD=abrobot-4m" },
  { name: "board-abrobot-16m", env: "BOARD=abrobot-16m" },
  { name: "strict-config", args: "--features strict-config" },
];

export function firmwareMatrix(mode) {
  switch (mode) {
    case "regular": return variants.filter((row) => SAFE_VARIANTS.includes(row.package ?? row.name));
    case "nightly": return variants;
    default: throw new Error(`Unknown firmware matrix: ${mode}`);
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  console.log(JSON.stringify({ include: firmwareMatrix(process.argv[2]) }));
}
