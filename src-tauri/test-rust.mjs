import { spawnSync } from 'node:child_process';
import { existsSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../', import.meta.url));
const args = ['test', '--locked', '--manifest-path', 'src-tauri/Cargo.toml', ...process.argv.slice(2)];
function cargo(command, options) {
  const result = spawnSync('cargo', command, { cwd: root, ...options });
  if (result.error) throw result.error;
  if (result.status !== 0) process.exit(result.status ?? 1);
  return result;
}

if (process.platform === 'win32') {
  // mt.exe is part of the Windows SDK used by the MSVC toolchain.
  let manifestTool = 'mt.exe';
  if (spawnSync('where.exe', [manifestTool], { stdio: 'ignore' }).status !== 0) {
    const sdk = process.env.WindowsSdkDir ?? join(process.env['ProgramFiles(x86)'], 'Windows Kits', '10');
    const bin = join(sdk, 'bin');
    const arch = process.arch === 'ia32' ? 'x86' : process.arch;
    const candidates = readdirSync(bin).sort((a, b) => b.localeCompare(a, 'en', { numeric: true }));
    manifestTool = candidates.map(version => join(bin, version, arch, 'mt.exe')).find(existsSync);
    if (!manifestTool) throw new Error('未找到 Windows SDK 的 mt.exe');
  }
  const separator = args.indexOf('--');
  const buildArgs = separator < 0 ? args : args.slice(0, separator);
  const build = cargo([...buildArgs, '--no-run', '--message-format=json'], {
    encoding: 'utf8', stdio: ['inherit', 'pipe', 'inherit'], maxBuffer: 32 * 1024 * 1024,
  });
  for (const line of build.stdout.trim().split(/\r?\n/).filter(Boolean)) {
    const artifact = JSON.parse(line);
    if (artifact.reason === 'compiler-artifact' && artifact.profile.test && artifact.target.name === 'lilt_lib' && artifact.executable) {
      const manifest = fileURLToPath(new URL('./windows-test.manifest', import.meta.url));
      const embed = spawnSync(manifestTool, ['-nologo', '-manifest', manifest, `-outputresource:${artifact.executable};#1`], { stdio: 'inherit' });
      if (embed.error) throw embed.error;
      if (embed.status !== 0) process.exit(embed.status ?? 1);
    }
  }
}
cargo(args, { stdio: 'inherit' });
