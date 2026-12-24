use crate::ids::LYMPH_SLIVER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Lymph Sliver: All Sliver creatures have absorb 1. (If a source would deal damage to a Sliver, prevent 1 of that damage.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(LYMPH_SLIVER, "Lymph Sliver", "{4}{W}", &["Sliver"], 3, 3)
        // Rule 702.64a: every Sliver on the battlefield, whoever controls it.
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::creature().subtype("Sliver"),
            ability: Box::new(Ability::absorb(1)),
        }))
}
