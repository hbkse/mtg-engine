//! Behaviour tests for the white Commander 2020 (C20) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn counters(s: &GameState, id: ObjectId, kind: &str) -> u32 {
    s.object(id)
        .and_then(|o| o.counters.get(&CounterKind::Named(kind.into())).copied())
        .unwrap_or(0)
}

/// How many creatures the player controls.
fn creatures(s: &GameState, player: PlayerId) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && s.is_creature(o.id))
        .count()
}

/// The alternative cost printed on the card ("without paying its mana cost").
fn printed_free() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::default()
    }
}

// ----- Avenging Huntbonder -----

/// Another target attacking creature: not itself, not one that stayed home;
/// a counter, so it keeps double strike.
#[test]
fn avenging_huntbonder_puts_a_double_strike_counter_on_another_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[AVENGING_HUNTBONDER, GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL],
        )
        .build();
    let [bonder, bears, giant, angel] =
        [AVENGING_HUNTBONDER, GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL].map(|c| bf(&s, P0, &c));
    let s = attack(&s, P0, &[bonder, bears, giant], P1);
    let refuse = |t| {
        let a = GameAction::ChooseTargets {
            player: P0,
            targets: vec![obj(t)],
        };
        apply(&s, a, &ApplyFlags::NONE).is_err()
    };
    assert!(refuse(bonder) && refuse(angel));
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    assert_eq!(counters(&s, bears, "double strike"), 1);
    assert!(s.has_keyword(bears, Keyword::DoubleStrike));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 20 - 6 - 4 - 3);
}

// ----- Call the Coppercoats -----

#[test]
fn call_the_coppercoats_counts_the_target_opponents_creatures() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[HILL_GIANT])
            .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL, FOREST])
            .hand(P0, &[CALL_THE_COPPERCOATS]),
        P0,
    )
    .build();
    let pool = Payment::from_pool;
    let you = vec![Target::Player(P0)];
    assert!(try_cast(&s, P0, &CALL_THE_COPPERCOATS, you, pool()).is_err());
    // The same target can't be chosen twice (115.3).
    let twice = vec![Target::Player(P1); 2];
    assert!(try_cast(&s, P0, &CALL_THE_COPPERCOATS, twice, pool()).is_err());
    let after = play(&s, P0, &CALL_THE_COPPERCOATS, vec![Target::Player(P1)]);
    assert_eq!(creatures(&after, P0), 3);
    let token = after.permanents().find(|o| o.card.is_token).unwrap();
    assert_eq!(pt(&after, token.id), (1, 1));
    assert!(token.card.subtypes.contains(&"Soldier".to_string()));
    // The ruling: it may be cast with no targets.
    let none = play(&s, P0, &CALL_THE_COPPERCOATS, vec![]);
    assert_eq!(creatures(&none, P0), 1);
}

// ----- Cartographer's Hawk -----

fn hawk(mine: &[OracleId], theirs: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[CARTOGRAPHERS_HAWK])
        .battlefield(P0, mine)
        .battlefield(P1, theirs)
        .library(P0, &[ISLAND, PLAINS, SAVANNAH])
        .build();
    let hawk = bf(&s, P0, &CARTOGRAPHERS_HAWK);
    hit_unblocked(&s, hawk)
}

/// "A Plains card" needn't be basic.
#[test]
fn cartographers_hawk_returns_to_fetch_a_plains() {
    let s = hawk(&[FOREST], &[FOREST, FOREST]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &CARTOGRAPHERS_HAWK).is_some());
    let declined = option(&s, P0, 0);
    assert!(declined.pending.is_none());
    let s = option(&s, P0, 1);
    let savannah = find_in_library(&s, P0, &SAVANNAH).unwrap();
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let pick = |id| GameAction::ChooseObjects {
        player: P0,
        objects: vec![id],
    };
    assert!(apply(&s, pick(island), &ApplyFlags::NONE).is_err());
    let s = act(&s, pick(savannah));
    assert!(s.object(bf(&s, P0, &SAVANNAH)).unwrap().tapped);
}

#[test]
fn cartographers_hawk_needs_an_opponent_with_more_lands_as_it_hits() {
    let s = hawk(&[FOREST, FOREST], &[FOREST, FOREST]);
    assert!(s.stack.is_empty());
    // No "if": losing the lead before it resolves changes nothing.
    let s = hawk(&[FOREST], &[FOREST, FOREST]);
    let mut s = s;
    let land = bf(&s, P1, &FOREST);
    s.object_mut(land).unwrap().controller = P0;
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &CARTOGRAPHERS_HAWK).is_some());
}

/// The ruling: if it left, it isn't returned from its new zone, so there's
/// nothing to pay off.
#[test]
fn cartographers_hawk_that_died_searches_for_nothing() {
    let s = hawk(&[FOREST], &[FOREST, FOREST]);
    let id = bf(&s, P0, &CARTOGRAPHERS_HAWK);
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .add_to(&s);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![obj(id)]);
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P0, &CARTOGRAPHERS_HAWK).is_some());
}

// ----- Dismantling Wave -----

#[test]
fn dismantling_wave_destroys_up_to_one_of_the_opponents() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[SOL_RING])
            .battlefield(P1, &[BONESPLITTER, GLORIOUS_ANTHEM, GRIZZLY_BEARS])
            .hand(P0, &[DISMANTLING_WAVE]),
        P0,
    )
    .build();
    let [ring] = [SOL_RING].map(|c| bf(&s, P0, &c));
    let [splitter, anthem, bears] =
        [BONESPLITTER, GLORIOUS_ANTHEM, GRIZZLY_BEARS].map(|c| bf(&s, P1, &c));
    let tries = |t: Vec<ObjectId>| {
        let targets = t.into_iter().map(obj).collect();
        try_cast(&s, P0, &DISMANTLING_WAVE, targets, Payment::from_pool())
    };
    assert!(tries(vec![ring]).is_err());
    assert!(tries(vec![bears]).is_err());
    assert!(tries(vec![splitter, anthem]).is_err());
    assert!(tries(vec![]).is_ok());
    let s = resolve_top(&tries(vec![anthem]).unwrap());
    assert!(s.find_on_battlefield(P1, &GLORIOUS_ANTHEM).is_none());
    assert!(s.find_on_battlefield(P1, &BONESPLITTER).is_some());
}

/// The trigger resolves before the draw, and hits everyone's.
#[test]
fn dismantling_wave_cycled_destroys_them_all() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[SOL_RING])
            .battlefield(P1, &[BONESPLITTER, GLORIOUS_ANTHEM, GRIZZLY_BEARS])
            .library(P0, &[FOREST])
            .hand(P0, &[DISMANTLING_WAVE]),
        P0,
    )
    .build();
    let s = resolve_top(&cycle(&s, P0, &DISMANTLING_WAVE));
    assert!(s.find_in_hand(P0, &FOREST).is_none());
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_none());
    assert!(s.find_on_battlefield(P1, &BONESPLITTER).is_none());
    assert!(s.find_on_battlefield(P1, &GLORIOUS_ANTHEM).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Flawless Maneuver -----

/// No card is anyone's commander outside a Commander game (903.3), so it
/// costs its mana.
#[test]
fn flawless_maneuver_makes_your_creatures_indestructible() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[FLAWLESS_MANEUVER]),
        P0,
    )
    .build();
    assert!(try_cast(&s, P0, &FLAWLESS_MANEUVER, vec![], printed_free()).is_err());
    let s = play(&s, P0, &FLAWLESS_MANEUVER, vec![]);
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    assert!(!s.has_keyword(giant, Keyword::Indestructible));
    let s = through_end_step(&s);
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(!s.has_keyword(bears, Keyword::Indestructible));
}

/// The free spells, were your creature a commander (none is in a two-player
/// game, rule 903.3): anyone's will do, but you must control it (the rulings).
#[test]
fn the_free_spells_cost_nothing_while_you_control_a_commander() {
    for card in [
        FLAWLESS_MANEUVER,
        FIERCE_GUARDIANSHIP,
        DEADLY_ROLLICK,
        DEFLECTING_SWAT,
    ] {
        for (controller, free) in [(P0, true), (P1, false)] {
            let s = plenty(
                Scenario::new()
                    .active_player(P1)
                    .battlefield(controller, &[GRIZZLY_BEARS])
                    .card_in_hand(P0, with_commanders(&card))
                    .hand(P1, &[SHOCK]),
                P1,
            )
            .build();
            let bears = bf(&s, controller, &GRIZZLY_BEARS);
            let s = cast(&s, P1, &SHOCK, vec![obj(bears)], Payment::from_pool());
            let shock = s.stack[0].source_object();
            let s = act(&s, GameAction::pass(P1));
            let targets = if card == FLAWLESS_MANEUVER {
                vec![]
            } else if card == DEADLY_ROLLICK {
                vec![obj(bears)]
            } else {
                vec![obj(shock)]
            };
            let paid = try_cast(&s, P0, &card, targets, printed_free());
            assert_eq!(paid.is_ok(), free, "{card}");
        }
    }
}

// ----- Herald of the Forgotten -----

#[test]
fn herald_of_the_forgotten_returns_permanent_cards_with_cycling() {
    let s = plenty(
        Scenario::new()
            .graveyard(
                P0,
                &[
                    DRANNITH_HEALER,
                    IMPOSING_VANTASAUR,
                    STARTLING_DEVELOPMENT,
                    GRIZZLY_BEARS,
                ],
            )
            .graveyard(P1, &[VALIANT_RESCUER])
            .hand(P0, &[HERALD_OF_THE_FORGOTTEN]),
        P0,
    )
    .build();
    let s = play(&s, P0, &HERALD_OF_THE_FORGOTTEN, vec![]);
    let mine = |c| obj(s.find_in_graveyard(P0, &c).unwrap());
    let wrong = [
        mine(STARTLING_DEVELOPMENT),
        mine(GRIZZLY_BEARS),
        obj(s.find_in_graveyard(P1, &VALIANT_RESCUER).unwrap()),
    ];
    for t in wrong {
        let a = GameAction::ChooseTargets {
            player: P0,
            targets: vec![t],
        };
        assert!(apply(&s, a, &ApplyFlags::NONE).is_err());
    }
    let both = vec![mine(DRANNITH_HEALER), mine(IMPOSING_VANTASAUR)];
    let s = resolve_top(&choose_targets(&s, P0, both));
    assert_eq!(creatures(&s, P0), 3);
}

#[test]
fn herald_of_the_forgotten_must_be_cast() {
    let s = plenty(
        Scenario::new()
            .graveyard(P0, &[DRANNITH_HEALER, HERALD_OF_THE_FORGOTTEN])
            .hand(P0, &[REANIMATE]),
        P0,
    )
    .build();
    let herald = s.find_in_graveyard(P0, &HERALD_OF_THE_FORGOTTEN).unwrap();
    let s = play(&s, P0, &REANIMATE, vec![obj(herald)]);
    assert!(
        s.find_on_battlefield(P0, &HERALD_OF_THE_FORGOTTEN)
            .is_some()
    );
    assert!(s.pending.is_none() && s.stack.is_empty());
}

// ----- Trynn, Champion of Freedom -----

#[test]
fn trynn_makes_a_soldier_if_you_attacked() {
    let start = Scenario::new()
        .battlefield(P0, &[TRYNN_CHAMPION_OF_FREEDOM, GRIZZLY_BEARS])
        .build();
    let end = |s: &GameState| {
        let s = advance_until(s, |s| s.turn.step == Step::End);
        resolve_stack(&s)
    };
    assert_eq!(creatures(&end(&start), P0), 2);
    let s = at_declare_attackers(&start);
    let both = [
        bf(&s, P0, &GRIZZLY_BEARS),
        bf(&s, P0, &TRYNN_CHAMPION_OF_FREEDOM),
    ];
    // Once, however many attacked.
    let s = end(&attack(&s, P0, &both, P1));
    assert_eq!(creatures(&s, P0), 3);
}

// ----- Verge Rangers -----

#[test]
fn verge_rangers_plays_lands_from_the_top_while_behind_on_lands() {
    let at = |mine: &[OracleId], theirs: &[OracleId], top: OracleId| {
        plenty(
            Scenario::new()
                .battlefield(P0, &[VERGE_RANGERS])
                .battlefield(P0, mine)
                .battlefield(P1, theirs)
                .library(P0, &[top, FOREST]),
            P0,
        )
        .build()
    };
    let play_top = |s: &GameState| {
        let top = s.player(P0).library[0];
        apply(s, GameAction::play_land(P0, top).build(), &ApplyFlags::NONE)
    };
    let behind = at(&[FOREST], &[FOREST, FOREST], PLAINS);
    let s = play_top(&behind).unwrap();
    assert!(s.find_on_battlefield(P0, &PLAINS).is_some());
    // Even now, and no land play is left either.
    assert!(play_top(&s).is_err());
    assert!(play_top(&at(&[FOREST], &[FOREST], PLAINS)).is_err());
    let bears = at(&[FOREST], &[FOREST, FOREST], GRIZZLY_BEARS);
    let top = bears.player(P0).library[0];
    assert!(cast_from(&bears, P0, top, vec![], Payment::from_pool()).is_err());
    // You may look at the top card any time; your opponent can't.
    let seen = |viewer| {
        let view = bears.view_for(viewer);
        view.object(top)
            .is_some_and(|o| o.card.oracle_id.as_ref() == Some(&GRIZZLY_BEARS))
    };
    assert!(seen(P0) && !seen(P1));
}

// ----- Vitality Hunter -----

#[test]
fn vitality_hunter_puts_lifelink_counters_on_up_to_x_creatures() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[VITALITY_HUNTER, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL]),
        P0,
    )
    .build();
    let hunter = bf(&s, P0, &VITALITY_HUNTER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let i = ability_index(&s, hunter, "onstrosity");
    let monstrosity = |s: &GameState, x| {
        resolve_top(&activate_x(s, P0, hunter, i, vec![], Payment::from_pool(), x).unwrap())
    };
    let s = monstrosity(&s, 2);
    assert_eq!(pt(&s, hunter), (5, 6));
    assert!(is_monstrous(&s, hunter));
    let three = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(bears), obj(giant), obj(angel)],
    };
    assert!(apply(&s, three, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears), obj(giant)]));
    for id in [bears, giant] {
        assert_eq!(counters(&s, id, "lifelink"), 1);
        assert!(s.has_keyword(id, Keyword::Lifelink));
    }
    assert!(!s.has_keyword(angel, Keyword::Lifelink));
    // Already monstrous: nothing happens.
    let s = monstrosity(&s, 1);
    assert_eq!(pt(&s, hunter), (5, 6));
    assert!(s.pending.is_none() && s.stack.is_empty());
}

// ----- Martial Impetus -----

/// "Your opponents": only those attacking the Aura's controller's opponent
/// get the bonus, whoever attacks; and not the enchanted creature again.
#[test]
fn martial_impetus_pumps_the_others_attacking_your_opponents() {
    let game = |turn: PlayerId| {
        let team = [HILL_GIANT, GRIZZLY_BEARS, SERRA_ANGEL];
        plenty(
            Scenario::new()
                .battlefield(turn, &team)
                .hand(P0, &[MARTIAL_IMPETUS])
                .unknown_library(P0, 3)
                .unknown_library(P1, 3),
            P0,
        )
        .build()
    };
    let size = |s: &GameState, id| (s.power(id).unwrap(), s.toughness(id).unwrap());

    let s = game(P0);
    let [giant, bears, angel] = [HILL_GIANT, GRIZZLY_BEARS, SERRA_ANGEL].map(|c| bf(&s, P0, &c));
    let s = play(&s, P0, &MARTIAL_IMPETUS, vec![obj(giant)]);
    assert_eq!((size(&s, giant), s.goaders(giant)), ((4, 4), vec![P0]));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let none = GameAction::declare_attackers(P0, vec![]).build();
    assert!(apply(&s, none, &ApplyFlags::NONE).is_err(), "it's goaded");
    let s = resolve_top(&attack(&s, P0, &[giant, bears], P1));
    assert_eq!(size(&s, giant), (4, 4));
    assert_eq!(size(&s, bears), (3, 3));
    assert_eq!(size(&s, angel), (4, 4), "it isn't attacking");

    // An opponent's creatures attacking you aren't.
    let s = game(P1);
    let [giant, bears] = [HILL_GIANT, GRIZZLY_BEARS].map(|c| bf(&s, P1, &c));
    let s = play(&s, P0, &MARTIAL_IMPETUS, vec![obj(giant)]);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P1, &[giant, bears], P0));
    assert_eq!((size(&s, giant), size(&s, bears)), ((4, 4), (2, 2)));
}

// ----- Partner with -----

/// Rule 702.124j and the rulings: as each of the four enters, target player
/// may search their own library for its partner, reveal it and put it into
/// their hand, then shuffles.
#[test]
fn partner_with_finds_the_partner_in_the_target_players_library() {
    for (card, partner) in [
        (TRYNN_CHAMPION_OF_FREEDOM, "Silvar, Devourer of the Free"),
        (HALDAN_AVID_ARCANIST, "Pako, Arcane Retriever"),
        (NIKARA_LAIR_SCAVENGER, "Yannik, Scavenging Sentinel"),
        (BRALLIN_SKYSHARK_RIDER, "Shabraz, the Skyshark"),
    ] {
        // Player 1's partner goes into their library first.
        let other = OracleId::new("test-partner");
        let hide = Effect::PutIntoLibrary {
            what: Objects::Matching(ObjectFilter::in_zone(FilterZone::Hand).named(partner)),
            position: LibraryPosition::Top,
        };
        let s = Scenario::new()
            .card_in_hand(
                P1,
                CardDefinition::creature(other.clone(), partner, "{2}", &["Beast"], 2, 2),
            )
            .card_in_hand(
                P0,
                CardDefinition::sorcery(OracleId::new("test-hide"), "Hide", "{0}")
                    .spell(vec![], hide),
            )
            .hand(P0, std::slice::from_ref(&card))
            .library(P1, &[FOREST, ISLAND]);
        let s = plenty(s, P0).build();
        let s = play(&s, P0, &OracleId::new("test-hide"), vec![]);
        assert_eq!(s.player(P1).library.len(), 3);
        let s = play(&s, P0, &card, vec![]);
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
        let declined = option(&s, P1, 0);
        assert_eq!(declined.player(P1).library.len(), 3);
        let s = option(&s, P1, 1);
        let found = find_in_library(&s, P1, &other).unwrap();
        let s = choose(&s, P1, vec![found]);
        assert!(s.find_in_hand_named(P1, partner).is_some(), "{partner}");
        assert_eq!(s.player(P1).library.len(), 2);
    }
}
