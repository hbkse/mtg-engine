use crate::helpers::*;
use crate::ids::VINE_GECKO;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Vine Gecko: The first kicked spell you cast each turn costs {1} less to cast.
// Whenever you cast a kicked spell, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VINE_GECKO,
        "Vine Gecko",
        "{1}{G}",
        &["Elemental", "Lizard"],
        2,
        2,
    )
    // Rules 601.2b / 601.2f / 702.33d: judged with the kicker announced.
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell()
            .kicked()
            .nth_among_spells_this_turn(1, ObjectFilter::spell().kicked()),
        amount: 1,
        per: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().kicked()),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever you cast a kicked spell, put a +1/+1 counter on this creature."),
    )
}
