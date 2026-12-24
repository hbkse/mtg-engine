use crate::ids::WORMFANG_BEHEMOTH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Wormfang Behemoth: When this creature enters, exile all cards from your hand.
// When this creature leaves the battlefield, return the exiled cards to their owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WORMFANG_BEHEMOTH, "Wormfang Behemoth", "{3}{U}{U}", &["Nightmare", "Fish", "Beast"], 5, 5)
    .with_ability(Ability::triggered(Trigger::this_enters(), vec![], Effect::ExileWithSource(Objects::Matching(ObjectFilter::card_in_hand().you_own()))).with_text("When this creature enters, exile all cards from your hand."))
    // Rule 607.2a: linked to the ability above.
    .with_ability(Ability::triggered(Trigger::this_leaves(), vec![], Effect::ReturnToHand(Objects::ExiledWithThis)).with_text("When this creature leaves the battlefield, return the exiled cards to their owner's hand."))
}
