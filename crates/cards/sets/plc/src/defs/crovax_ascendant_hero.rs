use crate::ids::CROVAX_ASCENDANT_HERO;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Crovax, Ascendant Hero: Other white creatures get +1/+1.
// Nonwhite creatures get -1/-1.
// Pay 2 life: Return Crovax to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CROVAX_ASCENDANT_HERO,
        "Crovax, Ascendant Hero",
        "{4}{W}{W}",
        &["Human", "Noble"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::anthem(
        ObjectFilter::creature().color(Color::White).other(),
        1,
        1,
    ))
    .with_ability(Ability::anthem(
        ObjectFilter::creature().not_color(Color::White),
        -1,
        -1,
    ))
    .with_ability(
        Ability::activated(
            vec![Cost::PayLife(2)],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("Pay 2 life: Return Crovax to its owner's hand."),
    )
}
