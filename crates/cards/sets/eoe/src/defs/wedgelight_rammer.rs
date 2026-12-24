use crate::helpers::*;
use crate::ids::WEDGELIGHT_RAMMER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Wedgelight Rammer: When this Spacecraft enters, create a 2/2 colorless Robot artifact creature token.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 9+.)
// 9+ | Flying, first strike
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WEDGELIGHT_RAMMER, "Wedgelight Rammer", "{3}{W}")
        .with_subtypes(&["Spacecraft"])
        .with_pt(3, 4)
        .with_ability(
            Ability::when_enters(Effect::create_tokens(
                token("eoe", token_ids::ROBOT_2_2_COLORLESS),
                1,
            ))
            .with_text("When this Spacecraft enters, create a 2/2 colorless Robot artifact creature token."),
        )
        .with_ability(Ability::station())
        .station_symbol(
            9,
            vec![
                Ability::Keyword(Keyword::Flying),
                Ability::Keyword(Keyword::FirstStrike),
            ],
            true,
        )
}
