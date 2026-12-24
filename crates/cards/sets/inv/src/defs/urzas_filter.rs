use crate::ids::URZAS_FILTER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Urza's Filter: Multicolored spells cost {2} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(URZAS_FILTER, "Urza's Filter", "{4}").with_ability(
        // Rules 601.2f / 118.7a / 613.10: every player's spells, each
        // player's "spells you cast cost {2} less".
        Ability::Static(StaticAbility::ForPlayers {
            players: ControllerFilter::Any,
            ability: Box::new(StaticAbility::CostReduction {
                spells: ObjectFilter::spell().multicolored(),
                amount: 2,
                per: None,
            }),
        }),
    )
}
