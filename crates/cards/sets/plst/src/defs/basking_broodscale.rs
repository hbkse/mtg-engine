use crate::helpers::*;
use crate::ids::BASKING_BROODSCALE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Basking Broodscale: Devoid (This card has no color.)
// {1}{G}: Adapt 1. (If this creature has no +1/+1 counters on it, put a +1/+1 counter on it.)
// Whenever one or more +1/+1 counters are put on this creature, you may create a 0/1 colorless Eldrazi Spawn creature token with "Sacrifice this token: Add {C}."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BASKING_BROODSCALE,
        "Basking Broodscale",
        "{1}{G}",
        &["Eldrazi", "Lizard"],
        2,
        2,
    )
    .devoid()
    .with_ability(
        Ability::activated(vec![mana("{1}{G}")], vec![], Effect::adapt(1))
            .with_text("{1}{G}: Adapt 1."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::counters_put(
                ObjectFilter::attached_self(),
                CounterKind::PlusOnePlusOne,
                Who::Any,
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::create_tokens(token("mh3", token_ids::ELDRAZI_SPAWN), 1)),
            },
        )
        .with_text("Whenever one or more +1/+1 counters are put on this creature, you may create a 0/1 colorless Eldrazi Spawn creature token with \"Sacrifice this token: Add {C}.\""),
    )
}
