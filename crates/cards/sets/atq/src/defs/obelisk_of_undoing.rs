use crate::helpers::*;
use crate::ids::OBELISK_OF_UNDOING;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Obelisk of Undoing: {6}, {T}: Return target permanent you both own and control to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(OBELISK_OF_UNDOING, "Obelisk of Undoing", "{1}").with_ability(
        Ability::activated(
            vec![mana("{6}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().you_control().you_own(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{6}, {T}: Return target permanent you both own and control to your hand."),
    )
}
