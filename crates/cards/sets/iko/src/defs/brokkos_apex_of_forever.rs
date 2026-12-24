use crate::ids::BROKKOS_APEX_OF_FOREVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Brokkos, Apex of Forever: Mutate {2}{U/B}{G}{G} (If you cast this spell for its mutate cost, put it over or under target non-Human creature you own. They mutate into the creature on top plus all abilities from under it.)
// Trample
// You may cast this card from your graveyard using its mutate ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BROKKOS_APEX_OF_FOREVER,
        "Brokkos, Apex of Forever",
        "{2}{B}{G}{U}",
        &["Nightmare", "Beast", "Elemental"],
        6,
        6,
    )
    .legendary()
    .mutate("{2}{U/B}{G}{G}")
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::mutate_from_graveyard())
}
