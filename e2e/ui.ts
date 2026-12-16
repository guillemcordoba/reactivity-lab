/** Page actions in terms of the data-testids the components expose. */

function byTestId(browser: WebdriverIO.Browser, testId: string) {
	return browser.$(`[data-testid="${testId}"]`);
}

async function fill(
	browser: WebdriverIO.Browser,
	testId: string,
	text: string,
) {
	const input = byTestId(browser, testId);
	await input.waitForDisplayed();
	await input.clearValue();
	await input.setValue(text);
}

async function click(browser: WebdriverIO.Browser, testId: string) {
	const button = byTestId(browser, testId);
	await button.waitForClickable();
	await button.click();
}

async function texts(
	browser: WebdriverIO.Browser,
	testId: string,
): Promise<string[]> {
	return browser
		.$$(`[data-testid="${testId}"]`)
		.map(element => element.getText());
}

/** Waits for the texts to match, without any interaction: this is where
 * reactivity is tested. */
async function waitForTexts(
	browser: WebdriverIO.Browser,
	testId: string,
	expected: string[],
): Promise<void> {
	let actual: string[] = [];
	await browser
		.waitUntil(
			async () => {
				actual = await texts(browser, testId);
				return JSON.stringify(actual) === JSON.stringify(expected);
			},
			{
				timeoutMsg: `expected ${testId} to be ${JSON.stringify(expected)}`,
			},
		)
		.catch(err => {
			throw new Error(`${err.message}, got ${JSON.stringify(actual)}`);
		});
}

/** The row of `rowTestId` whose `labelTestId` child reads `text`. */
async function rowWithText(
	browser: WebdriverIO.Browser,
	rowTestId: string,
	labelTestId: string,
	text: string,
) {
	let found: WebdriverIO.Element | undefined;
	await browser.waitUntil(
		async () => {
			for (const row of await browser
				.$$(`[data-testid="${rowTestId}"]`)
				.getElements()) {
				const label = row.$(`[data-testid="${labelTestId}"]`);
				if ((await label.isExisting()) && (await label.getText()) === text) {
					found = row;
					return true;
				}
			}
			return false;
		},
		{ timeoutMsg: `no ${rowTestId} "${text}"` },
	);
	return found!;
}

export async function expectNoProfile(browser: WebdriverIO.Browser) {
	await byTestId(browser, 'profile-name-input').waitForDisplayed();
	await waitForTexts(browser, 'profile-name', []);
}

export async function createProfile(
	browser: WebdriverIO.Browser,
	name: string,
) {
	await fill(browser, 'profile-name-input', name);
	await click(browser, 'save-profile');
}

export async function renameProfile(
	browser: WebdriverIO.Browser,
	name: string,
) {
	await click(browser, 'edit-profile');
	await fill(browser, 'profile-name-input', name);
	await click(browser, 'save-profile');
}

export async function expectProfile(
	browser: WebdriverIO.Browser,
	name: string,
) {
	await waitForTexts(browser, 'profile-name', [name]);
}

export async function createProject(
	browser: WebdriverIO.Browser,
	name: string,
) {
	await fill(browser, 'new-project-name', name);
	await click(browser, 'create-project');
}

export async function joinProject(browser: WebdriverIO.Browser, id: string) {
	await fill(browser, 'join-project-id', id);
	await click(browser, 'join-project');
}

export async function expectProjects(
	browser: WebdriverIO.Browser,
	names: string[],
) {
	if (names.length === 0) {
		await byTestId(browser, 'no-projects').waitForDisplayed();
		return;
	}
	await waitForTexts(browser, 'project-link', names);
}

export async function openProject(browser: WebdriverIO.Browser, name: string) {
	const link = browser.$(`[data-testid="project-link"]=${name}`);
	await link.waitForClickable();
	await link.click();
	await waitForTexts(browser, 'project-name', [name]);
}

export async function projectId(browser: WebdriverIO.Browser): Promise<string> {
	const id = byTestId(browser, 'project-id');
	await id.waitForDisplayed();
	return await id.getText();
}

export async function renameProject(
	browser: WebdriverIO.Browser,
	name: string,
) {
	await click(browser, 'rename-project');
	await fill(browser, 'rename-project-input', name);
	await click(browser, 'save-project-name');
}

export async function expectProjectName(
	browser: WebdriverIO.Browser,
	name: string,
) {
	await waitForTexts(browser, 'project-name', [name]);
}

export async function leaveProject(browser: WebdriverIO.Browser) {
	await click(browser, 'leave-project');
}

export async function goBack(browser: WebdriverIO.Browser) {
	await click(browser, 'back');
}

export async function addTask(browser: WebdriverIO.Browser, text: string) {
	await fill(browser, 'new-task-text', text);
	await click(browser, 'add-task');
}

export async function editTask(
	browser: WebdriverIO.Browser,
	from: string,
	to: string,
) {
	const row = await rowWithText(browser, 'task', 'task-text', from);
	await row.$('[data-testid="edit-task"]').click();
	const input = row.$('[data-testid="edit-task-input"]');
	await input.waitForDisplayed();
	await input.clearValue();
	await input.setValue(to);
	await row.$('[data-testid="save-task"]').click();
}

export async function deleteTask(browser: WebdriverIO.Browser, text: string) {
	const row = await rowWithText(browser, 'task', 'task-text', text);
	await row.$('[data-testid="delete-task"]').click();
}

export async function expectTasks(
	browser: WebdriverIO.Browser,
	tasks: string[],
) {
	if (tasks.length === 0) {
		await byTestId(browser, 'no-tasks').waitForDisplayed();
		return;
	}
	await waitForTexts(browser, 'task-text', tasks);
}

/** The count in the open project's header. */
export async function expectTaskCount(
	browser: WebdriverIO.Browser,
	text: string,
) {
	await waitForTexts(browser, 'project-task-count', [text]);
}

/** Each project row's task count, in list order, and the total under it. */
export async function expectProjectTaskCounts(
	browser: WebdriverIO.Browser,
	counts: string[],
	total: string,
) {
	await waitForTexts(browser, 'project-row-task-count', counts);
	await waitForTexts(browser, 'projects-total', [total]);
}

export async function expectGreeting(
	browser: WebdriverIO.Browser,
	text: string,
) {
	await waitForTexts(browser, 'greeting', [text]);
}
