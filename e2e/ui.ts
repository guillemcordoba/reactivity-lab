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

export async function addTodo(browser: WebdriverIO.Browser, text: string) {
	await fill(browser, 'new-todo-text', text);
	await click(browser, 'add-todo');
}

async function todoRow(browser: WebdriverIO.Browser, text: string) {
	let found: WebdriverIO.Element | undefined;
	await browser.waitUntil(
		async () => {
			for (const row of await browser
				.$$('[data-testid="todo"]')
				.getElements()) {
				const label = row.$('[data-testid="todo-text"]');
				if ((await label.isExisting()) && (await label.getText()) === text) {
					found = row;
					return true;
				}
			}
			return false;
		},
		{ timeoutMsg: `no todo "${text}"` },
	);
	return found!;
}

export async function editTodo(
	browser: WebdriverIO.Browser,
	from: string,
	to: string,
) {
	const row = await todoRow(browser, from);
	await row.$('[data-testid="edit-todo"]').click();
	const input = row.$('[data-testid="edit-todo-input"]');
	await input.waitForDisplayed();
	await input.clearValue();
	await input.setValue(to);
	await row.$('[data-testid="save-todo"]').click();
}

export async function deleteTodo(browser: WebdriverIO.Browser, text: string) {
	await (await todoRow(browser, text)).$('[data-testid="delete-todo"]').click();
}

export async function expectTodos(
	browser: WebdriverIO.Browser,
	todos: string[],
) {
	if (todos.length === 0) {
		await byTestId(browser, 'no-todos').waitForDisplayed();
		return;
	}
	await waitForTexts(browser, 'todo-text', todos);
}
