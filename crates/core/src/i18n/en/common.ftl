# The engine's words, by topic (crates/core/src/i18n/mod.rs): every message
# a client shows, by id.
#
# Ids are <topic>-<what>. A message's $values are what the engine fills
# in: numbers (which select plural forms), card names and card text, words
# already rendered, and data such as a player's name or a mana cost. Each
# string a client shows is one whole message.
#
# This file: words used across topics.

# Text kept from before messages existed (an old save's log line), shown
# as it is.
verbatim = { $text }

## Players, as the words address them (the viewer is "you").


player-you = you
player-your-opponent = your opponent

# The name the engine gives a player nobody named ("Player 1").
player-default-name = Player { $number }

## A cost with hybrid symbols of which its payer has yet to choose the
## halves (rule 601.2b), in mana symbols.

# "{2/G}{2/U} less {1}".
mana-cost-less = { $cost } less { $less }
# "{2/G} less {1}, at least {3}" (a spell that can't cost less than three
# mana).
mana-cost-at-least = { $cost }, at least { $least }

## The engine's own names for objects whose name no player may see or that
## have none (rule 708.5).

name-face-down-spell = a face-down spell
name-face-down-creature = a face-down creature
name-face-down-land = a face-down land
name-face-down-card = a face-down card
name-nameless = a nameless permanent
# Before the word "token" ("creates a nameless token").
name-nameless-token = nameless
name-unknown-card = Unknown card
name-player-effects = Until end of turn
