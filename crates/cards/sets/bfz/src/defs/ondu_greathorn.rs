use crate::helpers::*;
use crate::ids::ONDU_GREATHORN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Ondu Greathorn: First strike
// Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ONDU_GREATHORN, "Ondu Greathorn", "{3}{W}", &["Beast"], 2, 3)
        .with_keywords(&[Keyword::FirstStrike])
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![],
                Effect::Pump {
                    what: Objects::This,
                    power: mtg_engine_core::effect::Amount::Fixed(2),
                    toughness: mtg_engine_core::effect::Amount::Fixed(2),
                },
            )
            .with_text("Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn."),
        )
}
