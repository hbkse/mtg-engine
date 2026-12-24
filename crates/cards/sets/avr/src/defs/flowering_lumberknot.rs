use crate::ids::FLOWERING_LUMBERKNOT;
use mtg_engine_core::ability::{Ability, KeywordAbility, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Flowering Lumberknot: This creature can't attack or block unless it's paired with a creature with soulbond.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLOWERING_LUMBERKNOT,
        "Flowering Lumberknot",
        "{3}{G}",
        &["Treefolk"],
        5,
        5,
    )
    // Rules 702.95b, 508.1c / 509.1b: judged as attackers or blockers are
    // declared.
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::creature().paired_with(
                ObjectFilter::creature().with_keyword_ability(KeywordAbility::Soulbond, true),
            ),
        })),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttackOrBlock,
        },
    ))
}
