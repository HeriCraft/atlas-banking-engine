.PHONY: env up down restart logs status test-env test-down clean

env:
	@if [ ! -f .env ]; then \
		cp .env.example .env; \
		echo "Created .env from .env.example"; \
	else \
		echo ".env already exists"; \
	fi

up:
	docker compose -f atlas-infrastructure/docker-compose.yml --env-file .env up -d

down:
	docker compose -f atlas-infrastructure/docker-compose.yml down

restart: down up

logs:
	docker compose -f atlas-infrastructure/docker-compose.yml logs -f

status:
	docker compose -f atlas-infrastructure/docker-compose.yml ps

test-env:
	docker compose -f atlas-infrastructure/docker-compose.test.yml up -d

test-down:
	docker compose -f atlas-infrastructure/docker-compose.test.yml down

clean:
	docker compose -f atlas-infrastructure/docker-compose.yml down -v
	docker compose -f atlas-infrastructure/docker-compose.test.yml down -v
