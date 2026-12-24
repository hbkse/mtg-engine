use crate::ids::MIGHT_OF_THE_NEPHILIM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Might of the Nephilim: Target creature gets +2/+2 until end of turn for each of its colors.
pub fn card() -> CardDefinition {
    // Counted as it resolves.
    let bonus = || {
        Amount::Scaled(
            Box::new(Amount::Quantity {
                of: Objects::Target(0),
                what: Quantity::ColorCount,
            }),
            2,
        )
    };
    CardDefinition::instant(MIGHT_OF_THE_NEPHILIM, "Might of the Nephilim", "{1}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::Pump {
            what: Objects::Target(0),
            power: bonus(),
            toughness: bonus(),
        },
    )
}
