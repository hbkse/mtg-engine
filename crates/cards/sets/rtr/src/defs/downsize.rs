use crate::ids::DOWNSIZE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Downsize: Target creature you don't control gets -4/-0 until end of turn.
// Overload {2}{U} (You may cast this spell for its overload cost. If you do, change "target" in its text to "each.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(DOWNSIZE, "Downsize", "{U}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().opponent_controls(),
            )],
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::Fixed(-4),
                toughness: Amount::Fixed(0),
            },
        )
        .with_overload(
            "{2}{U}",
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature().opponent_controls()),
                power: Amount::Fixed(-4),
                toughness: Amount::Fixed(0),
            },
        )
}
