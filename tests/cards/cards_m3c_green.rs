//! Behaviour tests for the green Modern Horizons 3 Commander (M3C) cards: each
//! test puts the card in a position and checks it does what its oracle text
//! says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

// ----- Desert Warfare --------------------------------------------------------

/// "Whenever you sacrifice a Desert ..., put that card onto the battlefield
/// under your control at the beginning of your next end step."
#[test]
fn desert_warfare_returns_a_sacrificed_desert() {
    let s = Scenario::new()
        .battlefield(P0, &[DESERT_WARFARE, ZURAN_ORB, DESERT, FOREST])
        .build();
    let (orb, desert, forest) = (
        bf(&s, P0, &ZURAN_ORB),
        bf(&s, P0, &DESERT),
        bf(&s, P0, &FOREST),
    );
    let s = activate(&s, P0, orb, 0, vec![], sacrificing(forest)).unwrap();
    assert_eq!(s.stack.len(), 1, "a Forest isn't a Desert");
    let s = resolve_top(&s);
    let s = activate(&s, P0, orb, 0, vec![], sacrificing(desert)).unwrap();
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P0, &DESERT).is_some());
    let s = through_end_step(&s);
    bf(&s, P0, &DESERT);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// "... a Desert card is put into your graveyard from your hand or
/// library": discarded and milled; a Desert put into the opponent's
/// graveyard stays there.
#[test]
fn desert_warfare_returns_discarded_and_milled_deserts() {
    let s = Scenario::new()
        .battlefield(P0, &[DESERT_WARFARE])
        .hand(
            P0,
            &[FAITHLESS_LOOTING, TOME_SCOUR, TOME_SCOUR, DESERT, SHOCK],
        )
        .library(
            P0,
            &[SHOCK, SHOCK, DESERT, FOREST, SHOCK, SHOCK, SHOCK, SHOCK],
        )
        .library(P1, &[DESERT, SHOCK, SHOCK, SHOCK, SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = play(&s, P0, &FAITHLESS_LOOTING, vec![]);
    let discarded = vec![
        s.find_in_hand(P0, &DESERT).unwrap(),
        s.find_in_hand(P0, &SHOCK).unwrap(),
    ];
    let s = resolve_stack(&choose(&s, P0, discarded));
    let s = play(&s, P0, &TOME_SCOUR, vec![Target::Player(P0)]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_stack(&s);
    let s = play(&s, P0, &TOME_SCOUR, vec![Target::Player(P1)]);
    assert!(s.stack.is_empty());
    let s = through_end_step(&s);
    let deserts = s.permanents().filter(|o| o.card.name == "Desert").count();
    assert_eq!(deserts, 2);
    assert!(s.find_in_graveyard(P1, &DESERT).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// The ruling: a Desert that left the graveyard before the delayed ability
/// resolves isn't found in its new zone.
#[test]
fn desert_warfare_doesnt_follow_a_desert_that_left_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[DESERT_WARFARE, ZURAN_ORB, DESERT, TORMODS_CRYPT])
        .build();
    let (orb, desert) = (bf(&s, P0, &ZURAN_ORB), bf(&s, P0, &DESERT));
    let s = resolve_stack(&activate(&s, P0, orb, 0, vec![], sacrificing(desert)).unwrap());
    let crypt = bf(&s, P0, &TORMODS_CRYPT);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            crypt,
            0,
            vec![Target::Player(P0)],
            Payment::default(),
        )
        .unwrap(),
    );
    exiled(&s, &DESERT);
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &DESERT).is_none());
}

/// "Your next end step": a Desert sacrificed on the opponent's turn waits
/// for yours.
#[test]
fn desert_warfare_waits_for_your_own_end_step() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DESERT_WARFARE, ZURAN_ORB, DESERT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.priority == Some(P0));
    let (orb, desert) = (bf(&s, P0, &ZURAN_ORB), bf(&s, P0, &DESERT));
    let s = resolve_stack(&activate(&s, P0, orb, 0, vec![], sacrificing(desert)).unwrap());
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.find_on_battlefield(P0, &DESERT).is_none());
    let s = through_end_step(&s);
    bf(&s, P0, &DESERT);
}

/// The Sand Warriors P0 has once their beginning of combat has gone by with
/// `n` Deserts (P1 has another).
fn sand_warriors(n: usize) -> (GameState, Vec<ObjectId>) {
    let s = Scenario::new()
        .battlefield(P0, &[DESERT_WARFARE])
        .battlefield(P0, &vec![DESERT; n])
        .battlefield(P1, &[DESERT])
        .build();
    let s = to_declare_attackers(&s);
    let warriors = s
        .permanents()
        .filter(|o| o.card.name == "Sand Warrior Token")
        .map(|o| o.id)
        .collect();
    (s, warriors)
}

/// "If you control five or more Deserts, create that many 1/1 ... Sand
/// Warrior creature tokens. They gain haste."
#[test]
fn desert_warfare_makes_a_hasty_warrior_for_each_of_five_deserts() {
    let (s, warriors) = sand_warriors(6);
    assert_eq!(warriors.len(), 6);
    for w in &warriors {
        assert_eq!(pt(&s, *w), (1, 1));
        assert!(s.has_keyword(*w, Keyword::Haste));
        assert_eq!(s.characteristics(*w).unwrap().colors.len(), 3);
    }
    let s = attack(&s, P0, &warriors, P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 14);
    assert!(sand_warriors(4).1.is_empty());
}

// ----- Rampant Frogantua -----------------------------------------------------

/// Rampant Frogantua (a 3/3 while nobody has lost) has hit P1 with
/// `library` as P0's, and its trigger has resolved up to its first choice.
fn frogantua_hits(library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[RAMPANT_FROGANTUA])
        .library(P0, library)
        .build();
    let frog = bf(&s, P0, &RAMPANT_FROGANTUA);
    assert_eq!(pt(&s, frog), (3, 3));
    assert!(s.has_keyword(frog, Keyword::Trample));
    let s = hit_unblocked(&s, frog);
    assert_eq!(s.player(P1).life, 17);
    resolve_top(&s)
}

/// "You may mill that many cards. Put any number of land cards from among
/// them onto the battlefield tapped."
#[test]
fn rampant_frogantua_mills_and_puts_lands_onto_the_battlefield() {
    let s = frogantua_hits(&[FOREST, SHOCK, ISLAND, MOUNTAIN]);
    let declined = option(&s, P0, 0);
    assert_eq!(declined.player(P0).library.len(), 4);

    let s = option(&s, P0, 1);
    let [forest, shock, island] =
        [FOREST, SHOCK, ISLAND].map(|c| s.find_in_graveyard(P0, &c).unwrap());
    let with_shock = GameAction::ChooseObjects {
        player: P0,
        objects: vec![forest, shock],
    };
    assert!(apply(&s, with_shock, &ApplyFlags::NONE).is_err());
    let one = choose(&s, P0, vec![forest]);
    assert!(one.find_in_graveyard(P0, &ISLAND).is_some());
    let s = choose(&s, P0, vec![forest, island]);
    for land in [&FOREST, &ISLAND] {
        assert!(s.object(bf(&s, P0, land)).unwrap().tapped);
    }
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

/// The ruling: with fewer cards than the damage, you can't choose to mill.
#[test]
fn rampant_frogantua_cant_mill_more_than_the_library_holds() {
    let s = frogantua_hits(&[FOREST, ISLAND]);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// "+10/+10 for each player who has lost the game": in a two-player game,
/// only once it's over.
#[test]
fn rampant_frogantua_counts_the_player_who_lost() {
    let s = Scenario::new()
        .battlefield(P0, &[RAMPANT_FROGANTUA])
        .life(P1, 3)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert!(s.is_finished());
    assert_eq!(pt(&s, bf(&s, P0, &RAMPANT_FROGANTUA)), (13, 13));
}

// ----- Sage of the Maze ------------------------------------------------------

/// "{T}: Add two mana in any combination of colors."
#[test]
fn sage_of_the_maze_adds_two_mana_of_any_colors() {
    let s = Scenario::new().battlefield(P0, &[SAGE_OF_THE_MAZE]).build();
    let sage = bf(&s, P0, &SAGE_OF_THE_MAZE);
    let payment = Payment {
        additional: vec![AdditionalCost::ManaCombination {
            source: sage,
            ability: 0,
            mana: vec![ManaType::White, ManaType::Blue],
        }],
        ..Payment::default()
    };
    let s = activate(&s, P0, sage, 0, vec![], payment).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert!(s.object(sage).unwrap().tapped);
}

/// "Target land you control becomes an X/X Citizen creature with haste in
/// addition to its other types, where X is twice the number of Gates you
/// control" until end of turn; X once, as it resolves; and "tap an untapped
/// Gate you control: untap this creature".
#[test]
fn sage_of_the_maze_animates_a_land_and_untaps_with_a_gate() {
    let s = Scenario::new()
        .battlefield(P0, &[SAGE_OF_THE_MAZE, BOROS_GUILDGATE, FOREST])
        .battlefield(P0, &[BOROS_GUILDGATE, ZURAN_ORB])
        .battlefield(P1, &[BOROS_GUILDGATE])
        .unknown_library(P1, 3)
        .build();
    let [sage, orb, forest, gate] =
        [SAGE_OF_THE_MAZE, ZURAN_ORB, FOREST, BOROS_GUILDGATE].map(|c| bf(&s, P0, &c));
    let animate = ability_index(&s, sage, "becomes an X/X");
    let theirs = Target::Object(bf(&s, P1, &BOROS_GUILDGATE));
    assert!(activate(&s, P0, sage, animate, vec![theirs], Payment::default()).is_err());
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sage,
            animate,
            vec![Target::Object(forest)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(pt(&s, forest), (4, 4));
    let c = s.characteristics(forest).unwrap();
    assert!(c.has_type(CardType::Land) && c.has_type(CardType::Creature));
    assert!(c.has_subtype("Forest") && c.has_subtype("Citizen"));
    assert!(s.has_keyword(forest, Keyword::Haste));

    let untap = ability_index(&s, sage, "Untap this creature");
    assert!(activate(&s, P0, sage, untap, vec![], tapping(&[forest])).is_err());
    let s = resolve_top(&activate(&s, P0, sage, untap, vec![], tapping(&[gate])).unwrap());
    assert!(!s.object(sage).unwrap().tapped);
    assert!(s.object(gate).unwrap().tapped);
    assert!(activate(&s, P0, sage, untap, vec![], tapping(&[gate])).is_err());

    // One Gate fewer: still 4/4.
    let s = resolve_top(&activate(&s, P0, orb, 0, vec![], sacrificing(gate)).unwrap());
    assert_eq!(pt(&s, forest), (4, 4));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!s.is_creature(forest));
}

/// "Activate only as a sorcery."
#[test]
fn sage_of_the_maze_animates_only_as_a_sorcery() {
    let s = Scenario::new()
        .battlefield(P0, &[SAGE_OF_THE_MAZE, BOROS_GUILDGATE])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    let [sage, gate] = [SAGE_OF_THE_MAZE, BOROS_GUILDGATE].map(|c| bf(&s, P0, &c));
    let i = ability_index(&s, sage, "becomes an X/X");
    let targets = vec![Target::Object(gate)];
    assert!(activate(&s, P0, sage, i, targets, Payment::default()).is_err());
}

// ----- Polygoyf and Chittering Dispatcher (myriad) ---------------------------

/// Polygoyf is Tarmogoyf's size, in every zone, with trample.
#[test]
fn polygoyf_counts_the_card_types_in_all_graveyards() {
    let s = Scenario::new()
        .battlefield(P0, &[POLYGOYF])
        .hand(P0, &[POLYGOYF])
        .graveyard(P0, &[ORNITHOPTER, ORNITHOPTER])
        .graveyard(P1, &[LIGHTNING_BOLT])
        .build();
    let goyf = bf(&s, P0, &POLYGOYF);
    assert_eq!(pt(&s, goyf), (3, 4));
    assert!(s.has_keyword(goyf, Keyword::Trample));
    let hand = s.find_in_hand(P0, &POLYGOYF).unwrap();
    assert_eq!(s.characteristics(hand).unwrap().power, Some(3));
}

/// The ruling: if the defending player is your only opponent, myriad makes
/// no tokens.
#[test]
fn myriad_makes_no_tokens_with_one_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[POLYGOYF, CHITTERING_DISPATCHER])
        .graveyard(P0, &[SHOCK])
        .build();
    let s = to_declare_attackers(&s);
    let attackers = [bf(&s, P0, &POLYGOYF), bf(&s, P0, &CHITTERING_DISPATCHER)];
    let s = attack(&s, P0, &attackers, P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.permanents_controlled_by(P0).len(), 2);
    assert_eq!(s.player(P1).life, 17);
}

/// "When this creature leaves the battlefield", dying or not, an Eldrazi
/// Spawn that sacrifices for {C}.
#[test]
fn chittering_dispatcher_leaves_an_eldrazi_spawn() {
    for (card, mana) in [(SHOCK, ManaType::Red), (UNSUMMON, ManaType::Blue)] {
        let s = Scenario::new()
            .hand(P0, &[card.clone(), SHOCK])
            .battlefield(P0, &[CHITTERING_DISPATCHER])
            .counters(P0, &CHITTERING_DISPATCHER, CounterKind::MinusOneMinusOne, 1)
            .mana(P0, mana, 1)
            .build();
        let dispatcher = bf(&s, P0, &CHITTERING_DISPATCHER);
        assert!(s.characteristics(dispatcher).unwrap().colors.is_empty());
        let s = resolve_stack(&play(&s, P0, &card, vec![Target::Object(dispatcher)]));
        let spawn = s.permanents_controlled_by(P0);
        assert_eq!(spawn.len(), 1);
        assert_eq!(pt(&s, spawn[0]), (0, 1));
        let i = s
            .abilities_of(spawn[0])
            .iter()
            .position(|a| matches!(a, Ability::Activated(_)))
            .unwrap();
        let s = activate(&s, P0, spawn[0], i, vec![], Payment::default()).unwrap();
        assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
        assert!(s.permanents_controlled_by(P0).is_empty());
    }
}

/// "Under your control": a Desert its opponent owns, sacrificed, comes back
/// from the opponent's graveyard to the one who sacrificed it.
#[test]
fn desert_warfare_returns_an_opponents_desert_to_you() {
    let s = plenty(Scenario::new(), P1)
        .active_player(P1)
        .battlefield(P0, &[DESERT_WARFARE, ZURAN_ORB])
        .battlefield(P1, &[DESERT])
        .hand(P1, &[HARMLESS_OFFERING])
        .unknown_library(P0, 5)
        .build();
    let (orb, desert) = (bf(&s, P0, &ZURAN_ORB), bf(&s, P1, &DESERT));
    let s = act(&give_away(&s, P1, desert), GameAction::pass(P1));
    let s = resolve_stack(&activate(&s, P0, orb, 0, vec![], sacrificing(desert)).unwrap());
    assert!(s.find_in_graveyard(P1, &DESERT).is_some());
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    let s = through_end_step(&s);
    bf(&s, P0, &DESERT);
}
