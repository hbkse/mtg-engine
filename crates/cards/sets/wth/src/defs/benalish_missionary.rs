use crate::helpers::*;
use crate::ids::BENALISH_MISSIONARY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Benalish Missionary: {1}{W}, {T}: Prevent all combat damage that would be dealt by target blocked creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BENALISH_MISSIONARY,
        "Benalish Missionary",
        "{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().with(Predicate::Blocked),
            )],
            DamageShield::dealt_by(Objects::Target(0)).combat().effect(),
        )
        .with_text("{1}{W}, {T}: Prevent all combat damage that would be dealt by target blocked creature this turn."),
    )
}
