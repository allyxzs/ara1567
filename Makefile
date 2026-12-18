.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1567 demo
grafico: build
	./bin/ara1567 grafico assets/grafico.svg
serve: build
	./bin/ara1567 serve
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1567 grafico /tmp/ara1567-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1567-grafico-check.svg
	./bin/ara1567 demo > /dev/null
	./bin/ara1567 audit exemplo/tracks.json > /dev/null
clean:
	cargo clean
