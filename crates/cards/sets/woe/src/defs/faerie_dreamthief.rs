use crate::helpers::*;
use crate::ids::FAERIE_DREAMTHIEF;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Faerie Dreamthief: Flying
// When this creature enters, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
// {2}{B}, Exile this card from your graveyard: You draw a card and you lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FAERIE_DREAMTHIEF,
        "Faerie Dreamthief",
        "{B}",
        &["Faerie", "Warlock"],
        1,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::surveil(1)).with_text("When this creature enters, surveil 1."),
    )
    // Rule 113.6: the ability works from the graveyard.
    .with_ability(graveyard_ability(
        vec![mana("{2}{B}"), Cost::ExileThis],
        Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
        None,
        "{2}{B}, Exile this card from your graveyard: You draw a card and you lose 1 life.",
    ))
}
