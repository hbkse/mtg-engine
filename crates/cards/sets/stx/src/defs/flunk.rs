use crate::helpers::*;
use crate::ids::FLUNK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Flunk: Target creature gets -X/-X until end of turn, where X is 7 minus the number of cards in that creature's controller's hand.
pub fn card() -> CardDefinition {
    let shrink = || {
        Amount::Scaled(
            Box::new(Amount::Minus(
                Box::new(Amount::Fixed(7)),
                Box::new(count(
                    ObjectFilter::card_in_hand()
                        .owned_by(ControllerFilter::TargetPlayerOrController(0)),
                )),
            )),
            -1,
        )
    };
    CardDefinition::instant(FLUNK, "Flunk", "{1}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::Pump {
            what: Objects::Target(0),
            power: shrink(),
            toughness: shrink(),
        },
    )
}
