import type { CodegenConfig } from '@graphql-codegen/cli';

/** Types for every document in the store, from the schema the Rust crate
 * exports. Run `pnpm codegen` after changing either. */
const config: CodegenConfig = {
	schema: '../crates/projects-graphql/schema.graphql',
	documents: ['src/lib/profiles/*.ts', 'src/lib/projects/*.ts'],
	generates: {
		'src/lib/gql/': {
			preset: 'client',
			presetConfig: { fragmentMasking: false },
			config: { useTypeImports: true, enumsAsTypes: true },
		},
	},
};

export default config;
