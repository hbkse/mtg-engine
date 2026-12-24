use crate::ids::YOUTHFUL_SCHOLAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Youthful Scholar: When this creature dies, draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YOUTHFUL_SCHOLAR,
        "Youthful Scholar",
        "{3}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(Trigger::this_dies(), vec![], Effect::draw(2))
            .with_text("When this creature dies, draw two cards."),
    )
}
