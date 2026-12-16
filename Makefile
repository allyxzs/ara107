# ARA 107 — Git do Zero
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo:
	./bin/ara107 demo

serve:
	./bin/ara107 serve

grafico:
	./bin/ara107 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test
	./bin/ara107 grafico /tmp/ara107-grafico-check.svg
	diff assets/grafico.svg /tmp/ara107-grafico-check.svg
	./bin/ara107 demo > /dev/null
	./bin/ara107 executar exemplo/acoes-exemplo.json > /dev/null

clean:
	cargo clean
