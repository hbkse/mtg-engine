//! Behaviour tests for the multicolor Commander 2011 (CMD) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Basandra: nobody casts spells during combat, but abilities can still be
/// activated; outside it, spells are fine.
#[test]
fn basandra_stops_spells_during_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[BASANDRA_BATTLE_SERAPH, MOUNTAIN])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[LIGHTNING_BOLT])
        .build();
    let mountains = [P0, P1].map(|p| Payment::tap(&[bf(&s, p, &MOUNTAIN)]));
    let bolt = |s: &GameState, p: PlayerId| {
        try_cast(
            s,
            p,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            mountains[p.0 as usize].clone(),
        )
    };
    assert!(bolt(&s, P0).is_ok());
    let combat = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && s.priority == Some(P0)
    });
    assert!(bolt(&combat, P0).is_err());
    assert!(bolt(&act(&combat, GameAction::pass(P0)), P1).is_err());
    let basandra = bf(&s, P0, &BASANDRA_BATTLE_SERAPH);
    let i = ability_index(&combat, basandra, "attacks this turn");
    let target = vec![Target::Object(basandra)];
    let must = activate(&combat, P0, basandra, i, target, mountains[0].clone()).unwrap();
    let must = advance_until(&resolve_top(&must), |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(try_declare_attack(&must, P0, &[], P1).is_err());
    assert!(try_declare_attack(&must, P0, &[basandra], P1).is_ok());
    let after = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(bolt(&after, P0).is_ok());
}

/// Basandra: "attacks this turn" is met by one attack: the creature may stay
/// home in the turn's second combat (rule 508.1d).
#[test]
fn basandra_asks_for_one_attack_a_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[BASANDRA_BATTLE_SERAPH, HILL_GIANT])
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[RELENTLESS_ASSAULT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let basandra = bf(&s, P0, &BASANDRA_BATTLE_SERAPH);
    let i = ability_index(&s, basandra, "attacks this turn");
    let pay = Payment::tap(&[bf(&s, P0, &MOUNTAIN)]);
    let s = activate(&s, P0, basandra, i, vec![Target::Object(giant)], pay).unwrap();
    let attackers = |s: &GameState| {
        advance_until(s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        })
    };
    let s = attackers(&resolve_top(&s));
    assert!(try_declare_attack(&s, P0, &[], P1).is_err());
    let s = attack(&s, P0, &[giant], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let s = Scenario::new().mana(P0, ManaType::Red, 4).add_to(&s);
    let pay = Payment::from_pool();
    let s = cast(&s, P0, &RELENTLESS_ASSAULT, vec![], pay);
    let s = attackers(&resolve_top(&s));
    assert!(try_declare_attack(&s, P0, &[], P1).is_ok());
}

/// Tariel: a creature card at random, from the opponent's graveyard only,
/// onto the battlefield under your control.
#[test]
fn tariel_takes_a_random_creature() {
    let mut taken = std::collections::BTreeSet::new();
    for seed in 0..12 {
        let s = Scenario::new()
            .seed(seed)
            .battlefield(P0, &[TARIEL_RECKONER_OF_SOULS])
            .graveyard(P0, &[AIR_ELEMENTAL])
            .graveyard(P1, &[GRIZZLY_BEARS, HILL_GIANT, SOL_RING])
            .build();
        let use_on = |p| {
            use_ability(
                &s,
                P0,
                &TARIEL_RECKONER_OF_SOULS,
                "at random",
                vec![Target::Player(p)],
            )
        };
        assert!(use_on(P0).is_err());
        let s = resolve_top(&use_on(P1).unwrap());
        assert_eq!(s.player(P1).graveyard.len(), 2);
        assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
        let got = s.permanents_controlled_by(P0);
        assert_eq!(got.len(), 2);
        let card = s.object(got[1]).unwrap();
        assert_eq!((card.owner, card.controller), (P1, P0));
        taken.insert(card.card.name.clone());
    }
    assert_eq!(taken.len(), 2, "both come up: {taken:?}");
}

/// Karador costs {1} less for each creature card in your graveyard.
#[test]
fn karador_costs_less_for_your_dead() {
    let cast_with = |creatures: &[OracleId], generic: u32| {
        let s = pool_for(Scenario::new(), P0, "{W}{B}{G}")
            .mana(P0, ManaType::Colorless, generic)
            .hand(P0, &[KARADOR_GHOST_CHIEFTAIN])
            .graveyard(P0, creatures)
            .graveyard(P0, &[FOREST])
            .graveyard(P1, &[GRIZZLY_BEARS])
            .build();
        try_cast(
            &s,
            P0,
            &KARADOR_GHOST_CHIEFTAIN,
            vec![],
            Payment::from_pool(),
        )
    };
    assert!(cast_with(&[GRIZZLY_BEARS, HILL_GIANT], 3).is_ok());
    assert!(cast_with(&[GRIZZLY_BEARS, HILL_GIANT], 2).is_err());
    assert!(cast_with(&[GRIZZLY_BEARS; 6], 0).is_ok());
}

/// Karador: one creature spell from your graveyard in each of your turns; a
/// new Karador allows another (its ruling), and never on their turn.
#[test]
fn karador_casts_one_creature_from_the_graveyard_each_turn() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[KARADOR_GHOST_CHIEFTAIN])
        .hand(P0, &[UNSUMMON, KARADOR_GHOST_CHIEFTAIN])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, SOL_RING, LLANOWAR_ELVES])
        .build();
    let from_graveyard = |s: &GameState, card: &OracleId| {
        let id = s.find_in_graveyard(P0, card).unwrap();
        apply(
            s,
            GameAction::cast(P0, id)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(from_graveyard(&s, &SOL_RING).is_err());
    let s = resolve_top(&from_graveyard(&s, &GRIZZLY_BEARS).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(from_graveyard(&s, &HILL_GIANT).is_err());
    let karador = bf(&s, P0, &KARADOR_GHOST_CHIEFTAIN);
    let s = play(&s, P0, &UNSUMMON, vec![Target::Object(karador)]);
    let s = play(&s, P0, &KARADOR_GHOST_CHIEFTAIN, vec![]);
    assert!(from_graveyard(&s, &LLANOWAR_ELVES).is_ok());
}

/// Animar: a counter for each creature spell you cast, which makes the next
/// one cheaper, not that one; only generic mana.
#[test]
fn animar_makes_the_next_creature_cheaper() {
    let s = pool_for(Scenario::new(), P0, "{1}{G}{2}{R}")
        .battlefield(P0, &[ANIMAR_SOUL_OF_ELEMENTS])
        .hand(P0, &[GRIZZLY_BEARS, HILL_GIANT, HILL_GIANT, SOL_RING])
        .build();
    let animar = bf(&s, P0, &ANIMAR_SOUL_OF_ELEMENTS);
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(plus_ones(&s, animar), 1);
    let s = resolve_top(&s);
    // {3}{R} for {2}{R}.
    let s = cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool());
    let s = resolve_stack(&s);
    assert_eq!(plus_ones(&s, animar), 2);
    assert_eq!(pt(&s, animar), (3, 3));
    // Not enough even with {2} off, and noncreature spells aren't reduced.
    assert!(try_cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()).is_err());
    assert!(try_cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()).is_err());
}

/// Animar has protection from white and from black.
#[test]
fn animar_is_protected_from_white_and_black() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ANIMAR_SOUL_OF_ELEMENTS])
        .hand(P0, &[SWORDS_TO_PLOWSHARES, TERROR, LIGHTNING_BOLT])
        .build();
    let at = |card: &OracleId| {
        let target = vec![Target::Object(bf(&s, P0, &ANIMAR_SOUL_OF_ELEMENTS))];
        try_cast(&s, P0, card, target, Payment::from_pool())
    };
    assert!(at(&SWORDS_TO_PLOWSHARES).is_err());
    assert!(at(&TERROR).is_err());
    assert!(at(&LIGHTNING_BOLT).is_ok());
}

/// Edric: the damaging creature's controller may draw; nothing when an
/// opponent's creature hits you.
#[test]
fn edric_pays_for_hitting_your_opponents() {
    let s = Scenario::new()
        .battlefield(P0, &[EDRIC_SPYMASTER_OF_TREST, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&hit_unblocked(&s, bf(&s, P0, &GRIZZLY_BEARS)));
    assert_eq!(option(&s, P0, 1).player(P0).hand.len(), 1);
    assert_eq!(option(&s, P0, 0).player(P0).hand.len(), 0);

    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[EDRIC_SPYMASTER_OF_TREST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let s = attack(&s, P1, &[bf(&s, P1, &GRIZZLY_BEARS)], P0);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.player(P0).life, 18);
    assert!(s.stack.is_empty());
}

/// Ghave: five counters, traded for Saprolings and back.
#[test]
fn ghave_trades_counters_and_creatures() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[GHAVE_GURU_OF_SPORES])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let s = play(&s, P0, &GHAVE_GURU_OF_SPORES, vec![]);
    let ghave = bf(&s, P0, &GHAVE_GURU_OF_SPORES);
    assert_eq!((plus_ones(&s, ghave), pt(&s, ghave)), (5, (5, 5)));
    let i = ability_index(&s, ghave, "Remove a +1/+1 counter");
    let payment = |object| Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
            object,
            CounterKind::PlusOnePlusOne,
            1,
        )])],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, ghave, i, vec![], payment(ghave)).unwrap());
    assert_eq!(plus_ones(&s, ghave), 4);
    let saproling = *s.permanents_controlled_by(P0).last().unwrap();
    assert_eq!(pt(&s, saproling), (1, 1));

    let i = ability_index(&s, ghave, "Sacrifice a creature");
    let giant = bf(&s, P1, &HILL_GIANT);
    let give =
        |s: &GameState, payment| activate(s, P0, ghave, i, vec![Target::Object(giant)], payment);
    assert!(give(&s, sacrificing(giant)).is_err());
    let s = resolve_top(&give(&s, sacrificing(saproling)).unwrap());
    assert_eq!(pt(&s, giant), (4, 4));
}

/// Ruhan must attack the opponent this combat, not a planeswalker of
/// theirs; tapped, it doesn't have to.
#[test]
fn ruhan_attacks_the_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[RUHAN_OF_THE_FOMORI])
        .permanent(P1, test_jace())
        .build();
    let ruhan = bf(&s, P0, &RUHAN_OF_THE_FOMORI);
    let jace = s.permanents_controlled_by(P1)[0];
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(try_declare_attack(&s, P0, &[], P1).is_err());
    let at_jace = GameAction::declare_attackers(
        P0,
        vec![AttackDeclaration {
            attacker: ruhan,
            target: AttackTarget::Planeswalker(jace),
        }],
    )
    .build();
    assert!(apply(&s, at_jace, &ApplyFlags::NONE).is_err());
    assert!(try_declare_attack(&s, P0, &[ruhan], P1).is_ok());

    // Only on your turn's combats.
    let theirs = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[RUHAN_OF_THE_FOMORI])
        .build();
    let theirs = advance_until(&theirs, |s| s.turn.step == Step::BeginningOfCombat);
    assert!(theirs.stack.is_empty());
}

/// Damia: no draw step; at your upkeep you draw up to seven, counted as it
/// resolves.
#[test]
fn damia_refills_your_hand() {
    let with_hand = |n: usize| {
        at_upkeep_of(
            Scenario::new()
                .battlefield(P0, &[DAMIA_SAGE_OF_STONE])
                .unknown_hand(P0, n),
            P0,
        )
    };
    let s = resolve_top(&with_hand(3));
    assert_eq!(s.player(P0).hand.len(), 7);
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    assert_eq!(s.player(P0).hand.len(), 7, "the draw step is skipped");
    assert!(with_hand(7).stack.is_empty());
}

/// Riku: pay {U}{R} to copy your instant or sorcery, once.
#[test]
fn riku_copies_a_spell() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[RIKU_OF_TWO_REFLECTIONS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    let declined = pay(&s, P0, None);
    assert_eq!(resolve_stack(&declined).player(P1).life, 17);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(s.pending.is_some(), "new targets may be chosen");
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Riku: pay {G}{U} for a token copy of another nontoken creature entering
/// under your control; the token doesn't trigger it again, and a creature
/// already gone is still copied (its ruling).
#[test]
fn riku_copies_a_creature() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[RIKU_OF_TWO_REFLECTIONS])
        .hand(P0, &[HILL_GIANT, UNSUMMON])
        .build();
    let s = play(&s, P0, &HILL_GIANT, vec![]);
    let copied = pay(&resolve_top(&s), P0, Some(Payment::from_pool()));
    assert_eq!(copied.find_all_on_battlefield(P0, &HILL_GIANT).len(), 2);
    assert!(copied.stack.is_empty());

    let giant = bf(&s, P0, &HILL_GIANT);
    let s = cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    // Unsummon is an instant: Riku offers to copy it.
    let s = pay(&resolve_top(&s), P0, None);
    let s = resolve_top(&resolve_top(&s));
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    let token = bf(&s, P0, &HILL_GIANT);
    assert!(s.object(token).unwrap().card.is_token);
}

/// Zedruu: give permanents away, then profit from each at your upkeep.
#[test]
fn zedruu_profits_from_gifts() {
    let s = plenty(Scenario::new().turn(2), P0)
        .battlefield(P0, &[ZEDRUU_THE_GREATHEARTED, SOL_RING, FOREST])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let give = |s: &GameState, id| {
        use_ability(
            s,
            P0,
            &ZEDRUU_THE_GREATHEARTED,
            "gains control",
            vec![Target::Player(P1), Target::Object(id)],
        )
    };
    assert!(give(&s, bf(&s, P1, &HILL_GIANT)).is_err());
    let s = resolve_top(&give(&s, bf(&s, P0, &SOL_RING)).unwrap());
    let s = resolve_top(&give(&s, bf(&s, P0, &FOREST)).unwrap());
    assert_eq!(s.permanents_controlled_by(P1).len(), 3);
    let s = to_upkeep_trigger(&s);
    assert_eq!(s.turn.active_player, P0);
    let before = s.player(P0).hand.len();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.player(P0).hand.len(), before + 2);
}

/// The Mimeoplasm cast by P0 with these cards in the graveyards, resolved to
/// its first question.
fn mimeoplasm(mine: &[OracleId], theirs: &[OracleId], board: &[OracleId]) -> GameState {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[THE_MIMEOPLASM])
        .battlefield(P0, board)
        .graveyard(P0, mine)
        .graveyard(P1, theirs)
        .build();
    play(&s, P0, &THE_MIMEOPLASM, vec![])
}

/// The Mimeoplasm: exiles two creature cards, from any graveyards, and
/// enters as one with counters equal to the other's power.
#[test]
fn the_mimeoplasm_is_two_dead_creatures() {
    let s = mimeoplasm(&[AIR_ELEMENTAL, SOL_RING], &[GRIZZLY_BEARS], &[]);
    let (air, bears) = (
        s.find_in_graveyard(P0, &AIR_ELEMENTAL).unwrap(),
        s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap(),
    );
    let Some(Decision::EnterChooseObject { candidates, .. }) = &s.pending else {
        panic!("{:?}", s.pending)
    };
    assert_eq!(candidates.len(), 2);
    // Not just one.
    let one = GameAction::ChooseObjects {
        player: P0,
        objects: vec![air],
    };
    assert!(apply(&s, one, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![air, bears]);
    let copy_of = |card: &OracleId| {
        let s = choose(&s, P0, vec![exiled(&s, card)]);
        assert!(s.pending.is_none() && s.stack.is_empty());
        let it = *s.permanents_controlled_by(P0).last().unwrap();
        assert_eq!(s.object(it).unwrap().card.oracle_id.as_ref(), Some(card));
        assert_eq!(s.exile.len(), 2);
        (s, it)
    };
    let (flying, it) = copy_of(&AIR_ELEMENTAL);
    assert_eq!((pt(&flying, it), plus_ones(&flying, it)), ((6, 6), 2));
    assert!(flying.has_keyword(it, Keyword::Flying));
    let (bears, it) = copy_of(&GRIZZLY_BEARS);
    assert_eq!((pt(&bears, it), plus_ones(&bears, it)), ((6, 6), 4));
}

/// The Mimeoplasm may exile nothing, and can't exile just one: then it's 0/0.
#[test]
fn the_mimeoplasm_without_two_creature_cards() {
    let s = mimeoplasm(&[AIR_ELEMENTAL], &[GRIZZLY_BEARS], &[]);
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_in_graveyard(P0, &THE_MIMEOPLASM).is_some());
    assert!(declined.exile.is_empty());
    let only_one = mimeoplasm(&[AIR_ELEMENTAL, SOL_RING], &[], &[]);
    assert!(only_one.find_in_graveyard(P0, &THE_MIMEOPLASM).is_some());
    assert!(only_one.exile.is_empty());
}

/// The Mimeoplasm's rulings: what the copied card does "as" and "with" and
/// "when" it enters happens too.
#[test]
fn the_mimeoplasm_enters_as_the_copied_card_would() {
    // "Enters with five +1/+1 counters": those and the other's.
    let s = mimeoplasm(&[GHAVE_GURU_OF_SPORES, GRIZZLY_BEARS], &[], &[]);
    let both = s.player(P0).graveyard.clone();
    let s = choose(&s, P0, both);
    let s = choose(&s, P0, vec![exiled(&s, &GHAVE_GURU_OF_SPORES)]);
    let ghave = bf(&s, P0, &GHAVE_GURU_OF_SPORES);
    assert_eq!((plus_ones(&s, ghave), pt(&s, ghave)), (7, (7, 7)));

    // "As this enters, choose a player", then "when this enters".
    let s = mimeoplasm(&[SEWER_NEMESIS, GRIZZLY_BEARS], &[FOREST], &[]);
    let creatures = s.player(P0).graveyard.clone();
    let s = choose(&s, P0, creatures);
    let s = choose(&s, P0, vec![exiled(&s, &SEWER_NEMESIS)]);
    let Some(Decision::ChoosePlayer { candidates, .. }) = s.pending.clone() else {
        panic!("{:?}", s.pending)
    };
    let s = option(&s, P0, candidates.iter().position(|p| *p == P1).unwrap());
    assert_eq!(pt(&s, bf(&s, P0, &SEWER_NEMESIS)), (3, 3));

    let s = mimeoplasm(&[WALL_OF_OMENS, GRIZZLY_BEARS], &[], &[]);
    let both = s.player(P0).graveyard.clone();
    let s = choose(&s, P0, both);
    let s = choose(&s, P0, vec![exiled(&s, &WALL_OF_OMENS)]);
    assert_eq!(s.stack.len(), 1);
}

/// The Mimeoplasm copying a card that may itself enter as a copy, or
/// another Mimeoplasm: the copied choice is made too (707.5, 707.9g).
#[test]
fn the_mimeoplasm_copies_a_copier() {
    let s = mimeoplasm(&[CLONE, GRIZZLY_BEARS], &[], &[HILL_GIANT]);
    let both = s.player(P0).graveyard.clone();
    let s = choose(&s, P0, both);
    let s = choose(&s, P0, vec![exiled(&s, &CLONE)]);
    assert!(matches!(s.pending, Some(Decision::EnterAsCopy { .. })));
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = choose(&s, P0, vec![giant]);
    let giants = s.find_all_on_battlefield(P0, &HILL_GIANT);
    assert_eq!(giants.len(), 2);
    assert_eq!(pt(&s, giants[1]), (5, 5));

    let s = mimeoplasm(
        &[THE_MIMEOPLASM, GRIZZLY_BEARS],
        &[AIR_ELEMENTAL, HILL_GIANT],
        &[],
    );
    let mine = s.player(P0).graveyard.clone();
    let s = choose(&s, P0, mine);
    let s = choose(&s, P0, vec![exiled(&s, &THE_MIMEOPLASM)]);
    let theirs = s.player(P1).graveyard.clone();
    let s = choose(&s, P0, theirs);
    let s = choose(&s, P0, vec![exiled(&s, &AIR_ELEMENTAL)]);
    let it = bf(&s, P0, &AIR_ELEMENTAL);
    assert_eq!(pt(&s, it), (9, 9), "4/4, two for the Bears, three more");
}

/// Vish Kal: grows by the sacrificed creature's power as it was, and trades
/// every counter for a shrink.
#[test]
fn vish_kal_eats_and_drains() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[VISH_KAL_BLOOD_ARBITER, HILL_GIANT])
        .counters(P0, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[AIR_ELEMENTAL])
        .build();
    let vish = bf(&s, P0, &VISH_KAL_BLOOD_ARBITER);
    let i = ability_index(&s, vish, "Sacrifice a creature");
    let food = sacrificing(bf(&s, P0, &HILL_GIANT));
    let s = resolve_top(&activate(&s, P0, vish, i, vec![], food).unwrap());
    assert_eq!(pt(&s, vish), (9, 9));
    let air = bf(&s, P1, &AIR_ELEMENTAL);
    let s = use_ability(
        &s,
        P0,
        &VISH_KAL_BLOOD_ARBITER,
        "Remove all",
        vec![Target::Object(air)],
    )
    .unwrap();
    assert_eq!(pt(&s, vish), (5, 5), "every counter is the cost");
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &AIR_ELEMENTAL).is_some());
}

/// Nin: X damage to a creature and X cards for its controller, however much
/// damage it took.
#[test]
fn nin_trades_pain_for_cards() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[NIN_THE_PAIN_ARTIST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P1, 10)
        .build();
    let nin = bf(&s, P0, &NIN_THE_PAIN_ARTIST);
    let i = ability_index(&s, nin, "deals X damage");
    let bears = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    let s = activate_x(&s, P0, nin, i, vec![bears], Payment::from_pool(), 4).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).hand.len(), 4);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Skullbriar: a counter for each combat damage to a player, and every
/// counter follows it to the graveyard, exile, the stack and back.
#[test]
fn skullbriar_keeps_its_counters() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SKULLBRIAR_THE_WALKING_GRAVE])
        .hand(P0, &[TERMINATE, REANIMATE, SWORDS_TO_PLOWSHARES, UNSUMMON])
        .build();
    let hit = resolve_top(&hit_unblocked(
        &s,
        bf(&s, P0, &SKULLBRIAR_THE_WALKING_GRAVE),
    ));
    let it = bf(&hit, P0, &SKULLBRIAR_THE_WALKING_GRAVE);
    assert_eq!(pt(&hit, it), (2, 2));

    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SKULLBRIAR_THE_WALKING_GRAVE])
        .counters(
            P0,
            &SKULLBRIAR_THE_WALKING_GRAVE,
            CounterKind::PlusOnePlusOne,
            3,
        )
        .counters(
            P0,
            &SKULLBRIAR_THE_WALKING_GRAVE,
            CounterKind::Named("flying".into()),
            1,
        )
        .hand(P0, &[TERMINATE, REANIMATE, SWORDS_TO_PLOWSHARES, UNSUMMON])
        .build();
    let it = bf(&s, P0, &SKULLBRIAR_THE_WALKING_GRAVE);
    let kill = |s: &GameState, card: &OracleId, it| play(s, P0, card, vec![Target::Object(it)]);
    let dead = kill(&s, &TERMINATE, it);
    let card = dead
        .find_in_graveyard(P0, &SKULLBRIAR_THE_WALKING_GRAVE)
        .unwrap();
    assert_eq!(plus_ones(&dead, card), 3);
    assert_eq!(pt(&dead, card), (4, 4), "counted in the graveyard too");
    let back = kill(&dead, &REANIMATE, card);
    let it2 = bf(&back, P0, &SKULLBRIAR_THE_WALKING_GRAVE);
    assert_eq!(pt(&back, it2), (4, 4));
    assert!(back.has_keyword(it2, Keyword::Flying));
    let swords = kill(&back, &SWORDS_TO_PLOWSHARES, it2);
    let card = exiled(&swords, &SKULLBRIAR_THE_WALKING_GRAVE);
    assert_eq!(plus_ones(&swords, card), 3);

    // Not to a hand.
    let hand = kill(&s, &UNSUMMON, it);
    let card = hand
        .find_in_hand(P0, &SKULLBRIAR_THE_WALKING_GRAVE)
        .unwrap();
    assert_eq!(plus_ones(&hand, card), 0);
}

/// Skullbriar's rulings: the counters remain only if it has the ability in
/// the zone it leaves. The counters aren't put on it again.
#[test]
fn skullbriar_needs_its_ability_where_it_leaves() {
    let with = |board: &[OracleId]| {
        plenty(Scenario::new(), P0)
            .battlefield(P0, &[SKULLBRIAR_THE_WALKING_GRAVE])
            .battlefield(P0, board)
            .counters(
                P0,
                &SKULLBRIAR_THE_WALKING_GRAVE,
                CounterKind::PlusOnePlusOne,
                2,
            )
            .hand(P0, &[TERMINATE, REANIMATE])
            .build()
    };
    let kill = |s: &GameState| {
        let it = bf(s, P0, &SKULLBRIAR_THE_WALKING_GRAVE);
        let s = play(s, P0, &TERMINATE, vec![Target::Object(it)]);
        let card = s.find_in_graveyard(P0, &SKULLBRIAR_THE_WALKING_GRAVE);
        (s, card.unwrap())
    };
    let raise = |s: &GameState, card| {
        let s = play(s, P0, &REANIMATE, vec![Target::Object(card)]);
        plus_ones(&s, bf(&s, P0, &SKULLBRIAR_THE_WALKING_GRAVE))
    };
    let (s, card) = kill(&with(&[HUMILITY]));
    assert_eq!(plus_ones(&s, card), 0);
    let (s, card) = kill(&with(&[YIXLID_JAILER]));
    assert_eq!(plus_ones(&s, card), 2);
    assert_eq!(raise(&s, card), 0);
    let (s, card) = kill(&with(&[DOUBLING_SEASON]));
    assert_eq!(raise(&s, card), 2, "not doubled");
}

/// Skullbriar's ruling: a card that was a copy of Skullbriar keeps its
/// counters as it dies, and loses them when it next changes zones.
#[test]
fn a_copy_of_skullbriar_keeps_its_counters_once() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P1, &[SKULLBRIAR_THE_WALKING_GRAVE])
        .hand(P0, &[CLONE, TERMINATE, REANIMATE])
        .build();
    let theirs = bf(&s, P1, &SKULLBRIAR_THE_WALKING_GRAVE);
    let s = play(&s, P0, &CLONE, vec![]);
    let mut s = choose(&s, P0, vec![theirs]);
    let copy = bf(&s, P0, &SKULLBRIAR_THE_WALKING_GRAVE);
    s.object_mut(copy)
        .unwrap()
        .counters
        .insert(CounterKind::PlusOnePlusOne, 3);
    let s = play(&s, P0, &TERMINATE, vec![Target::Object(copy)]);
    let card = s.find_in_graveyard(P0, &CLONE).unwrap();
    assert_eq!(plus_ones(&s, card), 3);
    let s = play(&s, P0, &REANIMATE, vec![Target::Object(card)]);
    let s = choose(&s, P0, vec![theirs]);
    let copy = bf(&s, P0, &SKULLBRIAR_THE_WALKING_GRAVE);
    assert_eq!(plus_ones(&s, copy), 0);
}
