use crate::ids::DYNACHARGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dynacharge: Target creature you control gets +2/+0 until end of turn.
// Overload {2}{R} (You may cast this spell for its overload cost. If you do, change "target" in its text to "each.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(DYNACHARGE, "Dynacharge", "{R}")
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().you_control())],
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(0),
            },
        )
        .with_overload(
            "{2}{R}",
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature().you_control()),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(0),
            },
        )
}
