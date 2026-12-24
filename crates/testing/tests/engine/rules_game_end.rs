//! Winning and losing (rule 104) by effects, and draws replaced by an
//! effect (rule 121.6): Laboratory Maniac, Demonic Pact, and "you can't
//! lose the game and your opponents can't win the game".

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn quick_study_with_maniac(library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[LABORATORY_MANIAC, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[QUICK_STUDY])
        .library(P0, library)
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = cast(&s, P0, &QUICK_STUDY, vec![], Payment::tap(&islands));
    resolve_top(&s)
}

#[test]
fn laboratory_maniac_wins_when_a_draw_from_an_empty_library_is_replaced() {
    // Rules 121.6a / 121.6b / 104.2b: "draw two cards" with one card left:
    // the first draw happens, the second is replaced as it would happen,
    // and the effect says its controller wins.
    let s = quick_study_with_maniac(&[FOREST]);

    assert_eq!(s.status, GameStatus::Finished { winner: Some(P0) });
    assert_eq!(s.player(P0).status, PlayerStatus::Won);
    assert_eq!(s.player(P1).status, PlayerStatus::Lost);
    assert_eq!(s.player(P0).hand.len(), 1, "the first card was drawn");
    assert!(
        !s.player(P0).drew_from_empty_library,
        "the replaced draw never happened"
    );
}

#[test]
fn laboratory_maniac_does_nothing_while_the_library_has_cards() {
    let s = quick_study_with_maniac(&[FOREST, FOREST]);

    assert_eq!(s.status, GameStatus::InProgress);
    assert_eq!(s.player(P0).hand.len(), 2);
}

#[test]
fn an_opponent_who_cant_lose_stops_the_win() {
    // "Your opponents can't win the game": the draw is still replaced, so
    // nobody draws from the empty library, but nobody loses either.
    let s = Scenario::new()
        .battlefield(P0, &[LABORATORY_MANIAC, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[HERALD_OF_ETERNAL_DAWN])
        .hand(P0, &[QUICK_STUDY])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = cast(&s, P0, &QUICK_STUDY, vec![], Payment::tap(&islands));

    let s = resolve_top(&s);

    assert_eq!(s.status, GameStatus::InProgress);
    assert!(s.player(P0).in_game() && s.player(P1).in_game());
    assert!(s.player(P0).hand.is_empty());
}

#[test]
fn an_effect_that_says_you_lose_doesnt_beat_you_cant_lose() {
    // Rule 104.3e with rule 101.1: Demonic Pact's last mode says its
    // controller loses, but "you can't lose the game" is the card's text
    // overriding that.
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[DEMONIC_PACT, HERALD_OF_ETERNAL_DAWN])
        .library(P0, &[FOREST])
        .build();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerMode { .. }))
    });
    let s = option(&s, P0, 3);

    let s = resolve_top(&s);

    assert_eq!(s.status, GameStatus::InProgress);
    assert!(s.player(P0).in_game());
}

#[test]
fn an_effect_that_says_you_lose_ends_the_game() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[DEMONIC_PACT])
        .library(P0, &[FOREST])
        .build();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerMode { .. }))
    });
    let s = option(&s, P0, 3);

    let s = resolve_top(&s);

    assert_eq!(s.status, GameStatus::Finished { winner: Some(P1) });
}

#[test]
fn an_effect_can_make_the_game_a_draw() {
    // Rule 104.4c: Divine Intervention's last counter comes off.
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[DIVINE_INTERVENTION])
        .counters(
            P0,
            &DIVINE_INTERVENTION,
            CounterKind::Named("intervention".into()),
            1,
        )
        .library(P0, &[FOREST])
        .build();

    let s = advance_until(&s, |s| s.is_finished() || s.turn.step == Step::Draw);

    assert_eq!(s.status, GameStatus::Finished { winner: None });
}

#[test]
fn divine_intervention_counts_down_each_upkeep() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[DIVINE_INTERVENTION])
        .counters(
            P0,
            &DIVINE_INTERVENTION,
            CounterKind::Named("intervention".into()),
            2,
        )
        .library(P0, &[FOREST])
        .build();

    let s = advance_until(&s, |s| s.turn.step == Step::Draw);

    let di = s.find_on_battlefield(P0, &DIVINE_INTERVENTION).unwrap();
    assert_eq!(
        s.object(di)
            .unwrap()
            .counter(&CounterKind::Named("intervention".into())),
        1
    );
    assert_eq!(s.status, GameStatus::InProgress);
}

/// Rules 614.1c / 101.1 / 704.5a: Lich: as it enters its controller loses
/// life equal to their life total (an action as it enters, before it's
/// on the battlefield), and "you don't lose the game for having 0 or less
/// life" keeps them in the game; an effect saying they lose still ends it
/// (only 704.5a is excepted): losing Lich loses the game.
#[test]
fn no_loss_for_zero_life_excepts_only_the_life_state_based_action() {
    let s = Scenario::new()
        .hand(P0, &[LICH])
        .hand(P1, &[DISENCHANT])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[PLAINS, PLAINS])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = resolve_top(&cast(&s, P0, &LICH, vec![], Payment::tap(&swamps)));
    assert_eq!(s.player(P0).life, 0);
    let lich = s.find_on_battlefield(P0, &LICH).unwrap();
    assert_eq!(s.status, GameStatus::InProgress);
    assert!(s.player(P0).in_game());
    let s = act(&s, GameAction::pass(P0));
    let plains = s.find_all_on_battlefield(P1, &PLAINS);
    let s = cast(
        &s,
        P1,
        &DISENCHANT,
        vec![Target::Object(lich)],
        Payment::tap(&plains),
    );
    let s = resolve_top(&resolve_top(&s));
    assert!(!s.player(P0).in_game(), "{:?}", s.status);
}

/// "If you would lose the game, instead exile this creature and your life
/// total becomes your starting life total" (Exquisite Archangel's shape).
fn archangel(name: &str) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{0}",
        &[],
        5,
        5,
    )
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::LoseGame { who: Who::You },
        instead: Instead::Effect(Box::new(Effect::Sequence(vec![
            Effect::exile(Objects::This),
            Effect::SetLifeTotal {
                player: PlayerRef::Controller,
                amount: Amount::StartingLife,
            },
        ]))),
    }))
}

fn spell(name: &str, effect: Effect) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new(format!("test-{name}")), name, "{0}")
        .spell(vec![], effect)
}

fn cast_spell(s: &GameState, name: &str) -> GameState {
    let card = s.find_in_hand_named(P0, name).unwrap();
    resolve_top(&cast_from(s, P0, card, vec![], Payment::default()).unwrap())
}

/// Rules 614.1a / 104.3b / 704.5a: losing the game for 0 or less life is
/// an event a replacement effect can replace: the player stays in the game,
/// the creature is exiled and their life total becomes 20; with two such
/// creatures only one applies (614.5).
#[test]
fn rule_614_1a_losing_the_game_for_0_life_can_be_replaced() {
    let drain = spell(
        "Drain",
        Effect::LoseLife {
            player: PlayerRef::Controller,
            amount: Amount::Fixed(5),
        },
    );
    let s = Scenario::new()
        .permanent(P0, archangel("Archangel"))
        .permanent(P0, archangel("Seraph"))
        .card_in_hand(P0, drain)
        .life(P0, 3)
        .build();
    let s = cast_spell(&s, "Drain");
    assert!(s.player(P0).in_game());
    assert_eq!(s.status, GameStatus::InProgress);
    assert_eq!(s.player(P0).life, 20);
    let left = ["Archangel", "Seraph"]
        .iter()
        .filter(|n| s.find_on_battlefield_named(P0, n).is_some())
        .count();
    assert_eq!(left, 1, "one replacement applied");
}

/// Rules 614.1a / 104.3c / 104.3d / 104.3e: drawing from an empty library,
/// ten poison counters and "you lose the game" are replaced too; ten
/// poison counters stay, so with the creature gone the player then loses
/// (704.5c).
#[test]
fn rule_614_1a_every_way_of_losing_is_replaced() {
    let doom = spell(
        "Doom",
        Effect::LoseGame {
            player: PlayerRef::Controller,
        },
    );
    let s = Scenario::new()
        .permanent(P0, archangel("Archangel"))
        .card_in_hand(P0, doom)
        .build();
    let s = cast_spell(&s, "Doom");
    assert!(s.player(P0).in_game());
    assert!(s.find_on_battlefield_named(P0, "Archangel").is_none());

    let study = spell(
        "Study",
        Effect::DrawCards {
            player: PlayerRef::Controller,
            count: Amount::Fixed(1),
        },
    );
    let s = Scenario::new()
        .permanent(P0, archangel("Archangel"))
        .card_in_hand(P0, study)
        .build();
    let s = cast_spell(&s, "Study");
    assert!(s.player(P0).in_game(), "the empty-library draw is replaced");
    assert!(s.find_on_battlefield_named(P0, "Archangel").is_none());

    let poison = spell("Poison", Effect::poison_counters(PlayerRef::Controller, 10));
    let s = Scenario::new()
        .permanent(P0, archangel("Archangel"))
        .card_in_hand(P0, poison)
        .build();
    let s = cast_spell(&s, "Poison");
    assert!(!s.player(P0).in_game(), "the poison counters stay");
}

/// Rules 101.1 / 104.2b: "you can't lose the game" means there's no loss
/// to replace, and an opponent's "you win the game" isn't the player
/// losing (Exquisite Archangel's rulings).
#[test]
fn rule_104_2b_an_opponent_winning_isnt_replaced() {
    let triumph = spell(
        "Triumph",
        Effect::WinGame {
            player: PlayerRef::EachOpponent,
        },
    );
    let s = Scenario::new()
        .permanent(P0, archangel("Archangel"))
        .card_in_hand(P0, triumph)
        .build();
    let s = cast_spell(&s, "Triumph");
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P1) });

    let undying = CardDefinition::enchantment(OracleId::new("test-undying"), "Undying", "{0}")
        .with_ability(Ability::Static(StaticAbility::cant_lose(Who::You)));
    let drain = spell(
        "Drain",
        Effect::LoseLife {
            player: PlayerRef::Controller,
            amount: Amount::Fixed(5),
        },
    );
    let s = Scenario::new()
        .permanent(P0, archangel("Archangel"))
        .permanent(P0, undying)
        .card_in_hand(P0, drain)
        .life(P0, 3)
        .build();
    let s = cast_spell(&s, "Drain");
    assert!(s.player(P0).in_game());
    assert!(
        s.find_on_battlefield_named(P0, "Archangel").is_some(),
        "nothing to replace"
    );
    assert_eq!(s.player(P0).life, -2);
}

/// Rules 104.3 / 603.2: "Whenever a player loses the game" triggers when a
/// player loses, here by the state-based action for 0 life (704.5a); in a
/// two-player game it never resolves, as the game is over.
#[test]
fn rule_104_3_whenever_a_player_loses_the_game() {
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Watcher", "{B}")
        .with_ability(
            Ability::triggered(
                Trigger::On(EventFilter::new(EventKind::PlayerLost)),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever a player loses the game, you gain 1 life."),
        );
    let s = Scenario::new()
        .permanent(P0, watcher)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .life(P1, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.is_finished());
    assert!(
        s.history
            .this_turn
            .contains(&GameEvent::PlayerLost { player: P1 })
    );
    assert_eq!(s.pending_triggers.len(), 1, "it triggered");
}

/// Rules 101.1 / 104.2b / 104.3e / 704.5a: "you can't win the game and
/// your opponents can't lose the game": an opponent at 0 life stays in the
/// game, an effect saying its controller wins or an opponent loses does
/// nothing; once it's gone, the opponent loses as a state-based action
/// (Abyssal Persecutor's rulings).
#[test]
fn rule_104_2b_you_cant_win_and_your_opponents_cant_lose() {
    let persecutor =
        CardDefinition::enchantment(OracleId::new("test-persecutor"), "Persecutor", "{0}")
            .with_ability(Ability::Static(StaticAbility::cant_win(Who::You)))
            .with_ability(Ability::Static(StaticAbility::cant_lose(Who::Opponent)));
    let drain = spell(
        "Drain",
        Effect::LoseLife {
            player: PlayerRef::EachOpponent,
            amount: Amount::Fixed(5),
        },
    );
    let triumph = spell(
        "Triumph",
        Effect::WinGame {
            player: PlayerRef::Controller,
        },
    );
    let s = Scenario::new()
        .permanent(P0, persecutor)
        .card_in_hand(P0, drain)
        .card_in_hand(P0, triumph)
        .card_in_hand(
            P0,
            CardDefinition::sorcery(OracleId::new("test-disenchant"), "Disenchant", "{0}").spell(
                vec![TargetSpec::object(ObjectFilter::permanent())],
                Effect::Destroy(Objects::Target(0)),
            ),
        )
        .life(P1, 3)
        .build();
    let s = cast_spell(&s, "Drain");
    assert_eq!(s.player(P1).life, -2);
    assert!(s.player(P1).in_game());
    let s = cast_spell(&s, "Triumph");
    assert_eq!(s.status, GameStatus::InProgress);
    assert!(s.player(P1).in_game());
    // Once it's gone, the state-based action applies.
    let persecutor = s.find_on_battlefield_named(P0, "Persecutor").unwrap();
    let card = s.find_in_hand_named(P0, "Disenchant").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(persecutor)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P0) });
}

/// Rules 614.1a / 611.2a: "the next time you would lose the game this turn,
/// instead ..." replaces one loss, then the effect has ended; one not used
/// ends with the turn.
#[test]
fn rule_614_1a_the_next_loss_this_turn_is_replaced_once() {
    let reversal = spell(
        "Reversal",
        Effect::this_turn_only(StaticAbility::Replace {
            event: ProposedEvent::LoseGame { who: Who::You },
            instead: Instead::NextTimeOnly(Box::new(Instead::Effect(Box::new(
                Effect::SetLifeTotal {
                    player: PlayerRef::Controller,
                    amount: Amount::Fixed(1),
                },
            )))),
        }),
    );
    let drain = |name: &str| {
        spell(
            name,
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(5),
            },
        )
    };
    let s = Scenario::new()
        .card_in_hand(P0, reversal)
        .card_in_hand(P0, drain("Drain"))
        .card_in_hand(P0, drain("Second Drain"))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .life(P0, 3)
        .build();
    let reversed = cast_spell(&s, "Reversal");
    let s = cast_spell(&reversed, "Drain");
    assert!(s.player(P0).in_game());
    assert_eq!(s.player(P0).life, 1);
    let s = cast_spell(&s, "Second Drain");
    assert!(!s.player(P0).in_game(), "only the next time");
    let later = advance_until(&reversed, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let s = cast_spell(&later, "Drain");
    assert!(!s.player(P0).in_game(), "only this turn");
}
