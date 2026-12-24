use crate::helpers::*;
use crate::ids::TALLOWISP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Tallowisp: Whenever you cast a Spirit or Arcane spell, you may search your library for an Aura card with enchant creature, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TALLOWISP, "Tallowisp", "{1}{W}", &["Spirit"], 1, 3)
.with_ability(Ability::triggered(you_cast_spirit_or_arcane(), vec![], Effect::Optional { effect: Box::new(Effect::search_library(ObjectFilter::card_in_library().subtype("Aura").with_enchant(ObjectFilter::creature()), 1, CardDestination::Hand)) }).with_text("Whenever you cast a Spirit or Arcane spell, you may search your library for an Aura card with enchant creature, reveal it, put it into your hand, then shuffle."))
}
