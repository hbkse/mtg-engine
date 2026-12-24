use crate::helpers::*;
use crate::ids::STIRRING_ADDRESS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Stirring Address: Target creature you control gets +2/+2 until end of turn.
// Overload {5}{W} (You may cast this spell for its overload cost. If you do, change "target" in its text to "each.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(STIRRING_ADDRESS, "Stirring Address", "{1}{W}")
        .spell(
            vec![TargetSpec::object(creatures_you_control())],
            Effect::pump(0, 2, 2),
        )
        .with_overload(
            "{5}{W}",
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            },
        )
}
