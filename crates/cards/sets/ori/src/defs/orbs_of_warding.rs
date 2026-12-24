use crate::ids::ORBS_OF_WARDING;
use mtg_engine_core::ability::{Ability, PreventionAmount, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Orbs of Warding: You have hexproof. (You can't be the target of spells or abilities your opponents control.)
// If a creature would deal damage to you, prevent 1 of that damage.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ORBS_OF_WARDING, "Orbs of Warding", "{5}")
        .with_ability(Ability::Static(StaticAbility::you_have(Ability::Keyword(
            mtg_engine_core::ability::Keyword::Hexproof,
        ))))
        // Rule 615.10.
        .with_ability(Ability::Static(StaticAbility::Prevent {
            combat: None,
            to: None,
            to_player: Some(Who::You),
            from: Some(ObjectFilter::creature()),
            amount: PreventionAmount::N(Amount::Fixed(1)),
            then: None,
        }))
}
