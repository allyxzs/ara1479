.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1479 demo
serve: build
	./bin/ara1479 serve
grafico: build
	./bin/ara1479 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1479 grafico /tmp/ara1479-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1479-grafico-check.svg
	./bin/ara1479 demo > /dev/null
	./bin/ara1479 analyze exemplo/events.json > /dev/null
clean:
	cargo clean
