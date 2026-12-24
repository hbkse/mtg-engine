use crate::ids::SPHINX_OF_JWAR_ISLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Sphinx of Jwar Isle: Flying
// Shroud (This creature can't be the target of spells or abilities.)
// You may look at the top card of your library any time.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPHINX_OF_JWAR_ISLE,
        "Sphinx of Jwar Isle",
        "{4}{U}{U}",
        &["Sphinx"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Shroud])
    .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
}
