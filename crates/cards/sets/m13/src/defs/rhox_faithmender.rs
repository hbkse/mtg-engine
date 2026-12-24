use crate::ids::RHOX_FAITHMENDER;
use mtg_engine_core::ability::{Ability, Instead, Keyword::*, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;

// Rhox Faithmender: Lifelink (Damage dealt by this creature also causes you to gain that much life.)
// If you would gain life, you gain twice that much life instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RHOX_FAITHMENDER,
        "Rhox Faithmender",
        "{3}{W}",
        &["Rhino", "Monk"],
        1,
        5,
    )
    .with_keywords(&[Lifelink])
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::life_gained(Who::You),
        instead: Instead::Double,
    }))
}
