use crate::helpers::*;
use crate::ids::GROWTH_CYCLE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Growth Cycle: Target creature gets +3/+3 until end of turn. It gets an additional +2/+2 until end of turn for each card named Growth Cycle in your graveyard.
pub fn card() -> CardDefinition {
    let bonus = || {
        Amount::Plus(
            Box::new(Amount::Scaled(
                Box::new(count(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .named("Growth Cycle"),
                )),
                2,
            )),
            3,
        )
    };
    CardDefinition::instant(GROWTH_CYCLE, "Growth Cycle", "{1}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::Pump {
            what: Objects::Target(0),
            power: bonus(),
            toughness: bonus(),
        },
    )
}
