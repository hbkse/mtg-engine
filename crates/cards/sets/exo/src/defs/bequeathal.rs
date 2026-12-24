use crate::ids::BEQUEATHAL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Bequeathal: Enchant creature
// When enchanted creature dies, you draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::aura(BEQUEATHAL, "Bequeathal", "{G}", ObjectFilter::creature()).with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            vec![],
            Effect::draw(2),
        )
        .with_text("When enchanted creature dies, you draw two cards."),
    )
}
