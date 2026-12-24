use crate::helpers::*;
use crate::ids::CRYOGEN_RELIC;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cryogen Relic: When this artifact enters or leaves the battlefield, draw a card.
// {1}{U}, Sacrifice this artifact: Put a stun counter on up to one target tapped creature. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CRYOGEN_RELIC, "Cryogen Relic", "{1}{U}")
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_leaves()]),
                vec![],
                Effect::draw(1),
            )
            .with_text("When this artifact enters or leaves the battlefield, draw a card."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}{U}"), Cost::SacrificeThis],
                vec![TargetSpec::object(ObjectFilter::creature().tapped(true)).optional()],
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: stun(),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("{1}{U}, Sacrifice this artifact: Put a stun counter on up to one target tapped creature."),
        )
}
