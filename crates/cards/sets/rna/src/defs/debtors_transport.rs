use crate::ids::DEBTORS_TRANSPORT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Debtors' Transport: Afterlife 2 (When this creature dies, create two 1/1 white and black Spirit creature tokens with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEBTORS_TRANSPORT,
        "Debtors' Transport",
        "{5}{B}",
        &["Thrull"],
        5,
        3,
    )
    .with_ability(Ability::afterlife(2))
}
