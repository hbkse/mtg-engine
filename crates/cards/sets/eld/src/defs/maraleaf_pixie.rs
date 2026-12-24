use crate::ids::MARALEAF_PIXIE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Blue, Green};

// Maraleaf Pixie: Flying
// {T}: Add {G} or {U}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARALEAF_PIXIE,
        "Maraleaf Pixie",
        "{G}{U}",
        &["Faerie"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::tap_for_mana_of_choice(&[Green, Blue]))
}
