import { after, before, describe, it } from 'node:test';

import { type Agent, freshDataDir, launch } from './app.ts';
import * as ui from './ui.ts';

/** The same spec runs on every branch: only the reactivity pattern behind the
 * UI changes. Steps run in order and share the two agents. */
describe('profile and todos', () => {
	const aliceDir = freshDataDir('alice');
	const bobDir = freshDataDir('bob');
	let alice: Agent;
	let bob: Agent;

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

	it('creates, edits and deletes todos', async () => {
		await ui.expectTodos(alice.browser, []);
		await ui.addTodo(alice.browser, 'Milk');
		await ui.addTodo(alice.browser, 'Eggs');
		await ui.addTodo(alice.browser, 'Bread');
		await ui.expectTodos(alice.browser, ['Milk', 'Eggs', 'Bread']);

		await ui.editTodo(alice.browser, 'Milk', 'Oat milk');
		await ui.expectTodos(alice.browser, ['Oat milk', 'Eggs', 'Bread']);

		await ui.deleteTodo(alice.browser, 'Eggs');
		await ui.expectTodos(alice.browser, ['Oat milk', 'Bread']);
	});

	it('shows the todos on a peer without any interaction', async () => {
		await ui.expectTodos(bob.browser, ['Oat milk', 'Bread']);
	});

	it("keeps a peer's profile to that peer", async () => {
		await ui.expectNoProfile(bob.browser);
	});

	it("shows a peer's edits without any interaction", async () => {
		await ui.addTodo(bob.browser, 'Coffee');
		await ui.expectTodos(alice.browser, ['Oat milk', 'Bread', 'Coffee']);

		await ui.editTodo(alice.browser, 'Bread', 'Rye bread');
		await ui.expectTodos(bob.browser, ['Oat milk', 'Rye bread', 'Coffee']);

		await ui.deleteTodo(bob.browser, 'Oat milk');
		await ui.expectTodos(alice.browser, ['Rye bread', 'Coffee']);
	});

	it('keeps everything after a restart', async () => {
		await alice.stop();
		alice = await launch('alice', aliceDir, 4445);
		await ui.expectProfile(alice.browser, 'Alice B');
		await ui.expectTodos(alice.browser, ['Rye bread', 'Coffee']);
	});
});
