use crate::helpers::*;
use crate::ids::PLAGUE_DOGS;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Plague Dogs: When this creature dies, all creatures get -1/-1 until end of turn.
// {2}, Sacrifice this creature: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PLAGUE_DOGS,
        "Plague Dogs",
        "{4}{B}",
        &["Phyrexian", "Zombie", "Dog"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::pump(Objects::Matching(ObjectFilter::creature()), -1, -1),
        )
        .with_text("When this creature dies, all creatures get -1/-1 until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::SacrificeThis],
            vec![],
            Effect::draw(1),
        )
        .with_text("{2}, Sacrifice this creature: Draw a card."),
    )
}
