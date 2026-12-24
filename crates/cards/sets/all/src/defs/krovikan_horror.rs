use crate::helpers::ice_age::creature_card_directly_above;
use crate::helpers::*;
use crate::ids::KROVIKAN_HORROR;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Krovikan Horror: At the beginning of the end step, if this card is in your graveyard with a creature card directly above it, you may return this card to your hand.
// {1}, Sacrifice a creature: This creature deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KROVIKAN_HORROR,"Krovikan Horror","{3}{B}",&["Horror","Spirit"],2,2)
.with_ability(Ability::triggered_from_graveyard(Trigger::step_begins(Step::End, Who::Any), Some(creature_card_directly_above()), vec![], Effect::Optional { effect: Box::new(Effect::ReturnToHand(Objects::This)) }).with_text("At the beginning of the end step, if this card is in your graveyard with a creature card directly above it, you may return this card to your hand."))
.with_ability(Ability::activated(vec![mana("{1}"), Cost::SacrificeMatching(creatures_you_control())], vec![TargetSpec::any_target()], Effect::damage(1, 0)).with_text("{1}, Sacrifice a creature: This creature deals 1 damage to any target."))
}
