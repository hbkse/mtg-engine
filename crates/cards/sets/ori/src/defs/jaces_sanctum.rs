use crate::helpers::*;
use crate::ids::JACES_SANCTUM;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Jace's Sanctum: Instant and sorcery spells you cast cost {1} less to cast.
// Whenever you cast an instant or sorcery spell, scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(JACES_SANCTUM, "Jace's Sanctum", "{3}{U}")
        // Rule 118.7a.
        .with_ability(Ability::Static(StaticAbility::CostReduction {
            spells: instant_or_sorcery_spell(),
            amount: 1,
            per: None,
        }))
        .with_ability(
            Ability::triggered(you_cast_instant_or_sorcery(), vec![], Effect::scry(1))
                .with_text("Whenever you cast an instant or sorcery spell, scry 1."),
        )
}
