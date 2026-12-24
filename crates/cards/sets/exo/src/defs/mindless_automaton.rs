use crate::helpers::*;
use crate::ids::MINDLESS_AUTOMATON;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Mindless Automaton: This creature enters with two +1/+1 counters on it.
// {1}, Discard a card: Put a +1/+1 counter on this creature.
// Remove two +1/+1 counters from this creature: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINDLESS_AUTOMATON,
        "Mindless Automaton",
        "{4}",
        &["Construct"],
        0,
        0,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(2),
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::DiscardCard],
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("{1}, Discard a card: Put a +1/+1 counter on this creature."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::RemoveCounters {
                counter: CounterKind::PlusOnePlusOne,
                count: 2,
            }],
            vec![],
            Effect::draw(1),
        )
        .with_text("Remove two +1/+1 counters from this creature: Draw a card."),
    )
}
