use crate::ids::SYNDICATE_ENFORCER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Syndicate Enforcer: Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and you gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SYNDICATE_ENFORCER,
        "Syndicate Enforcer",
        "{3}{B}",
        &["Human", "Rogue"],
        3,
        2,
    )
    .with_ability(Ability::extort())
}
