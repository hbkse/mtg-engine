use crate::helpers::*;
use crate::ids::MOORLAND_INQUISITOR;
use mtg_engine_core::ability::{Ability, Keyword::FirstStrike};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Moorland Inquisitor: {2}{W}: This creature gains first strike until end of turn. (It deals combat damage before creatures without first strike.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOORLAND_INQUISITOR,
        "Moorland Inquisitor",
        "{1}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}")],
            vec![],
            Effect::gain_keyword(Objects::This, FirstStrike),
        )
        .with_text("{2}{W}: This creature gains first strike until end of turn."),
    )
}
