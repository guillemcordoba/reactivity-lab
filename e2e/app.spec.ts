import { after, before, describe, it } from 'node:test';

import { type Agent, freshDataDir, launch } from './app.ts';
import * as ui from './ui.ts';

/** `m1` … `m{n}`. */
function numbered(from: number, to: number): string[] {
	return Array.from({ length: to - from + 1 }, (_, i) => `m${from + i}`);
}

/** The same spec runs on every branch: only the reactivity pattern behind the
 * UI changes. Steps run in order and share the two agents. A chat shows 10
 * messages a page. */
describe('profile, chats and messages', () => {
	const aliceDir = freshDataDir('alice');
	const bobDir = freshDataDir('bob');
	let alice: Agent;
	let bob: Agent;
	let groceriesId: string;
	let choresId: string;

	before(async () => {
		[alice, bob] = await Promise.all([
			launch('alice', aliceDir, 4445),
			launch('bob', bobDir, 4446),
		]);
	});

	after(async () => {
		await Promise.all([alice?.stop(), bob?.stop()]);
	});

	it('shows a created profile without reloading', async () => {
		await ui.expectNoProfile(alice.browser);
		await ui.createProfile(alice.browser, 'Alice');
		await ui.expectProfile(alice.browser, 'Alice');

		await ui.renameProfile(alice.browser, 'Alice B');
		await ui.expectProfile(alice.browser, 'Alice B');
	});

	it('shows created chats without reloading', async () => {
		await ui.expectChats(alice.browser, []);
		await ui.createChat(alice.browser, 'Groceries');
		await ui.expectChats(alice.browser, ['Groceries']);
		await ui.createChat(alice.browser, 'Chores');
		await ui.expectChats(alice.browser, ['Groceries', 'Chores']);
		await ui.expectChatPreviews(alice.browser, ['No messages', 'No messages']);
		await ui.expectGreeting(alice.browser, 'Alice B · 2 chats');
	});

	it('pages a chat longer than a page', async () => {
		await ui.openChat(alice.browser, 'Chores');
		choresId = await ui.chatId(alice.browser);
		await ui.goBack(alice.browser);
		await ui.openChat(alice.browser, 'Groceries');
		groceriesId = await ui.chatId(alice.browser);
		await ui.expectMessages(alice.browser, []);
		for (const text of numbered(1, 12)) {
			await ui.createMessage(alice.browser, text);
		}
		await ui.expectNewestMessages(alice.browser, numbered(3, 12));
		await ui.loadOlderUntil(alice.browser, 'm1');
		await ui.expectMessages(alice.browser, numbered(1, 12));
	});

	it('edits and deletes messages', async () => {
		await ui.editMessage(alice.browser, 'm12', 'm12 edited');
		await ui.deleteMessage(alice.browser, 'm11');
		await ui.expectNewestMessages(alice.browser, ['m9', 'm10', 'm12 edited']);
	});

	it('syncs chats to a peer that joins them by id, history included', async () => {
		await ui.expectChats(bob.browser, []);
		await ui.joinChat(bob.browser, groceriesId);
		await ui.expectChats(bob.browser, ['Groceries']);
		await ui.joinChat(bob.browser, choresId);
		await ui.expectChats(bob.browser, ['Groceries', 'Chores']);

		await ui.openChat(bob.browser, 'Groceries');
		const history = [...numbered(1, 10), 'm12 edited'];
		// Not a whole page: a page read while the history syncs is anchored to
		// what had arrived, and a patch branch reduces later arrivals into it.
		await ui.expectNewestMessages(bob.browser, history.slice(-5));
		await ui.loadOlderUntil(bob.browser, 'm1');
		await ui.expectMessages(bob.browser, history);
	});

	it("shows a peer's messages, edits and deletes without any interaction", async () => {
		await ui.createMessage(alice.browser, 'Hello Bob');
		await ui.expectNewestMessages(bob.browser, ['m12 edited', 'Hello Bob']);

		await ui.editMessage(alice.browser, 'Hello Bob', 'Hello Bob!');
		await ui.expectNewestMessages(bob.browser, ['m12 edited', 'Hello Bob!']);

		await ui.createMessage(bob.browser, 'Hi Alice');
		await ui.expectNewestMessages(alice.browser, ['Hello Bob!', 'Hi Alice']);

		await ui.deleteMessage(alice.browser, 'Hello Bob!');
		await ui.expectNewestMessages(bob.browser, ['m12 edited', 'Hi Alice']);

		await ui.renameChat(bob.browser, 'Weekly groceries');
		await ui.expectChatName(alice.browser, 'Weekly groceries');
	});

	it('reorders the chat list when a message arrives in a chat not open', async () => {
		await ui.goBack(alice.browser);
		await ui.expectChats(alice.browser, ['Weekly groceries', 'Chores']);
		await ui.expectChatPreviews(alice.browser, ['Hi Alice', 'No messages']);

		await ui.goBack(bob.browser);
		await ui.openChat(bob.browser, 'Chores');
		await ui.createMessage(bob.browser, 'Chores today?');
		await ui.expectChats(alice.browser, ['Chores', 'Weekly groceries']);
		await ui.expectChatPreviews(alice.browser, ['Chores today?', 'Hi Alice']);
	});

	it('keeps everything after a restart', async () => {
		await alice.stop();
		alice = await launch('alice', aliceDir, 4445);
		await ui.expectProfile(alice.browser, 'Alice B');
		await ui.expectChats(alice.browser, ['Chores', 'Weekly groceries']);
		await ui.expectChatPreviews(alice.browser, ['Chores today?', 'Hi Alice']);

		await ui.goBack(bob.browser);
		await ui.openChat(bob.browser, 'Weekly groceries');
		await ui.createMessage(bob.browser, 'Back?');
		await ui.expectChats(alice.browser, ['Weekly groceries', 'Chores']);
		await ui.openChat(alice.browser, 'Weekly groceries');
		await ui.expectNewestMessages(alice.browser, ['Hi Alice', 'Back?']);
	});

	it('leaves a chat without taking it from the peer', async () => {
		await ui.leaveChat(alice.browser);
		await ui.expectChats(alice.browser, ['Chores']);
		await ui.expectGreeting(alice.browser, 'Alice B · 1 chat');

		await ui.goBack(bob.browser);
		await ui.expectChats(bob.browser, ['Weekly groceries', 'Chores']);
		await ui.expectNoProfile(bob.browser);
	});
});
