use crate::helpers::*;
use crate::ids::BLOOD_SPATTER_ANALYSIS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Blood Spatter Analysis: When this enchantment enters, it deals 3 damage to target creature an opponent controls.
// Whenever one or more creatures die, mill a card and put a bloodstain counter on this enchantment. Then sacrifice it if it has five or more bloodstain counters on it. When you do, return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BLOOD_SPATTER_ANALYSIS, "Blood Spatter Analysis", "{B}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(opponents_creature())],
                Effect::DealDamage {
                    from: Objects::This,
                    to: mtg_engine_core::effect::DamageTo::Target(0),
                    amount: Amount::Fixed(3),
                },
            )
            .with_text("When this enchantment enters, it deals 3 damage to target creature an opponent controls."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(EventFilter::dies(ObjectFilter::creature())),
                vec![],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(1),
                    },
                    put_counters(Objects::This, named("bloodstain"), 1),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::Quantity {
                                of: Objects::This,
                                what: Quantity::Counters(named("bloodstain")),
                            },
                            n: 5,
                        },
                        Effect::seq(vec![
                            Effect::sacrifice(Objects::This).named("sacrificed"),
                            // Rule 603.12: "When you do": only if it was
                            // sacrificed by this resolution (another of its
                            // triggers may find it already gone).
                            Effect::when(
                                Condition::AmountAtLeast {
                                    amount: Amount::Aggregate {
                                        over: Objects::named("sacrificed"),
                                        what: Aggregate::Count,
                                    },
                                    n: 1,
                                },
                            Effect::ReflexiveTrigger {
                                targets: vec![TargetSpec::object(
                                    ObjectFilter::card_in_graveyard()
                                        .you_own()
                                        .with_type(mtg_engine_core::card::CardType::Creature),
                                )],
                                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
                            },
                            ),
                        ]),
                    ),
                ]),
            )
            .with_text("Whenever one or more creatures die, mill a card and put a bloodstain counter on this enchantment. Then sacrifice it if it has five or more bloodstain counters on it. When you do, return target creature card from your graveyard to your hand."),
        )
}
