# # #==============# # #
# # ### MAKEFILE ### # #
# # #==============# # #

## === VARIABLES === ##

NAME = snake-game

BINARY = $(NAME)-bin

BIN_PATH = snake-game/target/debug/$(NAME)

## === RULES === ##

all: build

build:
	cargo build --manifest-path snake-game/Cargo.toml
	@ cp $(BIN_PATH) $(BINARY)

run:
	cargo run --manifest-path snake-game/Cargo.toml

re: fclean all

clean:
	cargo clean --manifest-path snake-game/Cargo.toml

fclean: clean
	@ rm -f -- $(BINARY)
