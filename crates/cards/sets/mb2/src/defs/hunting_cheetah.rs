use crate::ids::HUNTING_CHEETAH;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Hunting Cheetah: Whenever this creature deals damage to an opponent, you may search your library for a Forest card, reveal that card, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HUNTING_CHEETAH, "Hunting Cheetah", "{2}{G}", &["Cat"], 2, 3).with_ability(Ability::triggered(Trigger::deals_damage(ObjectFilter::attached_self(), None, DamageRecipient::Player(Who::Opponent)), vec![], Effect::Optional { effect: Box::new(Effect::search_library(ObjectFilter::card_in_library().subtype("Forest"), 1, CardDestination::Hand)) }).with_text("Whenever this creature deals damage to an opponent, you may search your library for a Forest card, reveal that card, put it into your hand, then shuffle."))
}
