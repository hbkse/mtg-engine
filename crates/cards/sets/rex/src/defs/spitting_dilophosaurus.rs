use crate::helpers::*;
use crate::ids::SPITTING_DILOPHOSAURUS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spitting Dilophosaurus: Whenever this creature enters or attacks, put a -1/-1 counter on up to one target creature.
// Creatures your opponents control with -1/-1 counters on them can't block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPITTING_DILOPHOSAURUS,
        "Spitting Dilophosaurus",
        "{2}{B}",
        &["Dinosaur"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![TargetSpec::creature().optional()],
            put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 1),
        )
        .with_text("Whenever this creature enters or attacks, put a -1/-1 counter on up to one target creature."),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::creature()
            .opponent_controls()
            .with_counter(CounterKind::MinusOneMinusOne),
        restriction: Restriction::CantBlock,
    }))
}
