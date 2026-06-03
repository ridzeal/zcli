default: build

build:
    @cargo build --quiet

test: build
    @bash scripts/test.sh
