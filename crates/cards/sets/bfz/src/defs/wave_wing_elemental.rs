use crate::helpers::*;
use crate::ids::WAVE_WING_ELEMENTAL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Wave-Wing Elemental: Flying
// Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WAVE_WING_ELEMENTAL,
        "Wave-Wing Elemental",
        "{5}{U}",
        &["Elemental"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            },
        )
        .with_text("Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn."),
    )
}
