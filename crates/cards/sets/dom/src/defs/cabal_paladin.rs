use crate::helpers::*;
use crate::ids::CABAL_PALADIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Cabal Paladin: Whenever you cast a historic spell, this creature deals 2 damage to each opponent. (Artifacts, legendaries, and Sagas are historic.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CABAL_PALADIN,
        "Cabal Paladin",
        "{3}{B}",
        &["Human", "Knight"],
        4,
        2,
    )
    .with_ability(
        Ability::triggered(historic_spell_cast(), vec![], damage_each_opponent(2)).with_text(
            "Whenever you cast a historic spell, this creature deals 2 damage to each opponent.",
        ),
    )
}
