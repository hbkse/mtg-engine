//! Behaviour tests for the multicolor Mystery Booster Commander (MBC) cards: each
//! test plays the card and checks the result against its Oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// The tokens `p` controls with this name.
fn tokens(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name.starts_with(name))
        .map(|o| o.id)
        .collect()
}

fn counters(s: &GameState, id: ObjectId, kind: &CounterKind) -> u32 {
    s.object(id).unwrap().counter(kind)
}

/// `source`'s first mana ability, for the mana it adds to P0's pool.
fn tap_for_mana(s: &GameState, source: ObjectId) -> GameState {
    let i = s
        .abilities_of(source)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    activate(s, P0, source, i, vec![], Payment::default()).unwrap()
}

#[test]
fn arzakon_burns_makes_a_lotus_and_restarts_hands() {
    let s = Scenario::new()
        .battlefield(P0, &[ARZAKON])
        .counters(P0, &ARZAKON, CounterKind::Loyalty, 3)
        .hand(P0, &[FOREST])
        .graveyard(P1, &[ISLAND, ISLAND])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let arzakon = bf(&s, P0, &ARZAKON);
    let burn = |t| use_ability(&s, P0, &ARZAKON, "3 damage", vec![t]);
    assert!(burn(Target::Object(arzakon)).is_err(), "any other target");
    let hit = resolve_top(&burn(Target::Player(P1)).unwrap());
    assert_eq!(hit.player(P1).life, 17);

    let run = |f: &str| resolve_top(&use_ability(&s, P0, &ARZAKON, f, vec![]).unwrap());
    let lotus = run("Black Lotus");
    assert!(
        lotus
            .object(bf(&lotus, P0, &BLACK_LOTUS))
            .unwrap()
            .card
            .is_token
    );
    let new = run("shuffles");
    assert_eq!(
        (new.player(P0).hand.len(), new.player(P0).library.len()),
        (7, 4),
        "Arzakon, dead of it, too"
    );
    assert_eq!(
        (new.player(P1).hand.len(), new.player(P1).library.len()),
        (7, 4)
    );
    assert!(new.player(P1).graveyard.is_empty());
}

#[test]
fn ashayas_enduring_bond_discovers_what_was_spent() {
    let build = |legend: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, legend)
            .hand(P0, &[ASHAYAS_ENDURING_BOND])
            .library(P0, &[FOREST, SERRA_ANGEL, HILL_GIANT, GRIZZLY_BEARS])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 2)
            .build()
    };
    let without = build(&[GRIZZLY_BEARS]);
    assert!(
        try_cast(
            &without,
            P0,
            &ASHAYAS_ENDURING_BOND,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = play(
        &build(&[ISTVAN_BUTCHER_OF_ELN]),
        P0,
        &ASHAYAS_ENDURING_BOND,
        vec![],
    );
    // Hill Giant costs {3}{R}: past it, to the Bears, for the three spent.
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
}

#[test]
fn davvol_bleeds_you_for_black_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[DAVVOL_EVINCAR_OF_RATH])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 1);
}

#[test]
fn feroz_makes_birds_drops_permanents_and_bans_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[FEROZ_ULGROTHAS_WARDEN])
        .counters(P0, &FEROZ_ULGROTHAS_WARDEN, CounterKind::Loyalty, 2)
        .hand(P0, &[LIGHTNING_BOLT, SERRA_ANGEL])
        .library(P0, &[HILL_GIANT])
        .build();
    let run =
        |f: &str| resolve_top(&use_ability(&s, P0, &FEROZ_ULGROTHAS_WARDEN, f, vec![]).unwrap());
    let birds = run("Bird");
    let bird = tokens(&birds, P0, "Bird");
    assert_eq!(bird.len(), 2);
    assert!(birds.has_keyword(bird[0], Keyword::Flying));

    let drop = run("Draw a card");
    let giant = drop.find_in_hand(P0, &HILL_GIANT).unwrap();
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &drop.pending
    else {
        panic!("{:?}", drop.pending)
    };
    assert_eq!(
        *candidates,
        vec![giant],
        "the card just drawn, of mana value 4"
    );
    let put = choose(&drop, P0, vec![giant]);
    assert!(put.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(
        choose(&drop, P0, vec![])
            .find_in_hand(P0, &HILL_GIANT)
            .is_some()
    );

    let ban = run("Feroz's Ban");
    assert!(ban.object(bf(&ban, P0, &FEROZS_BAN)).unwrap().card.is_token);
}

#[test]
fn grizzlegom_counts_each_basic_land_type() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                GRIZZLEGOM_HURLOON_HERO,
                SAVANNAH,
                TROPICAL_ISLAND,
                SWAMP,
                SWAMP,
                MOUNTAIN,
            ],
        )
        .battlefield(P1, &[PLAINS, SWAMP])
        .library(P0, &[OPT, OPT])
        .step(Step::DeclareAttackers)
        .build();
    let hero = bf(&s, P0, &GRIZZLEGOM_HURLOON_HERO);
    let s = resolve_top(&attack(&s, P0, &[hero], P1));
    assert_eq!(tokens(&s, P0, "Soldier").len(), 1);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(pt(&s, hero), (5, 5));
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn homer_mills_two_for_each_shellfish() {
    let s = Scenario::new()
        .battlefield(P0, &[HOMER_THE_HERMIT, RIKALA_HOMARID_KING])
        .hand(P0, &[FOREST])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = play_land(&s, P0, &FOREST);
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(none.player(P1).graveyard.is_empty());
    let s = choose_targets(&s, P0, vec![Target::Player(P0), Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).graveyard.len(), 4);
    assert_eq!(s.player(P1).graveyard.len(), 4);
}

#[test]
fn itazura_burns_for_the_number_and_shares_the_cards() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[ITAZURA_LINGERING_WICK])
        .library(P0, &[GRIZZLY_BEARS, FOREST, HILL_GIANT, ISLAND])
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    }));
    assert_eq!(s.exile.len(), 3);
    let s = option(&s, P1, 3);
    assert_eq!(s.player(P1).life, 17);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let forest = exiled(&s, &FOREST);
    let pick = |c| GameAction::ChooseObjects {
        player: P1,
        objects: vec![c],
    };
    assert!(
        apply(&s, pick(forest), &ApplyFlags::NONE).is_err(),
        "a spell"
    );
    let cast = cast_from(&act(&s, pick(bears)), P1, bears, vec![], free()).unwrap();
    // The one they cast is no longer among them.
    assert!(
        apply(
            &cast,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "you put one into your hand"
    );
    let cast = choose(&cast, P0, vec![forest]);
    assert!(cast.find_in_hand(P0, &FOREST).is_some());
    let cast = resolve_top(&cast);
    assert!(cast.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(cast.exile.len(), 1);

    // They decline: any of the three.
    let no = choose(&s, P1, vec![]);
    let no = choose(&no, P0, vec![bears]);
    assert!(no.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(no.exile.len(), 2);
}

#[test]
fn jandor_saddles_beasts_of_burden() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[JANDOR_FORTUNED_TRAVELER, TIMBER_WOLVES, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[TIMBER_WOLVES])
        .unknown_library(P0, 3)
        .build();
    let wolf = bf(&s, P0, &TIMBER_WOLVES);
    let jandor = bf(&s, P0, &JANDOR_FORTUNED_TRAVELER);
    let mount = |id| s.characteristics(id).unwrap().has_subtype("Mount");
    assert!(mount(wolf) && s.characteristics(wolf).unwrap().has_subtype("Wolf"));
    assert!(!mount(bf(&s, P0, &GRIZZLY_BEARS)));
    assert!(!mount(bf(&s, P1, &TIMBER_WOLVES)));
    // Not saddled: nothing.
    let plain = attack(&to_declare_attackers(&s), P0, &[wolf], P1);
    assert!(plain.stack.is_empty());

    let i = ability_index(&s, wolf, "Saddle 2");
    let saddle = Payment {
        additional: vec![AdditionalCost::Tap(vec![jandor])],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, wolf, i, vec![], saddle).unwrap());
    let s = attack(&to_declare_attackers(&s), P0, &[wolf], P1);
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, wolf), (3, 3));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(tokens(&s, P0, "Food").len(), 1);
}

#[test]
fn the_madcap_jester_plays_what_you_exile_from_their_library() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_MADCAP_JESTER])
        .library(P1, &[GRIZZLY_BEARS, FOREST])
        .unknown_library(P1, 5)
        .unknown_library(P0, 5)
        .step(Step::DeclareAttackers)
        .build();
    let jester = bf(&s, P0, &THE_MADCAP_JESTER);
    let s = resolve_top(&attack(&s, P0, &[jester], P1));
    assert_eq!(s.stack.len(), 1, "exiling triggers the second ability");
    let s = resolve_top(&s);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let main = |turn: u32, s: &GameState| {
        let mut s = advance_until(s, |s| {
            s.turn.number == turn && s.turn.step == Step::PrecombatMain && s.priority == Some(P0)
        });
        s.players[0].mana_pool.add(ManaType::Black, 2);
        s
    };
    let next = main(3, &s);
    let cast = resolve_top(&cast_from(&next, P0, bears, vec![], Payment::from_pool()).unwrap());
    assert!(cast.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let late = main(5, &s);
    assert!(cast_from(&late, P0, bears, vec![], Payment::from_pool()).is_err());
}

#[test]
fn the_muckslinger_gang_bulks_up_everything_but_fighters() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_MUCKSLINGER_GANG, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SAVANNAH_LIONS])
        .hand(P1, &[SAVANNAH_LIONS])
        .graveyard(P0, &[CENTAUR_COURSER])
        .library(P0, &[SERRA_ANGEL])
        .exile(P0, &[CRAW_WURM])
        .mana(P0, ManaType::White, 1)
        .build();
    let of = |s: &GameState, id| {
        let c = s.characteristics(id).unwrap();
        (c.power.unwrap(), c.toughness.unwrap())
    };
    let gang = bf(&s, P0, &THE_MUCKSLINGER_GANG);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, gang), (3, 3));
    assert_eq!(pt(&s, bears), (5, 5));
    assert_eq!(pt(&s, bf(&s, P1, &HILL_GIANT)), (3, 3));
    let lions = s.find_in_hand(P0, &SAVANNAH_LIONS).unwrap();
    assert_eq!(of(&s, lions), (5, 4));
    assert_eq!(of(&s, s.find_in_hand(P1, &SAVANNAH_LIONS).unwrap()), (2, 1));
    assert_eq!(
        of(&s, s.find_in_graveyard(P0, &CENTAUR_COURSER).unwrap()),
        (6, 6)
    );
    assert_eq!(of(&s, s.player(P0).library[0]), (7, 7));
    assert_eq!(of(&s, exiled(&s, &CRAW_WURM)), (9, 7));
    let spell = cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool());
    assert_eq!(of(&spell, spell_at(&spell, 0)), (5, 4), "once, as a spell");
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    assert_eq!(pt(&s, bears), (2, 2), "attacking");
}

#[test]
fn nephilim_epochal_finds_and_unites_nephilim() {
    let s = Scenario::new()
        .hand(P0, &[NEPHILIM_EPOCHAL])
        .battlefield(P0, &[YORE_TILLER_NEPHILIM])
        .library(P0, &[GRIZZLY_BEARS, WITCH_MAW_NEPHILIM])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&play(&s, P0, &NEPHILIM_EPOCHAL, vec![]));
    let witch = find_in_library(&s, P0, &WITCH_MAW_NEPHILIM).unwrap();
    let s = choose(&s, P0, vec![witch]);
    assert!(s.find_in_hand(P0, &WITCH_MAW_NEPHILIM).is_some());
    assert_eq!(pt(&s, bf(&s, P0, &NEPHILIM_EPOCHAL)), (5, 5));
    assert_eq!(pt(&s, bf(&s, P0, &YORE_TILLER_NEPHILIM)), (3, 3));

    let s = Scenario::new()
        .battlefield(P0, &[NEPHILIM_EPOCHAL])
        .battlefield(P1, &[GRIZZLY_BEARS, WATCHWOLF, ORNITHOPTER])
        .step(Step::DeclareAttackers)
        .build();
    let elder = bf(&s, P0, &NEPHILIM_EPOCHAL);
    assert_eq!(pt(&s, elder), (4, 4), "not for itself");
    let s = to_declare_blockers(&attack(&s, P0, &[elder], P1));
    let blocks = |c: &OracleId| try_declare_blocks(&s, P1, &[(bf(&s, P1, c), elder)]).is_ok();
    assert!(!blocks(&GRIZZLY_BEARS));
    assert!(blocks(&WATCHWOLF));
    assert!(blocks(&ORNITHOPTER), "colorless isn't monocolored");
}

#[test]
fn olag_and_miau_share_with_cats_and_zombies() {
    let s = Scenario::new()
        .battlefield(P0, &[OLAG_AND_MIAU_NEW_FRIENDS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[WALKING_CORPSE, SAVANNAH_LIONS, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let friends = bf(&s, P0, &OLAG_AND_MIAU_NEW_FRIENDS);
    let settle = |s: &GameState, t: ObjectId| {
        let s = if s.pending.is_some() {
            choose_targets(s, P0, vec![Target::Object(t)])
        } else {
            s.clone()
        };
        resolve_stack(&s)
    };
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert!(s.stack.is_empty() && s.pending.is_none());
    let s = settle(&play(&s, P0, &WALKING_CORPSE, vec![]), friends);
    assert_eq!(pt(&s, friends), (4, 4));
    let corpse = bf(&s, P0, &WALKING_CORPSE);
    let s = settle(&play(&s, P0, &SAVANNAH_LIONS, vec![]), corpse);
    assert_eq!(counters(&s, corpse, &CounterKind::PlusOnePlusOne), 1);

    // Olag and Miau, both a Cat and a Zombie, count once; the Bears don't.
    let s = Scenario::new()
        .battlefield_tapped(
            P0,
            &[OLAG_AND_MIAU_NEW_FRIENDS, WALKING_CORPSE, GRIZZLY_BEARS],
        )
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield_tapped(P1, &[SAVANNAH_LIONS])
        .step(Step::PostcombatMain)
        .build();
    assert_eq!(through_end_step(&s).player(P1).life, 18);
}

/// Rikala with `n` tide counters, a Bears, an Island and a Forest.
fn at_tide(n: u32) -> Scenario {
    let tide = CounterKind::Named("tide".into());
    Scenario::new()
        .battlefield(P0, &[RIKALA_HOMARID_KING, GRIZZLY_BEARS, ISLAND, FOREST])
        .counters(P0, &RIKALA_HOMARID_KING, tide, n)
}

#[test]
fn rikala_rides_the_tide() {
    let tide = CounterKind::Named("tide".into());
    let s = resolve_top(&at_upkeep_of(at_tide(2), P0));
    let king = bf(&s, P0, &RIKALA_HOMARID_KING);
    assert_eq!(counters(&s, king, &tide), 3);
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (5, 2));
    assert_eq!(pt(&s, king), (3, 4));
    let s = resolve_top(&at_upkeep_of(at_tide(3), P0));
    assert_eq!(counters(&s, bf(&s, P0, &RIKALA_HOMARID_KING), &tide), 0);
}

#[test]
fn rikala_adds_blue_for_an_island_only_at_high_tide() {
    // Rule 603.4: the "if" of a triggered mana ability (605.1b) too.
    let blue = |n: u32, land: &OracleId| {
        let s = at_tide(n).build();
        let s = tap_for_mana(&s, bf(&s, P0, land));
        assert!(s.stack.is_empty());
        s.player(P0).mana_pool.get(ManaType::Blue)
    };
    assert_eq!(blue(3, &ISLAND), 2);
    assert_eq!(blue(3, &FOREST), 0);
    assert_eq!(blue(2, &ISLAND), 1);
}

#[test]
fn tsagan_leads_the_first_strikers() {
    let build = |speed| {
        Scenario::new()
            .battlefield(P0, &[TSAGAN_RAIDER_WARLORD, WHITE_KNIGHT, GRIZZLY_BEARS])
            .speed(P0, speed)
            .step(Step::DeclareAttackers)
            .build()
    };
    let s = build(1);
    let tsagan = bf(&s, P0, &TSAGAN_RAIDER_WARLORD);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(!s.has_keyword(tsagan, Keyword::Deathtouch));
    assert!(!s.has_keyword(bears, Keyword::FirstStrike));
    let s = resolve_top(&attack(&s, P0, &[tsagan], P1));
    assert_eq!(pt(&s, tsagan), (3, 4), "Tsagan and the Knight");
    assert_eq!(pt(&s, bears), (4, 2));

    let s = build(4);
    assert!(s.has_keyword(tsagan, Keyword::Deathtouch));
    assert!(
        !s.has_keyword(tsagan, Keyword::FirstStrike),
        "other creatures"
    );
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
    let s = resolve_top(&attack(&s, P0, &[tsagan], P1));
    assert_eq!(pt(&s, bears), (5, 2));
}

#[test]
fn uugguu_splits_dying_oozes() {
    let s = Scenario::new()
        .battlefield(P0, &[UUGGUU_THE_OMNIPLASM, PREDATOR_OOZE, GRIZZLY_BEARS])
        .hand(P0, &[MURDER, DAMNATION])
        .mana(P0, ManaType::Black, 7)
        .build();
    let damned = resolve_stack(&cast(&s, P0, &DAMNATION, vec![], Payment::from_pool()));
    // Rule 702.12b: the indestructible Ooze survives; nothing else is one.
    assert!(tokens(&damned, P0, "").is_empty());

    let s = Scenario::new()
        .battlefield(P0, &[UUGGUU_THE_OMNIPLASM, SCAVENGING_OOZE, GRIZZLY_BEARS])
        .battlefield(P1, &[SCAVENGING_OOZE])
        .hand(P0, &[MURDER, MURDER, MURDER])
        .mana(P0, ManaType::Black, 9)
        .build();
    let kill = |s: &GameState, t| {
        let s = cast(
            s,
            P0,
            &MURDER,
            vec![Target::Object(t)],
            Payment::from_pool(),
        );
        resolve_stack(&s)
    };
    let s = kill(&s, bf(&s, P1, &SCAVENGING_OOZE));
    assert!(tokens(&s, P0, "").is_empty(), "theirs");
    let s = kill(&s, bf(&s, P0, &SCAVENGING_OOZE));
    let oozes = tokens(&s, P0, "Scavenging Ooze");
    assert_eq!(oozes.len(), 2);
    assert_eq!(pt(&s, oozes[0]), (2, 2));
    let s = kill(&s, oozes[0]);
    assert_eq!(tokens(&s, P0, "Scavenging Ooze").len(), 1, "a token");
}

#[test]
fn uugguu_copies_a_legend_as_two_that_arent() {
    let big = CardDefinition::creature(
        OracleId::new("test-ooze"),
        "Test Ooze",
        "{4}{G}",
        &["Ooze"],
        5,
        4,
    )
    .legendary();
    let s = Scenario::new()
        .battlefield(P0, &[UUGGUU_THE_OMNIPLASM])
        .permanent(P0, big)
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let ooze = bf(&s, P0, &OracleId::new("test-ooze"));
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(ooze)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    let two = tokens(&s, P0, "Test Ooze");
    assert_eq!(two.len(), 2);
    for t in two {
        assert_eq!(pt(&s, t), (2, 2));
        assert!(!s.object(t).unwrap().card.is_legendary());
    }
}

#[test]
fn venser_strengthens_creatures_that_took_another_way_in() {
    let plus = CounterKind::PlusOnePlusOne;
    let s = Scenario::new()
        .battlefield(P0, &[VENSER_VISIONARY_TRAVELER, SAVANNAH_LIONS, MANALITH])
        .battlefield(P1, &[HILL_GIANT, FOREST])
        .counters(P0, &SAVANNAH_LIONS, plus.clone(), 1)
        .hand(P0, &[GRIZZLY_BEARS, RESURRECTION, RAISE_THE_ALARM])
        .graveyard(P0, &[CENTAUR_COURSER])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 6)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let venser = bf(&s, P0, &VENSER_VISIONARY_TRAVELER);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let cast_bears = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert_eq!(pt(&cast_bears, bf(&cast_bears, P0, &GRIZZLY_BEARS)), (2, 2));
    let courser = s.find_in_graveyard(P0, &CENTAUR_COURSER).unwrap();
    let back = play(
        &cast_bears,
        P0,
        &RESURRECTION,
        vec![Target::Object(courser)],
    );
    assert_eq!(pt(&back, bf(&back, P0, &CENTAUR_COURSER)), (5, 5));
    let alarm = play(&back, P0, &RAISE_THE_ALARM, vec![]);
    assert_eq!(
        pt(&alarm, tokens(&alarm, P0, "Soldier")[0]),
        (1, 1),
        "a token"
    );

    // +1: gone until the end step, back as a new object.
    let blink = |t: ObjectId| {
        use_ability(
            &s,
            P0,
            &VENSER_VISIONARY_TRAVELER,
            "+1",
            vec![Target::Object(t)],
        )
    };
    assert!(blink(venser).is_err(), "one other");
    assert!(blink(bf(&s, P1, &HILL_GIANT)).is_err());
    let gone = resolve_top(&blink(lions).unwrap());
    assert!(gone.find_on_battlefield(P0, &SAVANNAH_LIONS).is_none());
    let back = through_end_step(&gone);
    let lions = bf(&back, P0, &SAVANNAH_LIONS);
    assert_eq!(counters(&back, lions, &plus), 2);

    // −2: a nonland permanent an opponent controls.
    let bounce = |t: ObjectId| {
        use_ability(
            &s,
            P0,
            &VENSER_VISIONARY_TRAVELER,
            "−2",
            vec![Target::Object(t)],
        )
    };
    assert!(bounce(bf(&s, P1, &FOREST)).is_err());
    assert!(bounce(bf(&s, P0, &MANALITH)).is_err());
    let s = resolve_top(&bounce(bf(&s, P1, &HILL_GIANT)).unwrap());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
}

#[test]
fn the_weaver_king_takes_a_creature_it_milled() {
    let build = |top: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[THE_WEAVER_KING])
            .graveyard(P1, &[SERRA_ANGEL])
            .library(P1, top)
            .unknown_library(P1, 5)
            .build();
        let king = bf(&s, P0, &THE_WEAVER_KING);
        resolve_top(&hit_unblocked(&s, king))
    };
    let s = build(&[GRIZZLY_BEARS, FOREST, HILL_GIANT]);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending)
    };
    assert_eq!(candidates.len(), 2, "not the Angel, there before");
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let s = choose(&s, P0, vec![giant]);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    let s = build(&[FOREST, FOREST, FOREST]);
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

#[test]
fn zagorka_buys_peace_with_sanctums() {
    let s = Scenario::new()
        .battlefield(P0, &[ZAGORKA_MOTHER_OF_SANCTUM])
        .permanent(P0, test_jace())
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .step(Step::PostcombatMain)
        .build();
    let s = resolve_top(&advance_until(&s, |s| s.turn.step == Step::End));
    let s = option(&s, P0, 0);
    let mine = tokens(&s, P0, "Sanctum");
    assert_eq!(mine.len(), 1);
    let land = s.object(mine[0]).unwrap();
    assert!(land.tapped && land.card.is_land());
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let jace = bf(&s, P0, &OracleId::new("test-jace"));
    let combat = |s: &GameState, turn: u32| {
        advance_until(s, |s| {
            s.turn.number == turn && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        })
    };
    let took = option(&s, P1, 0);
    assert_eq!(tokens(&took, P1, "Sanctum").len(), 1);
    let next = combat(&took, 2);
    assert!(try_declare_attack(&next, P1, &[bears], P0).is_err());
    let walker = AttackDeclaration {
        attacker: bears,
        target: AttackTarget::Planeswalker(jace),
    };
    let at_jace = GameAction::declare_attackers(P1, vec![walker]).build();
    assert!(apply(&next, at_jace, &ApplyFlags::NONE).is_ok());

    let refused = option(&s, P1, 1);
    assert!(tokens(&refused, P1, "Sanctum").is_empty());
    assert!(try_declare_attack(&combat(&refused, 2), P1, &[bears], P0).is_ok());
}

#[test]
fn zagorkas_peace_lasts_one_turn() {
    // Zagorka dies meanwhile: the effect stays, for that player's next turn
    // only.
    let s = Scenario::new()
        .battlefield(P0, &[ZAGORKA_MOTHER_OF_SANCTUM])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .hand(P1, &[SAVANNAH_LIONS])
        .step(Step::PostcombatMain)
        .build();
    let s = resolve_top(&advance_until(&s, |s| s.turn.step == Step::End));
    let s = option(&option(&s, P0, 1), P1, 0);
    assert!(tokens(&s, P0, "Sanctum").is_empty(), "each player may");
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let mut s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::End);
    while !s.stack.is_empty() || s.pending.is_some() {
        s = match &s.pending {
            Some(Decision::EffectChoice { player, .. }) => option(&s, *player, 1),
            _ => resolve_top(&s),
        };
    }
    let s = advance_until(&s, |s| {
        s.turn.number == 4 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(try_declare_attack(&s, P1, &[bears], P0).is_ok());
}

/// Sifa Grent: each creature's death drains 1; +1 goads up to two creatures;
/// −6 lets you play the top two cards of the opponent's library for free.
#[test]
fn sifa_grent_drains_goads_and_plays_their_cards() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SIFA_GRENT])
        .counters(P0, &SIFA_GRENT, CounterKind::Loyalty, 2)
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P1, &[FOREST, HILL_GIANT, ISLAND])
        .build();
    let (bears, giant) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let goad = |targets| use_ability(&s, P0, &SIFA_GRENT, "Goad", targets);
    let one = resolve_top(&goad(vec![Target::Object(bears)]).unwrap());
    assert_eq!(one.goaders(bears), vec![P0]);
    assert!(one.goaders(giant).is_empty());
    let two = resolve_top(&goad(vec![Target::Object(bears), Target::Object(giant)]).unwrap());
    assert_eq!(
        (two.goaders(bears), two.goaders(giant)),
        (vec![P0], vec![P0])
    );

    let bolt = vec![Target::Object(bears)];
    let s = resolve_top(&cast(&s, P0, &LIGHTNING_BOLT, bolt, Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));

    let s = resolve_top(&use_ability(&s, P0, &SIFA_GRENT, "exiles the top two", vec![]).unwrap());
    assert_eq!(s.player(P1).library.len(), 1);
    let (land, creature) = (exiled(&s, &FOREST), exiled(&s, &HILL_GIANT));
    let s = act(&s, GameAction::play_land(P0, land).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    let s = resolve_top(&cast_from(&s, P0, creature, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

/// Elda: the first nonlegendary creature spell has demonstrate; a legendary
/// one before it doesn't count, nor does a second one get it.
#[test]
fn elda_gives_the_first_nonlegendary_creature_spell_demonstrate() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ELDA_CONJURER_OF_SPECTACLE])
        .hand(P0, &[ISAMARU_HOUND_OF_KONDA, GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let play = |s: &GameState, card: &OracleId| cast(s, P0, card, vec![], Payment::from_pool());
    let s = play(&s, &ISAMARU_HOUND_OF_KONDA);
    assert_eq!(s.stack.len(), 1, "legendary");
    let s = play(&resolve_top(&s), &GRIZZLY_BEARS);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&option(&resolve_top(&s), P0, 1));
    let bears = |p| s.find_all_on_battlefield(p, &GRIZZLY_BEARS);
    assert_eq!((bears(P0).len(), bears(P1).len()), (2, 1));
    assert!(s.object(bears(P1)[0]).unwrap().card.is_token);
    assert_eq!(play(&s, &HILL_GIANT).stack.len(), 1, "the second one");
}

#[test]
fn massimo_teaches_each_newcomer_a_trick() {
    let s = Scenario::new()
        .hand(P0, &[MASSIMO_THE_MAGICIAN, RAGING_GOBLIN])
        .graveyard(P0, &[LIGHTNING_BOLT, OPT, DIVINATION])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 2)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = play(&s, P0, &MASSIMO_THE_MAGICIAN, vec![]);
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let opt = s.find_in_graveyard(P0, &OPT).unwrap();
    let divination = s.find_in_graveyard(P0, &DIVINATION).unwrap();
    let pick = |c| GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(c)],
    };
    assert!(
        apply(&s, pick(divination), &ApplyFlags::NONE).is_err(),
        "mana value 1"
    );
    let s = resolve_top(&act(&s, pick(opt)));
    let massimo = bf(&s, P0, &MASSIMO_THE_MAGICIAN);
    let s = play(&s, P0, &RAGING_GOBLIN, vec![]);
    // Up to one: with none, the creature gains nothing.
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    let goblin = bf(&none, P0, &RAGING_GOBLIN);
    assert!(hit_unblocked(&none, goblin).stack.is_empty());
    let s = resolve_top(&act(&s, pick(bolt)));
    assert_eq!(s.exile.len(), 2);
    // Each creature copies its own card, and the card stays exiled.
    let hit = hit_unblocked(&s, goblin);
    assert_eq!(hit.player(P1).life, 19);
    let asked = resolve_top(&hit);
    let copy = match &asked.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastCopy { copy, .. },
            ..
        }) => *copy,
        other => panic!("{other:?}"),
    };
    assert_eq!(asked.object(copy).unwrap().card.name, "Lightning Bolt");
    let bolted = cast_from(&asked, P0, copy, vec![Target::Player(P1)], free()).unwrap();
    let bolted = resolve_stack(&bolted);
    assert_eq!(bolted.player(P1).life, 16);
    assert_eq!(bolted.exile.len(), 2);
    let declined = option(&asked, P0, 0);
    assert_eq!(declined.player(P1).life, 19);
    assert!(s.abilities_of(massimo).len() > 1);
}

/// Rule 118.12: three creatures, 3 life and an opponent's three cards, or
/// it is sacrificed.
#[test]
fn tresserhorns_lord_has_a_price() {
    let s = Scenario::new()
        .hand(P0, &[TRESSERHORNS_LORD_RETURNED])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, SAVANNAH_LIONS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 3)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = play(&s, P0, &TRESSERHORNS_LORD_RETURNED, vec![]);
    let s = match &s.pending {
        Some(Decision::TriggerTargets { .. }) => choose_targets(&s, P0, vec![Target::Player(P1)]),
        _ => s,
    };
    let s = resolve_top(&s);
    let refused = resolve_top(&pay(&s, P0, None));
    assert!(
        refused
            .find_on_battlefield(P0, &TRESSERHORNS_LORD_RETURNED)
            .is_none()
    );
    assert_eq!(
        refused.player(P0).hand.len(),
        1,
        "sacrificing him draws a card"
    );
    let three = [GRIZZLY_BEARS, HILL_GIANT, SAVANNAH_LIONS].map(|c| bf(&s, P0, &c));
    let payment = Payment {
        additional: three.map(AdditionalCost::Sacrifice).to_vec(),
        ..Payment::from_pool()
    };
    let s = pay(&s, P0, Some(payment));
    assert_eq!((s.player(P0).life, s.player(P1).hand.len()), (17, 3));
    assert_eq!(s.stack.len(), 3, "each sacrifice draws a card");
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(pt(&s, bf(&s, P0, &TRESSERHORNS_LORD_RETURNED)), (10, 4));
}

/// Rules 303.7 / 614.1a: life gained doubles while she's alive, and her
/// Curse doubles what the opponent loses once she's dead.
#[test]
fn selenia_leaves_a_curse_on_the_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[SELENIA_THE_CURSED_HEART])
        .hand(P0, &[MURDER, LIGHTNING_BOLT, ANGELS_MERCY])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = play(&s, P0, &ANGELS_MERCY, vec![]);
    assert_eq!(s.player(P0).life, 34);
    let selenia = Target::Object(bf(&s, P0, &SELENIA_THE_CURSED_HEART));
    let s = play(&s, P0, &MURDER, vec![selenia]);
    let s = match &s.pending {
        Some(Decision::TriggerTargets { .. }) => choose_targets(&s, P0, vec![Target::Player(P1)]),
        _ => s,
    };
    let s = resolve_top(&s);
    let curse = s.object(tokens(&s, P0, "Selenia's Curse")[0]).unwrap();
    assert_eq!(curse.attached_to_player, Some(P1));
    let c = s.characteristics(curse.id).unwrap();
    assert_eq!(c.types, vec![CardType::Enchantment]);
    assert_eq!(c.subtypes, vec!["Aura", "Curse"]);
    assert_eq!(c.colors, vec![Color::Black]);
    assert_eq!(c.supertypes, vec![Supertype::Legendary]);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 14);
}

/// Whtz: "{3}, {T}: You draw a card and gain 1 life. This ability costs {3}
/// less to activate if you had 200 or more cards in your starting deck."
#[test]
fn whtz_reads_for_free_from_a_deck_of_200() {
    let with = |deck: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[WHTZ_THE_BIBLIOPHILE])
            .library(P0, &[FOREST; 3])
            .starting_deck(P0, deck)
            .starting_deck(P1, 250)
            .build();
        let whtz = bf(&s, P0, &WHTZ_THE_BIBLIOPHILE);
        activate(&s, P0, whtz, 0, vec![], Payment::default()).map(|s| {
            let s = resolve_top(&s);
            (s.player(P0).hand.len(), s.player(P0).life)
        })
    };
    assert_eq!(with(200).unwrap(), (1, 21));
    assert!(with(199).is_err());
}

/// Lyna: a shadow counter gives another creature shadow (as a sorcery), and
/// combat damage to a player by yours with shadow draws a card.
#[test]
fn lyna_gives_shadow_and_draws_for_its_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[LYNA_VEIL_OF_VENGEANCE, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 6)
        .unknown_library(P0, 5)
        .build();
    let lyna = bf(&s, P0, &LYNA_VEIL_OF_VENGEANCE);
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let shadow = |s, id| {
        use_ability(
            s,
            P0,
            &LYNA_VEIL_OF_VENGEANCE,
            "{3}",
            vec![Target::Object(id)],
        )
    };
    assert!(shadow(&s, lyna).is_err(), "another creature");
    let s = resolve_top(&shadow(&s, bears).unwrap());
    assert!(s.has_keyword(bears, Keyword::Shadow));
    let s = attack(&to_declare_attackers(&s), P0, &[lyna, bears, giant], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(resolve_stack(&s).player(P0).hand.len(), 2, "not the Giant");
}

/// Chief Magistrate: "Then if you're the monarch, for each creature token
/// you control, create a token that's a copy of it": the new Goblin too.
#[test]
fn chief_magistrate_doubles_creature_tokens_for_the_monarch() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[CHIEF_MAGISTRATE_OF_MERCADIA])
        .build();
    let s = resolve_stack(&play(&s, P0, &CHIEF_MAGISTRATE_OF_MERCADIA, vec![]));
    assert_eq!(s.monarch, Some(P0));
    let upkeep = |monarch| {
        let s = Scenario::new()
            .turn(3)
            .step(Step::Untap)
            .battlefield(P0, &[CHIEF_MAGISTRATE_OF_MERCADIA])
            .hand(P0, &[RAISE_THE_ALARM])
            .mana(P0, ManaType::White, 2)
            .monarch(monarch)
            .build();
        to_upkeep_trigger(&s)
    };
    let s = resolve_top(&upkeep(P1));
    assert_eq!(tokens(&s, P0, "Goblin").len(), 1, "not the monarch");
    let s = resolve_top(&upkeep(P0));
    let goblins = tokens(&s, P0, "Goblin");
    assert_eq!(goblins.len(), 2);
    for goblin in goblins {
        assert_eq!(pt(&s, goblin), (2, 1));
        assert!(s.has_keyword(goblin, Keyword::Haste));
    }
}
