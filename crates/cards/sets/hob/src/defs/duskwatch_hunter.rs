use crate::helpers::*;
use crate::ids::DUSKWATCH_HUNTER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Duskwatch Hunter: This creature can't be blocked by tokens.
// When this creature enters, put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DUSKWATCH_HUNTER,
        "Duskwatch Hunter",
        "{2}{B/G}",
        &["Wolf"],
        3,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().token(true)),
    }))
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::creature()],
            plus_counter(0),
        )
        .with_text("When this creature enters, put a +1/+1 counter on target creature."),
    )
}
