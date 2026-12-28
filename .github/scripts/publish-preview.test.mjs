// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdtempSync, rmSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, test } from "node:test";
import {
  addCommentOnce,
  buildMetadata,
  createArchive,
  publish,
  relatedPullRequests,
  requestGitHubOidcToken,
  SAFE_VARIANTS,
  selectArtifacts,
} from "./publish-preview.mjs";

const originalFetch = globalThis.fetch;

afterEach(() => {
  globalThis.fetch = originalFetch;
  delete process.env.GITHUB_TOKEN;
  delete process.env.ACTIONS_ID_TOKEN_REQUEST_TOKEN;
  delete process.env.ACTIONS_ID_TOKEN_REQUEST_URL;
  delete process.env.PREVIEW_API_URL;
  delete process.env.PREVIEW_PAGE_URL;
});

function artifact(name, id) {
  return { id, name, expired: false };
}

test("the publisher selects all safe variants and never selects no-touch", () => {
  const sha = "a".repeat(40);
  const artifacts = SAFE_VARIANTS.map((variant, index) => artifact(`preview-firmware-${variant}-${sha}`, index + 1));
  artifacts.push(artifact(`preview-firmware-no-touch-${sha}`, 100));
  artifacts.push(artifact(`preview-firmware-no-touch-pqc-${sha}`, 101));

  const selected = selectArtifacts(artifacts);
  assert.equal(selected.size, 8);
  assert.equal([...selected.keys()].some((variant) => variant.startsWith("no-touch")), false);
});

test("a skipped firmware scope is a no-op and a partial set fails", () => {
  assert.equal(selectArtifacts([]), null);
  assert.throws(
    () => selectArtifacts([artifact(`preview-firmware-default-${"a".repeat(40)}`, 1)]),
    /incomplete preview set/,
  );
});

test("a fork pull request is resolved from the run head commit", async () => {
  process.env.GITHUB_TOKEN = "test-token";
  const sha = "b".repeat(40);
  globalThis.fetch = async (url) => {
    assert.match(String(url), new RegExp(`/commits/${sha}/pulls`));
    return Response.json([{
      number: 94,
      title: "Fork firmware change",
      html_url: "https://github.com/RS-Key/RS-Key/pull/94",
      head: { sha },
      base: { ref: "main" },
    }]);
  };

  const pullRequests = await relatedPullRequests("RS-Key/RS-Key", { head_sha: sha, pull_requests: [] });
  assert.deepEqual(pullRequests, [{
    number: 94,
    title: "Fork firmware change",
    url: "https://github.com/RS-Key/RS-Key/pull/94",
    baseBranch: "main",
  }]);
});

test("a fork pull request is resolved from its head when the commit lookup is empty", async () => {
  process.env.GITHUB_TOKEN = "test-token";
  const sha = "c".repeat(40);
  const calls = [];
  globalThis.fetch = async (url) => {
    calls.push(String(url));
    if (String(url).includes(`/commits/${sha}/pulls`)) return Response.json([]);
    assert.match(String(url), /pulls\?state=all&head=contributor%3Afeature%2Fpreview/);
    return Response.json([{
      number: 99,
      title: "Fork firmware change",
      html_url: "https://github.com/RS-Key/RS-Key/pull/99",
      head: { sha },
      base: { ref: "main" },
    }]);
  };

  const pullRequests = await relatedPullRequests("RS-Key/RS-Key", {
    head_sha: sha,
    head_branch: "feature/preview",
    head_repository: { full_name: "contributor/RS-Key" },
    pull_requests: [],
  });
  assert.deepEqual(pullRequests, [{
    number: 99,
    title: "Fork firmware change",
    url: "https://github.com/RS-Key/RS-Key/pull/99",
    baseBranch: "main",
  }]);
  assert.equal(calls.length, 2);
});

test("an existing marker makes the PR comment idempotent", async () => {
  process.env.GITHUB_TOKEN = "test-token";
  process.env.PREVIEW_PAGE_URL = "https://flash.rskey.dev/preview";
  const calls = [];
  globalThis.fetch = async (url, init) => {
    calls.push({ url: String(url), method: init?.method || "GET" });
    return Response.json([{
      user: { login: "github-actions[bot]" },
      body: "<!-- rs-key-flasher-preview -->\nalready posted",
    }]);
  };

  await addCommentOnce("RS-Key/RS-Key", { number: 16 });
  assert.deepEqual(calls.map((call) => call.method), ["GET"]);
});

test("metadata contains the GitHub run ID, attempt, and link", () => {
  const workflowRun = {
    event: "pull_request",
    id: 7788,
    run_attempt: 3,
    html_url: "https://github.com/RS-Key/RS-Key/actions/runs/7788",
    head_sha: "c".repeat(40),
    head_branch: "preview-test",
    actor: { login: "contributor" },
    head_repository: { full_name: "contributor/RS-Key" },
    created_at: "2026-08-28T12:00:00Z",
  };
  const metadata = buildMetadata(
    { repository: { full_name: "RS-Key/RS-Key", id: 1266469959 } },
    workflowRun,
    [],
    [{ variant: "default", filename: "firmware-default.uf2", size: 512, sha256: "d".repeat(64), bytes: new Uint8Array() }],
  );
  assert.equal(metadata.runId, 7788);
  assert.equal(metadata.runAttempt, 3);
  assert.equal(metadata.runUrl, workflowRun.html_url);
  assert.equal(metadata.sourceRepository, "contributor/RS-Key");
  assert.equal("bytes" in metadata.assets[0], false);
});

test("the archive is reproducible and contains only the firmware files", () => {
  const assets = ["pqc", "default"].map((variant) => ({
    filename: `firmware-${variant}.uf2`,
    bytes: Buffer.alloc(512, variant),
  }));
  const directories = [0, 1].map(() => mkdtempSync(join(tmpdir(), "rs-key-archive-test-")));
  try {
    const [first, second] = directories.map((directory) => createArchive(assets, directory, copyFileSync));
    assert.equal(first.sha256, second.sha256);
    assert.equal(first.size, first.bytes.byteLength);
    const names = execFileSync("tar", ["-tf", "-"], { input: first.bytes, encoding: "utf8" }).trim().split("\n");
    assert.deepEqual(names, ["firmware-default.uf2", "firmware-pqc.uf2"]);
  } finally {
    for (const directory of directories) rmSync(directory, { recursive: true, force: true });
  }
});

function mockPreviewApi(responses) {
  process.env.ACTIONS_ID_TOKEN_REQUEST_TOKEN = "runner-credential";
  process.env.ACTIONS_ID_TOKEN_REQUEST_URL = "https://token.actions.test/oidc?api-version=2.0";
  process.env.PREVIEW_API_URL = "https://flasher.test/api/previews";
  const calls = [];
  globalThis.fetch = async (url, init) => {
    if (String(url).startsWith("https://token.actions.test/")) return Response.json({ value: "jwt" });
    calls.push({ url: String(url), ...init });
    return responses.shift();
  };
  return calls;
}

test("the publisher announces a build and then uploads one archive", async () => {
  const calls = mockPreviewApi([
    Response.json({ id: "7788:3", status: "uploading" }, { status: 202 }),
    Response.json({ id: "7788:3" }, { status: 201 }),
  ]);
  const archive = { bytes: Buffer.from("archive"), size: 7, sha256: "e".repeat(64) };
  const build = await publish({ schemaVersion: 1, runId: 7788 }, archive);
  assert.equal(build.id, "7788:3");
  assert.deepEqual(calls.map((call) => [call.method, call.url]), [
    ["POST", "https://flasher.test/api/previews"],
    ["PUT", "https://flasher.test/api/previews/7788%3A3/archive"],
  ]);
  assert.deepEqual(JSON.parse(calls[0].body), {
    schemaVersion: 2, runId: 7788, archive: { size: 7, sha256: "e".repeat(64) },
  });
  assert.equal(calls[1].body, archive.bytes);
  for (const call of calls) assert.equal(call.headers.Authorization, "Bearer jwt");
});

test("the publisher does not upload an archive for a published build", async () => {
  const calls = mockPreviewApi([Response.json({ id: "7788:3" }, { status: 200 })]);
  await publish({ runId: 7788 }, { bytes: Buffer.from("archive"), size: 7, sha256: "e".repeat(64) });
  assert.equal(calls.length, 1);
});

test("the publisher requests an audience-scoped GitHub OIDC token", async () => {
  process.env.ACTIONS_ID_TOKEN_REQUEST_TOKEN = "runner-credential";
  process.env.ACTIONS_ID_TOKEN_REQUEST_URL = "https://token.actions.test/oidc?api-version=2.0";
  globalThis.fetch = async (url, init) => {
    assert.equal(String(url), "https://token.actions.test/oidc?api-version=2.0&audience=https%3A%2F%2Frskey.fob.wtf%2Fapi%2Fpreviews");
    assert.equal(init.headers.Authorization, "Bearer runner-credential");
    return Response.json({ value: "signed-github-jwt" });
  };

  assert.equal(
    await requestGitHubOidcToken("https://rskey.fob.wtf/api/previews"),
    "signed-github-jwt",
  );
});

test("the preview workflow grants OIDC and PR comment access with no upload secret", async () => {
  const workflow = await readFile(new URL("../workflows/preview-publish.yml", import.meta.url), "utf8");
  const publisher = await readFile(new URL("publish-preview.mjs", import.meta.url), "utf8");
  assert.match(workflow, /github\.repository == 'RS-Key\/RS-Key'/);
  assert.match(workflow, /github\.repository_id == '1266469959'/);
  assert.match(workflow, /github\.repository_owner_id == '293686327'/);
  assert.match(workflow, /id-token:\s*write/);
  assert.match(workflow, /pull-requests:\s*write/);
  assert.doesNotMatch(workflow, /issues:\s*write/);
  assert.doesNotMatch(workflow, /RS_KEY_FLASHER_UPLOAD_TOKEN/);
  assert.doesNotMatch(publisher, /RS_KEY_FLASHER_UPLOAD_TOKEN/);
});

test("regular CI builds eight variants and the nightly build covers every board and preview", async () => {
  const { firmwareMatrix } = await import("./firmware-matrix.mjs");
  const regular = firmwareMatrix("regular");
  const nightly = firmwareMatrix("nightly");
  assert.equal(regular.length, 8);
  assert.equal(new Set(regular.map((row) => row.name)).size, 8);
  assert.equal(nightly.length, 30);
  assert.equal(new Set(nightly.map((row) => row.name)).size, 30);
  for (const row of regular) {
    assert.deepEqual(row, nightly.find(({ name }) => name === row.name));
  }
  assert.deepEqual(regular.map((row) => row.package ?? row.name).sort(), [...SAFE_VARIANTS].sort());
  assert.ok(regular.every((row) => !row.args?.includes("no-touch")));
  for (const name of ["board-token2-pico", "board-romu"]) {
    assert.ok(regular.some((row) => row.name === name && row.env === `BOARD=${name.slice(6)}`), name);
  }
  assert.throws(() => firmwareMatrix("typo"));
});

test("CI adds the partition table before UF2 conversion", async () => {
  const ci = await readFile(new URL("../workflows/ci.yml", import.meta.url), "utf8");
  assert.match(ci, /flavors:[\s\S]*uses: \.\/\.github\/workflows\/firmware\.yml/);
  const workflow = await readFile(new URL("../workflows/firmware.yml", import.meta.url), "utf8");
  assert.match(workflow, /schedule:\s+- cron:/);
  assert.match(workflow, /github.event_name == 'schedule' && 'nightly' \|\| 'regular'/);
  assert.match(workflow, /matrix: \$\{\{ fromJSON\(needs.plan.outputs.matrix\) \}\}/);
  assert.ok(workflow.includes("name: preview-firmware-${{ env.VARIANT }}-${{ github.sha }}"));
  const builder = await readFile(new URL("../../scripts/build.sh", import.meta.url), "utf8");
  const buildStep = workflow.slice(workflow.indexOf("- name: build (${{ matrix.name }})"), workflow.indexOf("- name: package firmware-"));
  const packageStep = workflow.slice(workflow.indexOf("- name: package firmware-"), workflow.indexOf("- uses: actions/upload-artifact", workflow.indexOf("- name: package firmware-")));
  assert.match(buildStep, /bash scripts\/build\.sh/);
  assert.doesNotMatch(buildStep, /--no-partition-table/);
  assert.ok(packageStep.includes('cp target/trustzone/combined.uf2 "firmware-$VARIANT.uf2"'));
  assert.ok(packageStep.includes('cp "product/firmware-$VARIANT.uf2" .'));
  assert.match(builder, /^partition_table=1$/m);
  const host = await readFile(new URL("../../scripts/build/host.rs", import.meta.url), "utf8");
  const composer = await readFile(new URL("../../scripts/build/compose.rs", import.meta.url), "utf8");
  const compile = builder.indexOf('rustc --edition=2024 scripts/build/host.rs -o "$image_tmp/compose"');
  const partition = builder.indexOf('"$image_tmp/compose" "$out" "$image_tmp" "$secure_features" "$partition_table"');
  assert.ok(compile >= 0 && compile < partition);
  assert.match(host, /partition: partition == "1",[\s\S]*compose::compose\(plan,/);
  assert.match(composer, /if plan\.partition \{\s*partition\(&image, plan\.work, &combined\)\?/);
  assert.ok(composer.replace(/\s+/g, "").includes(
    'Command::new("picotool").args(["partition","create"]).arg(table).arg(combined).arg(image).args(["-t","elf"])'
  ));
  const convert = builder.indexOf('picotool uf2 convert -t elf "$image_tmp/combined.elf" "$image_tmp/combined.uf2"');
  const publish = builder.indexOf('mv "$image_tmp/combined.elf" "$image_tmp/combined.uf2" "$out/"');
  assert.ok(partition >= 0 && partition < convert && convert < publish);
});
