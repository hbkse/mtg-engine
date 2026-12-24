use crate::helpers::*;
use crate::ids::VRASKA_JOINS_UP;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};

// Vraska Joins Up: When Vraska Joins Up enters, put a deathtouch counter on each creature you control.
// Whenever a legendary creature you control deals combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(VRASKA_JOINS_UP, "Vraska Joins Up", "{B}{G}")
        .legendary()
        .with_ability(
            Ability::when_enters(put_counters(
                Objects::Matching(creatures_you_control()),
                named("deathtouch"),
                1,
            ))
            .with_text("When Vraska Joins Up enters, put a deathtouch counter on each creature you control."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    creatures_you_control().supertype(Supertype::Legendary),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever a legendary creature you control deals combat damage to a player, draw a card."),
        )
}
