/* eslint-disable */
import * as types from './graphql';
import type { TypedDocumentNode as DocumentNode } from '@graphql-typed-document-node/core';

/**
 * Map of all GraphQL operations in the project.
 *
 * This map has several performance disadvantages:
 * 1. It is not tree-shakeable, so it will include all operations in the project.
 * 2. It is not minifiable, so the string of a GraphQL query will be multiple times inside the bundle.
 * 3. It does not support dead code elimination, so it will add unused operations.
 *
 * Therefore it is highly recommended to use the babel or swc plugin for production.
 * Learn more about it here: https://the-guild.dev/graphql/codegen/plugins/presets/preset-client#reducing-bundle-size
 */
type Documents = {
	'\n\tquery MyProfile {\n\t\tmyProfile {\n\t\t\tname\n\t\t}\n\t}\n': typeof types.MyProfileDocument;
	'\n\tmutation SetMyProfile($name: String!) {\n\t\tsetMyProfile(profile: { name: $name }) {\n\t\t\tname\n\t\t}\n\t}\n': typeof types.SetMyProfileDocument;
	'\n\tquery Projects {\n\t\tprojects {\n\t\t\tid\n\t\t\tname\n\t\t}\n\t}\n': typeof types.ProjectsDocument;
	'\n\tquery Tasks($projectId: ID!) {\n\t\ttasks(projectId: $projectId) {\n\t\t\tid\n\t\t\tprojectId\n\t\t\ttext\n\t\t}\n\t}\n': typeof types.TasksDocument;
	'\n\tmutation CreateProject($name: String!) {\n\t\tcreateProject(name: $name) {\n\t\t\tid\n\t\t\tname\n\t\t}\n\t}\n': typeof types.CreateProjectDocument;
	'\n\tmutation JoinProject($projectId: ID!) {\n\t\tjoinProject(projectId: $projectId) {\n\t\t\tid\n\t\t\tname\n\t\t}\n\t}\n': typeof types.JoinProjectDocument;
	'\n\tmutation LeaveProject($projectId: ID!) {\n\t\tleaveProject(projectId: $projectId)\n\t}\n': typeof types.LeaveProjectDocument;
	'\n\tmutation RenameProject($projectId: ID!, $name: String!) {\n\t\trenameProject(projectId: $projectId, name: $name) {\n\t\t\tid\n\t\t\tname\n\t\t}\n\t}\n': typeof types.RenameProjectDocument;
	'\n\tmutation AddTask($projectId: ID!, $text: String!) {\n\t\taddTask(projectId: $projectId, text: $text) {\n\t\t\tid\n\t\t\tprojectId\n\t\t\ttext\n\t\t}\n\t}\n': typeof types.AddTaskDocument;
	'\n\tmutation UpdateTask($projectId: ID!, $taskId: ID!, $text: String!) {\n\t\tupdateTask(projectId: $projectId, taskId: $taskId, text: $text) {\n\t\t\tid\n\t\t\tprojectId\n\t\t\ttext\n\t\t}\n\t}\n': typeof types.UpdateTaskDocument;
	'\n\tmutation DeleteTask($projectId: ID!, $taskId: ID!) {\n\t\tdeleteTask(projectId: $projectId, taskId: $taskId)\n\t}\n': typeof types.DeleteTaskDocument;
};
const documents: Documents = {
	'\n\tquery MyProfile {\n\t\tmyProfile {\n\t\t\tname\n\t\t}\n\t}\n':
		types.MyProfileDocument,
	'\n\tmutation SetMyProfile($name: String!) {\n\t\tsetMyProfile(profile: { name: $name }) {\n\t\t\tname\n\t\t}\n\t}\n':
		types.SetMyProfileDocument,
	'\n\tquery Projects {\n\t\tprojects {\n\t\t\tid\n\t\t\tname\n\t\t}\n\t}\n':
		types.ProjectsDocument,
	'\n\tquery Tasks($projectId: ID!) {\n\t\ttasks(projectId: $projectId) {\n\t\t\tid\n\t\t\tprojectId\n\t\t\ttext\n\t\t}\n\t}\n':
		types.TasksDocument,
	'\n\tmutation CreateProject($name: String!) {\n\t\tcreateProject(name: $name) {\n\t\t\tid\n\t\t\tname\n\t\t}\n\t}\n':
		types.CreateProjectDocument,
	'\n\tmutation JoinProject($projectId: ID!) {\n\t\tjoinProject(projectId: $projectId) {\n\t\t\tid\n\t\t\tname\n\t\t}\n\t}\n':
		types.JoinProjectDocument,
	'\n\tmutation LeaveProject($projectId: ID!) {\n\t\tleaveProject(projectId: $projectId)\n\t}\n':
		types.LeaveProjectDocument,
	'\n\tmutation RenameProject($projectId: ID!, $name: String!) {\n\t\trenameProject(projectId: $projectId, name: $name) {\n\t\t\tid\n\t\t\tname\n\t\t}\n\t}\n':
		types.RenameProjectDocument,
	'\n\tmutation AddTask($projectId: ID!, $text: String!) {\n\t\taddTask(projectId: $projectId, text: $text) {\n\t\t\tid\n\t\t\tprojectId\n\t\t\ttext\n\t\t}\n\t}\n':
		types.AddTaskDocument,
	'\n\tmutation UpdateTask($projectId: ID!, $taskId: ID!, $text: String!) {\n\t\tupdateTask(projectId: $projectId, taskId: $taskId, text: $text) {\n\t\t\tid\n\t\t\tprojectId\n\t\t\ttext\n\t\t}\n\t}\n':
		types.UpdateTaskDocument,
	'\n\tmutation DeleteTask($projectId: ID!, $taskId: ID!) {\n\t\tdeleteTask(projectId: $projectId, taskId: $taskId)\n\t}\n':
		types.DeleteTaskDocument,
};

/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 *
 *
 * @example
 * ```ts
 * const query = graphql(`query GetUser($id: ID!) { user(id: $id) { name } }`);
 * ```
 *
 * The query argument is unknown!
 * Please regenerate the types.
 */
export function graphql(source: string): unknown;

/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(
	source: '\n\tquery MyProfile {\n\t\tmyProfile {\n\t\t\tname\n\t\t}\n\t}\n',
): (typeof documents)['\n\tquery MyProfile {\n\t\tmyProfile {\n\t\t\tname\n\t\t}\n\t}\n'];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(
	source: '\n\tmutation SetMyProfile($name: String!) {\n\t\tsetMyProfile(profile: { name: $name }) {\n\t\t\tname\n\t\t}\n\t}\n',
): (typeof documents)['\n\tmutation SetMyProfile($name: String!) {\n\t\tsetMyProfile(profile: { name: $name }) {\n\t\t\tname\n\t\t}\n\t}\n'];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(
	source: '\n\tquery Projects {\n\t\tprojects {\n\t\t\tid\n\t\t\tname\n\t\t}\n\t}\n',
): (typeof documents)['\n\tquery Projects {\n\t\tprojects {\n\t\t\tid\n\t\t\tname\n\t\t}\n\t}\n'];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(
	source: '\n\tquery Tasks($projectId: ID!) {\n\t\ttasks(projectId: $projectId) {\n\t\t\tid\n\t\t\tprojectId\n\t\t\ttext\n\t\t}\n\t}\n',
): (typeof documents)['\n\tquery Tasks($projectId: ID!) {\n\t\ttasks(projectId: $projectId) {\n\t\t\tid\n\t\t\tprojectId\n\t\t\ttext\n\t\t}\n\t}\n'];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(
	source: '\n\tmutation CreateProject($name: String!) {\n\t\tcreateProject(name: $name) {\n\t\t\tid\n\t\t\tname\n\t\t}\n\t}\n',
): (typeof documents)['\n\tmutation CreateProject($name: String!) {\n\t\tcreateProject(name: $name) {\n\t\t\tid\n\t\t\tname\n\t\t}\n\t}\n'];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(
	source: '\n\tmutation JoinProject($projectId: ID!) {\n\t\tjoinProject(projectId: $projectId) {\n\t\t\tid\n\t\t\tname\n\t\t}\n\t}\n',
): (typeof documents)['\n\tmutation JoinProject($projectId: ID!) {\n\t\tjoinProject(projectId: $projectId) {\n\t\t\tid\n\t\t\tname\n\t\t}\n\t}\n'];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(
	source: '\n\tmutation LeaveProject($projectId: ID!) {\n\t\tleaveProject(projectId: $projectId)\n\t}\n',
): (typeof documents)['\n\tmutation LeaveProject($projectId: ID!) {\n\t\tleaveProject(projectId: $projectId)\n\t}\n'];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(
	source: '\n\tmutation RenameProject($projectId: ID!, $name: String!) {\n\t\trenameProject(projectId: $projectId, name: $name) {\n\t\t\tid\n\t\t\tname\n\t\t}\n\t}\n',
): (typeof documents)['\n\tmutation RenameProject($projectId: ID!, $name: String!) {\n\t\trenameProject(projectId: $projectId, name: $name) {\n\t\t\tid\n\t\t\tname\n\t\t}\n\t}\n'];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(
	source: '\n\tmutation AddTask($projectId: ID!, $text: String!) {\n\t\taddTask(projectId: $projectId, text: $text) {\n\t\t\tid\n\t\t\tprojectId\n\t\t\ttext\n\t\t}\n\t}\n',
): (typeof documents)['\n\tmutation AddTask($projectId: ID!, $text: String!) {\n\t\taddTask(projectId: $projectId, text: $text) {\n\t\t\tid\n\t\t\tprojectId\n\t\t\ttext\n\t\t}\n\t}\n'];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(
	source: '\n\tmutation UpdateTask($projectId: ID!, $taskId: ID!, $text: String!) {\n\t\tupdateTask(projectId: $projectId, taskId: $taskId, text: $text) {\n\t\t\tid\n\t\t\tprojectId\n\t\t\ttext\n\t\t}\n\t}\n',
): (typeof documents)['\n\tmutation UpdateTask($projectId: ID!, $taskId: ID!, $text: String!) {\n\t\tupdateTask(projectId: $projectId, taskId: $taskId, text: $text) {\n\t\t\tid\n\t\t\tprojectId\n\t\t\ttext\n\t\t}\n\t}\n'];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(
	source: '\n\tmutation DeleteTask($projectId: ID!, $taskId: ID!) {\n\t\tdeleteTask(projectId: $projectId, taskId: $taskId)\n\t}\n',
): (typeof documents)['\n\tmutation DeleteTask($projectId: ID!, $taskId: ID!) {\n\t\tdeleteTask(projectId: $projectId, taskId: $taskId)\n\t}\n'];

export function graphql(source: string) {
	return (documents as any)[source] ?? {};
}

export type DocumentType<TDocumentNode extends DocumentNode<any, any>> =
	TDocumentNode extends DocumentNode<infer TType, any> ? TType : never;
