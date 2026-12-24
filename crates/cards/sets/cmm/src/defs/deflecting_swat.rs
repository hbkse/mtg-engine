use crate::helpers::*;
use crate::ids::DEFLECTING_SWAT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Deflecting Swat: If you control a commander, you may cast this spell without paying its mana cost.
// You may choose new targets for target spell or ability.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEFLECTING_SWAT, "Deflecting Swat", "{2}{R}")
        // Rules 118.9 / 903.3: an alternative cost of nothing; anyone's
        // commander will do (the ruling).
        .with_ability(free_if_you_control_a_commander())
        .spell(
            vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                TargetFilter::Object(ObjectFilter::spell()),
                TargetFilter::stack_ability(ControllerFilter::Any),
            ]))],
            // Rule 115.7d: any number of its targets may change.
            Effect::ChangeAnyTargetsOfTarget {
                target: Objects::Target(0),
            },
        )
}
