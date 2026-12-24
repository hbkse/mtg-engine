use crate::helpers::*;
use crate::ids::SOLITARY_CONFINEMENT;
use mtg_engine_core::ability::{Ability, Keyword, PreventionAmount, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::turn::Step;

// Solitary Confinement: At the beginning of your upkeep, sacrifice this enchantment unless you discard a card.
// Skip your draw step.
// You have shroud. (You can't be the target of spells or abilities.)
// Prevent all damage that would be dealt to you.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SOLITARY_CONFINEMENT, "Solitary Confinement", "{2}{W}")
    .with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], unless_paid(PlayerRef::Controller, ResolutionCost::Discard { count: 1 }, Effect::sacrifice(Objects::This))).with_text("At the beginning of your upkeep, sacrifice this enchantment unless you discard a card."))
    .with_ability(Ability::Static(StaticAbility::SkipStep { who: Who::You, step: Step::Draw }))
    .with_ability(Ability::Static(StaticAbility::you_have(Ability::Keyword(Keyword::Shroud))))
    .with_ability(Ability::Static(StaticAbility::Prevent { combat: None, to: None, to_player: Some(Who::You), from: None, amount: PreventionAmount::All, then: None }))
}
