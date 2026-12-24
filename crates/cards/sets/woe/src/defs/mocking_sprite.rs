use crate::ids::MOCKING_SPRITE;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::target::ObjectFilter;

// Mocking Sprite: Flying. Instant and sorcery spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOCKING_SPRITE,
        "Mocking Sprite",
        "{2}{U}",
        &["Faerie", "Rogue"],
        2,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().any_type(&[Instant, Sorcery]),
        amount: 1,
        per: None,
    }))
}
