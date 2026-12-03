import assert from "node:assert/strict";
import { mkdirSync, readFileSync, readdirSync, renameSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const target = "src-tauri/target";
const bundle = join(target, "release", "bundle");
const { version, bundle: { homepage } } = JSON.parse(readFileSync("src-tauri/tauri.conf.json", "utf8"));
const platforms = {
  win32: { name: "windows", folder: "nsis", suffix: "-setup.exe" },
  darwin: { name: "darwin", folder: "macos", suffix: ".app.tar.gz" },
  linux: { name: "linux", folder: "appimage", suffix: ".AppImage" },
};
const architectures = { x64: "x86_64", arm64: "aarch64", ia32: "i686", arm: "armv7" };
const platform = platforms[process.platform];
const architecture = architectures[process.arch];
const command = process.argv[2];

function writeJson(file, data) {
  writeFileSync(file, `${JSON.stringify(data, null, 2)}\n`);
}

if (command === "config") {
  const pubkey = process.env.TAURI_UPDATER_PUBLIC_KEY?.trim();
  assert.ok(pubkey, "Set TAURI_UPDATER_PUBLIC_KEY to the contents of the Tauri .pub file.");
  if (process.env.GITHUB_ACTIONS === "true") {
    assert.equal(process.env.GITHUB_REF, `refs/tags/v${version}`, "Signed builds must run on the matching release tag.");
  }
  mkdirSync(target, { recursive: true });
  writeJson(join(target, "updater.conf.json"), {
    bundle: { createUpdaterArtifacts: true },
    plugins: {
      updater: {
        pubkey,
        endpoints: [`${homepage}/releases/latest/download/latest-{{target}}-{{arch}}.json`],
        requireSignedVersion: true,
        windows: { installMode: "passive" },
      },
    },
  });
} else if (command === "manifest") {
  assert.ok(platform && architecture, "Unsupported updater platform or architecture.");
  const folder = join(bundle, platform.folder);
  const signatures = readdirSync(folder).filter((file) => file.endsWith(`${platform.suffix}.sig`));
  assert.equal(signatures.length, 1, `Expected exactly one signed updater package in ${folder}.`);
  const [signatureFile] = signatures;
  const file = signatureFile.slice(0, -".sig".length);
  const signature = readFileSync(join(folder, signatureFile), "utf8").trim();
  const trustedComment = Buffer.from(signature, "base64").toString("utf8")
    .split(/\r?\n/).find((line) => line.startsWith("trusted comment: "));
  assert.ok(trustedComment?.split("\t").includes(`version:${version}`),
    `The updater signature must declare version ${version}: ${signatureFile}`);
  assert.ok(readdirSync(folder).includes(file), `Missing updater package: ${file}`);
  // Use the same asset name in the artifact archive and in GitHub Releases.
  const asset = file.replaceAll(" ", ".");
  if (asset !== file) {
    renameSync(join(folder, file), join(folder, asset));
    renameSync(join(folder, signatureFile), join(folder, `${asset}.sig`));
  }
  writeJson(join(bundle, `latest-${platform.name}-${architecture}.json`), {
    version,
    url: `${homepage}/releases/download/v${version}/${encodeURIComponent(asset)}`,
    signature,
  });
} else {
  throw new Error("Usage: node scripts/package-updates.mjs <config|manifest>");
}
