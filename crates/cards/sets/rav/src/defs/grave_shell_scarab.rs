use crate::helpers::*;
use crate::ids::GRAVE_SHELL_SCARAB;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Grave-Shell Scarab: {1}, Sacrifice this creature: Draw a card.
// Dredge 1 (If you would draw a card, you may mill a card instead. If you do, return this card from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAVE_SHELL_SCARAB,
        "Grave-Shell Scarab",
        "{2}{B}{G}{G}",
        &["Insect"],
        4,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::SacrificeThis],
            vec![],
            Effect::draw(1),
        )
        .with_text("{1}, Sacrifice this creature: Draw a card."),
    )
    .with_ability(Ability::dredge(1))
}
