use crate::helpers::{creatures_you_control, have};
use crate::ids::ARCUS_ACOLYTE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::Predicate;

// Arcus Acolyte: Reach, lifelink
// Outlast {G/W} ({G/W}, {T}: Put a +1/+1 counter on this creature. Outlast only as a sorcery.)
// Each other creature you control without a +1/+1 counter on it has outlast {G/W}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCUS_ACOLYTE,
        "Arcus Acolyte",
        "{G}{W}",
        &["Human", "Cleric", "Archer"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Reach, Keyword::Lifelink])
    .with_ability(Ability::outlast("{G/W}"))
    .with_ability(have(
        creatures_you_control()
            .other()
            .with(Predicate::Not(Box::new(Predicate::Counter(
                CounterKind::PlusOnePlusOne,
            )))),
        Ability::outlast("{G/W}"),
    ))
}
