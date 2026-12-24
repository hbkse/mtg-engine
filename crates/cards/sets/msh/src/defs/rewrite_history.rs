use crate::helpers::*;
use crate::ids::REWRITE_HISTORY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rewrite History: Whenever one or more creatures you control become tapped, draw a card, then discard a card and put a plan counter on this enchantment.
// When the fourth plan counter is put on this enchantment, sacrifice it. When you do, return up to two target instant and/or sorcery cards from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(REWRITE_HISTORY, "Rewrite History", "{2}{U}")
        .with_subtypes(&["Plan"])
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::Tapped).object(creatures_you_control()),
                ),
                vec![],
                Effect::seq(vec![loot(), put_counters(Objects::This, named("plan"), 1)]),
            )
            .with_text("Whenever one or more creatures you control become tapped, draw a card, then discard a card and put a plan counter on this enchantment."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::nth_counter_put(ObjectFilter::attached_self(), named("plan"), 4),
                vec![],
                Effect::seq(vec![
                    Effect::sacrifice(Objects::This),
                    // Rule 603.12: a reflexive trigger, its targets chosen
                    // as it goes on the stack.
                    Effect::when(
                        Condition::YouSacrificedThisWay,
                        Effect::ReflexiveTrigger {
                            targets: vec![TargetSpec::object(
                                instant_or_sorcery_in_your_graveyard(),
                            )
                            .up_to(Amount::Fixed(2))],
                            effect: Box::new(Effect::ReturnToHand(Objects::EachTarget)),
                        },
                    ),
                ]),
            )
            .with_text("When the fourth plan counter is put on this enchantment, sacrifice it. When you do, return up to two target instant and/or sorcery cards from your graveyard to your hand."),
        )
}
