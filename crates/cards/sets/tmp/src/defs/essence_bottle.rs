use crate::helpers::*;
use crate::ids::ESSENCE_BOTTLE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Essence Bottle: {3}, {T}: Put an elixir counter on this artifact.
// {T}, Remove all elixir counters from this artifact: You gain 2 life for each elixir counter removed this way.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ESSENCE_BOTTLE, "Essence Bottle", "{2}")
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![],
                put_counters(Objects::This, named("elixir"), 1),
            )
            .with_text("{3}, {T}: Put an elixir counter on this artifact."),
        )
        .with_ability(
            all_counters_ability(
                vec![Cost::Tap, Cost::RemoveXCounters(named("elixir"))],
                named("elixir"),
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Scaled(Box::new(Amount::X), 2),
                },
            )
            .with_text("{T}, Remove all elixir counters from this artifact: You gain 2 life for each elixir counter removed this way."),
        )
}
