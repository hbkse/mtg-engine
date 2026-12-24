use crate::ids::SAGE_OF_THE_BEYOND;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Sage of the Beyond: Flying
// Spells you cast from anywhere other than your hand cost {2} less to cast.
// Foretell {4}{U} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAGE_OF_THE_BEYOND,
        "Sage of the Beyond",
        "{5}{U}{U}",
        &["Spirit", "Giant"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::in_zone(FilterZone::Any).not_cast_from_hand(),
        amount: 2,
        per: None,
    }))
    .with_ability(Ability::foretell("{4}{U}"))
}
