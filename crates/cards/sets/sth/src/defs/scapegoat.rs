use crate::helpers::*;
use crate::ids::SCAPEGOAT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Scapegoat: As an additional cost to cast this spell, sacrifice a creature.
// Return any number of target creatures you control to their owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SCAPEGOAT, "Scapegoat", "{W}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .spell(
            vec![TargetSpec::object(creatures_you_control()).any_number()],
            Effect::ReturnToHand(Objects::EachTarget),
        )
}
