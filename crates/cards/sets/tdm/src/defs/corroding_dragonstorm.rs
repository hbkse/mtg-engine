use crate::helpers::*;
use crate::ids::CORRODING_DRAGONSTORM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Corroding Dragonstorm: When this enchantment enters, each opponent loses 2 life and you gain 2 life. Surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
// When a Dragon you control enters, return this enchantment to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CORRODING_DRAGONSTORM, "Corroding Dragonstorm", "{1}{B}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![drain(2), Effect::surveil(2)])).with_text(
                "When this enchantment enters, each opponent loses 2 life and you gain 2 life. Surveil 2.",
            ),
        )
        .with_ability(dragonstorm_return())
}
