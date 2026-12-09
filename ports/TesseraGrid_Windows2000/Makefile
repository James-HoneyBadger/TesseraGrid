CC ?= cc
CFLAGS ?= -O2 -std=c89 -pedantic -Wall -Wextra
.PHONY: all test
all: build/tessera2000
build/tessera2000: classic.c analysis.c cli.c classic.h analysis.h
	mkdir -p build
	$(CC) $(CFLAGS) classic.c analysis.c cli.c -lm -o $@
test: all
	$(CC) $(CFLAGS) classic.c analysis.c history.c classic_test.c -lm -o build/classic_test
	cd build && ./classic_test
	./build/tessera2000 --width 32 --height 32 --steps 4 --divergence
