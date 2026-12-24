use crate::ids::DAUNTLESS_ONSLAUGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Dauntless Onslaught: Up to two target creatures each get +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DAUNTLESS_ONSLAUGHT, "Dauntless Onslaught", "{2}{W}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
        Effect::Pump {
            what: Objects::EachTarget,
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    )
}
