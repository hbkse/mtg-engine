use crate::helpers::*;
use crate::ids::FARSIGHT_MASK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::DamageRecipient;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Farsight Mask: Whenever a source an opponent controls deals damage to you, if this artifact is untapped, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FARSIGHT_MASK, "Farsight Mask", "{5}")
.with_ability(Ability::triggered_if(Trigger::deals_damage(ObjectFilter::in_zone(FilterZone::Any).opponent_controls(), None, DamageRecipient::Player(Who::You)), this_is_untapped(), vec![], Effect::Optional { effect: Box::new(Effect::draw(1)) }).with_text("Whenever a source an opponent controls deals damage to you, if this artifact is untapped, you may draw a card."))
}
