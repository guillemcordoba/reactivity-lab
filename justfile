_default:
    @just --list

# run the app in dev mode, with its data in .dbs/<name>
dev name="alice":
    DATA_DIR=.dbs/{{ name }} pnpm tauri dev

# the debug build the e2e spec drives, with the WebDriver server embedded
build-e2e:
    pnpm tauri build --debug --no-bundle --features e2e

# run the backend tests (includes two nodes syncing over localhost)
test-node:
    cargo test -p projects-node

# build the e2e app and run the spec against two instances
e2e: build-e2e
    pnpm -F e2e test

# typecheck the UI and the e2e spec
check:
    pnpm -F ui check
    pnpm -F e2e exec tsc -p tsconfig.json

# regenerate the GraphQL schema file and the frontend's types from it
codegen:
    UPDATE_SCHEMA=1 cargo test -p projects-graphql schema_file_is_up_to_date
    pnpm -F ui codegen
