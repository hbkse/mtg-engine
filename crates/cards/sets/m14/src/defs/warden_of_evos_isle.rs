use crate::ids::WARDEN_OF_EVOS_ISLE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Warden of Evos Isle: Flying
// Creature spells with flying you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WARDEN_OF_EVOS_ISLE,
        "Warden of Evos Isle",
        "{2}{U}",
        &["Bird", "Wizard"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    // Rule 118.7a.
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell()
            .with_type(CardType::Creature)
            .with_keyword(Keyword::Flying),
        amount: 1,
        per: None,
    }))
}
