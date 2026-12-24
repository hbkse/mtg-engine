use crate::ids::FATEFUL_DISCOVERY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Fateful Discovery: Whenever an artifact you control enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FATEFUL_DISCOVERY, "Fateful Discovery", "{3}{U}{U}").with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().with_type(Artifact).you_control()),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever an artifact you control enters, draw a card."),
    )
}
