# open-csv-jetbrains — IntelliJ Platform plugin
# Common tasks: make help

GRADLEW := ./gradlew

.PHONY: help build test package runIde clean

help: ## Show this help
	@grep -E '^[a-zA-Z_-]+:.*?## ' $(MAKEFILE_LIST) | \
	  awk 'BEGIN {FS = ":.*?## "}; {printf "  %-12s %s\n", $$1, $$2}'

build: ## Compile Kotlin sources
	$(GRADLEW) compileKotlin --console=plain

test: ## Run unit tests
	$(GRADLEW) test --console=plain

buildPlugin: ## Build the plugin distribution zip
	$(GRADLEW) buildPlugin --console=plain

runIde: ## Launch a sandbox IDE with the plugin installed
	$(GRADLEW) runIde --console=plain

clean: ## Remove build outputs
	$(GRADLEW) clean --console=plain
