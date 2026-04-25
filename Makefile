# Paths
CODE_PATH=$(CURDIR)/rocket

# Help
.PHONY: help
help: ## show make targets
	@awk 'BEGIN {FS = ":.*?## "} /^[a-zA-Z_-]+:.*?## / {sub("\\\\n",sprintf("\n%22c"," "), $$2);printf " \033[36m%-20s\033[0m  %s\n", $$1, $$2}' $(MAKEFILE_LIST)

# Build
.PHONY: build check
build: ## build the API
	cd $(CODE_PATH) && cargo build

check: ## check the API without building binaries
	cd $(CODE_PATH) && cargo check

# Tests
.PHONY: test
test: ## run unit tests
	cd $(CODE_PATH) && cargo test

# Development
.PHONY: local dev
local: ## run the API locally
	cd $(CODE_PATH) && cargo run

dev: local ## alias for local

# Formatting
.PHONY: fmt fmt-check
fmt: ## format Rust code
	cd $(CODE_PATH) && cargo fmt

fmt-check: ## check Rust code formatting
	cd $(CODE_PATH) && cargo fmt -- --check

# Utilities
.PHONY: clean
clean: ## remove Rust build artifacts
	cd $(CODE_PATH) && cargo clean
