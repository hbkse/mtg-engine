use crate::helpers::*;
use crate::ids::STRIXHAVEN_STADIUM;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Strixhaven Stadium: {T}: Add {C}. Put a point counter on this artifact.
// Whenever a creature deals combat damage to you, remove a point counter from this artifact.
// Whenever a creature you control deals combat damage to an opponent, put a point counter on this artifact. Then if it has ten or more point counters on it, remove them all and that player loses the game.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(STRIXHAVEN_STADIUM, "Strixhaven Stadium", "{3}")
        .with_ability(tap_mana_ability(Effect::seq(vec![
            Effect::add_mana(ManaType::Colorless),
            put_counters(Objects::This, named("point"), 1),
        ])))
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::player_dealt_damage(Who::You, Some(true))
                        .source(ObjectFilter::creature()),
                ),
                vec![],
                Effect::RemoveCounters {
                    from: Objects::This,
                    counter: named("point"),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("Whenever a creature deals combat damage to you, remove a point counter from this artifact."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    creatures_you_control(),
                    Some(true),
                    DamageRecipient::Player(Who::Opponent),
                ),
                vec![],
                Effect::seq(vec![
                    put_counters(Objects::This, named("point"), 1),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::Quantity {
                                of: Objects::This,
                                what: Quantity::Counters(named("point")),
                            },
                            n: 10,
                        },
                        Effect::seq(vec![
                            Effect::RemoveAllCounters(Objects::This),
                            Effect::LoseGame {
                                player: PlayerRef::Triggering,
                            },
                        ]),
                    ),
                ]),
            )
            .with_text("Whenever a creature you control deals combat damage to an opponent, put a point counter on this artifact. Then if it has ten or more point counters on it, remove them all and that player loses the game."),
        )
}
