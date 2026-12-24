use crate::helpers::*;
use crate::ids::LOCH_MARE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Loch Mare: This creature enters with three -1/-1 counters on it.
// {1}{U}, Remove a counter from this creature: Draw a card.
// {2}{U}, Remove two counters from this creature: Tap target creature. Put a stun counter on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    let remove = |count| Cost::remove_counters_from(ObjectFilter::attached_self(), None, count);
    CardDefinition::creature(
        LOCH_MARE,
        "Loch Mare",
        "{1}{U}",
        &["Horse", "Serpent"],
        4,
        5,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::MinusOneMinusOne,
        count: Amount::Fixed(3),
        condition: None,
    }))
    .with_ability(
        Ability::activated(vec![mana("{1}{U}"), remove(1)], vec![], Effect::draw(1))
            .with_text("{1}{U}, Remove a counter from this creature: Draw a card."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}"), remove(2)],
            vec![TargetSpec::creature()],
            tap_and_stun(Objects::Target(0)),
        )
        .with_text("{2}{U}, Remove two counters from this creature: Tap target creature. Put a stun counter on it."),
    )
}
