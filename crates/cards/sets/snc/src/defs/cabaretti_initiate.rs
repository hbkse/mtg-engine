use crate::helpers::*;
use crate::ids::CABARETTI_INITIATE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Cabaretti Initiate: {2}{R/W}: This creature gains double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CABARETTI_INITIATE,
        "Cabaretti Initiate",
        "{G}",
        &["Raccoon", "Citizen"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R/W}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::DoubleStrike),
        )
        .with_text("{2}{R/W}: This creature gains double strike until end of turn."),
    )
}
