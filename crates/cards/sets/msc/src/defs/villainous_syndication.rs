use crate::helpers::*;
use crate::ids::VILLAINOUS_SYNDICATION;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Villainous Syndication: Tap an untapped Villain you control: Mill a card. Put a plan counter on this enchantment. Activate only as a sorcery. (To mill a card, put the top card of your library into your graveyard.)
// When the fourth plan counter is put on this enchantment, sacrifice it. When you do, return target creature card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(VILLAINOUS_SYNDICATION, "Villainous Syndication", "{1}{B}")
        .with_subtypes(&["Plan"])
        .with_ability(
            Ability::activated_sorcery(
                vec![Cost::tap_matching(
                    ObjectFilter::permanent().subtype("Villain").you_control(),
                    1,
                )],
                vec![],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(1),
                    },
                    put_counters(Objects::This, named("plan"), 1),
                ]),
            )
            .with_text("Tap an untapped Villain you control: Mill a card. Put a plan counter on this enchantment. Activate only as a sorcery."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::nth_counter_put(ObjectFilter::attached_self(), named("plan"), 4),
                vec![],
                Effect::seq(vec![
                    Effect::sacrifice(Objects::This),
                    // Rule 603.12: a reflexive trigger, its target chosen as it goes on the
                    // stack.
                    Effect::when(
                        Condition::YouSacrificedThisWay,
                        Effect::ReflexiveTrigger {
                            targets: vec![TargetSpec::object(creature_card_in_your_graveyard())],
                            effect: Box::new(Effect::put_onto_battlefield(Objects::Target(0))),
                        },
                    ),
                ]),
            )
            .with_text("When the fourth plan counter is put on this enchantment, sacrifice it. When you do, return target creature card from your graveyard to the battlefield."),
        )
}
