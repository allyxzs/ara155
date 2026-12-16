# ARA 155 — Espanhol Essencial
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara155 demo

serve: build
	./bin/ara155 serve

grafico: build
	./bin/ara155 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test
	cargo build --release
	./bin/ara155 grafico .grafico-check.svg
	diff assets/grafico.svg .grafico-check.svg
	rm -f .grafico-check.svg
	./bin/ara155 demo > /dev/null
	./bin/ara155 quiz exemplo/quiz-exemplo.json > /dev/null
	./bin/ara155 falsos vaso > /dev/null

clean:
	cargo clean
