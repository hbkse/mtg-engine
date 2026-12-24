use crate::ids::BLOOD_LUST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Blood Lust: If target creature has toughness 5 or greater, it gets +4/-4 until end of turn. Otherwise, it gets +4/-X until end of turn, where X is its toughness minus 1.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLOOD_LUST, "Blood Lust", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::if_else(
            Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::creature().min_toughness(5),
            },
            Effect::pump(0, 4, -4),
            // X is its toughness minus 1, as the spell resolves (608.2h).
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::Fixed(4),
                toughness: Amount::Scaled(
                    Box::new(Amount::Plus(
                        Box::new(Amount::Quantity {
                            of: Objects::Target(0),
                            what: Quantity::Toughness,
                        }),
                        -1,
                    )),
                    -1,
                ),
            },
        ),
    )
}
