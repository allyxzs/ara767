# ARA 767 — Rollback Automático
.PHONY: build test demo avaliar serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara767 demo

avaliar: build
	./bin/ara767 avaliar exemplo/deploy.json || test $$? -eq 2

serve: build
	./bin/ara767 serve

grafico: build
	./bin/ara767 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara767 grafico /tmp/grafico-767.svg
	diff assets/grafico.svg /tmp/grafico-767.svg
	./bin/ara767 demo > /dev/null

clean:
	cargo clean
