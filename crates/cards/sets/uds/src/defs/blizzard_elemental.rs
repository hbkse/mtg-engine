use crate::helpers::*;
use crate::ids::BLIZZARD_ELEMENTAL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Blizzard Elemental: Flying
// {3}{U}: Untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLIZZARD_ELEMENTAL,
        "Blizzard Elemental",
        "{5}{U}{U}",
        &["Elemental"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(vec![mana("{3}{U}")], vec![], Effect::Untap(Objects::This))
            .with_text("{3}{U}: Untap this creature."),
    )
}
