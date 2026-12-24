use crate::helpers::*;
use crate::ids::SPARRING_REGIMEN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sparring Regimen: When this enchantment enters, learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or discard a card to draw a card.)
// Whenever you attack, put a +1/+1 counter on target attacking creature and untap it.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SPARRING_REGIMEN, "Sparring Regimen", "{2}{W}")
        .with_ability(
            Ability::when_enters(Effect::learn())
                .with_text("When this enchantment enters, learn."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::attack_with(Who::You, ObjectFilter::creature(), 1),
                vec![TargetSpec::object(creatures_you_control().attacking())],
                Effect::seq(vec![
                    plus_one_counter(Objects::Target(0)),
                    Effect::Untap(Objects::Target(0)),
                ]),
            )
            .with_text("Whenever you attack, put a +1/+1 counter on target attacking creature and untap it."),
        )
}
