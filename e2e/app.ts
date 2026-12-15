import { type ChildProcess, spawn } from 'node:child_process';
import { mkdirSync, rmSync } from 'node:fs';
import { connect } from 'node:net';
import path from 'node:path';
import { remote } from 'webdriverio';

const ROOT = path.resolve(import.meta.dirname, '..');
const BINARY = path.join(ROOT, 'target', 'debug', 'reactivity-lab');
const UI_TIMEOUT = 30_000;

/** WebKitGTK kept off the paths that hang under a driver (same as dash-chat's e2e). */
const WEBKITGTK_ENV = {
	NO_AT_BRIDGE: '1',
	GTK_A11Y: 'none',
	WEBKIT_DISABLE_DMABUF_RENDERER: '1',
};

/** One running instance of the app, with its own data dir and WebDriver session. */
export interface Agent {
	name: string;
	browser: WebdriverIO.Browser;
	stop(): Promise<void>;
}

/** A network per run keeps the agents apart from any other instance on the LAN. */
const NETWORK = `e2e-${Date.now()}`;

export function freshDataDir(name: string): string {
	const dir = path.join(ROOT, '.dbs', 'e2e', name);
	rmSync(dir, { recursive: true, force: true });
	mkdirSync(dir, { recursive: true });
	return dir;
}

export async function launch(
	name: string,
	dataDir: string,
	port: number,
): Promise<Agent> {
	const app = spawn(BINARY, [], {
		stdio: 'inherit',
		env: {
			...process.env,
			...WEBKITGTK_ENV,
			DATA_DIR: dataDir,
			NETWORK,
			TAURI_WEBDRIVER_PORT: String(port),
			RUST_LOG: process.env.RUST_LOG ?? 'warn',
		},
	});
	await waitForPort(port, app);
	const browser = await remote({
		hostname: '127.0.0.1',
		port,
		capabilities: { platformName: 'linux' } as WebdriverIO.Capabilities,
		logLevel: 'warn',
		waitforTimeout: UI_TIMEOUT,
	});
	return {
		name,
		browser,
		async stop() {
			await browser.deleteSession().catch(() => {});
			await kill(app);
		},
	};
}

async function kill(app: ChildProcess): Promise<void> {
	if (app.exitCode !== null) return;
	const exited = new Promise(resolve => app.once('exit', resolve));
	app.kill('SIGKILL');
	await exited;
}

async function waitForPort(port: number, app: ChildProcess): Promise<void> {
	const deadline = Date.now() + UI_TIMEOUT;
	while (Date.now() < deadline) {
		if (app.exitCode !== null) {
			throw new Error(
				`app exited with ${app.exitCode} before WebDriver came up`,
			);
		}
		if (await isListening(port)) return;
		await new Promise(resolve => setTimeout(resolve, 200));
	}
	throw new Error(`WebDriver did not listen on ${port}`);
}

function isListening(port: number): Promise<boolean> {
	return new Promise(resolve => {
		const socket = connect(port, '127.0.0.1');
		socket.once('connect', () => {
			socket.destroy();
			resolve(true);
		});
		socket.once('error', () => resolve(false));
	});
}
