use crate::helpers::*;
use crate::ids::FALLAJI_CHAINDANCER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Fallaji Chaindancer: {2}: This creature gains double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FALLAJI_CHAINDANCER,
        "Fallaji Chaindancer",
        "{3}{R}",
        &["Human", "Soldier"],
        2,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::DoubleStrike),
        )
        .with_text("{2}: This creature gains double strike until end of turn."),
    )
}
