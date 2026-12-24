use crate::helpers::*;
use crate::ids::BETRAYAL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Betrayal: Enchant creature an opponent controls
// Whenever enchanted creature becomes tapped, you draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::aura(BETRAYAL, "Betrayal", "{U}", opponents_creature()).with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached()),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever enchanted creature becomes tapped, you draw a card."),
    )
}
