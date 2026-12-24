use crate::helpers::*;
use crate::ids::ICATIAN_JAVELINEERS;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Icatian Javelineers: This creature enters with a javelin counter on it.
// {T}, Remove a javelin counter from this creature: It deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ICATIAN_JAVELINEERS,
        "Icatian Javelineers",
        "{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: named("javelin"),
        count: Amount::Fixed(1),
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::RemoveCounters {
                    counter: named("javelin"),
                    count: 1,
                },
            ],
            vec![TargetSpec::any_target()],
            mtg_engine_core::effect::Effect::damage(1, 0),
        )
        .with_text(
            "{T}, Remove a javelin counter from this creature: It deals 1 damage to any target.",
        ),
    )
}
