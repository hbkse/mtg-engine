//! Behaviour tests for the colorless Mirage (MIR) cards: each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Acidic Dagger: the target's combat damage destroys a non-Wall creature
/// but not a Wall; when the target leaves, the Dagger is sacrificed; no
/// activation once blockers are declared.
#[test]
fn acidic_dagger_destroys_what_the_creature_damages() {
    let position = |blocker: OracleId| {
        Scenario::new()
            .battlefield(
                P0,
                &[
                    ACIDIC_DAGGER,
                    LLANOWAR_ELVES,
                    FOREST,
                    FOREST,
                    FOREST,
                    FOREST,
                ],
            )
            .battlefield(P1, &[blocker])
            .build()
    };
    let run = |s: &GameState, blocker: OracleId| {
        let dagger = s.find_on_battlefield(P0, &ACIDIC_DAGGER).unwrap();
        let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
        let theirs = s.find_on_battlefield(P1, &blocker).unwrap();
        let lands = s.permanents_controlled_by(P0)[2..].to_vec();
        let at = || vec![Target::Object(elves)];
        let s = resolve_top(&activate(s, P0, dagger, 0, at(), Payment::tap(&lands)).unwrap());
        let s = attack(&to_declare_attackers(&s), P0, &[elves], P1);
        let s = block(&to_declare_blockers(&s), P1, theirs, elves);
        resolve_stack(&advance_until(&s, |s| s.turn.step == Step::CombatDamage))
    };
    // The Giant kills the Elves too: the Dagger goes with them.
    let s = run(&position(HILL_GIANT), HILL_GIANT);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P0, &ACIDIC_DAGGER).is_none());
    let s = run(&position(WALL_OF_STONE), WALL_OF_STONE);
    assert!(s.find_on_battlefield(P1, &WALL_OF_STONE).is_some());
    assert!(s.find_on_battlefield(P0, &ACIDIC_DAGGER).is_some());
}

#[test]
fn acidic_dagger_only_before_blockers() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[ACIDIC_DAGGER, HILL_GIANT, FOREST, FOREST, FOREST, FOREST],
        )
        .build();
    let dagger = s.find_on_battlefield(P0, &ACIDIC_DAGGER).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let lands = s.permanents_controlled_by(P0)[2..].to_vec();
    let go = |s: &GameState| {
        activate(
            s,
            P0,
            dagger,
            0,
            vec![Target::Object(giant)],
            Payment::tap(&lands),
        )
        .is_ok()
    };
    assert!(go(&s));
    let s = attack(&to_declare_attackers(&s), P0, &[giant], P1);
    assert!(go(&s));
    assert!(!go(
        &advance_until(&s, |s| s.turn.step == Step::DeclareBlockers)
    ));
    assert!(!go(
        &advance_until(&s, |s| s.turn.step == Step::PostcombatMain)
    ));
}

/// Basalt Golem: no artifact creature blocks it; a blocker is sacrificed at
/// end of combat and its controller gets a 0/2 Wall, unless it's gone.
#[test]
fn basalt_golem_turns_blockers_into_walls() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BASALT_GOLEM])
        .battlefield(P1, &[AIR_ELEMENTAL, ORNITHOPTER, LLANOWAR_ELVES])
        .build();
    let find = |c: &OracleId| s.find_on_battlefield(P1, c).unwrap();
    let golem = s.find_on_battlefield(P0, &BASALT_GOLEM).unwrap();
    let (air, thopter, elves) = (
        find(&AIR_ELEMENTAL),
        find(&ORNITHOPTER),
        find(&LLANOWAR_ELVES),
    );
    let s = to_declare_blockers(&attack(&s, P0, &[golem], P1));
    assert!(try_declare_blocks(&s, P1, &[(thopter, golem)]).is_err());
    let after = |blocker| {
        let s = try_declare_blocks(&s, P1, &[(blocker, golem)]).unwrap();
        let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
        let walls: Vec<ObjectId> = s
            .permanents_controlled_by(P1)
            .into_iter()
            .filter(|id| s.object(*id).unwrap().card.name == "Wall Token")
            .collect();
        (s, walls)
    };
    let (s, walls) = after(elves);
    assert!(s.find_on_battlefield(P1, &LLANOWAR_ELVES).is_none());
    assert!(walls.is_empty(), "they died, so weren't sacrificed");
    let (s, walls) = after(air);
    assert!(s.find_on_battlefield(P1, &AIR_ELEMENTAL).is_none());
    assert_eq!(walls.len(), 1);
    let wall = walls[0];
    assert!(s.has_keyword(wall, Keyword::Defender));
    assert_eq!((s.power(wall), s.toughness(wall)), (Some(0), Some(2)));
    assert!(
        s.characteristics(wall)
            .unwrap()
            .has_type(CardType::Artifact)
    );
}

/// Mangara's Tome: five cards found and exiled face down; {2} turns the
/// next draw into one of them, and a draw into nothing once they're gone.
#[test]
fn mangaras_tome_replaces_draws_with_its_pile() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .hand(P0, &[MANGARAS_TOME, DIVINATION])
        .library(
            P0,
            &[
                SHOCK,
                FOREST,
                HILL_GIANT,
                COUNTERSPELL,
                SOL_RING,
                PLAINS,
                PLAINS,
                PLAINS,
            ],
        )
        .mana(P0, ManaType::Colorless, 9)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_stack(&cast(&s, P0, &MANGARAS_TOME, vec![], Payment::from_pool()));
    let picked = s.player(P0).library[..5].to_vec();
    let s = choose(&s, P0, picked);
    let pile = exiled_owned_by(&s, P0);
    assert_eq!(pile.len(), 5);
    assert!(pile.iter().all(|id| s.object(*id).unwrap().face_down));
    assert_eq!(s.player(P0).library.len(), 3);
    let tome = s.find_on_battlefield(P0, &MANGARAS_TOME).unwrap();
    let i = ability_index(&s, tome, "next time you would draw");
    let s = resolve_top(&activate(&s, P0, tome, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
    // One card from the pile, one drawn.
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(exiled_owned_by(&s, P0).len(), 4);
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Phyrexian Dreadnought: kept by sacrificing creatures with total power 12
/// or more (itself among them if you like), all at once, else sacrificed.
#[test]
fn phyrexian_dreadnought_wants_twelve_power() {
    let enter = |mine: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[PHYREXIAN_DREADNOUGHT])
            .battlefield(P0, mine)
            .mana(P0, ManaType::Colorless, 1)
            .build();
        resolve_stack(&cast(
            &s,
            P0,
            &PHYREXIAN_DREADNOUGHT,
            vec![],
            Payment::from_pool(),
        ))
    };
    let giants = [
        HILL_GIANT,
        HILL_GIANT,
        HILL_GIANT,
        HILL_GIANT,
        GRIZZLY_BEARS,
    ];
    let s = enter(&giants);
    let mine = s.permanents_controlled_by(P0);
    let s1 = option(&s, P0, 0);
    let few = GameAction::ChooseObjects {
        player: P0,
        objects: mine[..3].to_vec(),
    };
    assert!(apply(&s1, few, &ApplyFlags::NONE).is_err());
    let s1 = choose(&s1, P0, mine[..4].to_vec());
    assert!(s1.find_on_battlefield(P0, &PHYREXIAN_DREADNOUGHT).is_some());
    assert_eq!(s1.permanents_controlled_by(P0).len(), 2);
    let s2 = option(&s, P0, 1);
    assert!(s2.find_on_battlefield(P0, &PHYREXIAN_DREADNOUGHT).is_none());
    assert_eq!(s2.permanents_controlled_by(P0).len(), 5);
}

/// Ventifact Bottle: X charge counters; at your first main phase it's
/// tapped and they become that much {C}.
#[test]
fn ventifact_bottle_saves_mana_for_a_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[VENTIFACT_BOTTLE])
        .mana(P0, ManaType::Green, 4)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bottle = s.find_on_battlefield(P0, &VENTIFACT_BOTTLE).unwrap();
    let s = resolve_top(&activate_x(&s, P0, bottle, 0, vec![], Payment::from_pool(), 3).unwrap());
    let charge = CounterKind::Named("charge".into());
    assert_eq!(s.object(bottle).unwrap().counters.get(&charge), Some(&3));
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 3);
    assert!(s.object(bottle).unwrap().tapped);
    assert!(
        s.object(bottle)
            .unwrap()
            .counters
            .get(&charge)
            .is_none_or(|n| *n == 0)
    );
}

/// Unerring Sling: the power of the creature tapped for it, to a flier in
/// combat only.
#[test]
fn unerring_sling_throws_a_creatures_power() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[UNERRING_SLING, HILL_GIANT, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[AIR_ELEMENTAL, SERRA_ANGEL])
        .build();
    let find = |p, c: &OracleId| s.find_on_battlefield(p, c).unwrap();
    let (sling, giant) = (find(P0, &UNERRING_SLING), find(P0, &HILL_GIANT));
    let (air, angel) = (find(P1, &AIR_ELEMENTAL), find(P1, &SERRA_ANGEL));
    let plains = s.permanents_controlled_by(P0)[2..].to_vec();
    let s = act(&attack(&s, P1, &[air], P0), GameAction::pass(P1));
    let go = |target| {
        let payment = Payment {
            additional: vec![AdditionalCost::Tap(vec![giant])],
            ..Payment::tap(&plains)
        };
        activate(&s, P0, sling, 0, vec![Target::Object(target)], payment)
    };
    assert!(go(angel).is_err());
    let s = resolve_top(&go(air).unwrap());
    assert_eq!(s.object(air).unwrap().damage, 3);
    assert!(s.object(giant).unwrap().tapped);
}

/// Lion's Eye Diamond: the hand and the Diamond for three mana of a color,
/// and only when an instant could be cast: not while paying for a spell.
#[test]
fn lions_eye_diamond_only_as_an_instant() {
    let s = Scenario::new()
        .battlefield(P0, &[LIONS_EYE_DIAMOND])
        .hand(P0, &[HILL_GIANT, SHOCK])
        .build();
    let diamond = s.find_on_battlefield(P0, &LIONS_EYE_DIAMOND).unwrap();
    let source = ManaSource::new(diamond, 0, Some(ManaType::Red));
    let paying = Payment {
        mana_sources: vec![source],
        ..Payment::default()
    };
    assert!(try_cast(&s, P0, &SHOCK, vec![Target::Player(P1)], paying).is_err());
    let s = activate_for_mana(&s, P0, diamond, 0, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 3);
    assert_eq!(s.player(P0).hand.len(), 0);
    assert_eq!(s.player(P0).graveyard.len(), 3);
}
