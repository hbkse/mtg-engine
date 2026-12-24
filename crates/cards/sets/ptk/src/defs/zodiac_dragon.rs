use crate::ids::ZODIAC_DRAGON;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Zodiac Dragon: When this creature is put into your graveyard from the battlefield, you may return it to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZODIAC_DRAGON, "Zodiac Dragon", "{7}{R}{R}", &["Dragon"], 8, 8).with_ability(Ability::triggered(Trigger::dies(ObjectFilter::attached_self().you_own()), vec![], Effect::Optional { effect: Box::new(Effect::ReturnToHand(Objects::Triggering)) }).with_text("When this creature is put into your graveyard from the battlefield, you may return it to your hand."))
}
