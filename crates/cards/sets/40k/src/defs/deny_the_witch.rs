use crate::helpers::*;
use crate::ids::DENY_THE_WITCH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Deny the Witch: Counter target spell, activated ability, or triggered ability. Its controller loses life equal to the number of creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DENY_THE_WITCH, "Deny the Witch", "{1}{W}{U}{B}").spell(
        vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
            TargetFilter::Object(ObjectFilter::spell()),
            TargetFilter::stack_ability(ControllerFilter::Any),
        ]))],
        Effect::seq(vec![
            Effect::counter(0),
            Effect::LoseLife {
                player: PlayerRef::ControllerOfTarget(0),
                amount: count(creatures_you_control()),
            },
        ]),
    )
}
