use crate::helpers::*;
use crate::ids::FESTIVE_FUNERAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Festive Funeral: Target creature gets -X/-X until end of turn, where X is the number of cards in your graveyard.
pub fn card() -> CardDefinition {
    let x = Amount::Scaled(
        Box::new(count(ObjectFilter::card_in_graveyard().you_control())),
        -1,
    );
    CardDefinition::instant(FESTIVE_FUNERAL, "Festive Funeral", "{4}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::Pump {
            what: Objects::Target(0),
            power: x.clone(),
            toughness: x,
        },
    )
}
