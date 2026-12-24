use crate::helpers::*;
use crate::ids::POLITICAL_TRIUMPH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Political Triumph: Whenever a creature you control enters, scry 1 and put a plan counter on this enchantment.
// When the fourth plan counter is put on this enchantment, sacrifice it, draw a card, and put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(POLITICAL_TRIUMPH, "Political Triumph", "{W}")
        .with_subtypes(&["Plan"])
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control()),
                vec![],
                Effect::seq(vec![
                    Effect::scry(1),
                    put_counters(Objects::This, named("plan"), 1),
                ]),
            )
            .with_text("Whenever a creature you control enters, scry 1 and put a plan counter on this enchantment."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::nth_counter_put(ObjectFilter::attached_self(), named("plan"), 4),
                vec![],
                Effect::seq(vec![
                    Effect::sacrifice(Objects::This),
                    Effect::draw(1),
                    plus_one_counter_on(Objects::Matching(creatures_you_control())),
                ]),
            )
            .with_text("When the fourth plan counter is put on this enchantment, sacrifice it, draw a card, and put a +1/+1 counter on each creature you control."),
        )
}
