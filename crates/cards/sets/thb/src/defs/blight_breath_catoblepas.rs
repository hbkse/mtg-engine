use crate::helpers::*;
use crate::ids::BLIGHT_BREATH_CATOBLEPAS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Blight-Breath Catoblepas: When this creature enters, target creature an opponent controls gets -X/-X until end of turn, where X is your devotion to black.
pub fn card() -> CardDefinition {
    let x = || Amount::Scaled(Box::new(Amount::Devotion(vec![Color::Black])), -1);
    CardDefinition::creature(
        BLIGHT_BREATH_CATOBLEPAS,
        "Blight-Breath Catoblepas",
        "{4}{B}{B}",
        &["Beast"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creatures())],
            Effect::Pump {
                what: Objects::Target(0),
                power: x(),
                toughness: x(),
            },
        )
        .with_text("When this creature enters, target creature an opponent controls gets -X/-X until end of turn, where X is your devotion to black."),
    )
}
