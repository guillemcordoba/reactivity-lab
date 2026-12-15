import { invoke } from '@tauri-apps/api/core';

import type { Profile, Todo, TodoId } from './types';

/** The Tauri commands in src-tauri/src/commands.rs, typed. */
export const client = {
	myProfile: () => invoke<Profile | null>('my_profile'),
	setMyProfile: (profile: Profile) =>
		invoke<void>('set_my_profile', { profile }),
	todos: () => invoke<Todo[]>('todos'),
	addTodo: (text: string) => invoke<TodoId>('add_todo', { text }),
	updateTodo: (todoId: TodoId, text: string) =>
		invoke<void>('update_todo', { todoId, text }),
	deleteTodo: (todoId: TodoId) => invoke<void>('delete_todo', { todoId }),
};
