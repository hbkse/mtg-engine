use crate::helpers::*;
use crate::ids::SWARM_SHAMBLER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Swarm Shambler: This creature enters with a +1/+1 counter on it.
// Whenever a creature you control with a +1/+1 counter on it becomes the target of a spell an opponent controls, create a 1/1 green Insect creature token.
// {1}, {T}: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SWARM_SHAMBLER,
        "Swarm Shambler",
        "{G}",
        &["Fungus", "Beast"],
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
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Targeted)
                    .object(creatures_you_control().with_counter(CounterKind::PlusOnePlusOne))
                    .by(Who::Opponent)
                    .with(EventPredicate::TargetedByAbility(false)),
            ),
            vec![],
            Effect::create_tokens(token("znr", token_ids::INSECT_1_1_GREEN), 1),
        )
        .with_text("Whenever a creature you control with a +1/+1 counter on it becomes the target of a spell an opponent controls, create a 1/1 green Insect creature token."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text("{1}, {T}: Put a +1/+1 counter on this creature."),
    )
}
