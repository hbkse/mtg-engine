use crate::helpers::*;
use crate::ids::NURGLES_ROT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Nurgle's Rot: Enchant creature an opponent controls
// When enchanted creature dies, return this card to its owner's hand and you create a 1/3 black Demon creature token named Plaguebearer of Nurgle.
pub fn card() -> CardDefinition {
    CardDefinition::aura(NURGLES_ROT, "Nurgle's Rot", "{B}", opponents_creature()).with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            vec![],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::This),
                Effect::create_tokens(token("40k", token_ids::PLAGUEBEARER_OF_NURGLE), 1),
            ]),
        )
        .with_text("When enchanted creature dies, return this card to its owner's hand and you create a 1/3 black Demon creature token named Plaguebearer of Nurgle."),
    )
}
