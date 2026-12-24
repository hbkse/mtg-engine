//! Behaviour tests for the blue Commander 2014 (C14) cards, checked against
//! their Oracle texts and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// `player`'s permanents named `name`.
fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.characteristics(*id).unwrap().name.starts_with(name))
        .collect()
}

fn tapped(s: &GameState, id: ObjectId) -> bool {
    s.object(id).unwrap().tapped
}

fn at(s: &GameState, turn: u32, step: Step) -> GameState {
    advance_until(s, |s| {
        s.turn.number == turn && s.turn.step == step && s.priority.is_some()
    })
}

/// Well of Ideas: two cards as it enters; one more in each other player's
/// draw step, two more in its controller's.
#[test]
fn well_of_ideas_draws_for_everyone() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[WELL_OF_IDEAS])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10),
        P0,
    )
    .build();
    let s = resolve_top(&play(&s, P0, &WELL_OF_IDEAS, vec![]));
    assert_eq!(s.player(P0).hand.len(), 2);
    let s = at(&s, 2, Step::PrecombatMain);
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (2, 2));
    let s = at(&s, 3, Step::PrecombatMain);
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (5, 2));
}

/// Stormsurge Kraken: with no commander, a 5/5 with hexproof that draws
/// nothing when it's blocked.
#[test]
fn stormsurge_kraken_without_a_commander() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[STORMSURGE_KRAKEN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let (kraken, bears) = (bf(&s, P0, &STORMSURGE_KRAKEN), bf(&s, P1, &GRIZZLY_BEARS));
    assert_eq!(pt(&s, kraken), (5, 5));
    assert!(s.has_keyword(kraken, Keyword::Hexproof));
    let s = to_declare_blockers(&attack(&s, P0, &[kraken], P1));
    let s = block(&s, P1, bears, kraken);
    assert!(s.stack.is_empty());
}

/// Breaching Leviathan, cast from hand: every nonblue creature (its
/// controller's too, tapped already or not) is tapped and skips its
/// controller's next untap step.
#[test]
fn breaching_leviathan_freezes_the_nonblue_creatures() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[AIR_ELEMENTAL])
            .battlefield_tapped(P1, &[HILL_GIANT])
            .hand(P0, &[BREACHING_LEVIATHAN])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10),
        P0,
    )
    .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let s = resolve_top(&play(&s, P0, &BREACHING_LEVIATHAN, vec![]));
    assert!(tapped(&s, bears) && tapped(&s, giant));
    assert!(!tapped(&s, bf(&s, P1, &AIR_ELEMENTAL)));
    assert!(!tapped(&s, bf(&s, P0, &BREACHING_LEVIATHAN)));
    let s = at(&s, 2, Step::PrecombatMain);
    assert!(tapped(&s, giant), "their next untap step");
    let s = at(&s, 3, Step::PrecombatMain);
    assert!(tapped(&s, bears), "yours");
    let s = at(&s, 4, Step::PrecombatMain);
    assert!(!tapped(&s, giant));
    let s = at(&s, 5, Step::PrecombatMain);
    assert!(!tapped(&s, bears));
}

/// Dulcet Sirens: the target creature must attack the target opponent, not
/// a planeswalker of theirs (the ruling); you aren't an opponent.
#[test]
fn dulcet_sirens_makes_a_creature_attack_an_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[DULCET_SIRENS, GRIZZLY_BEARS, HILL_GIANT])
        .permanent(P1, test_jace())
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let lure = |who| {
        let targets = vec![Target::Object(bears), Target::Player(who)];
        use_ability(&s, P0, &DULCET_SIRENS, "attacks target opponent", targets)
    };
    assert!(lure(P0).is_err());
    let t = to_declare_attackers(&resolve_top(&lure(P1).unwrap()));
    assert!(try_declare_attack(&t, P0, &[], P1).is_err());
    assert!(try_declare_attack(&t, P0, &[bf(&t, P0, &HILL_GIANT)], P1).is_err());
    let jace = t.permanents_controlled_by(P1)[0];
    let at_jace = vec![AttackDeclaration {
        attacker: bears,
        target: AttackTarget::Planeswalker(jace),
    }];
    let at_jace = GameAction::declare_attackers(P0, at_jace).build();
    assert!(apply(&t, at_jace, &ApplyFlags::NONE).is_err());
    assert!(try_declare_attack(&t, P0, &[bears], P1).is_ok());
}

/// Dulcet Sirens: another player's creature may be targeted, but it can't
/// attack its own controller, so nothing is forced on their turn.
#[test]
fn dulcet_sirens_on_their_turn_forces_nothing_at_themselves() {
    let s = plenty(
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[DULCET_SIRENS])
            .battlefield(P1, &[GRIZZLY_BEARS]),
        P0,
    )
    .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = act(&s, GameAction::pass(P1));
    let targets = vec![Target::Object(bears), Target::Player(P1)];
    let s = use_ability(&s, P0, &DULCET_SIRENS, "attacks target opponent", targets).unwrap();
    let s = to_declare_attackers(&resolve_top(&s));
    assert!(try_declare_attack(&s, P1, &[], P0).is_ok());
}

/// Dulcet Sirens: morph {U}.
#[test]
fn dulcet_sirens_morphs() {
    let s = Scenario::new()
        .hand(P0, &[DULCET_SIRENS])
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let id = s.find_in_hand(P0, &DULCET_SIRENS).unwrap();
    let morph = Payment {
        alternative: Some(AlternativeCost::Morph),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, id, vec![], morph).unwrap());
    let down = s.permanents_controlled_by(P0)[0];
    assert_eq!(pt(&s, down), (2, 2));
    let s = turn_face_up(&s, P0, down, 0);
    assert_eq!(pt(&s, down), (1, 3));
}

/// Domineering Will: the target player gains control of the creatures; they
/// untap, and block if able (the ones that can't aren't asked to).
#[test]
fn domineering_will_takes_blockers() {
    let s = plenty(
        Scenario::new()
            .active_player(P1)
            .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
            .battlefield_tapped(P1, &[GOBLIN_PIKER])
            .hand(P0, &[DOMINEERING_WILL])
            .unknown_library(P0, 3),
        P0,
    )
    .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let (giant, piker) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &GOBLIN_PIKER));
    let s = act(&s, GameAction::pass(P1));
    let targets = vec![
        Target::Player(P0),
        Target::Object(giant),
        Target::Object(piker),
    ];
    let s = play(&s, P0, &DOMINEERING_WILL, targets);
    for taken in [giant, piker] {
        assert_eq!(s.object(taken).unwrap().controller, P0);
        assert!(!tapped(&s, taken));
    }
    let s = attack(&to_declare_attackers(&s), P1, &[bears], P0);
    let s = to_declare_blockers(&s);
    let blocks = |blockers: &[ObjectId]| {
        let blocks = blockers
            .iter()
            .map(|b| BlockDeclaration {
                blocker: *b,
                attacker: bears,
            })
            .collect();
        let blocks = GameAction::declare_blockers(P0, blocks).build();
        apply(&s, blocks, &ApplyFlags::NONE)
    };
    assert!(blocks(&[]).is_err());
    assert!(blocks(&[giant]).is_err(), "both are able");
    let s = blocks(&[giant, piker]).unwrap();
    let s = at(&s, 2, Step::Upkeep);
    assert_eq!(s.object(giant).unwrap().controller, P1);
}

/// Domineering Will: only nonattacking creatures; up to three, or none.
#[test]
fn domineering_will_cant_target_attackers() {
    let s = plenty(
        Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
            .hand(P0, &[DOMINEERING_WILL]),
        P0,
    )
    .build();
    let (bears, giant) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let s = act(&attack(&s, P1, &[bears], P0), GameAction::pass(P1));
    let will = |at: Option<ObjectId>| {
        let mut targets = vec![Target::Player(P0)];
        targets.extend(at.map(Target::Object));
        try_cast(&s, P0, &DOMINEERING_WILL, targets, Payment::from_pool())
    };
    assert!(will(Some(bears)).is_err());
    assert!(will(Some(giant)).is_ok());
    assert!(will(None).is_ok());
}

/// Intellectual Offering: three cards each, and both players' nonland
/// permanents untap.
#[test]
fn intellectual_offering_draws_and_untaps_for_both() {
    let s = plenty(
        Scenario::new()
            .battlefield_tapped(P0, &[SOL_RING, FOREST])
            .battlefield_tapped(P1, &[GRIZZLY_BEARS, ISLAND])
            .hand(P0, &[INTELLECTUAL_OFFERING])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
        P0,
    )
    .build();
    let s = play(&s, P0, &INTELLECTUAL_OFFERING, vec![]);
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (3, 3));
    assert!(!tapped(&s, bf(&s, P0, &SOL_RING)) && !tapped(&s, bf(&s, P1, &GRIZZLY_BEARS)));
    assert!(tapped(&s, bf(&s, P0, &FOREST)) && tapped(&s, bf(&s, P1, &ISLAND)));
}

/// Stitcher Geralf: up to two of the creature cards either player milled,
/// and only those; the Zombie has their total power.
#[test]
fn stitcher_geralf_stitches_what_was_milled() {
    let s = Scenario::new()
        .battlefield(P0, &[STITCHER_GERALF])
        .graveyard(P0, &[GOBLIN_PIKER])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT, FOREST, SERRA_ANGEL])
        .library(P1, &[SERRA_ANGEL, SOL_RING, ISLAND, FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = use_ability(&s, P0, &STITCHER_GERALF, "mills three cards", vec![]).unwrap();
    let asked = resolve_top(&s);
    let here = |p, card: &OracleId| asked.find_in_graveyard(p, card).unwrap();
    let (giant, angel) = (here(P0, &HILL_GIANT), here(P1, &SERRA_ANGEL));
    let picks = |objects: Vec<ObjectId>| {
        let picks = GameAction::ChooseObjects {
            player: P0,
            objects,
        };
        apply(&asked, picks, &ApplyFlags::NONE)
    };
    assert!(
        picks(vec![here(P0, &GOBLIN_PIKER)]).is_err(),
        "it was there"
    );
    assert!(picks(vec![giant, angel, here(P0, &GRIZZLY_BEARS)]).is_err());
    let two = picks(vec![giant, angel]).unwrap();
    assert_eq!(pt(&two, named(&two, P0, "Zombie")[0]), (7, 7));
    assert_eq!(two.exile.len(), 2);
    let none = picks(vec![]).unwrap();
    assert!(named(&none, P0, "Zombie").is_empty(), "a 0/0 dies");
    assert!(none.exile.is_empty());
}

/// Teferi's +1 and −1.
#[test]
fn teferi_temporal_archmage_digs_and_untaps() {
    let s = Scenario::new()
        .battlefield(P0, &[TEFERI_TEMPORAL_ARCHMAGE])
        .battlefield_tapped(P0, &[FOREST, ISLAND, SOL_RING, GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .library(P0, &[SWAMP, PLAINS, MOUNTAIN])
        .build();
    let up = use_ability(&s, P0, &TEFERI_TEMPORAL_ARCHMAGE, "+1", vec![]).unwrap();
    let up = resolve_top(&up);
    let plains = find_in_library(&up, P0, &PLAINS).unwrap();
    let up = choose(&up, P0, vec![plains]);
    assert!(up.find_in_hand(P0, &PLAINS).is_some());
    let order: Vec<_> = up.player(P0).library.iter().collect();
    assert_eq!(up.object(*order[0]).unwrap().card.name, "Mountain");
    assert_eq!(up.object(*order[1]).unwrap().card.name, "Swamp");
    let all: Vec<Target> = s
        .permanents()
        .filter(|o| o.tapped)
        .map(|o| Target::Object(o.id))
        .collect();
    let down = |targets| use_ability(&s, P0, &TEFERI_TEMPORAL_ARCHMAGE, "−1", targets);
    assert!(down(all.clone()).is_err(), "five");
    let four = resolve_top(&down(all[..4].to_vec()).unwrap());
    assert_eq!(four.permanents().filter(|o| o.tapped).count(), 1);
    assert!(down(vec![]).is_ok());
}

/// Teferi's emblem: loyalty abilities of planeswalkers you control at
/// instant speed on any player's turn, still once each a turn (the ruling).
#[test]
fn teferi_temporal_archmages_emblem() {
    let s = Scenario::new()
        .battlefield(P0, &[TEFERI_TEMPORAL_ARCHMAGE])
        .counters(P0, &TEFERI_TEMPORAL_ARCHMAGE, CounterKind::Loyalty, 6)
        .battlefield(P0, &[FREYALISE_LLANOWARS_FURY])
        .battlefield(P1, &[FREYALISE_LLANOWARS_FURY])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let elf = |s: &GameState, p| use_ability(s, p, &FREYALISE_LLANOWARS_FURY, "+2", vec![]);
    let their_upkeep = |s: &GameState| act(&at(s, 2, Step::Upkeep), GameAction::pass(P1));
    assert!(elf(&their_upkeep(&s), P0).is_err(), "no emblem");
    let s = use_ability(&s, P0, &TEFERI_TEMPORAL_ARCHMAGE, "−10", vec![]).unwrap();
    let s = resolve_top(&s);
    let s = their_upkeep(&s);
    let s = elf(&s, P0).unwrap();
    let teferi = use_ability(&s, P0, &TEFERI_TEMPORAL_ARCHMAGE, "+1", vec![]);
    assert!(teferi.is_ok(), "with an ability on the stack");
    let s = resolve_top(&s);
    assert_eq!(named(&s, P0, "Elf Druid").len(), 1);
    assert!(elf(&s, P1).is_err(), "P1 has no emblem");
    let s = act(&s, GameAction::pass(P1));
    assert!(elf(&s, P0).is_err(), "once each turn");
    let s = at(&s, 3, Step::Upkeep);
    assert!(elf(&s, P0).is_ok(), "a new turn");
}

/// Aether Gale: exactly six different nonland permanents.
#[test]
fn aether_gale_returns_six_nonland_permanents() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[SOL_RING, GRIZZLY_BEARS, FOREST])
            .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL])
            .hand(P0, &[AETHER_GALE]),
        P0,
    )
    .build();
    let forest = bf(&s, P0, &FOREST);
    let six: Vec<Target> = s
        .permanents()
        .filter(|o| o.id != forest)
        .map(|o| Target::Object(o.id))
        .collect();
    let gale = |targets| try_cast(&s, P0, &AETHER_GALE, targets, Payment::from_pool());
    assert!(gale(six[..5].to_vec()).is_err());
    let mut land = six.clone();
    land[0] = Target::Object(forest);
    assert!(gale(land).is_err());
    let s = resolve_top(&gale(six).unwrap());
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (2, 4));
}
