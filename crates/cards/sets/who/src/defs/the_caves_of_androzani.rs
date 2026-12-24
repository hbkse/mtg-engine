use crate::helpers::*;
use crate::ids::THE_CAVES_OF_ANDROZANI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Caves of Androzani: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
// I — Put two stun counters on each of up to two target tapped creatures.
// II, III — For each non-Saga permanent, choose a counter on it. You may put an additional counter of that kind on that permanent.
// IV — Search your library for a Doctor card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_CAVES_OF_ANDROZANI, "The Caves of Androzani", "{3}{W}")
    .with_ability(
        Ability::chapter(
            &[1],
            vec![TargetSpec::object(ObjectFilter::creature().tapped(true)).up_to(Amount::Fixed(2))],
            put_counters(Objects::EachTarget, stun(), 2),
        )
        .with_text("I — Put two stun counters on each of up to two target tapped creatures."),
    )
    .with_ability(
        Ability::chapter(
            &[2, 3],
            vec![],
            Effect::may_put_another_counter_of_chosen_kind(Objects::Matching(
                ObjectFilter::permanent().not_subtype("Saga"),
            )),
        )
        .with_text("II, III — For each non-Saga permanent, choose a counter on it. You may put an additional counter of that kind on that permanent."),
    )
    .with_ability(
        Ability::chapter(
            &[4],
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().subtype("Doctor"),
                1,
                CardDestination::Hand,
            ),
        )
        .with_text("IV — Search your library for a Doctor card, reveal it, put it into your hand, then shuffle."),
    )
}
