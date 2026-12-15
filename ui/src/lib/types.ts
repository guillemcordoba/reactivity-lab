// Hand-written mirrors of the Rust types in crates/todo-node/src/model.rs
// and events.rs.

declare const todoIdBrand: unique symbol;

export type TodoId = string & { [todoIdBrand]: true };

export interface Profile {
	name: string;
}

export interface Todo {
	id: TodoId;
	text: string;
}

export type ProfileEvent = { type: 'profileSet'; profile: Profile };

export type TodoListEvent =
	| { type: 'todoUpserted'; todo: Todo }
	| { type: 'todoRemoved'; todoId: TodoId };
