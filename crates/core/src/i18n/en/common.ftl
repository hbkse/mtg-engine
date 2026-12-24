# The engine's words in English, by topic (crates/core/src/i18n/mod.rs):
# every message a client shows, by id. A translation is the same messages
# in another language, in files of the same names; a message it lacks is
# shown in English.
#
# Ids are <topic>-<what>. A message's $values are what the engine fills
# in: numbers (which select plural forms), card names and card text (in
# the reader's language), words already rendered, and data such as a
# player's name or a mana cost. Each string a client shows is one whole
# message, so a translation may order its values freely.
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

## The engine's own names for objects whose name no player may see or that
## have none (rule 708.5).

name-face-down-spell = a face-down spell
name-face-down-creature = a face-down creature
name-face-down-land = a face-down land
name-face-down-card = a face-down card
name-unknown-card = Unknown card
name-player-effects = Until end of turn

## The name of a token whose effect gives it none: its subtypes plus the word
## "Token" (rule 111.4), "Goblin Soldier Token".

name-token = { $types } Token
