use crate::helpers::*;
use crate::ids::MAELSTROM_WANDERER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Maelstrom Wanderer: Creatures you control have haste.
// Cascade, cascade (When you cast this spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order. Then do it again.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAELSTROM_WANDERER,
        "Maelstrom Wanderer",
        "{5}{G}{U}{R}",
        &["Elemental"],
        7,
        5,
    )
    .legendary()
    .with_ability(Ability::grant(creatures_you_control(), Keyword::Haste))
    // Rule 702.85c: each instance triggers separately.
    .with_ability(Ability::cascade())
    .with_ability(Ability::cascade())
}
