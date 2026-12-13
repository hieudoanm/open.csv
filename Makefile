# open-csv — CSV & SQLite toolkit
# Common tasks: make help

CARGO ?= cargo
OPEN_CSV ?= $(CARGO) run --release -p open-csv-cli --

.PHONY: help build release cli test lint fmt fmt-check clippy ci \
        landing extensions clean install

help: ## Show this help
	@grep -E '^[a-zA-Z_-]+:.*?## ' $(MAKEFILE_LIST) | \
	  awk 'BEGIN {FS = ":.*?## "}; {printf "  %-12s %s\n", $$1, $$2}'

build: ## Debug build (workspace)
	$(CARGO) build

release: ## Release build of the open-csv CLI
	$(CARGO) build --release -p open-csv-cli

cli: release ## Build + smoke-test the CLI
	./target/release/open-csv --help
	./target/release/open-csv csv --help
	./target/release/open-csv sqlite --help

landing: ## Build the landing site (Next.js static export) → packages/landing/out
	pnpm -C packages/landing install --frozen-lockfile
	pnpm -C packages/landing build

test: ## Run workspace tests + landing vitest
	$(CARGO) test --workspace
	pnpm -C packages/landing test

lint: clippy ## Alias for clippy

clippy: ## Clippy with warnings denied
	$(CARGO) clippy --workspace --all-targets -- -D warnings

fmt: ## Format all Rust code
	$(CARGO) fmt

fmt-check: ## Verify formatting (CI check)
	$(CARGO) fmt --check

extensions: ## Build all three editor extensions
	pnpm -C packages/extensions/editors/vscode build
	$(MAKE) -C packages/extensions/editors/zed build
	$(MAKE) -C packages/extensions/editors/jetbrains buildPlugin

ci: ## Reproduce the CI flow locally (./scripts/ci.sh)
	./scripts/ci.sh

install: release ## Install open-csv to ~/.local/bin
	cp target/release/open-csv $${HOME}/.local/bin/open-csv

clean: ## Remove build outputs
	$(CARGO) clean
	rm -rf packages/landing/out packages/landing/.next
