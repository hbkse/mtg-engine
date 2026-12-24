use crate::helpers::*;
use crate::ids::MACHINE_OVER_MATTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{Predicate, TargetSpec};

// Machine Over Matter: This spell costs {1} less to cast if you control an artifact creature.
// Return target nonland permanent to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MACHINE_OVER_MATTER, "Machine Over Matter", "{1}{U}")
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: None,
            condition: Some(you_control_one(
                creatures_you_control().with(Predicate::Type(vec![CardType::Artifact])),
            )),
        })
        .spell(
            vec![TargetSpec::object(nonland_permanent())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
}
