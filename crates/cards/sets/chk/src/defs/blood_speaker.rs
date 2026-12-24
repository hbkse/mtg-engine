use crate::ids::BLOOD_SPEAKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::ResolutionCost;
use mtg_engine_core::target::ObjectFilter;

// Blood Speaker: At the beginning of your upkeep, you may sacrifice this creature. If you do, search your library for a Demon card, reveal that card, put it into your hand, then shuffle.
// Whenever a Demon you control enters, return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLOOD_SPEAKER, "Blood Speaker", "{3}{B}", &["Ogre", "Shaman"], 3, 2)
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], Effect::PayOrElse { payer: PlayerRef::Controller, cost: ResolutionCost::Sacrifice { filter: ObjectFilter::attached_self() }, then: Some(Box::new(Effect::search_library(ObjectFilter::card_in_library().subtype("Demon"), 1, CardDestination::Hand))), otherwise: None }).with_text("At the beginning of your upkeep, you may sacrifice this creature. If you do, search your library for a Demon card, reveal that card, put it into your hand, then shuffle."))
.with_ability(Ability::triggered_from_graveyard(Trigger::enters(ObjectFilter::permanent().subtype("Demon").you_control()), None, vec![], Effect::ReturnToHand(Objects::This)).with_text("Whenever a Demon you control enters, return this card from your graveyard to your hand."))
}
