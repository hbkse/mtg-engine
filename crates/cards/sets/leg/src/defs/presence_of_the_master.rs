use crate::ids::PRESENCE_OF_THE_MASTER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Presence of the Master: Whenever a player casts an enchantment spell, counter it.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PRESENCE_OF_THE_MASTER, "Presence of the Master", "{3}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::casts(
                    Who::Any,
                    ObjectFilter::spell().with_type(CardType::Enchantment),
                ),
                vec![],
                Effect::counter(Objects::Triggering),
            )
            .with_text("Whenever a player casts an enchantment spell, counter it."),
        )
}
