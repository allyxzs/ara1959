.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo:
	./bin/ara1959 demo
grafico:
	./bin/ara1959 grafico assets/grafico.svg
serve:
	./bin/ara1959 serve
assets:
	python3 tools/make_assets.py
check: test
	./bin/ara1959 grafico /tmp/ara1959-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1959-grafico-check.svg
	./bin/ara1959 demo > /dev/null
	./bin/ara1959 protein exemplo/protein.json > /dev/null
clean:
	cargo clean
