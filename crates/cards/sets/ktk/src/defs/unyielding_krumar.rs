use crate::helpers::*;
use crate::ids::UNYIELDING_KRUMAR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Unyielding Krumar: {1}{W}: This creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNYIELDING_KRUMAR,
        "Unyielding Krumar",
        "{3}{B}",
        &["Orc", "Warrior"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
        )
        .with_text("{1}{W}: This creature gains first strike until end of turn."),
    )
}
