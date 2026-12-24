use crate::helpers::*;
use crate::ids::CLOUD_OF_DARKNESS;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Cloud of Darkness: Flying
// Particle Beam — When Cloud of Darkness enters, target creature an opponent controls gets -X/-X until end of turn, where X is the number of permanent cards in your graveyard.
pub fn card() -> CardDefinition {
    let x = || count(permanent_card(FilterZone::Graveyard).you_control());
    CardDefinition::creature(
        CLOUD_OF_DARKNESS,
        "Cloud of Darkness",
        "{2}{B}{G}{G}",
        &["Avatar"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::Scaled(Box::new(x()), -1),
                toughness: Amount::Scaled(Box::new(x()), -1),
            },
        )
        .with_text("Particle Beam — When Cloud of Darkness enters, target creature an opponent controls gets -X/-X until end of turn, where X is the number of permanent cards in your graveyard."),
    )
}
