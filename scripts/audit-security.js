import assert from 'node:assert/strict';
import fs from 'node:fs';

const readJson = (path) => JSON.parse(fs.readFileSync(path, 'utf8'));
const readFilesRecursively = (directory, extensions) => fs.readdirSync(directory, { withFileTypes: true })
  .flatMap((entry) => {
    const path = `${directory}/${entry.name}`;
    if (entry.isDirectory()) return readFilesRecursively(path, extensions);
    return extensions.some((extension) => entry.name.endsWith(extension))
      ? [fs.readFileSync(path, 'utf8')]
      : [];
  });

const tauriConfig = readJson('src-tauri/tauri.conf.json');
const capability = readJson('src-tauri/capabilities/default.json');
const packageJson = readJson('package.json');
const frontendSource = readFilesRecursively('src', ['.ts', '.tsx']).join('\n');
const rustSource = readFilesRecursively('src-tauri/src', ['.rs']).join('\n');
const cargoToml = fs.readFileSync('src-tauri/Cargo.toml', 'utf8');
const clipActions = fs.readFileSync('src/hooks/useClipActions.ts', 'utf8');
const plainText = fs.readFileSync('src/utils/plainText.ts', 'utf8');
const safeRasterImage = fs.readFileSync('src/components/SafeRasterImage.tsx', 'utf8');
const codeqlWorkflow = fs.readFileSync('.github/workflows/codeql.yml', 'utf8');
const desktopBuildWorkflow = fs.readFileSync('.github/workflows/desktop-builds.yml', 'utf8');
const dependabotComplianceWorkflow = fs.readFileSync(
  '.github/workflows/dependabot-compliance-refresh.yml',
  'utf8',
);
const dependabotComplianceApplyWorkflow = fs.readFileSync(
  '.github/workflows/dependabot-compliance-apply.yml',
  'utf8',
);
const safeRasterConsumers = [
  'src/components/CaptureFeedbackCard.tsx',
  'src/components/ClipCardThumbnails.tsx',
  'src/components/ClipPreviewContent.tsx',
  'src/components/SidebarFacetSections.tsx',
].map((path) => fs.readFileSync(path, 'utf8'));
const quickHud = fs.readFileSync('src/components/QuickHudWindow.tsx', 'utf8');
const clipImageThumbnail = fs.readFileSync('src/components/ClipImageThumbnail.tsx', 'utf8');
const security = tauriConfig.app?.security;

assert.match(codeqlWorkflow, /schedule:\s*\n\s*- cron:/, 'CodeQL must retain a scheduled full scan');
assert.match(
  codeqlWorkflow,
  /\.github\/workflows\/codeql\.yml\|\.github\/codeql\/\*[\s\S]*?actions=true[\s\S]*?javascript=true[\s\S]*?rust=true/,
  'CodeQL configuration changes must exercise every language analyzer',
);
for (const language of ['actions', 'javascript-typescript', 'rust']) {
  assert.match(
    codeqlWorkflow,
    new RegExp(`name: Analyze \\(${language}\\)[\\s\\S]*?languages: ${language}`),
    `CodeQL must retain the ${language} analyzer`,
  );
}
assert.match(codeqlWorkflow, /languages: rust\s*\n\s*build-mode: none/, 'Rust CodeQL must use its supported buildless mode');
assert.match(
  codeqlWorkflow,
  /codeql:\s*\n\s*name: CodeQL[\s\S]*?needs: \[scope, analyze-actions, analyze-javascript, analyze-rust\]/,
  'The CodeQL summary check must aggregate every scoped analyzer',
);

assert.match(
  dependabotComplianceWorkflow,
  /pull_request:[\s\S]*?paths:[\s\S]*?package-lock\.json[\s\S]*?src-tauri\/Cargo\.lock/,
  'Unprivileged Dependabot automation must only trigger for dependency manifests and lockfiles',
);
assert.doesNotMatch(
  dependabotComplianceWorkflow,
  /pull_request_target/,
  'Dependabot compliance preparation must not bypass the public-repository pull_request_target protection',
);
assert.match(
  dependabotComplianceWorkflow,
  /contents: read[\s\S]*?github\.actor == 'dependabot\[bot\]'[\s\S]*?pull_request\.user\.login == 'dependabot\[bot\]'[\s\S]*?head\.repo\.full_name == github\.repository/,
  'Dependency preparation must be read-only and limited to same-repository Dependabot branches',
);
assert.match(
  dependabotComplianceWorkflow,
  /persist-credentials: false[\s\S]*?Restrict the unprivileged workflow to dependency files[\s\S]*?git diff --name-only "\$BASE_SHA\.\.\.\$HEAD_SHA"/,
  'Dependency preparation must withhold write credentials and validate the complete pull-request diff',
);
assert.match(
  dependabotComplianceWorkflow,
  /npm ci --ignore-scripts/,
  'Dependency preparation must disable lifecycle scripts',
);
assert.match(
  dependabotComplianceWorkflow,
  /Reject unexpected generated changes[\s\S]*?THIRD_PARTY_LICENSES\.json\|THIRD_PARTY_NOTICES\.txt\|THIRD_PARTY_SBOM\.spdx\.json/,
  'Dependency preparation must limit generated changes to canonical compliance artifacts',
);
assert.match(
  dependabotComplianceWorkflow,
  /git diff --binary --full-index --no-ext-diff[\s\S]*?Upload the compliance patch/,
  'Dependency preparation must transfer only a scoped patch across the privilege boundary',
);

assert.match(
  dependabotComplianceApplyWorkflow,
  /workflow_run:[\s\S]*?workflows: \[Prepare Dependabot compliance artifacts\]/,
  'The privileged compliance workflow must run only after the unprivileged producer',
);
assert.match(
  dependabotComplianceApplyWorkflow,
  /head_repository\.full_name == github\.repository[\s\S]*?actor\.login == 'dependabot\[bot\]'[\s\S]*?startsWith\(github\.event\.workflow_run\.head_branch, 'dependabot\/'\)/,
  'The privileged compliance workflow must reject fork and non-Dependabot producers',
);
assert.match(
  dependabotComplianceApplyWorkflow,
  /concurrency:[\s\S]*?head_repository\.id[\s\S]*?actor\.id[\s\S]*?head_branch/,
  'Untrusted producers must not share a compliance concurrency group with Dependabot',
);
assert.match(
  dependabotComplianceApplyWorkflow,
  /actions: read\s+contents: write\s+pull-requests: read/,
  'The privileged compliance workflow must declare only its required repository permissions',
);
assert.match(
  dependabotComplianceApplyWorkflow,
  /runner\.temp[\s\S]*?Validate the artifact boundary[\s\S]*?exactly one regular patch file/,
  'The privileged compliance workflow must isolate and validate the untrusted artifact',
);
assert.match(
  dependabotComplianceApplyWorkflow,
  /EXPECTED_WORKFLOW_PATH[\s\S]*?commits\/\$EXPECTED_HEAD_SHA\/pulls[\s\S]*?user\.login == "dependabot\[bot\]"[\s\S]*?pulls\/\$pr_number\/files/,
  'The privileged compliance workflow must revalidate the producer, pull request, and changed files',
);
assert.match(
  dependabotComplianceApplyWorkflow,
  /ref: \$\{\{ github\.event\.workflow_run\.head_sha \}\}[\s\S]*?git apply --check --index[\s\S]*?git diff --cached --name-only -z/,
  'The privileged compliance workflow must apply data to the exact head and revalidate the staged paths',
);
assert.doesNotMatch(
  dependabotComplianceApplyWorkflow,
  /(?:npm|node|cargo) (?:ci|install|run|test|build)/,
  'The privileged compliance workflow must never execute repository or dependency code',
);
assert.match(
  dependabotComplianceApplyWorkflow,
  /branch:\s*\{\s*repositoryNameWithOwner:\s*\$repo,\s*branchName:\s*\$branch\s*\}/,
  'The signed commit must identify the Dependabot branch using GitHub’s CommittableBranch fields',
);
assert.match(
  dependabotComplianceApplyWorkflow,
  /persist-credentials: false[\s\S]*?git show ":\$path"[\s\S]*?createCommitOnBranch[\s\S]*?expectedHeadOid: \$sha[\s\S]*?fileChanges: \{additions: \.\}[\s\S]*?gh api graphql --input -[\s\S]*?\.signature\.isValid and \.signature\.wasSignedByGitHub/,
  'GitHub must sign the validated index data and reject moved heads atomically',
);
assert.doesNotMatch(
  dependabotComplianceApplyWorkflow,
  /git (?:commit|push)|actions: write|gh workflow run|\/approve\b/,
  'The trusted job must leave PR approval to a maintainer and avoid duplicate dispatches',
);
assert.match(
  desktopBuildWorkflow,
  /workflow_dispatch:[\s\S]*?dependency_review_base_ref:[\s\S]*?dependency_review_head_ref:/,
  'Desktop validation must accept explicit refs for compliance-generated commits',
);
assert.match(
  desktopBuildWorkflow,
  /dependency-review:[\s\S]*?inputs\.dependency_review_base_ref != ''[\s\S]*?inputs\.dependency_review_head_ref != ''[\s\S]*?Verify dispatched dependency-review head[\s\S]*?"\$EXPECTED_HEAD_SHA" != "\$GITHUB_SHA"[\s\S]*?base-ref: \$\{\{ inputs\.dependency_review_base_ref[\s\S]*?head-ref: \$\{\{ github\.event_name == 'workflow_dispatch' && github\.sha/,
  'Dispatched dependency reviews must reject a moved branch and evaluate the workflow head',
);
assert.match(
  desktopBuildWorkflow,
  /id: refresh[\s\S]*?github\.actor == 'dependabot\[bot\]'[\s\S]*?pull_request\.user\.login == 'dependabot\[bot\]'[\s\S]*?head\.repo\.full_name == github\.repository[\s\S]*?startsWith\(github\.event\.pull_request\.head\.ref, 'dependabot\/'\)/,
  'Only same-repository Dependabot events may wait for a compliance update',
);
assert.match(
  desktopBuildWorkflow,
  /lock_changed=false[\s\S]*?git show "\$HEAD_SHA:THIRD_PARTY_LICENSES\.json"[\s\S]*?\.packageLock == \$npm and \.cargoLock == \$cargo[\s\S]*?gh api "repos\/\$GITHUB_REPOSITORY\/pulls\/\$PR_NUMBER"[\s\S]*?"\$current" != "\$HEAD_SHA"[\s\S]*?superseded=true[\s\S]*?exit 1/,
  'Stale lockfiles must fail unless the PR advances to a different head',
);
assert.match(
  desktopBuildWorkflow,
  /validate-frontend:[\s\S]*?needs: \[validation-scope\][\s\S]*?needs\.validation-scope\.outputs\.superseded != 'true'[\s\S]*?npm run test:frontend/,
  'Frontend validation must run on every current non-draft PR head',
);
assert.match(
  desktopBuildWorkflow,
  /COMPLIANCE_DISPATCH: \$\{\{ github\.event_name == 'workflow_dispatch' && inputs\.dependency_review_head_ref != '' \}\}[\s\S]*?test "\$COMPLIANCE_DISPATCH" = "true"[\s\S]*?test "\$MACOS_RESULT" = "success"[\s\S]*?test "\$LINUX_RESULT" = "success"[\s\S]*?test "\$WINDOWS_RESULT" = "success"/,
  'Compliance dispatches must require the complete native smoke matrix',
);
for (const job of ['smoke-macos', 'smoke-linux', 'smoke-windows']) {
  const definition = desktopBuildWorkflow.split(`\n  ${job}:\n`)[1]?.split(/\n  [\w-]+:\n/)[0] ?? '';
  assert.match(
    definition,
    /needs: \[validation-scope, validate-frontend, dependency-review, dependency-policy\]/,
    `${job} must wait for frontend validation and both dependency gates`,
  );
  assert.match(
    desktopBuildWorkflow,
    new RegExp(`${job}:[\\s\\S]*?github\\.event_name == 'workflow_dispatch'[\\s\\S]*?inputs\\.dependency_review_head_ref != ''`),
    `Compliance dispatches must run ${job}`,
  );
}
for (const job of ['package', 'package-macos', 'package-macos-artifact']) {
  assert.match(
    desktopBuildWorkflow,
    new RegExp(`\\n  ${job}:[\\s\\S]*?inputs\\.dependency_review_head_ref == ''`),
    `Compliance dispatches must skip ${job}`,
  );
}

assert.ok(security?.csp, 'Production Tauri CSP must remain enabled');
assert.equal(security.freezePrototype, true, 'Tauri must freeze Object.prototype in packaged webviews');
assert.match(security.csp['default-src'], /'self'/, 'CSP default-src must be self-restricted');
assert.match(security.csp['connect-src'], /ipc:/, 'CSP must permit Tauri IPC');
assert.equal(security.csp['object-src'], "'none'", 'CSP must block embedded objects');
assert.equal(security.csp['base-uri'], "'none'", 'CSP must block base URL rewriting');
assert.equal(security.csp['frame-src'], "'none'", 'CSP must block framed content');

assert.ok(!capability.permissions.includes('opener:default'), 'Unused opener permission must not return');
assert.ok(!packageJson.dependencies?.['@tauri-apps/plugin-opener'], 'Unused opener dependency must not return');
for (const permission of ['autostart:allow-enable', 'autostart:allow-disable']) {
  assert.ok(
    capability.permissions.includes(permission),
    `The Launch automatically setting requires ${permission}`,
  );
}
assert.match(
  rustSource,
  /MacosLauncher::LaunchAgent,[\s\S]{0,80}Some\(vec!\["--autostart"\]\)/,
  'macOS autostart must preserve the startup marker through the LaunchAgent backend',
);
assert.ok(
  !capability.permissions.some((permission) => permission.startsWith('shell:')),
  'The webview must not receive Tauri shell permissions',
);
assert.ok(!packageJson.dependencies?.['@tauri-apps/plugin-shell'], 'The frontend must not gain shell access');
assert.doesNotMatch(cargoToml, /tauri-plugin-shell/, 'The backend must not enable the Tauri shell plugin');
assert.match(
  rustSource,
  /SQLITE_DBCONFIG_DEFENSIVE/,
  'SQLite connections must retain defensive mode as a second layer behind bound parameters',
);
assert.match(rustSource, /MAX_CLIP_TEXT_BYTES/, 'Untrusted clipboard text must remain bounded');
assert.match(rustSource, /MAX_PROVIDER_WORKSPACE_BYTES/, 'Provider disk output must remain bounded');
assert.match(rustSource, /PROVIDER_EXECUTION_TIMEOUT_SECS/, 'Provider execution must retain a timeout');
assert.doesNotMatch(frontendSource, /dangerouslySetInnerHTML/, 'Render untrusted clip content as text, never raw HTML');
assert.match(safeRasterImage, /decodeSafeRasterDataUrl\(source\)/, 'Dynamic image sources must pass the shared raster decoder');
assert.match(safeRasterImage, /URL\.createObjectURL\(new Blob/, 'Validated raster bytes must render through an inert object URL');
assert.match(safeRasterImage, /React\.useLayoutEffect\(\(\) => \{[\s\S]{0,300}URL\.createObjectURL/,
  'Validated raster object URLs must be ready before cached thumbnails paint');
assert.match(
  frontendSource,
  /decodedByteLength > MAX_RENDERABLE_RASTER_BYTES[\s\S]*atob\(payload\)/,
  'Dynamic raster sources must enforce the decoded-byte ceiling before allocating decoded data',
);
for (const consumer of safeRasterConsumers) {
  assert.match(consumer, /SafeRasterImage/, 'Every dynamic raster surface must use SafeRasterImage');
  assert.doesNotMatch(consumer, /<img\b/, 'Dynamic raster surfaces must not bypass SafeRasterImage');
}
assert.match(
  quickHud,
  /ClipImageThumbnail/,
  'The HUD must delegate dynamic raster rendering to the shared safe thumbnail surface',
);
assert.match(
  clipImageThumbnail,
  /export function ClipImageThumbnail[\s\S]*?<SafeRasterImage/,
  'The shared image thumbnail surface must retain SafeRasterImage validation',
);
assert.doesNotMatch(quickHud, /<img\b/, 'The HUD must not bypass its safe thumbnail surface');
assert.match(rustSource, /validate_raster_data_url/, 'Native clip and icon boundaries must validate raster data URLs');
assert.doesNotMatch(frontendSource, /\b(?:eval|Function)\s*\(/, 'Frontend dynamic code execution is forbidden');
assert.match(clipActions, /htmlToPlainText\((?:fullClip|clip)\.text_content\)/, 'Plain-text copying must use the shared HTML parser');
assert.match(plainText, /new DOMParser\(\)\.parseFromString\(value, 'text\/html'\)/, 'HTML-to-text conversion must use DOM parsing');
assert.match(plainText, /script, style, template, noscript/, 'HTML-to-text conversion must discard non-visible executable content');
assert.doesNotMatch(clipActions, /replace\(\/<\[\^>\]\*>\/g/, 'Do not restore one-pass regex HTML stripping');
assert.doesNotMatch(
  rustSource,
  /Command::new\(\s*"(?:\/[^"\s]+\/)?(?:ba|z|fi)?sh"\s*\)/,
  'Never restore a general-purpose shell interpreter to a transformation path',
);
assert.doesNotMatch(
  rustSource,
  /vaultPasscodeHash|set_vault_passcode|verify_vault_passcode/,
  'Do not expose the removed fast-hash passcode API without a reviewed credential design',
);

console.log('Security configuration, process, and frontend trust-boundary audit passed.');
