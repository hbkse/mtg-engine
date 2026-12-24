use crate::ids::HARVESTER_OF_SOULS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Harvester of Souls: Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
// Whenever another nontoken creature dies, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HARVESTER_OF_SOULS,
        "Harvester of Souls",
        "{4}{B}{B}",
        &["Demon"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().other().token(false)),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever another nontoken creature dies, you may draw a card."),
    )
}
