use crate::ids::CONTENTIOUS_PLAN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Contentious Plan: Proliferate.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CONTENTIOUS_PLAN, "Contentious Plan", "{1}{U}").spell(
        vec![],
        Effect::seq(vec![Effect::Proliferate, Effect::draw(1)]),
    )
}
