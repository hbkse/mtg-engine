use crate::helpers::*;
use crate::ids::PITCHSTONE_WALL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Pitchstone Wall: Defender (This creature can't attack.)
// Whenever you discard a card, you may sacrifice this creature. If you do, return the discarded card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PITCHSTONE_WALL, "Pitchstone Wall", "{2}{R}", &["Wall"], 2, 5)
    .with_keywords(&[Keyword::Defender])
    .with_ability(Ability::triggered(Trigger::discards(Who::You), vec![], may(Effect::seq(vec![
  Effect::sacrifice(Objects::This),
  Effect::when(Condition::YouSacrificedThisWay, Effect::ReturnToHand(Objects::Matching(ObjectFilter::card_in_graveyard().among(Objects::Triggering)))),
  ]))).with_text("Whenever you discard a card, you may sacrifice this creature. If you do, return the discarded card from your graveyard to your hand."))
}
