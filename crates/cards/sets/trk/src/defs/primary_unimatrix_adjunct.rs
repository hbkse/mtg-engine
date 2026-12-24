use crate::ids::PRIMARY_UNIMATRIX_ADJUNCT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Primary Unimatrix Adjunct: Artifact creatures you control have double strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRIMARY_UNIMATRIX_ADJUNCT,
        "Primary Unimatrix Adjunct",
        "{3}{W}",
        &["Borg"],
        2,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        // "Artifact creatures": both types, not "creature or artifact".
        filter: ObjectFilter::creature()
            .you_control()
            .with(Predicate::Type(vec![CardType::Artifact])),
        ability: Box::new(Ability::Keyword(Keyword::DoubleStrike)),
    }))
}
