use crate::ids::HELM_OF_AWAKENING;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Helm of Awakening: Spells cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HELM_OF_AWAKENING, "Helm of Awakening", "{2}").with_ability(
        Ability::Static(StaticAbility::ForPlayers {
            players: ControllerFilter::Any,
            ability: Box::new(StaticAbility::CostReduction {
                spells: ObjectFilter::spell(),
                amount: 1,
                per: None,
            }),
        }),
    )
}
