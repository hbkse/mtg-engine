use crate::ids::NAHIRIS_STONEBLADES;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Nahiri's Stoneblades: Up to two target creatures each get +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NAHIRIS_STONEBLADES, "Nahiri's Stoneblades", "{1}{R}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
        Effect::Pump {
            what: Objects::EachTarget,
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(0),
        },
    )
}
