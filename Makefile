# ARA 751 — Qualidade de Testes
.PHONY: build test demo analisar serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara751 demo

analisar: build
	./bin/ara751 analisar exemplo/suite.json

serve: build
	./bin/ara751 serve

grafico: build
	./bin/ara751 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara751 grafico /tmp/grafico-751.svg
	diff assets/grafico.svg /tmp/grafico-751.svg

clean:
	cargo clean
