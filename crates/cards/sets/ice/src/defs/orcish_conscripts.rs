use crate::ids::ORCISH_CONSCRIPTS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Orcish Conscripts: This creature can't attack unless at least two other creatures attack.
// This creature can't block unless at least two other creatures block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORCISH_CONSCRIPTS,
        "Orcish Conscripts",
        "{R}",
        &["Orc"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantAttackUnlessOthersAttack {
            at_least: 2,
            others: ObjectFilter::creature(),
        },
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlockUnlessOthersBlock {
            at_least: 2,
            others: ObjectFilter::creature(),
        },
    }))
}
