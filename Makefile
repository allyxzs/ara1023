.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1023 demo
grafico: build
	./bin/ara1023 grafico assets/grafico.svg
serve: build
	./bin/ara1023 serve
assets:
	python3 tools/make_assets.py
check: test
	./bin/ara1023 grafico /tmp/ara1023-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1023-grafico-check.svg
	./bin/ara1023 demo > /dev/null
	./bin/ara1023 guardian exemplo/risks.json > /dev/null
clean:
	cargo clean
