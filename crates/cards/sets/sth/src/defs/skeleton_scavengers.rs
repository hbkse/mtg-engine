use crate::helpers::*;
use crate::ids::SKELETON_SCAVENGERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::*;
use mtg_engine_core::target::*;

// Skeleton Scavengers: This creature enters with a +1/+1 counter on it.
// Pay {1} for each +1/+1 counter on this creature: Regenerate this creature. When it regenerates this way, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKELETON_SCAVENGERS,
        "Skeleton Scavengers",
        "{2}{B}",
        &["Skeleton"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{X}")],
            vec![],
            Effect::regenerate_and_when(Objects::This, plus_one_counter(Objects::This)),
        )
        // Rule 107.3c: {1} for each +1/+1 counter on it.
        .with_x_is(Amount::Quantity {
            of: Objects::This,
            what: Quantity::Counters(CounterKind::PlusOnePlusOne),
        })
        .with_text("Pay {1} for each +1/+1 counter on this creature: Regenerate this creature. When it regenerates this way, put a +1/+1 counter on it."),
    )
}
