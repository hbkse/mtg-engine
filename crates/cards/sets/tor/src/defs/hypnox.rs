use crate::ids::HYPNOX;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hypnox: Flying
// When this creature enters, if you cast it from your hand, exile all cards from target opponent's hand.
// When this creature leaves the battlefield, return the exiled cards to their owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HYPNOX, "Hypnox", "{8}{B}{B}{B}", &["Nightmare", "Horror"], 8, 8)
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::triggered_if(Trigger::this_enters(), Condition::CastFromHand, vec![TargetSpec::opponent()], Effect::ExileWithSource(Objects::Matching(ObjectFilter::card_in_hand().controlled_by_target(0)))).with_text("When this creature enters, if you cast it from your hand, exile all cards from target opponent's hand."))
    .with_ability(Ability::triggered(Trigger::this_leaves(), vec![], Effect::ReturnToHand(Objects::ExiledWithThis)).with_text("When this creature leaves the battlefield, return the exiled cards to their owner's hand."))
}
