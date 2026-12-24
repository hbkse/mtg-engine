use crate::helpers::*;
use crate::ids::MINSC_BOO_TIMELESS_HEROES;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Minsc & Boo, Timeless Heroes: When Minsc & Boo enters and at the beginning of your upkeep, you may create Boo, a legendary 1/1 red Hamster creature token with trample and haste.
// +1: Put three +1/+1 counters on up to one target creature with trample or haste.
// −2: Sacrifice a creature. When you do, Minsc & Boo deals X damage to any target, where X is that creature's power. If the sacrificed creature was a Hamster, draw X cards.
// Minsc & Boo, Timeless Heroes can be your commander.
pub fn card() -> CardDefinition {
    let its_power = || Amount::Quantity {
        of: Objects::named("sacrificed"),
        what: Quantity::Power,
    };
    CardDefinition::planeswalker(MINSC_BOO_TIMELESS_HEROES, "Minsc & Boo, Timeless Heroes", "{2}{R}{G}", "Minsc", 3)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::your_upkeep()]),
                vec![],
                may(Effect::create_tokens(token("clb", token_ids::BOO), 1)),
            )
            .with_text("When Minsc & Boo enters and at the beginning of your upkeep, you may create Boo, a legendary 1/1 red Hamster creature token with trample and haste."),
        )
        .with_ability(
            Ability::loyalty(
                1,
                vec![
                    TargetSpec::object(ObjectFilter::creature().any_of(vec![
                        ObjectFilter::creature().with_keyword(Keyword::Trample),
                        ObjectFilter::creature().with_keyword(Keyword::Haste),
                    ]))
                    .optional(),
                ],
                put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 3),
            )
            .with_text("+1: Put three +1/+1 counters on up to one target creature with trample or haste."),
        )
        .with_ability(
            Ability::loyalty(
                -2,
                vec![],
                Effect::seq(vec![
                    Effect::PlayerSacrifices {
                        player: PlayerRef::Controller,
                        filter: ObjectFilter::creature(),
                        count: Amount::Fixed(1),
                    }
                    .named("sacrificed"),
                    // Rules 603.12, 608.2h: the creature as it last existed.
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("sacrificed"),
                            n: 1,
                        },
                        Effect::ReflexiveTrigger {
                            targets: vec![TargetSpec::any_target()],
                            effect: Box::new(Effect::seq(vec![
                                Effect::DealDamage {
                                    from: Objects::This,
                                    to: DamageTo::Target(0),
                                    amount: its_power(),
                                },
                                Effect::when(
                                    Condition::Matches {
                                        what: Objects::named("sacrificed"),
                                        filter: ObjectFilter::in_zone(FilterZone::Any)
                                            .subtype("Hamster"),
                                    },
                                    Effect::DrawCards {
                                        player: PlayerRef::Controller,
                                        count: its_power(),
                                    },
                                ),
                            ])),
                        },
                    ),
                ]),
            )
            .with_text("−2: Sacrifice a creature. When you do, Minsc & Boo deals X damage to any target, where X is that creature's power. If the sacrificed creature was a Hamster, draw X cards."),
        )
}
