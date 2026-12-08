COMPOSE ?= docker compose -f docker-compose.yml
ARGS ?=

.PHONY: up down restart build logs ps shell app-shell db-shell valkey-shell key migrate fresh test fmt clippy check assets clean clean-dry-run clean-cache npm vite-logs worker-logs admin key-create fetch schedule schedule-logs

up:
	$(COMPOSE) up -d --build

down:
	$(COMPOSE) down

restart:
	$(COMPOSE) restart app web scheduler worker

build:
	$(COMPOSE) build

logs:
	$(COMPOSE) logs -f --tail=100 app web scheduler worker

vite-logs:
	$(COMPOSE) logs -f --tail=100 vite

worker-logs:
	$(COMPOSE) logs -f --tail=100 worker

ps:
	$(COMPOSE) ps

shell:
	$(COMPOSE) exec app sh

app-shell:
	$(COMPOSE) exec app sh

db-shell:
	$(COMPOSE) exec db sh -c 'psql -U monaca -d bcv_api'

valkey-shell:
	$(COMPOSE) exec valkey sh -c 'valkey-cli'

key:
	$(COMPOSE) run --rm app cargo run -- key:generate

migrate:
	$(COMPOSE) exec -T app cargo run -- migrate

fresh:
	$(COMPOSE) exec -T app cargo run -- migrate:fresh

admin:
	$(COMPOSE) run --rm app cargo run -- bcv:admin $(ARGS)

key-create:
	$(COMPOSE) run --rm app cargo run -- bcv:key:create $(ARGS)

fetch:
	$(COMPOSE) exec -T app cargo run -- bcv:fetch $(ARGS)

schedule:
	$(COMPOSE) up -d scheduler

schedule-logs:
	$(COMPOSE) logs -f --tail=100 scheduler

test:
	$(COMPOSE) exec -T app cargo test

fmt:
	$(COMPOSE) exec -T app cargo fmt

clippy:
	$(COMPOSE) exec -T app cargo clippy --all-targets -- -D warnings

check:
	$(COMPOSE) exec -T vite npm run check

assets:
	$(COMPOSE) exec -T vite npm run build

clean-dry-run:
	$(COMPOSE) exec -T app cargo clean --dry-run

clean:
	$(COMPOSE) exec -T app cargo clean --workspace

clean-cache:
	$(COMPOSE) down
	docker volume rm bcv-api_cargo-target bcv-api_cargo-registry
	$(COMPOSE) up -d

npm:
	$(COMPOSE) exec vite npm install
