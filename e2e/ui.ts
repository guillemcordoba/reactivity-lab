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

/** Every element's text in one WebDriver call rather than one per element:
 * the WebDriver plugin has crashed the app (heap corruption inside its
 * script evaluation) under the hundreds of calls a long list polled
 * element by element makes. */
async function texts(
	browser: WebdriverIO.Browser,
	testId: string,
): Promise<string[]> {
	return browser.execute(
		selector =>
			Array.from(document.querySelectorAll(selector), element =>
				(element.textContent ?? '').trim(),
			),
		`[data-testid="${testId}"]`,
	);
}

/** Waits for the texts to match, without any interaction: this is where
 * reactivity is tested. */
async function waitForTexts(
	browser: WebdriverIO.Browser,
	testId: string,
	expected: string[],
	pick: (all: string[]) => string[] = all => all,
): Promise<void> {
	let actual: string[] = [];
	await browser
		.waitUntil(
			async () => {
				actual = pick(await texts(browser, testId));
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

export async function createChat(browser: WebdriverIO.Browser, name: string) {
	await fill(browser, 'new-chat-name', name);
	await click(browser, 'create-chat');
}

export async function joinChat(browser: WebdriverIO.Browser, id: string) {
	await fill(browser, 'join-chat-id', id);
	await click(browser, 'join-chat');
}

/** The chat list's names, in its order. */
export async function expectChats(
	browser: WebdriverIO.Browser,
	names: string[],
) {
	if (names.length === 0) {
		await byTestId(browser, 'no-chats').waitForDisplayed();
		return;
	}
	await waitForTexts(browser, 'chat-link', names);
}

/** Each chat row's last message, in list order. */
export async function expectChatPreviews(
	browser: WebdriverIO.Browser,
	previews: string[],
) {
	await waitForTexts(browser, 'chat-last-message', previews);
}

export async function openChat(browser: WebdriverIO.Browser, name: string) {
	const link = browser.$(`[data-testid="chat-link"]=${name}`);
	await link.waitForClickable();
	await link.click();
	await waitForTexts(browser, 'chat-name', [name]);
}

export async function chatId(browser: WebdriverIO.Browser): Promise<string> {
	const id = byTestId(browser, 'chat-id');
	await id.waitForDisplayed();
	return await id.getText();
}

export async function renameChat(browser: WebdriverIO.Browser, name: string) {
	await click(browser, 'rename-chat');
	await fill(browser, 'rename-chat-input', name);
	await click(browser, 'save-chat-name');
}

export async function expectChatName(
	browser: WebdriverIO.Browser,
	name: string,
) {
	await waitForTexts(browser, 'chat-name', [name]);
}

export async function leaveChat(browser: WebdriverIO.Browser) {
	await click(browser, 'leave-chat');
}

export async function goBack(browser: WebdriverIO.Browser) {
	await click(browser, 'back');
}

/** Waits for the message to show before returning, as a person would before
 * sending the next: two create commands in flight at once run side by side
 * in the backend, and the later one can be timestamped first. */
export async function createMessage(
	browser: WebdriverIO.Browser,
	text: string,
) {
	await fill(browser, 'new-message-text', text);
	await click(browser, 'create-message');
	await expectNewestMessages(browser, [text]);
}

export async function editMessage(
	browser: WebdriverIO.Browser,
	from: string,
	to: string,
) {
	const row = await rowWithText(browser, 'message', 'message-text', from);
	await row.$('[data-testid="edit-message"]').click();
	const input = row.$('[data-testid="edit-message-input"]');
	await input.waitForDisplayed();
	await input.clearValue();
	await input.setValue(to);
	await row.$('[data-testid="save-message"]').click();
}

export async function deleteMessage(
	browser: WebdriverIO.Browser,
	text: string,
) {
	const row = await rowWithText(browser, 'message', 'message-text', text);
	await row.$('[data-testid="delete-message"]').click();
}

/** Every message shown, oldest first. */
export async function expectMessages(
	browser: WebdriverIO.Browser,
	messages: string[],
) {
	if (messages.length === 0) {
		await byTestId(browser, 'no-messages').waitForDisplayed();
		return;
	}
	await waitForTexts(browser, 'message-text', messages);
}

/** The newest messages shown, oldest first, whatever is above them: how
 * many older ones a chat keeps showing is up to each branch. */
export async function expectNewestMessages(
	browser: WebdriverIO.Browser,
	messages: string[],
) {
	await waitForTexts(browser, 'message-text', messages, all =>
		all.slice(-messages.length),
	);
}

/** Loads older messages until `text` is the first one shown. */
export async function loadOlderUntil(
	browser: WebdriverIO.Browser,
	text: string,
) {
	await browser.waitUntil(
		async () => {
			const [first] = await texts(browser, 'message-text');
			if (first === text) return true;
			const loadOlder = byTestId(browser, 'load-older');
			if (await loadOlder.isClickable().catch(() => false))
				await loadOlder.click();
			return false;
		},
		{ interval: 300, timeoutMsg: `"${text}" never became the first message` },
	);
}

export async function expectGreeting(
	browser: WebdriverIO.Browser,
	text: string,
) {
	await waitForTexts(browser, 'greeting', [text]);
}
