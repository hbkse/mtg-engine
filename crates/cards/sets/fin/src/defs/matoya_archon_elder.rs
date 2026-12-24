use crate::ids::MATOYA_ARCHON_ELDER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Matoya, Archon Elder: Whenever you scry or surveil, draw a card. (Draw after you scry or surveil.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MATOYA_ARCHON_ELDER,
        "Matoya, Archon Elder",
        "{2}{U}",
        &["Human", "Warlock"],
        1,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::scries(Who::You), Trigger::surveils(Who::You)]),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you scry or surveil, draw a card."),
    )
}
