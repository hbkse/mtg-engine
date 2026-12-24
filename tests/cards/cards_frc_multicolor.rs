//! Behaviour tests for the multicolor Reality Fracture Commander (FRC) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Nissa, Leyline Tamer: "Whenever a land you control enters, draw a card.
/// Then if this is the first time this ability has resolved this turn,
/// reveal cards from the top of your library until you reveal a creature
/// card. Put that card onto the battlefield and the rest on the bottom of
/// your library in a random order."
#[test]
fn nissa_finds_a_creature_with_the_first_land() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[FOREST, RAMPANT_GROWTH])
        .battlefield(P0, &[NISSA_LEYLINE_TAMER])
        .library(P0, &[OPT, ISLAND, SERRA_ANGEL, HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let s = resolve_top(&play_land(&s, P0, &FOREST));
    assert!(s.find_in_hand(P0, &OPT).is_some());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    let island = find_in_library(&s, P0, &ISLAND);
    assert_eq!(s.player(P0).library.last().copied(), island);
    let s = resolve_top(&cast(&s, P0, &RAMPANT_GROWTH, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![island.unwrap()]);
    let hand = s.player(P0).hand.len();
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    assert_eq!(s.creatures_controlled_by(P0).len(), 2, "only a card");
}

/// Niv-Mizzet, Ghost Counsel: "Whenever you gain life, you may pay that much
/// life. If you do, draw that many cards"; "{T}: Each opponent loses 1 life
/// and you gain 1 life."
#[test]
fn niv_mizzet_trades_the_life_you_gain_for_cards() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[HEALING_SALVE])
        .battlefield(P0, &[NIV_MIZZET_GHOST_COUNSEL])
        .unknown_library(P0, 5)
        .build();
    let niv = bf(&s, P0, &NIV_MIZZET_GHOST_COUNSEL);
    let salve = resolve_stack(&cast_mode(
        &s,
        P0,
        &HEALING_SALVE,
        vec![Target::Player(P0)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(salve.player(P0).life, 23);
    let paid = pay(&salve, P0, Some(Payment::default()));
    assert_eq!((paid.player(P0).life, paid.player(P0).hand.len()), (20, 3));
    let kept = pay(&salve, P0, None);
    assert_eq!((kept.player(P0).life, kept.player(P0).hand.len()), (23, 0));

    let i = ability_index(&s, niv, "Each opponent loses");
    let s = resolve_stack(&activate(&s, P0, niv, i, vec![], Payment::default()).unwrap());
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
    let s = pay(&s, P0, Some(Payment::default()));
    assert_eq!((s.player(P0).life, s.player(P0).hand.len()), (20, 2));
}

/// The Ur-Sphinx: "Eminence — [...] other Sphinx spells you cast cost {1}
/// less to cast."
#[test]
fn the_ur_sphinx_makes_other_sphinxes_cheaper() {
    let castable = |blue: u32, bolts: bool, player: PlayerId| {
        let card = if bolts {
            HILL_GIANT
        } else {
            SPHINX_OF_JWAR_ISLE
        };
        let s = Scenario::new()
            .active_player(player)
            .battlefield(P0, &[THE_UR_SPHINX])
            .hand(player, std::slice::from_ref(&card))
            .mana(player, ManaType::Blue, blue)
            .mana(player, ManaType::Red, u32::from(bolts))
            .build();
        try_cast(&s, player, &card, vec![], Payment::from_pool()).is_ok()
    };
    assert!(castable(5, false, P0), "{{4}}{{U}}{{U}} for five");
    assert!(!castable(4, false, P0));
    assert!(!castable(5, false, P1), "yours only");
    assert!(!castable(2, true, P0), "Sphinxes only");
}

fn ur_sphinx_attack(with: &[OracleId], yours: &[OracleId], theirs: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[THE_UR_SPHINX, SPHINX_OF_JWAR_ISLE, WAR_MAMMOTH])
        .library(P0, yours)
        .library(P1, theirs)
        .build();
    let attackers: Vec<ObjectId> = with.iter().map(|c| bf(&s, P0, c)).collect();
    attack(&s, P0, &attackers, P1)
}

fn free_from_graveyard(s: &GameState, owner: PlayerId, card: &OracleId) -> Option<GameState> {
    let card = s.find_in_graveyard(owner, card).unwrap();
    cast_from(s, P0, card, vec![], free()).ok()
}

/// The Ur-Sphinx: "Whenever one or more Sphinxes you control attack, each
/// player mills that many cards. For each player, you may cast a card that
/// player milled this way without paying its mana cost."
#[test]
fn the_ur_sphinx_casts_one_card_from_each_players_mill() {
    let yours = [GRIZZLY_BEARS, SERRA_ANGEL, OPT];
    let theirs = [HILL_GIANT, CRAW_WURM, OPT];
    let s = ur_sphinx_attack(&[THE_UR_SPHINX, SPHINX_OF_JWAR_ISLE], &yours, &theirs);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).graveyard.len(), 2, "two Sphinxes");
    assert_eq!(s.player(P1).graveyard.len(), 2);
    // Either player's first, but only one of each.
    for (first, second) in [(P0, P1), (P1, P0)] {
        let pick = |p| if p == P0 { GRIZZLY_BEARS } else { HILL_GIANT };
        let other = |p| if p == P0 { SERRA_ANGEL } else { CRAW_WURM };
        let s = free_from_graveyard(&s, first, &pick(first)).unwrap();
        assert!(free_from_graveyard(&s, first, &other(first)).is_none());
        let s = free_from_graveyard(&s, second, &pick(second)).unwrap();
        assert!(s.pending.is_none());
        let s = resolve_stack(&s);
        assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
        assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
        assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    }
    // Only one Sphinx among the attackers: one card each.
    let s = ur_sphinx_attack(&[SPHINX_OF_JWAR_ISLE, WAR_MAMMOTH], &yours, &theirs);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    // No Sphinx, no trigger; and lands can't be cast.
    let s = ur_sphinx_attack(&[WAR_MAMMOTH], &yours, &theirs);
    assert!(s.stack.is_empty());
    let s = ur_sphinx_attack(&[THE_UR_SPHINX], &[FOREST], &[ISLAND]);
    assert!(resolve_top(&s).pending.is_none());
}

/// The Ur-Sphinx: "in the command zone or on the battlefield".
#[test]
fn the_ur_sphinx_makes_sphinxes_cheaper_from_the_command_zone() {
    let position = || {
        Scenario::new()
            .hand(P0, &[SPHINX_OF_JWAR_ISLE])
            .mana(P0, ManaType::Blue, 5)
    };
    let castable = |s: Scenario| {
        try_cast(
            &s.build(),
            P0,
            &SPHINX_OF_JWAR_ISLE,
            vec![],
            Payment::from_pool(),
        )
        .is_ok()
    };
    assert!(castable(position().command_zone(P0, &[THE_UR_SPHINX])));
    assert!(!castable(position().command_zone(P1, &[THE_UR_SPHINX])));
    assert!(!castable(position().graveyard(P0, &[THE_UR_SPHINX])));
}

/// The Ur-Sphinx: both casts may be declined.
#[test]
fn the_ur_sphinx_may_cast_nothing() {
    let s = ur_sphinx_attack(&[THE_UR_SPHINX], &[GRIZZLY_BEARS], &[HILL_GIANT]);
    let s = option(&resolve_top(&s), P0, 0);
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// Jace, Multiverse Architect: "at the beginning of combat on each
/// opponent's turn, they may pay {2}. If they don't, creatures they control
/// can't attack Jaces you control this turn": every Jace, but nothing else.
#[test]
fn jace_multiverse_architect_taxes_attacks_on_jaces() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[JACE_MULTIVERSE_ARCHITECT, JACE_BELEREN, GIDEON_JURA])
        .battlefield(P1, &[HILL_GIANT, FOREST, FOREST])
        .build();
    let [architect, beleren, gideon] =
        [&JACE_MULTIVERSE_ARCHITECT, &JACE_BELEREN, &GIDEON_JURA].map(|id| bf(&s, P0, id));
    let giant = bf(&s, P1, &HILL_GIANT);
    let forests: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.oracle_id == Some(FOREST))
        .map(|o| o.id)
        .collect();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let may_attack = |s: &GameState| {
        assert_state_readable("Jace's restriction", s);
        let options = queries::attack_options(&to_declare_attackers(s), P1);
        let giant = options.into_iter().find(|o| o.attacker == giant);
        giant.unwrap().targets
    };
    let walker = AttackTarget::Planeswalker;
    let player = AttackTarget::Player(P0);
    let paid = pay(&s, P1, Some(Payment::tap(&forests)));
    assert_eq!(
        may_attack(&paid),
        vec![player, walker(architect), walker(beleren), walker(gideon)]
    );
    let unpaid = pay(&s, P1, None);
    assert_eq!(may_attack(&unpaid), vec![player, walker(gideon)]);
    let words = serde_json::to_string(&queries::effects_view(&unpaid, None)).unwrap();
    assert!(words.contains("can't attack Jaces"), "{words}");
}

/// Jace, Multiverse Architect: nothing happens on your own turn.
#[test]
fn jace_multiverse_architect_asks_only_on_an_opponents_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[JACE_MULTIVERSE_ARCHITECT, HILL_GIANT])
        .build();
    let s = to_declare_attackers(&s);
    assert!(s.stack.is_empty());
}

/// Jace, Multiverse Architect: "+1: Draw two cards, then put a card from
/// your hand on the bottom of your library."
#[test]
fn jace_multiverse_architect_draws_two_and_bottoms_one() {
    let s = Scenario::new()
        .battlefield(P0, &[JACE_MULTIVERSE_ARCHITECT])
        .library(P0, &[SHOCK, FOREST, GRIZZLY_BEARS])
        .build();
    let jace = bf(&s, P0, &JACE_MULTIVERSE_ARCHITECT);
    let i = ability_index(&s, jace, "Draw two cards");
    let s = resolve_top(&activate(&s, P0, jace, i, vec![], Payment::default()).unwrap());
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    assert_eq!(s.player(P0).hand.len(), 1);
    let bottom = *s.player(P0).library.last().unwrap();
    assert_eq!(face_name(&s, bottom), "Shock");
    assert_eq!(s.object(jace).unwrap().counter(&CounterKind::Loyalty), 5);
}

/// Jace, Multiverse Architect: "−3: Exile another target planeswalker or
/// creature you control. Reveal cards from the top of your library until you
/// reveal a creature or planeswalker card. Put that card onto the
/// battlefield and the rest on the bottom of your library in a random
/// order."
#[test]
fn jace_multiverse_architect_trades_a_permanent_for_the_next() {
    let s = Scenario::new()
        .battlefield(P0, &[JACE_MULTIVERSE_ARCHITECT, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[SHOCK, FOREST, JACE_BELEREN, SERRA_ANGEL])
        .build();
    let jace = bf(&s, P0, &JACE_MULTIVERSE_ARCHITECT);
    let i = ability_index(&s, jace, "Exile another target");
    let minus = |target: ObjectId| {
        let target = vec![Target::Object(target)];
        activate(&s, P0, jace, i, target, Payment::default())
    };
    assert!(minus(jace).is_err(), "another");
    assert!(minus(bf(&s, P1, &GRIZZLY_BEARS)).is_err(), "you control");
    let s = resolve_top(&minus(bf(&s, P0, &HILL_GIANT)).unwrap());
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
    assert!(s.find_on_battlefield(P0, &JACE_BELEREN).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
    assert_eq!(face_name(&s, s.player(P0).library[0]), "Serra Angel");
}

/// Tamiyo, Upriser Crowned: creatures that connect with you while you're the
/// monarch are tapped with a stun counter each, all by one trigger, though
/// their controller is the monarch by the time it resolves; not others.
#[test]
fn tamiyo_stuns_who_takes_the_crown() {
    let board = || {
        Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[TAMIYO_UPRISER_CROWNED])
            .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS, HILL_GIANT])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
    };
    let stuns = |s: &GameState, card: &OracleId| {
        let o = s.object(bf(s, P1, card)).unwrap();
        o.counter(&CounterKind::Named("stun".into()))
    };
    let hit = |s: &GameState| {
        let attackers = [SERRA_ANGEL, GRIZZLY_BEARS].map(|c| bf(s, P1, &c));
        let s = attack(s, P1, &attackers, P0);
        advance_until(&s, |s| s.turn.step == Step::PostcombatMain)
    };
    let s = hit(&board().monarch(P0).build());
    assert_eq!(s.player(P0).life, 14);
    assert_eq!(s.monarch, Some(P1));
    assert_eq!((stuns(&s, &SERRA_ANGEL), stuns(&s, &GRIZZLY_BEARS)), (1, 1));
    assert_eq!(stuns(&s, &HILL_GIANT), 0);
    assert!(
        s.object(bf(&s, P1, &SERRA_ANGEL)).unwrap().tapped,
        "vigilance or not"
    );
    let s = hit(&board().monarch(P1).build());
    assert_eq!(stuns(&s, &GRIZZLY_BEARS), 0, "not the monarch");
}

/// Tamiyo makes you the monarch as she enters.
#[test]
fn tamiyo_takes_the_crown() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[TAMIYO_UPRISER_CROWNED])
        .monarch(P1)
        .build();
    let s = resolve_stack(&play(&s, P0, &TAMIYO_UPRISER_CROWNED, vec![]));
    assert_eq!(s.monarch, Some(P0));
}
