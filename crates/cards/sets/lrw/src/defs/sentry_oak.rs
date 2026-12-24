use crate::ids::SENTRY_OAK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Sentry Oak: Defender
// At the beginning of combat on your turn, you may clash with an opponent. If you win, this creature gets +2/+0 and loses defender until end of turn. (Each clashing player reveals the top card of their library, then puts that card on their choice of the top or bottom. A player wins if their card had a greater mana value.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SENTRY_OAK,
        "Sentry Oak",
        "{4}{W}",
        &["Treefolk", "Warrior"],
        3,
        5,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(mtg_engine_core::turn::Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::clash(),
                    Effect::when(
                        Condition::won_clash(),
                        Effect::seq(vec![
                            Effect::Pump {
                                what: Objects::This,
                                power: Amount::Fixed(2),
                                toughness: Amount::Fixed(0),
                            },
                            Effect::until_end_of_turn(
                                Objects::This,
                                mtg_engine_core::state::ContinuousEffectKind::Characteristics(
                                    CharacteristicChanges {
                                        lose_keywords: vec![Keyword::Defender],
                                        ..Default::default()
                                    },
                                ),
                            ),
                        ]),
                    ),
                ])),
            },
        )
        .with_text("At the beginning of combat on your turn, you may clash with an opponent. If you win, this creature gets +2/+0 and loses defender until end of turn."),
    )
}
