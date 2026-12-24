use crate::ids::SYNCHRONIZED_STRIKE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Synchronized Strike: Untap up to two target creatures. They each get +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SYNCHRONIZED_STRIKE, "Synchronized Strike", "{2}{G}").spell(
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
