import { after, before, describe, it } from 'node:test';

import { type Agent, freshDataDir, launch } from './app.ts';
import * as ui from './ui.ts';

/** The same spec runs on every branch: only the reactivity pattern behind the
 * UI changes. Steps run in order and share the two agents. */
describe('profile, projects and tasks', () => {
	const aliceDir = freshDataDir('alice');
	const bobDir = freshDataDir('bob');
	let alice: Agent;
	let bob: Agent;
	let groceriesId: string;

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

	it('shows created projects without reloading', async () => {
		await ui.expectProjects(alice.browser, []);
		await ui.createProject(alice.browser, 'Groceries');
		await ui.expectProjects(alice.browser, ['Groceries']);
		await ui.createProject(alice.browser, 'Chores');
		await ui.expectProjects(alice.browser, ['Groceries', 'Chores']);
		await ui.expectProjectTaskCounts(
			alice.browser,
			['0 tasks', '0 tasks'],
			'0 tasks across 2 projects',
		);
		await ui.expectGreeting(alice.browser, 'Alice B · 2 projects');
	});

	it('creates, edits and deletes tasks in a project', async () => {
		await ui.openProject(alice.browser, 'Groceries');
		groceriesId = await ui.projectId(alice.browser);
		await ui.expectTasks(alice.browser, []);
		await ui.addTask(alice.browser, 'Milk');
		await ui.addTask(alice.browser, 'Eggs');
		await ui.addTask(alice.browser, 'Bread');
		await ui.expectTasks(alice.browser, ['Milk', 'Eggs', 'Bread']);
		await ui.expectTaskCount(alice.browser, '3 tasks');

		await ui.editTask(alice.browser, 'Milk', 'Oat milk');
		await ui.expectTasks(alice.browser, ['Oat milk', 'Eggs', 'Bread']);

		await ui.deleteTask(alice.browser, 'Eggs');
		await ui.expectTasks(alice.browser, ['Oat milk', 'Bread']);
		await ui.expectTaskCount(alice.browser, '2 tasks');
	});

	it('keeps each project to its own tasks', async () => {
		await ui.goBack(alice.browser);
		await ui.openProject(alice.browser, 'Chores');
		await ui.expectTasks(alice.browser, []);
		await ui.addTask(alice.browser, 'Laundry');
		await ui.expectTasks(alice.browser, ['Laundry']);
		await ui.expectTaskCount(alice.browser, '1 task');

		await ui.goBack(alice.browser);
		await ui.expectProjectTaskCounts(
			alice.browser,
			['2 tasks', '1 task'],
			'3 tasks across 2 projects',
		);
		await ui.openProject(alice.browser, 'Groceries');
		await ui.expectTasks(alice.browser, ['Oat milk', 'Bread']);
	});

	it('syncs a project to a peer that joins it by id', async () => {
		await ui.expectProjects(bob.browser, []);
		await ui.joinProject(bob.browser, groceriesId);
		await ui.expectProjects(bob.browser, ['Groceries']);
		await ui.openProject(bob.browser, 'Groceries');
		await ui.expectTasks(bob.browser, ['Oat milk', 'Bread']);
	});

	it("shows a peer's edits without any interaction", async () => {
		await ui.addTask(bob.browser, 'Coffee');
		await ui.expectTasks(alice.browser, ['Oat milk', 'Bread', 'Coffee']);

		await ui.editTask(alice.browser, 'Bread', 'Rye bread');
		await ui.expectTasks(bob.browser, ['Oat milk', 'Rye bread', 'Coffee']);

		await ui.deleteTask(bob.browser, 'Oat milk');
		await ui.expectTasks(alice.browser, ['Rye bread', 'Coffee']);

		await ui.renameProject(bob.browser, 'Weekly groceries');
		await ui.expectProjectName(alice.browser, 'Weekly groceries');
	});

	it('keeps everything after a restart', async () => {
		await alice.stop();
		alice = await launch('alice', aliceDir, 4445);
		await ui.expectProfile(alice.browser, 'Alice B');
		await ui.expectProjects(alice.browser, ['Weekly groceries', 'Chores']);
		await ui.expectProjectTaskCounts(
			alice.browser,
			['2 tasks', '1 task'],
			'3 tasks across 2 projects',
		);

		// A peer's task in a project Alice has not opened since the restart.
		await ui.addTask(bob.browser, 'Tea');
		await ui.expectProjectTaskCounts(
			alice.browser,
			['3 tasks', '1 task'],
			'4 tasks across 2 projects',
		);
		await ui.openProject(alice.browser, 'Weekly groceries');
		await ui.expectTasks(alice.browser, ['Rye bread', 'Coffee', 'Tea']);
	});

	it('leaves a project without taking it from the peer', async () => {
		await ui.leaveProject(alice.browser);
		await ui.expectProjects(alice.browser, ['Chores']);
		await ui.expectProjectTaskCounts(
			alice.browser,
			['1 task'],
			'1 task across 1 project',
		);
		await ui.expectGreeting(alice.browser, 'Alice B · 1 project');

		await ui.goBack(bob.browser);
		await ui.expectProjects(bob.browser, ['Weekly groceries']);
		await ui.expectNoProfile(bob.browser);
	});
});
