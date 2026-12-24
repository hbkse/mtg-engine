use crate::helpers::*;
use crate::ids::LUCY_MACLEAN_POSITIVELY_ARMED;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lucy MacLean, Positively Armed: Golden Rule — Whenever a token enters, you may have target player other than its controller create a token that's a copy of it, then you draw a card if an opponent created a token this way. Do this only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LUCY_MACLEAN_POSITIVELY_ARMED, "Lucy MacLean, Positively Armed", "{4}{W}", &["Human", "Survivor"], 3, 5)
        .legendary()
        .with_ability(
            // Rule 603.2h: it doesn't trigger once it was done this turn.
            Ability::triggered(
                Trigger::enters(ObjectFilter::permanent().token(true)),
                vec![TargetSpec::player_who(Condition::Not(Box::new(
                    Condition::SamePlayer(
                        PlayerRef::ThatPlayer,
                        PlayerRef::ControllerOf(That::Triggering),
                    ),
                )))],
                Effect::Optional {
                    // Recorded as the copy is made, so the copy entering
                    // doesn't trigger it again.
                    effect: Box::new(Effect::seq(vec![
                        Effect::DoneOnceThisTurn,
                        Effect::CreateTokenCopies {
                            tapped: false,
                            attached_to: None,
                            of: Objects::Triggering,
                            count: Amount::Fixed(1),
                            extra: vec![],
                            extra_subtypes: vec![],
                            player: Some(PlayerRef::Target(0)),
                            except: Default::default(),
                        }
                        .named("created"),
                        Effect::when(
                            Condition::All(vec![
                                Condition::AmountAtLeast {
                                    amount: Amount::Aggregate {
                                        over: Objects::named("created"),
                                        what: Aggregate::Count,
                                    },
                                    n: 1,
                                },
                                Condition::Not(Box::new(Condition::SamePlayer(
                                    PlayerRef::Target(0),
                                    PlayerRef::Controller,
                                ))),
                            ]),
                            Effect::draw(1),
                        ),
                    ])),
                },
            )
            .do_only_once_each_turn()
            .with_text("Golden Rule — Whenever a token enters, you may have target player other than its controller create a token that's a copy of it, then you draw a card if an opponent created a token this way. Do this only once each turn."),
        )
}
