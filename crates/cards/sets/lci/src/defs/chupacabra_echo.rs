use crate::helpers::*;
use crate::ids::CHUPACABRA_ECHO;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Chupacabra Echo: Fathomless descent — When this creature enters, target creature an opponent controls gets -X/-X until end of turn, where X is the number of permanent cards in your graveyard.
pub fn card() -> CardDefinition {
    let x = || {
        Amount::Scaled(
            Box::new(count(permanent_card(FilterZone::Graveyard).you_control())),
            -1,
        )
    };
    CardDefinition::creature(
        CHUPACABRA_ECHO,
        "Chupacabra Echo",
        "{2}{B}{B}",
        &["Beast", "Horror", "Spirit"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::Pump {
                what: Objects::Target(0),
                power: x(),
                toughness: x(),
            },
        )
        .with_text("Fathomless descent — When this creature enters, target creature an opponent controls gets -X/-X until end of turn, where X is the number of permanent cards in your graveyard."),
    )
}
