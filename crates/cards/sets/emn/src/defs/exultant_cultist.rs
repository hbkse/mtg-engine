use crate::ids::EXULTANT_CULTIST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Exultant Cultist: When this creature dies, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXULTANT_CULTIST,
        "Exultant Cultist",
        "{2}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(Trigger::this_dies(), vec![], Effect::draw(1))
            .with_text("When this creature dies, draw a card."),
    )
}
