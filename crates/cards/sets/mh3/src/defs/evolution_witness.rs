use crate::helpers::*;
use crate::ids::EVOLUTION_WITNESS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Evolution Witness: {1}{G}: Adapt 2. (If this creature has no +1/+1 counters on it, put two +1/+1 counters on it.)
// Whenever one or more +1/+1 counters are put on this creature, return target permanent card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EVOLUTION_WITNESS,
        "Evolution Witness",
        "{2}{G}",
        &["Elf", "Shaman", "Mutant"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(vec![mana("{1}{G}")], vec![], Effect::adapt(2))
            .with_text("{1}{G}: Adapt 2."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::counters_put(
                ObjectFilter::attached_self(),
                CounterKind::PlusOnePlusOne,
                Who::Any,
            ),
            vec![TargetSpec::object(
                permanent_card(FilterZone::Graveyard).you_control(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("Whenever one or more +1/+1 counters are put on this creature, return target permanent card from your graveyard to your hand."),
    )
}
