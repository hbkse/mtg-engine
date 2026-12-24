use crate::helpers::*;
use crate::ids::ASHAYAS_ENDURING_BOND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Ashaya's Enduring Bond: (You may cast a legendary sorcery only if you control a legendary creature or planeswalker.)
// Discover X, where X is the amount of mana spent to cast this spell. (Exile cards from the top of your library until you exile a nonland card with that mana value or less. Cast it without paying its mana cost or put it into your hand. Put the rest on the bottom in a random order.)
// Ashaya's Enduring Bond can be your commander.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ASHAYAS_ENDURING_BOND, "Ashaya's Enduring Bond", "{1}{R}{G}")
        .legendary()
        .spell(
            vec![],
            // Rule 601.2h: reductions and increases count, a copy had none spent on it (707.10).
            Effect::discover(PlayerRef::Controller, mana_spent_on(Objects::This)),
        )
}
