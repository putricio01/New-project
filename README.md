# Anchor Game Program

This repo contains an Anchor program that manages a two-player wager game with two PDAs:

- `game` PDA: stores player addresses, entry amount, authority, match id, timestamps, and state.
- `vault` PDA: holds the pooled lamports for the game.

## Instructions

- `create_game(entry_amount, match_id)`
  - Initializes `game` and `vault` PDAs.
  - Stores `player1`, `entry_amount`, `authority`, and `match_id`.
  - Validates `authority` against the program's upgrade authority (trusted server authority), so players cannot choose an arbitrary authority.
  - Uses `match_id` in the `game` PDA seeds so a creator can open multiple games.
  - Transfers `entry_amount` from `player1` into the vault.

- `join_game()`
  - Requires a second signer (`player2`).
  - Stores `player2` and transitions the game to `Joined`.
  - Transfers `entry_amount` from `player2` into the vault.

- `settle_game(winner)`
  - Requires the server authority signature.
  - Verifies the signer matches the program's trusted server authority.
  - Ensures the game is `Joined` and not settled.
  - Verifies `winner` is either `player1` or `player2`.
  - Transfers `2 * entry_amount` from the vault to `winner`.
  - Marks the game as `Settled`.

- `refund()`
  - If no `player2` joins within the join timeout, `player1` can refund.
  - If the game is `Joined` and the settle timeout passes, both players can refund (both must sign).
  - Closes the game and vault so funds can’t be paid again.

- `force_refund()`
  - Requires the server authority signature.
  - Verifies the signer matches the program's trusted server authority.
  - Allows an authority-triggered refund for `Created` or `Joined` games without waiting for timeout.
  - In `Joined`, refunds `entry_amount` to both players without requiring `player2` to sign.
  - Marks the game as `Refunded`.

## Timeouts

Defaults live in `programs/game/src/lib.rs`:

- `JOIN_TIMEOUT_SECONDS` (default: 1 hour)
- `SETTLE_TIMEOUT_SECONDS` (default: 24 hours)

Adjust these constants to fit your product requirements.
