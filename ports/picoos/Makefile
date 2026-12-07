PICOOS ?= $(HOME)/PicoOS
CC ?= cc
.PHONY: all test mapp bite sim clean
all: test mapp bite
test:
	mkdir -p build
	$(CC) -std=c11 -Wall -Wextra -Werror -fsanitize=address,undefined -g tests/engine_test.c -o build/engine_test
	./build/engine_test
mapp:
	touch src/tessera.c
	$(MAKE) -C $(PICOOS)/tools/sdk APP=tessera APP_NAME=TesseraGrid APP_CFLAGS=-fno-jump-tables APP_SRC=$(CURDIR)/src/tessera.c BUILD_DIR=$(CURDIR)/build mapp
	python3 tools/contract.py build/tessera.mapp
bite: mapp
	cp build/tessera.mapp build/tessera.bite
	@echo "Built native BITE executable (shared MAPP container, ABI 2)"
sim:
	$(MAKE) -C $(PICOOS)/tools/sim APP=tessera APP_SRC=$(CURDIR)/src/tessera.c
clean:
	rm -rf build
