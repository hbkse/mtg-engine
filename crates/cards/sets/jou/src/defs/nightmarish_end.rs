use crate::helpers::*;
use crate::ids::NIGHTMARISH_END;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Nightmarish End: Target creature gets -X/-X until end of turn, where X is the number of cards in your hand.
pub fn card() -> CardDefinition {
    // Rule 608.2h: X is determined once as this resolves.
    let x = || {
        Amount::Scaled(
            Box::new(count(ObjectFilter::card_in_hand().you_control())),
            -1,
        )
    };
    CardDefinition::instant(NIGHTMARISH_END, "Nightmarish End", "{2}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::Pump {
            what: mtg_engine_core::effect::Objects::Target(0),
            power: x(),
            toughness: x(),
        },
    )
}
