use crate::helpers::*;
use crate::ids::TOWERING_THUNDERFIST;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Towering Thunderfist: {W}: This creature gains vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOWERING_THUNDERFIST,
        "Towering Thunderfist",
        "{4}{R}",
        &["Giant", "Soldier"],
        4,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Vigilance),
        )
        .with_text("{W}: This creature gains vigilance until end of turn."),
    )
}
