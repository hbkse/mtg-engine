use crate::ids::WILLIE_LUMPKIN_POSTMAN;
use mtg_engine_core::ability::{
    Ability, DamageRecipient, Restriction, StaticAbility, Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, ForAsLongAs, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::ObjectFilter;

// Willie Lumpkin, Postman: Willie Lumpkin can't be blocked.
// Whenever Willie Lumpkin deals combat damage to an opponent, you draw a card and that player may draw a card. If they do, that player can't attack you or permanents you control during their next turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILLIE_LUMPKIN_POSTMAN,
        "Willie Lumpkin, Postman",
        "{W}{U}",
        &["Human", "Citizen"],
        1,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::ForEachPlayer {
                    players: PlayerRef::Triggering,
                    effect: Box::new(Effect::seq(vec![
                        // Rule 608.2d: that player makes the choice.
                        Effect::ChosenBy {
                            chooser: PlayerRef::ThatPlayer,
                            effect: Box::new(Effect::Optional {
                                effect: Box::new(Effect::DrawCards {
                                    player: PlayerRef::ThatPlayer,
                                    count: Amount::Fixed(1),
                                }),
                            }),
                        },
                        Effect::when(
                            Condition::Happened {
                                event: EventFilter::new(EventKind::Drew)
                                    .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                                window: Window::ThisResolution,
                            },
                            // Rules 508.1c / 611.2a: a rule for that player,
                            // so "you" in it is theirs, and Willie Lumpkin's
                            // controller their opponent.
                            Effect::ForAsLongAs {
                                condition: ForAsLongAs::DuringNextTurn(PlayerRef::ThatPlayer),
                                effect: Box::new(Effect::player_gets(
                                    PlayerRef::ThatPlayer,
                                    StaticAbility::Restriction {
                                        filter: ObjectFilter::creature().you_control(),
                                        restriction:
                                            Restriction::cant_attack_player_or_planeswalkers(
                                                Who::Opponent,
                                            ),
                                    },
                                )),
                            },
                        ),
                    ])),
                },
            ]),
        )
        .with_text("Whenever Willie Lumpkin deals combat damage to an opponent, you draw a card and that player may draw a card. If they do, that player can't attack you or permanents you control during their next turn."),
    )
}
