//! Tempest (TMP): colorless cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Landwalk of the sacrificed land's types, the types it had then.
#[test]
fn excavator_gives_landwalk_of_the_sacrificed_lands_types() {
    let s = Scenario::new()
        .battlefield(P0, &[EXCAVATOR, SWAMP, TROPICAL_ISLAND, BEAR_CUB])
        .battlefield(P1, &[SWAMP])
        .build();
    let id = s.find_on_battlefield(P0, &EXCAVATOR).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let with = |land: &OracleId| Payment {
        additional: vec![AdditionalCost::Sacrifice(
            s.find_on_battlefield(P0, land).unwrap(),
        )],
        ..Payment::default()
    };
    assert!(
        activate(
            &s,
            P0,
            id,
            0,
            vec![Target::Object(bear)],
            with(&TROPICAL_ISLAND)
        )
        .is_err()
    );
    let s =
        resolve_top(&activate(&s, P0, id, 0, vec![Target::Object(bear)], with(&SWAMP)).unwrap());
    assert!(s.has_keyword(bear, Keyword::Swampwalk));
    assert!(!s.has_keyword(bear, Keyword::Islandwalk));
}

/// The types the land had as it was sacrificed: a basic Forest that was an
/// Island gives islandwalk.
#[test]
fn excavator_uses_the_types_the_land_had_last() {
    let s = Scenario::new()
        .battlefield(P0, &[EXCAVATOR, FOREST, BEAR_CUB])
        .attached(P1, &SPREADING_SEAS, P0, &FOREST)
        .build();
    let id = s.find_on_battlefield(P0, &EXCAVATOR).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(
            s.find_on_battlefield(P0, &FOREST).unwrap(),
        )],
        ..Payment::default()
    };
    let s = resolve_stack(&activate(&s, P0, id, 0, vec![Target::Object(bear)], payment).unwrap());
    assert!(s.has_keyword(bear, Keyword::Islandwalk));
    assert!(!s.has_keyword(bear, Keyword::Forestwalk));
}

/// `card`'s ability with `text`, paid from the pool.
fn use_ability(
    s: &GameState,
    card: &OracleId,
    text: &str,
    on: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let id = s.find_on_battlefield(P0, card).unwrap();
    let i = ability_index(s, id, text);
    activate(s, P0, id, i, on, Payment::from_pool())
}

/// Cold Storage: what it exiled comes back under your control when it's
/// sacrificed; a token is gone.
#[test]
fn cold_storage_returns_the_creature_cards_it_exiled() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[COLD_STORAGE, HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let store = |s: &GameState, c: &OracleId| {
        let on = vec![Target::Object(s.find_on_battlefield(P0, c).unwrap())];
        resolve_top(&use_ability(s, &COLD_STORAGE, "Exile target", on).unwrap())
    };
    let s = store(&store(&s, &HILL_GIANT), &GRIZZLY_BEARS);
    assert_eq!(s.exile.len(), 2);
    let s = resolve_top(&use_ability(&s, &COLD_STORAGE, "Return each", vec![]).unwrap());
    assert!(s.exile.is_empty());
    assert_eq!(s.battlefield.len(), 2);
}

/// Cursed Scroll: 2 damage only if the card revealed has the name.
#[test]
fn cursed_scroll_hits_when_the_name_is_right() {
    let position = |hand: &[OracleId]| {
        plenty(Scenario::new(), P0)
            .battlefield(P0, &[CURSED_SCROLL])
            .hand(P0, hand)
            .build()
    };
    let life = |hand: &[OracleId], named: &str| {
        let on = vec![Target::Player(P1)];
        let s = use_ability(&position(hand), &CURSED_SCROLL, "Choose a card name", on).unwrap();
        let s = name(&resolve_top(&s), P0, named);
        assert_eq!(s.player(P0).hand.len(), hand.len());
        s.player(P1).life
    };
    assert_eq!(life(&[SHOCK], "Shock"), 18);
    assert_eq!(life(&[SHOCK], "Hill Giant"), 20);
    assert_eq!(life(&[], "Shock"), 20);
}

/// Echo Chamber: the opponent chooses which of their creatures is copied;
/// the hasty token is exiled at the next end step.
#[test]
fn echo_chamber_copies_the_creature_the_opponent_picks() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ECHO_CHAMBER])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .unknown_library(P1, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = use_ability(&s, &ECHO_CHAMBER, "An opponent chooses", vec![]).unwrap();
    let s = opponent_targets(&s, P1, giant);
    let s = resolve_top(&s);
    let token = *s.battlefield.last().unwrap();
    let object = s.object(token).unwrap();
    assert_eq!(
        (object.card.name.as_str(), object.controller),
        ("Hill Giant", P0)
    );
    assert!(s.has_keyword(token, Keyword::Haste));
    assert!(through_end_step(&s).object(token).is_none());
}

/// Essence Bottle and Torture Chamber: every counter is removed, and counted.
#[test]
fn essence_bottle_and_torture_chamber_use_all_their_counters() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ESSENCE_BOTTLE, TORTURE_CHAMBER])
        .counters(P0, &ESSENCE_BOTTLE, CounterKind::Named("elixir".into()), 3)
        .counters(P0, &TORTURE_CHAMBER, CounterKind::Named("pain".into()), 3)
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let run = |card: &OracleId, text: &str, on: Vec<Target>| {
        let id = s.find_on_battlefield(P0, card).unwrap();
        let i = ability_index(&s, id, text);
        // Rule 107.3c: the text sets X; naming another number changes nothing.
        let s = activate_x(&s, P0, id, i, on, Payment::from_pool(), 1).unwrap();
        let s = resolve_top(&s);
        assert!(s.object(id).unwrap().counters.is_empty());
        s
    };
    let s1 = run(&ESSENCE_BOTTLE, "Remove all", vec![]);
    assert_eq!(s1.player(P0).life, 26);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s2 = run(&TORTURE_CHAMBER, "Remove all", vec![Target::Object(giant)]);
    assert!(s2.object(giant).is_none());
}

/// Grindstone: again while the two cards milled share a color; two
/// colorless ones, or one card alone, end it.
#[test]
fn grindstone_repeats_while_colors_are_shared() {
    let milled = |library: &[OracleId]| {
        let s = plenty(Scenario::new(), P0)
            .battlefield(P0, &[GRINDSTONE])
            .library(P1, library)
            .build();
        let on = vec![Target::Player(P1)];
        let s = resolve_top(&use_ability(&s, &GRINDSTONE, "mills two", on).unwrap());
        s.player(P1).graveyard.len()
    };
    assert_eq!(milled(&[SHOCK, HILL_GIANT, FOREST, FOREST, SHOCK]), 4);
    assert_eq!(milled(&[SHOCK, GRIZZLY_BEARS, SHOCK]), 2);
    assert_eq!(milled(&[SHOCK, SHOCK, SHOCK]), 3);
}

/// Helm of Possession: control while you control it tapped; untapping ends
/// it for good.
#[test]
fn helm_of_possession_holds_a_creature_while_tapped() {
    let s = plenty(Scenario::new().turn(2), P0)
        .battlefield(P0, &[HELM_OF_POSSESSION, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let helm = s.find_on_battlefield(P0, &HELM_OF_POSSESSION).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::from_pool()
    };
    let i = ability_index(&s, helm, "Gain control");
    let on = vec![Target::Object(giant)];
    let s = resolve_top(&activate(&s, P0, helm, i, on, payment).unwrap());
    assert_eq!(s.object(giant).unwrap().controller, P0);
    let s = advance_until(&s, |s| s.pending.is_some() && s.turn.step == Step::Untap);
    let kept = choose(&s, P0, vec![]);
    assert_eq!(kept.object(giant).unwrap().controller, P0);
    let s = choose(&s, P0, vec![helm]);
    assert_eq!(s.object(giant).unwrap().controller, P1);
}

/// Magnetic Web: if one magnetized creature attacks, all that can do; and
/// all that can block it.
#[test]
fn magnetic_web_pulls_magnetized_creatures_together() {
    let magnet = || CounterKind::Named("magnet".into());
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MAGNETIC_WEB, HILL_GIANT, GRIZZLY_BEARS, SERRA_ANGEL])
        .counters(P0, &HILL_GIANT, magnet(), 1)
        .counters(P0, &GRIZZLY_BEARS, magnet(), 1)
        .battlefield(P1, &[LLANOWAR_ELVES, WALL_OF_STONE])
        .counters(P1, &LLANOWAR_ELVES, magnet(), 1)
        .build();
    let find = |p, c: &OracleId| s.find_on_battlefield(p, c).unwrap();
    let (giant, bears) = (find(P0, &HILL_GIANT), find(P0, &GRIZZLY_BEARS));
    let elves = find(P1, &LLANOWAR_ELVES);
    assert!(try_declare_attack(&s, P0, &[], P1).is_ok());
    assert!(try_declare_attack(&s, P0, &[find(P0, &SERRA_ANGEL)], P1).is_ok());
    assert!(try_declare_attack(&s, P0, &[giant], P1).is_err());
    let s = resolve_stack(&attack(&s, P0, &[giant, bears], P1));
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(elves, giant)]).is_ok());
}

/// Phyrexian Grimoire: one of your graveyard's top two cards, as the
/// opponent chooses, is exiled, and the other goes to your hand; a lone card
/// is exiled.
#[test]
fn phyrexian_grimoire_splits_the_top_two_cards() {
    let after = |graveyard: &[OracleId], pick: Option<OracleId>| {
        let s = plenty(Scenario::new(), P0)
            .battlefield(P0, &[PHYREXIAN_GRIMOIRE])
            .graveyard(P0, graveyard)
            .build();
        let on = vec![Target::Player(P1)];
        let s = use_ability(&s, &PHYREXIAN_GRIMOIRE, "Target opponent", on).unwrap();
        let s = resolve_top(&s);
        match pick {
            Some(c) => choose(&s, P1, vec![s.find_in_graveyard(P0, &c).unwrap()]),
            None => s,
        }
    };
    let s = after(&[FOREST, SHOCK, HILL_GIANT], Some(SHOCK));
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(s.exile.len(), 1);
    let s = after(&[SHOCK], None);
    assert_eq!((s.exile.len(), s.player(P0).hand.len()), (1, 0));
}

/// Phyrexian Splicer: the ability chosen moves from one target to another;
/// only a creature with it can be the first; if the first lost it in
/// response, the second still gains it (its ruling).
#[test]
fn phyrexian_splicer_moves_an_ability() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[PHYREXIAN_SPLICER, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SHOCK])
        .build();
    let splicer = s.find_on_battlefield(P0, &PHYREXIAN_SPLICER).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let splice = |mode, a, b| {
        let i = ability_index(&s, splicer, "Choose flying");
        let action = GameAction::activate(P0, splicer, i)
            .targets(vec![Target::Object(a), Target::Object(b)])
            .payment(Payment::from_pool())
            .mode(mode)
            .build();
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(splice(0, giant, angel).is_err(), "it has no flying");
    assert!(splice(2, angel, giant).is_err(), "it has no trample");
    assert!(splice(0, angel, angel).is_err(), "another creature");
    let s = resolve_top(&splice(0, angel, giant).unwrap());
    assert!(s.has_keyword(giant, Keyword::Flying));
    assert!(!s.has_keyword(angel, Keyword::Flying));
    assert!(s.has_keyword(angel, Keyword::Vigilance));
}

/// Scroll Rack: cards from your hand for as many from the top, then put
/// back in the order you choose.
#[test]
fn scroll_rack_swaps_hand_and_library_cards() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SCROLL_RACK])
        .hand(P0, &[SHOCK, FOREST, HILL_GIANT])
        .library(P0, &[ISLAND, SWAMP, PLAINS])
        .build();
    let hand = |c: &OracleId| s.find_in_hand(P0, c).unwrap();
    let (shock, forest) = (hand(&SHOCK), hand(&FOREST));
    let s = resolve_top(&use_ability(&s, &SCROLL_RACK, "Exile any number", vec![]).unwrap());
    let s = choose(&s, P0, vec![shock, forest]);
    for c in [ISLAND, SWAMP, HILL_GIANT] {
        assert!(s.find_in_hand(P0, &c).is_some());
    }
    assert!(s.pending.is_some(), "the order is yours");
    let exiled = |c: &OracleId| {
        let is = |id: &&ObjectId| s.object(**id).unwrap().card.oracle_id.as_ref() == Some(c);
        *s.exile.iter().find(is).unwrap()
    };
    let s = choose(&s, P0, vec![exiled(&FOREST), exiled(&SHOCK)]);
    assert!(s.exile.is_empty());
    let names: Vec<String> = s
        .player(P0)
        .library
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(names, ["Forest", "Shock", "Plains"]);
}

/// Watchdog: attackers get -1/-0 only while it's untapped, and it must
/// block.
#[test]
fn watchdog_weakens_attackers_while_untapped() {
    for tapped in [false, true] {
        let mut s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[HILL_GIANT]);
        s = if tapped {
            s.battlefield_tapped(P1, &[WATCHDOG])
        } else {
            s.battlefield(P1, &[WATCHDOG])
        };
        let s = s.build();
        let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
        assert_eq!(s.power(giant), Some(3));
        let s = attack(&s, P0, &[giant], P1);
        assert_eq!(s.power(giant), Some(if tapped { 3 } else { 2 }));
        let s = to_declare_blockers(&s);
        if !tapped {
            assert!(try_declare_blocks(&s, P1, &[]).is_err());
        }
    }
}

/// Flowstone Sculpture: a counter or one of the three keywords, for good.
#[test]
fn flowstone_sculpture_keeps_what_it_gains() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[FLOWSTONE_SCULPTURE])
        .hand(P0, &[SHOCK])
        .unknown_library(P1, 3)
        .build();
    let it = s.battlefield[0];
    let i = ability_index(&s, it, "Put a +1/+1");
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(s.player(P0).hand[0])],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, it, i, vec![], payment).unwrap());
    assert_eq!(option(&s, P0, 0).power(it), Some(5));
    let s = option(&s, P0, 3);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert!(s.has_keyword(it, Keyword::Trample));
}

/// Two cards come and one goes.
#[test]
fn emmessi_tome_draws_two_and_discards_one() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[EMMESSI_TOME])
        .hand(P0, &[BEAR_CUB])
        .library(P0, &[SWAMP, ISLAND, FOREST])
        .build();
    let tome = s.find_on_battlefield(P0, &EMMESSI_TOME).unwrap();
    let s = resolve_top(&activate(&s, P0, tome, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 3);
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![bear]);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 2);
}
