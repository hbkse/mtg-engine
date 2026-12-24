use crate::helpers::*;
use crate::ids::KABOOM;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Kaboom!: Choose any number of target players or planeswalkers. For each of them, reveal cards from the top of your library until you reveal a nonland card, Kaboom! deals damage equal to that card's mana value to that player or planeswalker, then you put the revealed cards on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(KABOOM, "Kaboom!", "{4}{R}").spell(
        vec![TargetSpec::player_or_planeswalker().any_number()],
        // Ruling: the targets are handled in turn order, each player with their
        // planeswalkers, in the order the spell's controller chooses.
        Effect::ForEachPlayer {
            players: PlayerRef::EachPlayer,
            effect: Box::new(Effect::seq(vec![
                Effect::when(
                    is_a_target(),
                    Effect::seq(vec![
                        planeswalkers_one_at_a_time(true),
                        explode(DamageTo::Players(PlayerRef::ThatPlayer)),
                    ]),
                ),
                planeswalkers_one_at_a_time(false),
            ])),
        },
    )
}

/// "That player" is one of the targets (of two players, either the only one
/// or one of both).
fn is_a_target() -> Condition {
    Condition::Any(vec![
        Condition::SamePlayer(PlayerRef::ThatPlayer, PlayerRef::EachTargetPlayer),
        Condition::AmountAtLeast {
            amount: Amount::CountPlayers {
                players: PlayerRef::EachTargetPlayer,
                condition: Box::new(Condition::SamePlayer(
                    PlayerRef::ThatPlayer,
                    PlayerRef::ThatPlayer,
                )),
            },
            n: 2,
        },
    ])
}

/// The targeted planeswalkers that player controls, each chosen in turn;
/// with `may_stop`, the ones to handle before the player.
fn planeswalkers_one_at_a_time(may_stop: bool) -> Effect {
    let left = ObjectFilter::permanent()
        .controlled_by_that_player()
        .among(Objects::EachTarget)
        .with(!Predicate::Is(Objects::named("done")))
        .with_type(CardType::Planeswalker);
    let done = ObjectFilter::permanent().any_of(vec![
        ObjectFilter::permanent().among(Objects::named("done")),
        ObjectFilter::permanent().among(Objects::named("next")),
    ]);
    Effect::Process(Box::new(Effect::seq(vec![
        Effect::ChooseObjects {
            chooser: PlayerRef::Controller,
            filter: left,
            count: Amount::Fixed(1),
            add_to_chosen: false,
            per_type: false,
            up_to: may_stop,
            together: vec![],
        }
        .named("next"),
        Effect::when(
            Condition::AmountAtLeast {
                amount: Amount::named("next"),
                n: 1,
            },
            Effect::seq(vec![
                explode(DamageTo::Each(
                    ObjectFilter::permanent().among(Objects::named("next")),
                )),
                Effect::call("done", Objects::Matching(done)),
                Effect::RepeatProcess,
            ]),
        ),
    ])))
}

fn explode(to: DamageTo) -> Effect {
    reveal_until_nonland(|amount| Effect::DealDamage {
        from: Objects::This,
        to,
        amount,
    })
}
