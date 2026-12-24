use crate::helpers::*;
use crate::ids::RIVETEERS_INITIATE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Riveteers Initiate: {1}{B/G}: This creature gains deathtouch until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIVETEERS_INITIATE,
        "Riveteers Initiate",
        "{1}{R}",
        &["Lizard", "Citizen"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B/G}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Deathtouch),
        )
        .with_text("{1}{B/G}: This creature gains deathtouch until end of turn."),
    )
}
