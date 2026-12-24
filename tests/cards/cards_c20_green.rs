//! Behaviour tests for the green Commander 2020 (C20) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .map_or(0, |o| o.counter(&CounterKind::PlusOnePlusOne))
}

fn pays(s: &GameState, card: ObjectId, payment: Payment) -> Result<GameState, InvalidAction> {
    cast_from(s, P0, card, vec![], payment)
}

/// Obscuring Haze: no creature an opponent controls deals damage this turn,
/// one that comes later included; yours still do. Without a commander
/// (rule 903.3) it isn't free.
#[test]
fn obscuring_haze_prevents_opposing_creatures_damage() {
    let s = Scenario::new()
        .active_player(P1)
        .step(turn::Step::DeclareAttackers)
        .hand(P0, &[OBSCURING_HAZE])
        .battlefield(P0, &[FOREST, FOREST, FOREST, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let haze = s.find_in_hand(P0, &OBSCURING_HAZE).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack(&s, P1, &[bears, giant], P0);
    let s = act(&s, GameAction::pass(P1));
    assert!(pays(&s, haze, free()).is_err(), "no commander, not free");
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Forest")
        .map(|o| o.id)
        .collect();
    let s = resolve_top(&pays(&s, haze, Payment::tap(&lands)).unwrap());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, mine, bears);
    let s = advance_until(&s, |s| s.turn.step == turn::Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 20);
    assert!(s.object(mine).unwrap().is_on_battlefield());
    assert!(
        s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(),
        "yours deals damage"
    );
}

/// Curious Herd: a Beast for each artifact the target opponent controls, not
/// for yours.
#[test]
fn curious_herd_counts_the_opponents_artifacts() {
    let s = Scenario::new()
        .hand(P0, &[CURIOUS_HERD])
        .mana(P0, ManaType::Green, 4)
        .battlefield(P0, &[SOL_RING])
        .battlefield(P1, &[SOL_RING, ORNITHOPTER, GRIZZLY_BEARS])
        .build();
    let herd = s.find_in_hand(P0, &CURIOUS_HERD).unwrap();
    assert!(
        cast_from(&s, P0, herd, vec![Target::Player(P0)], Payment::from_pool()).is_err(),
        "an opponent"
    );
    let s = cast_from(&s, P0, herd, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let beasts: Vec<_> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.is_token)
        .map(|o| (s.power(o.id), s.toughness(o.id)))
        .collect();
    assert_eq!(beasts, vec![(Some(3), Some(3)); 2]);
}

/// Glademuse: a player casting on another player's turn draws a card, before
/// the spell resolves; on their own turn they don't.
#[test]
fn glademuse_rewards_casting_on_others_turns() {
    let position = |active| {
        Scenario::new()
            .active_player(active)
            .hand(P0, &[LIGHTNING_BOLT])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .mana(P1, ManaType::Red, 1)
            .library(P0, &[FOREST, FOREST])
            .library(P1, &[FOREST, FOREST])
            .battlefield(P0, &[GLADEMUSE])
            .build()
    };
    for active in [P0, P1] {
        let other = if active == P0 { P1 } else { P0 };
        let s = position(active);
        let own = cast(
            &s,
            active,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        );
        assert_eq!(own.stack.len(), 1, "no trigger on their own turn");
        let s = act(&s, GameAction::pass(active));
        let s = cast(
            &s,
            other,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        );
        assert_eq!(s.stack.len(), 2);
        let s = resolve_top(&s);
        assert_eq!(s.player(other).hand.len(), 1, "that player draws");
        assert_eq!(s.stack.len(), 1, "before the spell resolves");
        assert_eq!(s.player(active).hand.len(), 1, "only their bolt");
    }
}

/// Ravenous Gigantotherium: devours, then divides damage equal to its power;
/// each target deals its power back before dying.
#[test]
fn ravenous_gigantotherium_devours_and_divides_damage() {
    let s = Scenario::new()
        .hand(P0, &[RAVENOUS_GIGANTOTHERIUM])
        .mana(P0, ManaType::Green, 7)
        .battlefield(P0, &[LLANOWAR_ELVES])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast(
        &s,
        P0,
        &RAVENOUS_GIGANTOTHERIUM,
        vec![],
        Payment::from_pool(),
    );
    let s = choose(&resolve_top(&s), P0, vec![elves]);
    let beast = s.find_on_battlefield(P0, &RAVENOUS_GIGANTOTHERIUM).unwrap();
    assert_eq!(
        s.power(beast),
        Some(6),
        "three counters for the one creature"
    );
    let five = GameAction::ChooseTargets {
        player: P0,
        targets: [
            vec![Target::Object(bears); 2],
            vec![Target::Object(giant); 3],
        ]
        .concat(),
    };
    assert!(
        apply(&s, five, &ApplyFlags::NONE).is_err(),
        "all 6 are divided"
    );
    let targets = [
        vec![Target::Object(bears); 2],
        vec![Target::Object(giant); 4],
    ]
    .concat();
    let s = resolve_top(&choose_targets(&s, P0, targets));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(s.object(beast).unwrap().damage, 5, "2 and 3 back");
}

/// Ravenous Gigantotherium: with no targets chosen nothing deals damage.
#[test]
fn ravenous_gigantotherium_may_choose_no_targets() {
    let s = Scenario::new()
        .hand(P0, &[RAVENOUS_GIGANTOTHERIUM])
        .mana(P0, ManaType::Green, 7)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAVENOUS_GIGANTOTHERIUM,
        vec![],
        Payment::from_pool(),
    ));
    let beast = s.find_on_battlefield(P0, &RAVENOUS_GIGANTOTHERIUM).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!(s.object(beast).unwrap().damage, 0);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// The revealed cards of Selective Adaptation's choices: flying (Serra
/// Angel, Ornithopter), first strike (none left), ... vigilance.
fn adaptation(library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[SELECTIVE_ADAPTATION])
        .mana(P0, ManaType::Green, 6)
        .library(P0, library)
        .build();
    resolve_top(&cast(
        &s,
        P0,
        &SELECTIVE_ADAPTATION,
        vec![],
        Payment::from_pool(),
    ))
}

/// Selective Adaptation: one card for each keyword; a card with two of them
/// is chosen for either. One goes onto the battlefield, the other chosen
/// cards to the hand, the rest to the graveyard; the eighth card stays.
#[test]
fn selective_adaptation_sorts_the_revealed_cards() {
    let s = adaptation(&[
        SERRA_ANGEL,
        ORNITHOPTER,
        FOREST,
        GIANT_SPIDER,
        GRIZZLY_BEARS,
        CRAW_WURM,
        COLOSSAL_DREADMAW,
        BIRDS_OF_PARADISE,
    ]);
    let ornithopter = find_in_library(&s, P0, &ORNITHOPTER).unwrap();
    let dreadmaw = find_in_library(&s, P0, &COLOSSAL_DREADMAW).unwrap();
    // A card with flying: Serra Angel or Ornithopter. The Ornithopter leaves
    // the Angel for vigilance; reach and trample have one card each.
    let s = choose(&s, P0, vec![ornithopter]);
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let wrong = GameAction::ChooseObjects {
        player: P0,
        objects: vec![bears],
    };
    assert!(
        apply(&s, wrong, &ApplyFlags::NONE).is_err(),
        "one of the chosen cards"
    );
    let s = choose(&s, P0, vec![dreadmaw]);
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P0, &COLOSSAL_DREADMAW).is_some());
    for card in [SERRA_ANGEL, ORNITHOPTER, GIANT_SPIDER] {
        assert!(s.find_in_hand(P0, &card).is_some(), "{card}");
    }
    for card in [FOREST, GRIZZLY_BEARS, CRAW_WURM] {
        assert!(s.find_in_graveyard(P0, &card).is_some(), "{card}");
    }
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Selective Adaptation: the Angel chosen for flying isn't chosen for
/// vigilance too, and the Ornithopter, without another keyword, is left.
#[test]
fn selective_adaptation_chooses_a_card_for_one_keyword() {
    let s = adaptation(&[SERRA_ANGEL, ORNITHOPTER]);
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_in_graveyard(P0, &ORNITHOPTER).is_some());
}

/// Cazur, Ruthless Stalker: partner with Ukkima, and a counter for each
/// creature of yours that deals combat damage to a player.
#[test]
fn cazur_finds_ukkima_and_grows_the_stalkers() {
    let s = Scenario::new()
        .hand(P0, &[CAZUR_RUTHLESS_STALKER])
        .mana(P0, ManaType::Green, 4)
        .library(P0, &[UKKIMA_STALKING_SHADOW])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CAZUR_RUTHLESS_STALKER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P0)]));
    let s = option(&s, P0, 1);
    let ukkima = find_in_library(&s, P0, &UKKIMA_STALKING_SHADOW).unwrap();
    let s = choose(&s, P0, vec![ukkima]);
    assert!(s.find_in_hand(P0, &UKKIMA_STALKING_SHADOW).is_some());

    let s = Scenario::new()
        .step(turn::Step::DeclareAttackers)
        .battlefield(P0, &[CAZUR_RUTHLESS_STALKER, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[CRAW_WURM])
        .build();
    let on = |card: &OracleId| s.find_on_battlefield(P0, card).unwrap();
    let (cazur, bears, giant) = (
        on(&CAZUR_RUTHLESS_STALKER),
        on(&GRIZZLY_BEARS),
        on(&HILL_GIANT),
    );
    let wurm = s.find_on_battlefield(P1, &CRAW_WURM).unwrap();
    let s = attack(&s, P0, &[cazur, bears, giant], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, wurm, giant);
    let s = advance_until(&s, |s| {
        s.turn.step == turn::Step::EndOfCombat && s.stack.is_empty()
    });
    assert_eq!((counters(&s, cazur), counters(&s, bears)), (1, 1));
}

/// Predatory Impetus: +3/+3, goaded, and it must be blocked if able.
#[test]
fn predatory_impetus_forces_the_fight() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 5)
        .hand(P0, &[PREDATORY_IMPETUS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PREDATORY_IMPETUS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let declared = |action: GameAction| apply(&s, action, &ApplyFlags::NONE);
    assert!(
        declared(GameAction::declare_attackers(P0, vec![]).build()).is_err(),
        "a goaded creature attacks if able"
    );
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let none = GameAction::declare_blockers(P1, vec![]).build();
    assert!(
        apply(&s, none, &ApplyFlags::NONE).is_err(),
        "it must be blocked"
    );
    let s = block(&s, P1, giant, bears);
    assert!(s.pending.is_none());
}

/// Slippery Bogbonder: a hexproof counter on the target, then any number of
/// counters of any kinds from your creatures onto it.
#[test]
fn slippery_bogbonder_gathers_counters() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 4)
        .hand(P0, &[SLIPPERY_BOGBONDER])
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 3)
        .counters(P1, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SLIPPERY_BOGBONDER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    // Only the Bears have counters to move: two of the three.
    let moved = option(&s, P0, 2);
    assert!(moved.pending.is_none(), "{:?}", moved.pending);
    assert_eq!((counters(&moved, bears), counters(&moved, angel)), (1, 2));
    assert!(moved.has_keyword(angel, Keyword::Hexproof));
    assert_eq!(counters(&moved, giant), 1, "not a creature you control");
    let none = option(&s, P0, 0);
    assert_eq!((counters(&none, bears), counters(&none, angel)), (3, 0));
}

/// Sawtusk Demolisher destroys a noncreature permanent; its controller gets
/// the Beast, even if it's indestructible.
#[test]
fn sawtusk_demolisher_trades_a_permanent_for_a_beast() {
    for (artifact, survives) in [(SOL_RING, false), (DARKSTEEL_INGOT, true)] {
        let sc = Scenario::new().battlefield(P1, std::slice::from_ref(&artifact));
        let (s, id) = mutate_onto_bear(sc, &SAWTUSK_DEMOLISHER, &GRIZZLY_BEARS, true);
        assert!(s.has_keyword(id, Keyword::Trample));
        let target = bf(&s, P1, &artifact);
        let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(target)]));
        assert_eq!(s.battlefield.contains(&target), survives);
        let beast = s.permanents().find(|o| o.card.is_token).unwrap();
        assert_eq!((beast.controller, pt(&s, beast.id)), (P1, (3, 3)));
    }
}

/// Capricopian enters with X counters. Only the player it's attacking (not
/// one whose planeswalker it attacks, nor its controller) activates it, as
/// often as they pay, and only during the declare attackers step; with no
/// other player to attack, it keeps attacking them.
#[test]
fn capricopian_grows_for_the_player_it_attacks() {
    let s = Scenario::new()
        .hand(P0, &[CAPRICOPIAN])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = cast_x(&s, P0, &CAPRICOPIAN, vec![], 3, Payment::from_pool());
    let s = resolve_top(&s);
    let goat = s.find_on_battlefield(P0, &CAPRICOPIAN).unwrap();
    assert_eq!((s.power(goat), s.toughness(goat)), (Some(3), Some(3)));

    let s = Scenario::new()
        .step(turn::Step::DeclareAttackers)
        .battlefield(P0, &[CAPRICOPIAN, FOREST, FOREST])
        .counters(P0, &CAPRICOPIAN, CounterKind::PlusOnePlusOne, 2)
        .battlefield(P1, &[JACE_MIRROR_MAGE])
        .battlefield(P1, &[FOREST; 6])
        .build();
    let goat = s.find_on_battlefield(P0, &CAPRICOPIAN).unwrap();
    let jace = s.find_on_battlefield(P1, &JACE_MIRROR_MAGE).unwrap();
    let forests = |p| -> Vec<ObjectId> {
        s.permanents()
            .filter(|o| o.controller == p && o.card.name == "Forest")
            .map(|o| o.id)
            .collect()
    };
    let (mine, theirs) = (forests(P0), forests(P1));
    let grow = |s: &GameState, p, lands: &[ObjectId]| {
        let i = ability_index(s, goat, "reselect");
        activate(s, p, goat, i, vec![], Payment::tap(lands))
    };

    let attacking = attack(&s, P0, &[goat], P1);
    assert!(grow(&attacking, P0, &mine).is_err(), "not its controller");
    let s1 = act(&attacking, GameAction::pass(P0));
    let s1 = grow(&s1, P1, &theirs[..2]).unwrap();
    let s1 = grow(&s1, P1, &theirs[2..4]).unwrap();
    let s1 = resolve_top(&resolve_top(&s1));
    assert!(s1.pending.is_none(), "{:?}", s1.pending);
    assert_eq!(counters(&s1, goat), 4);
    assert_eq!(
        s1.object(goat).unwrap().attacking,
        Some(AttackTarget::Player(P1))
    );
    // Later in the combat it's too late.
    let blocks = to_declare_blockers(&s1);
    let blocks = act(&blocks, GameAction::declare_blockers(P1, vec![]).build());
    let blocks = act(&blocks, GameAction::pass(P0));
    assert_eq!(blocks.turn.step, turn::Step::DeclareBlockers);
    assert!(grow(&blocks, P1, &theirs[4..]).is_err());

    // Attacking a planeswalker, it attacks no player.
    let at_jace = act(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: goat,
                target: AttackTarget::Planeswalker(jace),
            }],
        )
        .build(),
    );
    let at_jace = act(&at_jace, GameAction::pass(P0));
    assert!(grow(&at_jace, P1, &theirs[..2]).is_err());
}
