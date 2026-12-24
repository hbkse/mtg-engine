use crate::ids::GRISELBRAND;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Griselbrand: Flying, lifelink
// Pay 7 life: Draw seven cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRISELBRAND,
        "Griselbrand",
        "{4}{B}{B}{B}{B}",
        &["Demon"],
        7,
        7,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
    .with_ability(
        Ability::activated(vec![Cost::PayLife(7)], vec![], Effect::draw(7))
            .with_text("Pay 7 life: Draw seven cards."),
    )
}
