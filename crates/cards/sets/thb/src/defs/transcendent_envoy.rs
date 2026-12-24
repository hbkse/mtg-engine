use crate::ids::TRANSCENDENT_ENVOY;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Transcendent Envoy: Flying
// Aura spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRANSCENDENT_ENVOY,
        "Transcendent Envoy",
        "{1}{W}",
        &["Griffin"],
        1,
        2,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().subtype("Aura"),
        amount: 1,
        per: None,
    }))
}
