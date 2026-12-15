# ARA 691 — Automações de Viagem
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara691 demo

serve: build
	./bin/ara691 serve

grafico: build
	./bin/ara691 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara691 grafico /tmp/grafico-691.svg
	diff assets/grafico.svg /tmp/grafico-691.svg
	./bin/ara691 demo > /dev/null
	./bin/ara691 preparar exemplo/viagem.json > /dev/null
	./bin/ara691 lembretes exemplo/viagem.json > /dev/null
	./bin/ara691 roteiro exemplo/viagem.json > /dev/null

clean:
	cargo clean
