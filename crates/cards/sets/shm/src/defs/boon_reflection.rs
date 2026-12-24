use crate::ids::BOON_REFLECTION;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;

// Boon Reflection: If you would gain life, you gain twice that much life instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BOON_REFLECTION, "Boon Reflection", "{4}{W}").with_ability(
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::life_gained(Who::You),
            instead: Instead::Double,
        }),
    )
}
