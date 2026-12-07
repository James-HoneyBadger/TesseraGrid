CC ?= cc
CFLAGS ?= -O2 -std=c89 -pedantic -Wall -Wextra -Werror
.PHONY: test clean
test: build/life_test
	./build/life_test
build/life_test: src/life.c src/life.h tests/life_test.c
	mkdir -p build
	$(CC) $(CFLAGS) src/life.c tests/life_test.c -o $@
clean:
	rm -rf build
