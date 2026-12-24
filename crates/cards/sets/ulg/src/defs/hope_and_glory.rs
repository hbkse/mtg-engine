use crate::ids::HOPE_AND_GLORY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hope and Glory: Untap two target creatures. Each of them gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HOPE_AND_GLORY, "Hope and Glory", "{1}{W}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::object(ObjectFilter::creature().other_than_target(0)),
        ],
        Effect::seq(vec![
            Effect::Untap(Objects::EachTarget),
            Effect::Pump {
                what: Objects::EachTarget,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        ]),
    )
}
