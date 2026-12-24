//! The monarch (rule 726).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn sorcery(name: &str, effect: Effect) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new(format!("test-{name}")), name, "{0}")
        .spell(vec![], effect)
}

fn crown(who: PlayerRef) -> CardDefinition {
    sorcery("Coronation", Effect::become_monarch(who))
}

/// "[Trigger], you gain N life."
fn watcher(name: &str, trigger: Trigger, life: i32) -> CardDefinition {
    CardDefinition::artifact(OracleId::new(format!("test-{name}")), name, "{0}").with_ability(
        Ability::triggered(trigger, vec![], Effect::gain_life(life))
            .with_text(&format!("{name}, you gain {life} life.")),
    )
}

fn cast_named(s: &GameState, p: PlayerId, name: &str) -> GameState {
    let card = s.find_in_hand_named(p, name).unwrap();
    resolve_top(&cast_from(s, p, card, vec![], Payment::from_pool()).unwrap())
}

fn game() -> Scenario {
    Scenario::new()
        .turn(2)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
}

/// Rules 726.1 / 726.3: no monarch until an effect makes one, then one at a
/// time; becoming it while already it does nothing (Custodi Lich's ruling).
#[test]
fn rule_726_1_one_monarch() {
    let s = game()
        .card_in_hand(P0, crown(PlayerRef::Controller))
        .card_in_hand(P0, crown(PlayerRef::Controller))
        .card_in_hand(
            P0,
            sorcery(
                "Abdication",
                Effect::become_monarch(PlayerRef::EachOpponent),
            ),
        )
        .permanent(
            P0,
            watcher("Fanfare", Trigger::becomes_monarch(Who::You), 1),
        )
        .permanent(
            P0,
            watcher("Dirge", Trigger::becomes_monarch(Who::Opponent), 10),
        )
        .build();
    let life = s.player(P0).life;
    assert_eq!(s.monarch, None);
    let s = resolve_top(&cast_named(&s, P0, "Coronation"));
    assert_eq!((s.monarch, s.player(P0).life), (Some(P0), life + 1));
    assert!(
        queries::turn_view(&s)
            .player_designations
            .iter()
            .any(|d| d.player == P0 && d.label == "The monarch")
    );
    let s = cast_named(&s, P0, "Coronation");
    assert!(s.stack.is_empty(), "already the monarch");
    let s = resolve_top(&cast_named(&s, P0, "Abdication"));
    assert_eq!((s.monarch, s.player(P0).life), (Some(P1), life + 11));
}

/// Rule 726.2: "At the beginning of the monarch's end step, that player
/// draws a card", on their own end step only; the player who was the
/// monarch as it triggered draws even if another is by then.
#[test]
fn rule_726_2_the_monarch_draws() {
    let steal = CardDefinition::instant(OracleId::new("test-steal"), "Usurp", "{0}")
        .spell(vec![], Effect::become_monarch(PlayerRef::Controller));
    let s = game().monarch(P0).card_in_hand(P1, steal).build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.stack.len() == 1);
    assert_eq!(s.stack[0].controller, P0);
    let hand = s.player(P0).hand.len();
    let s = act(&s, GameAction::pass(P0));
    let s = cast_named(&s, P1, "Usurp");
    assert_eq!(s.monarch, Some(P1));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    assert_eq!(s.player(P1).hand.len(), 0, "not their end step");
}

/// Rule 726.2: "Whenever a creature deals combat damage to the monarch, its
/// controller becomes the monarch"; once for each creature, and damage that
/// isn't combat damage doesn't do it.
#[test]
fn rule_726_2_combat_damage_takes_the_crown() {
    let bolt = CardDefinition::instant(OracleId::new("test-zap"), "Zap", "{0}").spell(
        vec![],
        Effect::damage(1, DamageTo::Players(PlayerRef::EachOpponent)),
    );
    let s = game()
        .monarch(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .card_in_hand(P0, bolt)
        .build();
    let bears = [BEAR_CUB, GRIZZLY_BEARS].map(|c| s.find_on_battlefield(P0, &c).unwrap());
    let s = attack(&s, P0, &bears, P1);
    let s = cast_named(&s, P0, "Zap");
    assert_eq!((s.stack.len(), s.monarch), (0, Some(P1)));
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.stack.len(), 2);
    assert!(s.stack.iter().all(|e| e.controller == P1));
    let s = resolve_top(&s);
    assert_eq!(s.monarch, Some(P0));
    assert_eq!(resolve_top(&s).monarch, Some(P0));
}

/// Conditions and players (726.1, 726.5): "you're the monarch", "an
/// opponent is", "there is no monarch", "creatures the monarch controls".
#[test]
fn rule_726_5_asking_about_the_monarch() {
    let gets = |power: i32, st: fn(StaticAbility) -> Ability| {
        st(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::creature().controlled_by(ControllerFilter::Monarch),
            power: Amount::Fixed(power),
            toughness: Amount::Fixed(0),
        })
    };
    let banner = CardDefinition::artifact(OracleId::new("test-banner"), "Banner", "{0}")
        .with_ability(gets(1, Ability::Static))
        .with_ability(gets(10, |st| {
            Ability::as_long_as(Condition::you_are_the_monarch(), st)
        }))
        .with_ability(gets(100, |st| {
            Ability::as_long_as(Condition::is_the_monarch(PlayerRef::EachOpponent), st)
        }))
        .with_ability(Ability::as_long_as(
            Condition::no_monarch(),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::creature(),
                power: Amount::Fixed(1000),
                toughness: Amount::Fixed(0),
            },
        ));
    let powers = |monarch: Option<PlayerId>| {
        let mut sc = game()
            .permanent(P0, banner.clone())
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[BEAR_CUB])
            .card_in_hand(P0, crown(PlayerRef::EachOpponent));
        if let Some(p) = monarch {
            sc = sc.monarch(p);
        }
        let s = sc.build();
        let power = |s: &GameState| {
            [P0, P1].map(|p| {
                s.power(s.find_on_battlefield(p, &BEAR_CUB).unwrap())
                    .unwrap()
            })
        };
        // The layers see it change.
        (power(&s), power(&cast_named(&s, P0, "Coronation")))
    };
    assert_eq!(powers(None), ([1002, 1002], [2, 103]));
    assert_eq!(powers(Some(P0)), ([13, 2], [2, 103]));
    assert_eq!(powers(Some(P1)), ([2, 103], [2, 103]));
}

/// "You can't become the monarch this turn" (101.2): the monarch stays who
/// it was.
#[test]
fn a_player_who_cant_become_the_monarch() {
    let modesty = sorcery(
        "Modesty",
        Effect::this_turn_only(StaticAbility::Cant(vec![ProposedEvent::BecomesMonarch {
            who: Who::You,
        }])),
    );
    let s = game()
        .monarch(P1)
        .card_in_hand(P0, modesty)
        .card_in_hand(P0, crown(PlayerRef::Controller))
        .build();
    let s = cast_named(&cast_named(&s, P0, "Modesty"), P0, "Coronation");
    assert_eq!(s.monarch, Some(P1));
}

/// "If you were the monarch as the turn began" (Knights of the Black Rose):
/// whoever has been it since.
#[test]
fn the_monarch_as_the_turn_began() {
    let check = sorcery(
        "Memory",
        Effect::when(
            Condition::was_the_monarch_as_turn_began(PlayerRef::Controller),
            Effect::gain_life(5),
        ),
    );
    for (began, gained) in [(P0, 5), (P1, 0)] {
        let s = game()
            .monarch(began)
            .card_in_hand(P0, crown(PlayerRef::EachOpponent))
            .card_in_hand(P0, crown(PlayerRef::Controller))
            .card_in_hand(P0, check.clone())
            .build();
        let life = s.player(P0).life;
        assert_eq!(cast_named(&s, P0, "Memory").player(P0).life, life + gained);
        let s = cast_named(&cast_named(&s, P0, "Coronation"), P0, "Coronation");
        assert_eq!(cast_named(&s, P0, "Memory").player(P0).life, life + gained);
    }
}

/// Layer 2 (rule 613.1b): "the monarch controls enchanted permanent" gives
/// control to whoever the monarch is as that changes, and to nobody new
/// while there is none.
#[test]
fn the_monarch_controls_enchanted_creature() {
    let aura = CardDefinition::aura(
        OracleId::new("test-fealty"),
        "Test Fealty",
        "{0}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::MonarchControlsAttached));
    let crown = |name: &str, who| {
        CardDefinition::sorcery(OracleId::new(format!("test-{name}")), name, "{0}")
            .spell(vec![], Effect::become_monarch(who))
    };
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(P0, aura)
        .card_in_hand(P0, crown("Mine", PlayerRef::Controller))
        .card_in_hand(P0, crown("Theirs", PlayerRef::EachOpponent))
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let play = |s: &GameState, name: &str, targets| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        resolve_top(&cast_from(s, P0, card, targets, Payment::default()).unwrap())
    };
    let controller = |s: &GameState| s.object(bears).unwrap().controller;
    let s = play(&s, "Test Fealty", vec![Target::Object(bears)]);
    assert_eq!(controller(&s), P1);
    let s = play(&s, "Mine", vec![]);
    assert_eq!(controller(&s), P0);
    let s = play(&s, "Theirs", vec![]);
    assert_eq!(controller(&s), P1);
}

/// Rules 611.2b / 726.1: "gain control of target
/// creature for as long as you're the monarch" ends as another player becomes
/// the monarch, and doesn't begin if you aren't it.
#[test]
fn for_as_long_as_a_player_is_the_monarch() {
    let borrow = CardDefinition::sorcery(OracleId::new("test-borrow"), "Borrow", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::ForAsLongAs {
            condition: ForAsLongAs::IsMonarch(PlayerRef::Controller),
            effect: Box::new(Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: true,
            }),
        },
    );
    for monarch in [P0, P1] {
        let s = game()
            .monarch(monarch)
            .battlefield(P1, &[BEAR_CUB])
            .card_in_hand(P0, borrow.clone())
            .card_in_hand(P0, crown(PlayerRef::EachOpponent))
            .build();
        let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        let card = s.find_in_hand_named(P0, "Borrow").unwrap();
        let target = vec![Target::Object(cub)];
        let s = resolve_top(&cast_from(&s, P0, card, target, Payment::from_pool()).unwrap());
        assert_eq!(s.object(cub).unwrap().controller, monarch);
        let s = cast_named(&s, P0, "Coronation");
        assert_eq!(s.object(cub).unwrap().controller, P1);
    }
}
