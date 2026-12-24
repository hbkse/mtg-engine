use crate::helpers::*;
use crate::ids::ARCANE_MELEE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ControllerFilter;

// Arcane Melee: Instant and sorcery spells cost {2} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ARCANE_MELEE, "Arcane Melee", "{4}{U}").with_ability(
        // Rules 601.2f / 118.7a / 613.10: every player's spells, each
        // player's "spells you cast cost {2} less".
        Ability::Static(StaticAbility::ForPlayers {
            players: ControllerFilter::Any,
            ability: Box::new(StaticAbility::CostReduction {
                spells: instant_or_sorcery_spell(),
                amount: 2,
                per: None,
            }),
        }),
    )
}
