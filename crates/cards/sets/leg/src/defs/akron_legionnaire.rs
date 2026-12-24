use crate::helpers::*;
use crate::ids::AKRON_LEGIONNAIRE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::Predicate;

// Akron Legionnaire: Except for creatures named Akron Legionnaire and artifact creatures, creatures you control can't attack.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AKRON_LEGIONNAIRE,
        "Akron Legionnaire",
        "{6}{W}{W}",
        &["Giant", "Soldier"],
        8,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: creatures_you_control()
            .not_type(CardType::Artifact)
            .with(Predicate::Not(Box::new(Predicate::Name(
                "Akron Legionnaire".to_string(),
            )))),
        restriction: Restriction::CantAttack,
    }))
}
