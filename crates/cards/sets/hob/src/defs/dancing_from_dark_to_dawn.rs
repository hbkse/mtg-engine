use crate::helpers::*;
use crate::ids::DANCING_FROM_DARK_TO_DAWN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dancing from Dark to Dawn: Whenever you cast a creature spell, put X +1/+1 counters on target creature you control, where X is that spell's mana value.
// Landfall — Whenever a land you control enters, create a 2/2 green Bear creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        DANCING_FROM_DARK_TO_DAWN,
        "Dancing from Dark to Dawn",
        "{3}{G}{G}",
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().with_type(Creature)),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::ManaValue,
                },
            },
        )
        .with_text("Whenever you cast a creature spell, put X +1/+1 counters on target creature you control, where X is that spell's mana value."),
    )
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::create_tokens(token("hob", token_ids::BEAR_2_2_GREEN), 1),
        )
        .with_text("Landfall — Whenever a land you control enters, create a 2/2 green Bear creature token."),
    )
}
