use crate::ids::TWINS_OF_MAURER_ESTATE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Twins of Maurer Estate: Madness {2}{B} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TWINS_OF_MAURER_ESTATE,
        "Twins of Maurer Estate",
        "{4}{B}",
        &["Vampire"],
        3,
        5,
    )
    .with_ability(Ability::madness("{2}{B}"))
}
