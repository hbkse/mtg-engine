//! Duskmourn: House of Horror Commander (DSC) black cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Ancient Cellarspawn: "Each spell you cast that's a Demon, Horror, or
/// Nightmare costs {1} less to cast", and that saving makes the second
/// ability trigger: "target opponent loses life equal to the difference."
#[test]
fn ancient_cellarspawn_discounts_a_horror_and_drains_the_difference() {
    let s = Scenario::new()
        .battlefield(P0, &[ANCIENT_CELLARSPAWN])
        .hand(P0, &[ANCIENT_CELLARSPAWN, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    // A Bear costs its whole {1}{G}.
    let bear = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(bear.player(P0).mana_pool.total(), 1);
    let s = cast(&s, P0, &ANCIENT_CELLARSPAWN, vec![], Payment::from_pool());
    assert_eq!(s.player(P0).mana_pool.total(), 1);
    let s = opponent_targets_if_asked(&s);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.stack.len(), 1, "before the spell resolves");
}

fn opponent_targets_if_asked(s: &GameState) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, vec![Target::Player(P1)])
    } else {
        s.clone()
    }
}

/// Ancient Cellarspawn: a spell paid in full, or cast by an opponent, does
/// nothing.
#[test]
fn ancient_cellarspawn_ignores_spells_paid_in_full() {
    let s = Scenario::new()
        .battlefield(P0, &[ANCIENT_CELLARSPAWN])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
    assert!(s.pending.is_none());
}

/// Ancient Cellarspawn's rulings: the ability resolves even if the spell is
/// countered, using its mana value as it last existed on the stack. A
/// 5-drop cast without paying its mana cost: 5.
#[test]
fn ancient_cellarspawn_uses_a_countered_spells_mana_value() {
    let gift = CardDefinition::sorcery(OracleId::new("test-gift"), "Test Gift", "{0}").spell(
        vec![],
        Effect::may_cast(
            Objects::Matching(
                ObjectFilter::card_in_hand()
                    .you_own()
                    .with_type(CardType::Creature),
            ),
            true,
        ),
    );
    let s = Scenario::new()
        .battlefield(P0, &[ANCIENT_CELLARSPAWN])
        .hand(P0, &[SERRA_ANGEL])
        .card_in_hand(P0, gift)
        .hand(P1, &[COUNTERSPELL])
        .mana(P1, ManaType::Blue, 2)
        .build();
    let card = s.find_in_hand_named(P0, "Test Gift").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    let s = cast_from(&s, P0, angel, vec![], free()).unwrap();
    let s = opponent_targets_if_asked(&s);
    assert_eq!(s.stack.len(), 2);
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![obj(spell)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 15);
}

/// Cramped Vents: "this Room deals 6 damage to target creature an opponent
/// controls. You gain life equal to the excess damage dealt this way."
#[test]
fn cramped_vents_gains_the_excess_damage() {
    let s = Scenario::new()
        .hand(P0, &[CRAMPED_VENTS_ACCESS_MAZE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 4)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast_room_half(
        &s,
        P0,
        &CRAMPED_VENTS_ACCESS_MAZE,
        SplitHalf::Left,
        vec![],
        Payment::from_pool(),
    ));
    let refused = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(mine)],
    };
    assert!(apply(&s, refused, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(angel)]));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).life, 22, "6 to a 4 toughness creature");
}

/// Access Maze: "Once during each of your turns, you may cast a spell from
/// your hand by paying life equal to its mana value rather than paying its
/// mana cost."
#[test]
fn access_maze_casts_one_spell_a_turn_for_life() {
    let s = Scenario::new()
        .battlefield(P0, &[CRAMPED_VENTS_ACCESS_MAZE])
        .unlocked(P0, &CRAMPED_VENTS_ACCESS_MAZE, &[SplitHalf::Right])
        .hand(P0, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let life = || Payment {
        alternative: Some(AlternativeCost::Allowed),
        ..Payment::default()
    };
    let s = resolve_top(&cast(&s, P0, &SERRA_ANGEL, vec![], life()));
    assert_eq!(s.player(P0).life, 15);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(
        try_cast(&s, P0, &GRIZZLY_BEARS, vec![], life()).is_err(),
        "once each turn"
    );
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], life());
    assert_eq!(s.player(P0).life, 13);
}

/// Access Maze: only on your turn (an instant on the opponent's), and with
/// the spell's own timing on yours.
#[test]
fn access_maze_works_only_during_your_turn() {
    let build = |active| {
        Scenario::new()
            .active_player(active)
            .battlefield(P0, &[CRAMPED_VENTS_ACCESS_MAZE])
            .unlocked(P0, &CRAMPED_VENTS_ACCESS_MAZE, &[SplitHalf::Right])
            .hand(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
            .build()
    };
    let life = || Payment {
        alternative: Some(AlternativeCost::Allowed),
        ..Payment::default()
    };
    let face = || vec![Target::Player(P1)];
    let s = act(&build(P1), GameAction::pass(P1));
    assert!(try_cast(&s, P0, &LIGHTNING_BOLT, face(), life()).is_err());
    let s = cast(&build(P0), P0, &LIGHTNING_BOLT, face(), life());
    assert_eq!(s.player(P0).life, 19);
}

/// Access Maze's ruling: additional costs are still paid (a kicker with its
/// mana); and of a Room card, the mana value is that of the half cast. Life
/// you don't have can't be paid (118.3b), nor does it need any mana.
#[test]
fn access_maze_pays_for_the_spell_as_cast() {
    let build = |life| {
        Scenario::new()
            .life(P0, life)
            .battlefield(P0, &[CRAMPED_VENTS_ACCESS_MAZE])
            .unlocked(P0, &CRAMPED_VENTS_ACCESS_MAZE, &[SplitHalf::Right])
            .hand(P0, &[BOTTOMLESS_POOL_LOCKER_ROOM, KROSAN_DRUID])
            .mana(P0, ManaType::Green, 5)
            .build()
    };
    let life = |additional| Payment {
        alternative: Some(AlternativeCost::Allowed),
        additional,
        ..Payment::from_pool()
    };
    let half = |s: &GameState, half| {
        let card = s.find_in_hand(P0, &BOTTOMLESS_POOL_LOCKER_ROOM).unwrap();
        let cast = GameAction::cast(P0, card).half(half).payment(life(vec![]));
        apply(s, cast.build(), &ApplyFlags::NONE)
    };
    let s = build(20);
    assert_eq!(half(&s, SplitHalf::Left).unwrap().player(P0).life, 19);
    let locker = half(&s, SplitHalf::Right).unwrap();
    assert_eq!(locker.player(P0).life, 15);
    assert_eq!(locker.player(P0).mana_pool.total(), 5);
    assert!(half(&build(4), SplitHalf::Right).is_err());

    // Krosan Druid {2}{G}, kicker {4}{G}: 3 life and five mana, 10 life gained.
    let druid = life(vec![AdditionalCost::Kicker { times: 1 }]);
    let s = cast(&s, P0, &KROSAN_DRUID, vec![], druid);
    assert_eq!(s.player(P0).life, 17);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    assert_eq!(resolve_stack(&s).player(P0).life, 27);
}

/// Deluge of Doom: "All creatures get -X/-X until end of turn, where X is
/// the number of card types among cards in your graveyard." Creature and
/// land: 2 (the Deluge itself isn't there yet).
#[test]
fn deluge_of_doom_counts_card_types() {
    let s = Scenario::new()
        .hand(P0, &[DELUGE_OF_DOOM])
        .graveyard(P0, &[GRIZZLY_BEARS, FOREST, ISLAND])
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = play(&s, P0, &DELUGE_OF_DOOM, vec![]);
    assert_eq!(pt(&s, bf(&s, P0, &SERRA_ANGEL)), (2, 2));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Into the Pit: "You may cast spells from the top of your library by
/// sacrificing a nonland permanent in addition to paying their other costs."
#[test]
fn into_the_pit_casts_from_the_top_for_a_sacrifice() {
    let s = Scenario::new()
        .battlefield(P0, &[INTO_THE_PIT, ORNITHOPTER, FOREST])
        .library(P0, &[GRIZZLY_BEARS, SWAMP])
        .mana(P0, ManaType::Green, 2)
        .build();
    let top = s.player(P0).library[0];
    assert!(s.visible_to(top, P0) && !s.visible_to(top, P1));
    assert!(
        cast_from(&s, P0, top, vec![], Payment::from_pool()).is_err(),
        "the sacrifice is required"
    );
    let forest = bf(&s, P0, &FOREST);
    assert!(cast_from(&s, P0, top, vec![], sacrificing(forest)).is_err());
    let thopter = bf(&s, P0, &ORNITHOPTER);
    let s = cast_from(&s, P0, top, vec![], sacrificing(thopter)).unwrap();
    assert!(s.find_in_graveyard(P0, &ORNITHOPTER).is_some());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    // The land now on top can't be played.
    let swamp = s.player(P0).library[0];
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, swamp).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Metamorphosis Fanatic: "return up to one target creature card from your
/// graveyard to the battlefield with a lifelink counter on it."
#[test]
fn metamorphosis_fanatic_returns_a_creature_with_lifelink() {
    let s = Scenario::new()
        .hand(P0, &[METAMORPHOSIS_FANATIC])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = play(&s, P0, &METAMORPHOSIS_FANATIC, vec![]);
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(none.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let card = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(card)]));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let lifelink = CounterKind::Named("lifelink".into());
    assert_eq!(s.object(bears).unwrap().counter(&lifelink), 1);
    assert!(s.has_keyword(bears, Keyword::Lifelink));
}

/// Metamorphosis Fanatic: "Miracle {1}{B}", on an opponent's turn too, and
/// ignoring a creature's timing.
#[test]
fn metamorphosis_fanatic_has_miracle_on_any_turn() {
    let draw = CardDefinition::instant(OracleId::new("test-draw"), "Test Draw", "{0}")
        .spell(vec![], Effect::draw(1));
    let s = Scenario::new()
        .active_player(P1)
        .card_in_hand(P0, draw)
        .library(P0, &[METAMORPHOSIS_FANATIC])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let card = s.find_in_hand_named(P0, "Test Draw").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert!(matches!(s.pending, Some(Decision::Miracle { .. })));
    let s = resolve_top(&option(&s, P0, 1));
    let fanatic = s.find_in_hand(P0, &METAMORPHOSIS_FANATIC).unwrap();
    let pay = Payment {
        alternative: Some(AlternativeCost::Miracle),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, fanatic, vec![], pay).unwrap());
    assert!(s.find_on_battlefield(P0, &METAMORPHOSIS_FANATIC).is_some());
}

/// Persistent Constrictor: "At the beginning of each opponent's upkeep, they
/// lose 1 life and you put a -1/-1 counter on up to one target creature they
/// control."
#[test]
fn persistent_constrictor_drains_and_shrinks_each_opponents_upkeep() {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[PERSISTENT_CONSTRICTOR])
            .battlefield(P1, &[SERRA_ANGEL]),
        P1,
    );
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!(none.player(P1).life, 19);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(angel)]));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(pt(&s, angel), (3, 3));
    let mine = at_upkeep_of(
        Scenario::new().battlefield(P0, &[PERSISTENT_CONSTRICTOR]),
        P0,
    );
    assert!(mine.stack.is_empty(), "not on your upkeep");
}

/// Its ruling: with the target gone, nothing happens, no life lost.
#[test]
fn persistent_constrictor_does_nothing_without_its_target() {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[PERSISTENT_CONSTRICTOR, SWAMP, SWAMP, SWAMP])
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[MURDER]),
        P1,
    );
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = choose_targets(&s, P0, vec![obj(angel)]);
    let s = act(&s, GameAction::pass(P1));
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = cast(&s, P0, &MURDER, vec![obj(angel)], Payment::tap(&swamps));
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 20);
}

/// Persistent Constrictor: persist brings it back once with a -1/-1
/// counter.
#[test]
fn persistent_constrictor_persists_once() {
    let s = Scenario::new()
        .battlefield(P0, &[PERSISTENT_CONSTRICTOR])
        .hand(P0, &[MURDER, MURDER])
        .mana(P0, ManaType::Black, 6)
        .build();
    let first = bf(&s, P0, &PERSISTENT_CONSTRICTOR);
    let s = resolve_stack(&play(&s, P0, &MURDER, vec![obj(first)]));
    let again = bf(&s, P0, &PERSISTENT_CONSTRICTOR);
    assert_eq!(pt(&s, again), (4, 2));
    let s = resolve_stack(&play(&s, P0, &MURDER, vec![obj(again)]));
    assert!(s.find_in_graveyard(P0, &PERSISTENT_CONSTRICTOR).is_some());
}

/// Polluted Cistern: "each opponent loses 1 life for each card type among
/// those cards": the Dim Oubliette's mill of an artifact creature, a land
/// and a creature is one event with three types. Then "return a creature
/// card from your graveyard to the battlefield".
#[test]
fn polluted_cistern_counts_the_types_dim_oubliette_mills() {
    let s = Scenario::new()
        .battlefield(P0, &[POLLUTED_CISTERN_DIM_OUBLIETTE])
        .unlocked(P0, &POLLUTED_CISTERN_DIM_OUBLIETTE, &[SplitHalf::Left])
        .library(P0, &[ORNITHOPTER, FOREST, GRIZZLY_BEARS, LIGHTNING_BOLT])
        .graveyard(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 5)
        .build();
    let room = bf(&s, P0, &POLLUTED_CISTERN_DIM_OUBLIETTE);
    let s = unlock_door(&s, P0, room, SplitHalf::Right);
    let s = resolve_top(&s);
    // Any creature card in the graveyard, not only a milled one.
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.stack.len(), 1, "one trigger for the three cards");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17, "artifact, creature, land");
}

/// Dim Oubliette: the return is mandatory, but with no creature card nothing
/// returns.
#[test]
fn dim_oubliette_with_no_creature_card_returns_nothing() {
    let s = Scenario::new()
        .hand(P0, &[POLLUTED_CISTERN_DIM_OUBLIETTE])
        .library(P0, &[SOL_RING, FOREST, LIGHTNING_BOLT, SWAMP])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_stack(&cast_room_half(
        &s,
        P0,
        &POLLUTED_CISTERN_DIM_OUBLIETTE,
        SplitHalf::Right,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert_eq!(s.player(P1).life, 20, "the Cistern is locked");
}

/// Sadistic Shell Game: "Starting with the next opponent in turn order, each
/// player chooses a creature you don't control. Destroy the chosen
/// creatures."
#[test]
fn sadistic_shell_game_asks_the_opponent_first_then_you() {
    let s = Scenario::new()
        .hand(P0, &[SADISTIC_SHELL_GAME])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL, MEMNITE])
        .mana(P0, ManaType::Black, 5)
        .build();
    let mine = bf(&s, P0, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = play(&s, P0, &SADISTIC_SHELL_GAME, vec![]);
    let yours = GameAction::ChooseObjects {
        player: P1,
        objects: vec![mine],
    };
    assert!(apply(&s, yours, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P1, vec![bears]);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    // Choosing the same creature again destroys only that one.
    let same = choose(&s, P0, vec![bears]);
    assert_eq!(same.player(P1).graveyard.len(), 1);
    let s = choose(&s, P0, vec![angel]);
    assert_eq!(s.player(P1).graveyard.len(), 2);
    assert!(s.find_on_battlefield(P1, &MEMNITE).is_some());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

/// Suspended Sentence: "Destroy target creature an opponent controls. That
/// player loses 3 life. Exile Suspended Sentence with three time counters on
/// it."
#[test]
fn suspended_sentence_destroys_and_suspends_itself() {
    let s = Scenario::new()
        .hand(P0, &[SUSPENDED_SENTENCE])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 4)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = play(&s, P0, &SUSPENDED_SENTENCE, vec![obj(angel)]);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P1).life, 17);
    let card = exiled(&s, &SUSPENDED_SENTENCE);
    assert_eq!(s.object(card).unwrap().counter(&CounterKind::time()), 3);
}

/// Suspended Sentence: "Suspend 3—{1}{B}"; when the last counter is removed
/// it's cast free and exiles itself with three more.
#[test]
fn suspended_sentence_comes_back_from_suspend() {
    let s = Scenario::new()
        .hand(P0, &[SUSPENDED_SENTENCE])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Black, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let card = s.find_in_hand(P0, &SUSPENDED_SENTENCE).unwrap();
    let mut s = act(
        &s,
        GameAction::suspend(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    for _ in 0..3 {
        let turn = s.turn.number;
        s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.number > turn && !s.stack.is_empty()
        });
        s = resolve_top(&s);
    }
    let s = resolve_top(&s);
    let card = exiled(&s, &SUSPENDED_SENTENCE);
    let s = cast_from(&s, P0, card, vec![obj(angel)], free()).unwrap();
    assert_eq!(s.turn.number, 7);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    let card = exiled(&s, &SUSPENDED_SENTENCE);
    assert_eq!(s.object(card).unwrap().counter(&CounterKind::time()), 3);
}

/// Demonic Covenant: "whenever one or more Demons you control attack a
/// player, you draw a card and lose 1 life": once for two Demons, never for
/// another creature.
#[test]
fn demonic_covenant_draws_once_for_attacking_demons() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DEMONIC_COVENANT, DESECRATION_DEMON, HILL_GIANT])
        .battlefield(P0, &[ABYSSAL_PERSECUTOR])
        .unknown_library(P0, 5)
        .build();
    let demon = bf(&s, P0, &DESECRATION_DEMON);
    let persecutor = bf(&s, P0, &ABYSSAL_PERSECUTOR);
    let giant = bf(&s, P0, &HILL_GIANT);
    let both = attack(&s, P0, &[demon, persecutor, giant], P1);
    assert_eq!(both.stack.len(), 1);
    let both = resolve_top(&both);
    assert_eq!((both.player(P0).hand.len(), both.player(P0).life), (1, 19));
    assert!(attack(&s, P0, &[giant], P1).stack.is_empty());
}

/// Demonic Covenant: "create a 5/5 black Demon creature token with flying,
/// then mill two cards. If two cards that share all their card types were
/// milled this way, sacrifice this enchantment": the same combination
/// exactly, supertypes and subtypes not counted, wherever they went.
#[test]
fn demonic_covenant_stays_unless_the_milled_cards_have_the_same_types() {
    let after = |milled: &[OracleId], theirs: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::PostcombatMain)
            .battlefield(P0, &[DEMONIC_COVENANT])
            .battlefield(P1, theirs)
            .library(P0, milled)
            .build();
        let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
        assert!(s.player(P0).library.is_empty());
        let token = s.permanents().find(|o| o.card.is_token).unwrap().id;
        assert_eq!(pt(&s, token), (5, 5));
        assert!(s.has_keyword(token, Keyword::Flying));
        s.find_on_battlefield(P0, &DEMONIC_COVENANT).is_some()
    };
    assert!(
        after(&[GRIZZLY_BEARS, ORNITHOPTER], &[]),
        "creature in both"
    );
    assert!(after(&[SOL_RING, ORNITHOPTER], &[]), "artifact in both");
    assert!(after(&[GRIZZLY_BEARS, FOREST], &[]));
    assert!(!after(&[GRIZZLY_BEARS, SERRA_ANGEL], &[]));
    assert!(!after(&[ORNITHOPTER, ORNITHOPTER], &[]));
    assert!(
        !after(&[FOREST, DARK_DEPTHS], &[]),
        "a basic and a legendary"
    );
    assert!(!after(&[SHOCK, LIGHTNING_BOLT], &[REST_IN_PEACE]), "exiled");
}
