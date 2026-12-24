use crate::ids::JOIN_FORCES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Join Forces: Untap up to two target creatures. They each get +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(JOIN_FORCES, "Join Forces", "{2}{W}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
        Effect::seq(vec![
            Effect::Untap(Objects::EachTarget),
            Effect::Pump {
                what: Objects::EachTarget,
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            },
        ]),
    )
}
