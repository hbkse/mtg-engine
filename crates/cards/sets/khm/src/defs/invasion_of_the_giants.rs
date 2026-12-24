use crate::helpers::*;
use crate::ids::INVASION_OF_THE_GIANTS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Invasion of the Giants: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Scry 2.
// II — Draw a card. Then you may reveal a Giant card from your hand. When you do, this Saga deals 2 damage to target opponent or planeswalker.
// III — The next Giant spell you cast this turn costs {2} less to cast.
pub fn card() -> CardDefinition {
    let giants_in_hand = || ObjectFilter::card_in_hand().you_own().subtype("Giant");
    CardDefinition::saga(INVASION_OF_THE_GIANTS, "Invasion of the Giants", "{U}{R}")
        .with_ability(Ability::chapter(&[1], vec![], Effect::scry(2)).with_text("I — Scry 2."))
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::seq(vec![
                    Effect::draw(1),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: count(giants_in_hand()),
                            n: 1,
                        },
                        Effect::Optional {
                            effect: Box::new(Effect::seq(vec![
                                Effect::ChooseObjects {
                                    add_to_chosen: false,
                                    chooser: PlayerRef::Controller,
                                    filter: giants_in_hand(),
                                    count: Amount::Fixed(1),
                                    per_type: false,
                                    up_to: false,
                                    together: vec![],
                                }.named("chosen"),
                                Effect::Reveal(Objects::named("chosen")),
                                Effect::ReflexiveTrigger {
                                    targets: vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                                        TargetFilter::Player(ControllerFilter::Opponent),
                                        TargetFilter::Object(planeswalker()),
                                    ]))],
                                    effect: Box::new(Effect::damage(2, 0)),
                                },
                            ])),
                        },
                    ),
                ]),
            )
            .with_text("II — Draw a card. Then you may reveal a Giant card from your hand. When you do, this Saga deals 2 damage to target opponent or planeswalker."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::NextSpellThisTurn {
                    spells: ObjectFilter::spell().subtype("Giant"),
                    ability: Box::new(Ability::CostsLess {
                        amount: 2,
                        per: None,
                        condition: None,
                    }),
                },
            )
            .with_text("III — The next Giant spell you cast this turn costs {2} less to cast."),
        )
}
