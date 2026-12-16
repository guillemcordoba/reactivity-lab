/* eslint-disable */
import type { TypedDocumentNode as DocumentNode } from '@graphql-typed-document-node/core';
/** Internal type. DO NOT USE DIRECTLY. */
type Exact<T extends { [key: string]: unknown }> = { [K in keyof T]: T[K] };
/** Internal type. DO NOT USE DIRECTLY. */
export type Incremental<T> =
	| T
	| {
			[P in keyof T]?: P extends ' $fragmentName' | '__typename' ? T[P] : never;
	  };
export type MyProfileQueryVariables = Exact<{ [key: string]: never }>;

export type MyProfileQuery = { myProfile: { name: string } | null };

export type SetMyProfileMutationVariables = Exact<{
	name: string;
}>;

export type SetMyProfileMutation = { setMyProfile: { name: string } };

export type ProjectsQueryVariables = Exact<{ [key: string]: never }>;

export type ProjectsQuery = { projects: Array<{ id: string; name: string }> };

export type TasksQueryVariables = Exact<{
	projectId: string | number;
}>;

export type TasksQuery = {
	tasks: Array<{ id: string; projectId: string; text: string }>;
};

export type CreateProjectMutationVariables = Exact<{
	name: string;
}>;

export type CreateProjectMutation = {
	createProject: { id: string; name: string };
};

export type JoinProjectMutationVariables = Exact<{
	projectId: string | number;
}>;

export type JoinProjectMutation = { joinProject: { id: string; name: string } };

export type LeaveProjectMutationVariables = Exact<{
	projectId: string | number;
}>;

export type LeaveProjectMutation = { leaveProject: string };

export type RenameProjectMutationVariables = Exact<{
	projectId: string | number;
	name: string;
}>;

export type RenameProjectMutation = {
	renameProject: { id: string; name: string };
};

export type AddTaskMutationVariables = Exact<{
	projectId: string | number;
	text: string;
}>;

export type AddTaskMutation = {
	addTask: { id: string; projectId: string; text: string };
};

export type UpdateTaskMutationVariables = Exact<{
	projectId: string | number;
	taskId: string | number;
	text: string;
}>;

export type UpdateTaskMutation = {
	updateTask: { id: string; projectId: string; text: string };
};

export type DeleteTaskMutationVariables = Exact<{
	projectId: string | number;
	taskId: string | number;
}>;

export type DeleteTaskMutation = { deleteTask: string };

export const MyProfileDocument = {
	kind: 'Document',
	definitions: [
		{
			kind: 'OperationDefinition',
			operation: 'query',
			name: { kind: 'Name', value: 'MyProfile' },
			selectionSet: {
				kind: 'SelectionSet',
				selections: [
					{
						kind: 'Field',
						name: { kind: 'Name', value: 'myProfile' },
						selectionSet: {
							kind: 'SelectionSet',
							selections: [
								{ kind: 'Field', name: { kind: 'Name', value: 'name' } },
							],
						},
					},
				],
			},
		},
	],
} as unknown as DocumentNode<MyProfileQuery, MyProfileQueryVariables>;
export const SetMyProfileDocument = {
	kind: 'Document',
	definitions: [
		{
			kind: 'OperationDefinition',
			operation: 'mutation',
			name: { kind: 'Name', value: 'SetMyProfile' },
			variableDefinitions: [
				{
					kind: 'VariableDefinition',
					variable: { kind: 'Variable', name: { kind: 'Name', value: 'name' } },
					type: {
						kind: 'NonNullType',
						type: {
							kind: 'NamedType',
							name: { kind: 'Name', value: 'String' },
						},
					},
				},
			],
			selectionSet: {
				kind: 'SelectionSet',
				selections: [
					{
						kind: 'Field',
						name: { kind: 'Name', value: 'setMyProfile' },
						arguments: [
							{
								kind: 'Argument',
								name: { kind: 'Name', value: 'profile' },
								value: {
									kind: 'ObjectValue',
									fields: [
										{
											kind: 'ObjectField',
											name: { kind: 'Name', value: 'name' },
											value: {
												kind: 'Variable',
												name: { kind: 'Name', value: 'name' },
											},
										},
									],
								},
							},
						],
						selectionSet: {
							kind: 'SelectionSet',
							selections: [
								{ kind: 'Field', name: { kind: 'Name', value: 'name' } },
							],
						},
					},
				],
			},
		},
	],
} as unknown as DocumentNode<
	SetMyProfileMutation,
	SetMyProfileMutationVariables
>;
export const ProjectsDocument = {
	kind: 'Document',
	definitions: [
		{
			kind: 'OperationDefinition',
			operation: 'query',
			name: { kind: 'Name', value: 'Projects' },
			selectionSet: {
				kind: 'SelectionSet',
				selections: [
					{
						kind: 'Field',
						name: { kind: 'Name', value: 'projects' },
						selectionSet: {
							kind: 'SelectionSet',
							selections: [
								{ kind: 'Field', name: { kind: 'Name', value: 'id' } },
								{ kind: 'Field', name: { kind: 'Name', value: 'name' } },
							],
						},
					},
				],
			},
		},
	],
} as unknown as DocumentNode<ProjectsQuery, ProjectsQueryVariables>;
export const TasksDocument = {
	kind: 'Document',
	definitions: [
		{
			kind: 'OperationDefinition',
			operation: 'query',
			name: { kind: 'Name', value: 'Tasks' },
			variableDefinitions: [
				{
					kind: 'VariableDefinition',
					variable: {
						kind: 'Variable',
						name: { kind: 'Name', value: 'projectId' },
					},
					type: {
						kind: 'NonNullType',
						type: { kind: 'NamedType', name: { kind: 'Name', value: 'ID' } },
					},
				},
			],
			selectionSet: {
				kind: 'SelectionSet',
				selections: [
					{
						kind: 'Field',
						name: { kind: 'Name', value: 'tasks' },
						arguments: [
							{
								kind: 'Argument',
								name: { kind: 'Name', value: 'projectId' },
								value: {
									kind: 'Variable',
									name: { kind: 'Name', value: 'projectId' },
								},
							},
						],
						selectionSet: {
							kind: 'SelectionSet',
							selections: [
								{ kind: 'Field', name: { kind: 'Name', value: 'id' } },
								{ kind: 'Field', name: { kind: 'Name', value: 'projectId' } },
								{ kind: 'Field', name: { kind: 'Name', value: 'text' } },
							],
						},
					},
				],
			},
		},
	],
} as unknown as DocumentNode<TasksQuery, TasksQueryVariables>;
export const CreateProjectDocument = {
	kind: 'Document',
	definitions: [
		{
			kind: 'OperationDefinition',
			operation: 'mutation',
			name: { kind: 'Name', value: 'CreateProject' },
			variableDefinitions: [
				{
					kind: 'VariableDefinition',
					variable: { kind: 'Variable', name: { kind: 'Name', value: 'name' } },
					type: {
						kind: 'NonNullType',
						type: {
							kind: 'NamedType',
							name: { kind: 'Name', value: 'String' },
						},
					},
				},
			],
			selectionSet: {
				kind: 'SelectionSet',
				selections: [
					{
						kind: 'Field',
						name: { kind: 'Name', value: 'createProject' },
						arguments: [
							{
								kind: 'Argument',
								name: { kind: 'Name', value: 'name' },
								value: {
									kind: 'Variable',
									name: { kind: 'Name', value: 'name' },
								},
							},
						],
						selectionSet: {
							kind: 'SelectionSet',
							selections: [
								{ kind: 'Field', name: { kind: 'Name', value: 'id' } },
								{ kind: 'Field', name: { kind: 'Name', value: 'name' } },
							],
						},
					},
				],
			},
		},
	],
} as unknown as DocumentNode<
	CreateProjectMutation,
	CreateProjectMutationVariables
>;
export const JoinProjectDocument = {
	kind: 'Document',
	definitions: [
		{
			kind: 'OperationDefinition',
			operation: 'mutation',
			name: { kind: 'Name', value: 'JoinProject' },
			variableDefinitions: [
				{
					kind: 'VariableDefinition',
					variable: {
						kind: 'Variable',
						name: { kind: 'Name', value: 'projectId' },
					},
					type: {
						kind: 'NonNullType',
						type: { kind: 'NamedType', name: { kind: 'Name', value: 'ID' } },
					},
				},
			],
			selectionSet: {
				kind: 'SelectionSet',
				selections: [
					{
						kind: 'Field',
						name: { kind: 'Name', value: 'joinProject' },
						arguments: [
							{
								kind: 'Argument',
								name: { kind: 'Name', value: 'projectId' },
								value: {
									kind: 'Variable',
									name: { kind: 'Name', value: 'projectId' },
								},
							},
						],
						selectionSet: {
							kind: 'SelectionSet',
							selections: [
								{ kind: 'Field', name: { kind: 'Name', value: 'id' } },
								{ kind: 'Field', name: { kind: 'Name', value: 'name' } },
							],
						},
					},
				],
			},
		},
	],
} as unknown as DocumentNode<JoinProjectMutation, JoinProjectMutationVariables>;
export const LeaveProjectDocument = {
	kind: 'Document',
	definitions: [
		{
			kind: 'OperationDefinition',
			operation: 'mutation',
			name: { kind: 'Name', value: 'LeaveProject' },
			variableDefinitions: [
				{
					kind: 'VariableDefinition',
					variable: {
						kind: 'Variable',
						name: { kind: 'Name', value: 'projectId' },
					},
					type: {
						kind: 'NonNullType',
						type: { kind: 'NamedType', name: { kind: 'Name', value: 'ID' } },
					},
				},
			],
			selectionSet: {
				kind: 'SelectionSet',
				selections: [
					{
						kind: 'Field',
						name: { kind: 'Name', value: 'leaveProject' },
						arguments: [
							{
								kind: 'Argument',
								name: { kind: 'Name', value: 'projectId' },
								value: {
									kind: 'Variable',
									name: { kind: 'Name', value: 'projectId' },
								},
							},
						],
					},
				],
			},
		},
	],
} as unknown as DocumentNode<
	LeaveProjectMutation,
	LeaveProjectMutationVariables
>;
export const RenameProjectDocument = {
	kind: 'Document',
	definitions: [
		{
			kind: 'OperationDefinition',
			operation: 'mutation',
			name: { kind: 'Name', value: 'RenameProject' },
			variableDefinitions: [
				{
					kind: 'VariableDefinition',
					variable: {
						kind: 'Variable',
						name: { kind: 'Name', value: 'projectId' },
					},
					type: {
						kind: 'NonNullType',
						type: { kind: 'NamedType', name: { kind: 'Name', value: 'ID' } },
					},
				},
				{
					kind: 'VariableDefinition',
					variable: { kind: 'Variable', name: { kind: 'Name', value: 'name' } },
					type: {
						kind: 'NonNullType',
						type: {
							kind: 'NamedType',
							name: { kind: 'Name', value: 'String' },
						},
					},
				},
			],
			selectionSet: {
				kind: 'SelectionSet',
				selections: [
					{
						kind: 'Field',
						name: { kind: 'Name', value: 'renameProject' },
						arguments: [
							{
								kind: 'Argument',
								name: { kind: 'Name', value: 'projectId' },
								value: {
									kind: 'Variable',
									name: { kind: 'Name', value: 'projectId' },
								},
							},
							{
								kind: 'Argument',
								name: { kind: 'Name', value: 'name' },
								value: {
									kind: 'Variable',
									name: { kind: 'Name', value: 'name' },
								},
							},
						],
						selectionSet: {
							kind: 'SelectionSet',
							selections: [
								{ kind: 'Field', name: { kind: 'Name', value: 'id' } },
								{ kind: 'Field', name: { kind: 'Name', value: 'name' } },
							],
						},
					},
				],
			},
		},
	],
} as unknown as DocumentNode<
	RenameProjectMutation,
	RenameProjectMutationVariables
>;
export const AddTaskDocument = {
	kind: 'Document',
	definitions: [
		{
			kind: 'OperationDefinition',
			operation: 'mutation',
			name: { kind: 'Name', value: 'AddTask' },
			variableDefinitions: [
				{
					kind: 'VariableDefinition',
					variable: {
						kind: 'Variable',
						name: { kind: 'Name', value: 'projectId' },
					},
					type: {
						kind: 'NonNullType',
						type: { kind: 'NamedType', name: { kind: 'Name', value: 'ID' } },
					},
				},
				{
					kind: 'VariableDefinition',
					variable: { kind: 'Variable', name: { kind: 'Name', value: 'text' } },
					type: {
						kind: 'NonNullType',
						type: {
							kind: 'NamedType',
							name: { kind: 'Name', value: 'String' },
						},
					},
				},
			],
			selectionSet: {
				kind: 'SelectionSet',
				selections: [
					{
						kind: 'Field',
						name: { kind: 'Name', value: 'addTask' },
						arguments: [
							{
								kind: 'Argument',
								name: { kind: 'Name', value: 'projectId' },
								value: {
									kind: 'Variable',
									name: { kind: 'Name', value: 'projectId' },
								},
							},
							{
								kind: 'Argument',
								name: { kind: 'Name', value: 'text' },
								value: {
									kind: 'Variable',
									name: { kind: 'Name', value: 'text' },
								},
							},
						],
						selectionSet: {
							kind: 'SelectionSet',
							selections: [
								{ kind: 'Field', name: { kind: 'Name', value: 'id' } },
								{ kind: 'Field', name: { kind: 'Name', value: 'projectId' } },
								{ kind: 'Field', name: { kind: 'Name', value: 'text' } },
							],
						},
					},
				],
			},
		},
	],
} as unknown as DocumentNode<AddTaskMutation, AddTaskMutationVariables>;
export const UpdateTaskDocument = {
	kind: 'Document',
	definitions: [
		{
			kind: 'OperationDefinition',
			operation: 'mutation',
			name: { kind: 'Name', value: 'UpdateTask' },
			variableDefinitions: [
				{
					kind: 'VariableDefinition',
					variable: {
						kind: 'Variable',
						name: { kind: 'Name', value: 'projectId' },
					},
					type: {
						kind: 'NonNullType',
						type: { kind: 'NamedType', name: { kind: 'Name', value: 'ID' } },
					},
				},
				{
					kind: 'VariableDefinition',
					variable: {
						kind: 'Variable',
						name: { kind: 'Name', value: 'taskId' },
					},
					type: {
						kind: 'NonNullType',
						type: { kind: 'NamedType', name: { kind: 'Name', value: 'ID' } },
					},
				},
				{
					kind: 'VariableDefinition',
					variable: { kind: 'Variable', name: { kind: 'Name', value: 'text' } },
					type: {
						kind: 'NonNullType',
						type: {
							kind: 'NamedType',
							name: { kind: 'Name', value: 'String' },
						},
					},
				},
			],
			selectionSet: {
				kind: 'SelectionSet',
				selections: [
					{
						kind: 'Field',
						name: { kind: 'Name', value: 'updateTask' },
						arguments: [
							{
								kind: 'Argument',
								name: { kind: 'Name', value: 'projectId' },
								value: {
									kind: 'Variable',
									name: { kind: 'Name', value: 'projectId' },
								},
							},
							{
								kind: 'Argument',
								name: { kind: 'Name', value: 'taskId' },
								value: {
									kind: 'Variable',
									name: { kind: 'Name', value: 'taskId' },
								},
							},
							{
								kind: 'Argument',
								name: { kind: 'Name', value: 'text' },
								value: {
									kind: 'Variable',
									name: { kind: 'Name', value: 'text' },
								},
							},
						],
						selectionSet: {
							kind: 'SelectionSet',
							selections: [
								{ kind: 'Field', name: { kind: 'Name', value: 'id' } },
								{ kind: 'Field', name: { kind: 'Name', value: 'projectId' } },
								{ kind: 'Field', name: { kind: 'Name', value: 'text' } },
							],
						},
					},
				],
			},
		},
	],
} as unknown as DocumentNode<UpdateTaskMutation, UpdateTaskMutationVariables>;
export const DeleteTaskDocument = {
	kind: 'Document',
	definitions: [
		{
			kind: 'OperationDefinition',
			operation: 'mutation',
			name: { kind: 'Name', value: 'DeleteTask' },
			variableDefinitions: [
				{
					kind: 'VariableDefinition',
					variable: {
						kind: 'Variable',
						name: { kind: 'Name', value: 'projectId' },
					},
					type: {
						kind: 'NonNullType',
						type: { kind: 'NamedType', name: { kind: 'Name', value: 'ID' } },
					},
				},
				{
					kind: 'VariableDefinition',
					variable: {
						kind: 'Variable',
						name: { kind: 'Name', value: 'taskId' },
					},
					type: {
						kind: 'NonNullType',
						type: { kind: 'NamedType', name: { kind: 'Name', value: 'ID' } },
					},
				},
			],
			selectionSet: {
				kind: 'SelectionSet',
				selections: [
					{
						kind: 'Field',
						name: { kind: 'Name', value: 'deleteTask' },
						arguments: [
							{
								kind: 'Argument',
								name: { kind: 'Name', value: 'projectId' },
								value: {
									kind: 'Variable',
									name: { kind: 'Name', value: 'projectId' },
								},
							},
							{
								kind: 'Argument',
								name: { kind: 'Name', value: 'taskId' },
								value: {
									kind: 'Variable',
									name: { kind: 'Name', value: 'taskId' },
								},
							},
						],
					},
				],
			},
		},
	],
} as unknown as DocumentNode<DeleteTaskMutation, DeleteTaskMutationVariables>;
