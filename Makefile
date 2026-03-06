.PHONY: dev migrate test fmt clippy lint compose-up compose-down

dev:
	@docker compose up -d --build postgres redis minio prometheus grafana
	@./scripts/wait_for_db.sh
	@make migrate
	@docker compose up -d --build identity user profile matching interaction messaging-api messaging-gateway media notification subscription moderation analytics

migrate:
	@./scripts/migrate.sh

test:
	@./ci.sh test

fmt:
	@cargo fmt --all

clippy:
	@cargo clippy --all-targets --all-features -- -D warnings

lint: fmt clippy

compose-up:
	@docker compose up -d --build

compose-down:
	@docker compose down -v
