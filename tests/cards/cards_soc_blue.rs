//! Behaviour tests for the blue Secrets of Strixhaven Commander (SOC) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn piles(s: &GameState) -> (PlayerId, Vec<Vec<ObjectId>>) {
    match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::ChoosePile { piles, .. },
            ..
        }) => (*player, piles.clone()),
        other => panic!("expected a pile choice, got {other:?}"),
    }
}

fn offered(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a choice of card, got {other:?}"),
    }
}

fn abstract_performance(library: &[OracleId]) -> GameState {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[ABSTRACT_PERFORMANCE])
            .library(P0, library),
        P0,
    )
    .build();
    play(&s, P0, &ABSTRACT_PERFORMANCE, vec![])
}

const NINE: [OracleId; 9] = [
    FOREST,
    GRIZZLY_BEARS,
    DIVINATION,
    LIGHTNING_BOLT,
    SERRA_ANGEL,
    ISLAND,
    SWAMP,
    HILL_GIANT,
    PLAINS,
];

/// The first pile is hidden from both players, the second open; the
/// opponent's choice goes to the graveyard; one spell of the other pile is
/// free, and the rest go to the hand.
#[test]
fn abstract_performance_opponent_bins_the_face_up_pile() {
    let s = abstract_performance(&NINE);
    let (chooser, p) = piles(&s);
    assert_eq!(chooser, P1);
    assert_eq!((p[0].len(), p[1].len()), (4, 4));
    for id in &p[0] {
        assert!(s.object(*id).unwrap().face_down);
        assert!(!s.visible_to(*id, P0) && !s.visible_to(*id, P1));
    }
    for id in &p[1] {
        assert!(!s.object(*id).unwrap().face_down);
        assert!(s.visible_to(*id, P1));
    }
    let s = option(&s, P1, 1);
    for card in [&SERRA_ANGEL, &ISLAND, &SWAMP, &HILL_GIANT] {
        assert!(s.find_in_graveyard(P0, card).is_some());
    }
    // The other pile: the caster looks at it, the opponent doesn't.
    for id in &p[0] {
        assert!(s.visible_to(*id, P0));
        assert!(!s.visible_to(*id, P1));
    }
    let named = |card: &OracleId| {
        p[0].iter()
            .copied()
            .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(card))
            .unwrap()
    };
    // The spells to choose from: no land, and nothing of the other pile.
    let mut offered = offered(&s);
    offered.sort();
    let mut spells = [&GRIZZLY_BEARS, &DIVINATION, &LIGHTNING_BOLT].map(named);
    spells.sort();
    assert_eq!(offered, spells);
    // A creature spell, whatever its timing (ruling).
    let s = choose(&s, P0, vec![named(&GRIZZLY_BEARS)]);
    let s = resolve_stack(&cast_from(&s, P0, named(&GRIZZLY_BEARS), vec![], free()).unwrap());
    assert!(s.pending.is_none(), "one spell only: {:?}", s.pending);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    for card in [&FOREST, &DIVINATION, &LIGHTNING_BOLT] {
        assert!(s.find_in_hand(P0, card).is_some());
    }
    assert!(s.exile.is_empty());
    assert_eq!(s.player(P0).library.len(), 1);
}

#[test]
fn abstract_performance_opponent_bins_the_face_down_pile() {
    let s = option(&abstract_performance(&NINE), P1, 0);
    for card in [&FOREST, &GRIZZLY_BEARS, &DIVINATION, &LIGHTNING_BOLT] {
        assert!(s.find_in_graveyard(P0, card).is_some());
    }
    // Declining the spell: all four go to the hand.
    let s = resolve_stack(&choose(&s, P0, vec![]));
    for card in [&SERRA_ANGEL, &ISLAND, &SWAMP, &HILL_GIANT] {
        assert!(s.find_in_hand(P0, card).is_some());
    }
    assert!(s.exile.is_empty());
}

/// A pile that's exiled instead of being put into the graveyard is still the
/// chosen one: its spells aren't offered, and it doesn't go to the hand.
#[test]
fn abstract_performance_with_the_graveyard_replaced() {
    for pile in [0, 1] {
        let s = plenty(
            Scenario::new()
                .battlefield(P0, &[REST_IN_PEACE])
                .hand(P0, &[ABSTRACT_PERFORMANCE])
                .library(P0, &NINE),
            P0,
        )
        .build();
        let s = play(&s, P0, &ABSTRACT_PERFORMANCE, vec![]);
        let s = option(&s, P1, pile);
        assert_eq!(offered(&s).len(), if pile == 0 { 2 } else { 3 });
        let s = resolve_stack(&choose(&s, P0, vec![]));
        assert_eq!(s.player(P0).hand.len(), 4);
        assert_eq!(s.exile.len(), 5, "the pile and the sorcery");
    }
}

/// Ruling: with fewer cards the second pile is smaller, or empty.
#[test]
fn abstract_performance_with_a_small_library() {
    let s = abstract_performance(&NINE[..6]);
    let (_, p) = piles(&s);
    assert_eq!((p[0].len(), p[1].len()), (4, 2));

    let s = abstract_performance(&NINE[..3]);
    let (_, p) = piles(&s);
    assert_eq!((p[0].len(), p[1].len()), (3, 0));
    let s = option(&s, P1, 0);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).graveyard.len(), 4);
    assert!(s.player(P0).hand.is_empty());
}

/// Dirgur Focusmage: the spells you cast cost {1} less (its own prepare
/// spell too); a five-mana spell from hand prepares it, before that spell
/// resolves.
#[test]
fn dirgur_focusmage_is_prepared_by_a_big_spell_from_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[DIRGUR_FOCUSMAGE_BRAINGEYSER])
        .hand(P0, &[TIDINGS, DIVINATION])
        .unknown_library(P0, 20)
        .mana(P0, ManaType::Blue, 6)
        .build();
    let djinn = bf(&s, P0, &DIRGUR_FOCUSMAGE_BRAINGEYSER);
    // Divination ({2}{U}) for two: mana value 3, no trigger.
    let small = cast(&s, P0, &DIVINATION, vec![], Payment::from_pool());
    assert_eq!(small.player(P0).mana_pool.total(), 4);
    assert_eq!(small.stack.len(), 1);

    // Tidings ({3}{U}{U}) for four; its mana value is still 5 (ruling).
    let s = cast(&s, P0, &TIDINGS, vec![], Payment::from_pool());
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert!(is_prepared(&s, djinn), "before Tidings resolves");
    let mut s = resolve_top(&s);
    s.players[0].mana_pool.add(ManaType::Blue, 1);
    // Braingeyser with X = 2: {2}{U}{U} less {1}.
    let copy = prepared_copy(&s, djinn);
    let s = act(
        &s,
        GameAction::cast(P0, copy)
            .targets(vec![Target::Player(P0)])
            .x(2)
            .build(),
    );
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    assert!(!is_prepared(&s, djinn));
    let before = s.player(P0).hand.len();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), before + 2);
}

/// "From your hand": the same spell cast from anywhere else doesn't count.
#[test]
fn dirgur_focusmage_ignores_a_big_spell_from_exile() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[DIRGUR_FOCUSMAGE_BRAINGEYSER])
            .hand(P0, &[ABSTRACT_PERFORMANCE])
            .library(P0, &[TIDINGS])
            .unknown_library(P0, 20),
        P0,
    )
    .build();
    let s = cast(&s, P0, &ABSTRACT_PERFORMANCE, vec![], Payment::from_pool());
    // Its own trigger, then the spell.
    let s = resolve_stack(&s);
    let s = option(&s, P1, 1);
    let tidings = s
        .exile
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&TIDINGS))
        .unwrap();
    let s = choose(&s, P0, vec![tidings]);
    let s = cast_from(&s, P0, tidings, vec![], free()).unwrap();
    assert_eq!(s.stack.len(), 1, "no trigger for a spell cast from exile");
}

fn proliferating(s: &GameState, targets: Vec<Target>) -> GameState {
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Proliferate { .. },
                ..
            })
        ),
        "{:?}",
        s.pending
    );
    choose_targets(s, P0, targets)
}

/// Expansion Algorithm: X separate proliferations, each with its own choice.
#[test]
fn expansion_algorithm_proliferates_x_times() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
            .counters(P1, &HILL_GIANT, CounterKind::MinusOneMinusOne, 1)
            .hand(P0, &[EXPANSION_ALGORITHM]),
        P0,
    )
    .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let run = |x| {
        resolve_top(&cast_x(
            &s,
            P0,
            &EXPANSION_ALGORITHM,
            vec![],
            x,
            Payment::from_pool(),
        ))
    };
    let t = run(0);
    assert!(t.pending.is_none());
    let t = run(2);
    let t = proliferating(&t, vec![Target::Object(bears), Target::Object(giant)]);
    let t = proliferating(&t, vec![Target::Object(bears)]);
    assert!(t.pending.is_none());
    assert_eq!(pt(&t, bears), (5, 5));
    assert_eq!(pt(&t, giant), (1, 1));
}

fn composers(s: &GameState) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.name == "Leitmotif Composer")
        .map(|o| o.id)
        .collect()
}

/// Leitmotif Composer: a big instant or sorcery copies it (before the spell
/// resolves), a small one doesn't; X counts (ruling).
#[test]
fn leitmotif_composer_copies_itself_for_a_big_spell() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[LEITMOTIF_COMPOSER])
            .counters(P0, &LEITMOTIF_COMPOSER, CounterKind::PlusOnePlusOne, 1)
            .hand(P0, &[DIVINATION, BLAZE, BLAZE, SERRA_ANGEL])
            .unknown_library(P0, 5),
        P0,
    )
    .build();
    let to_face = vec![Target::Player(P1)];
    let small = cast(&s, P0, &DIVINATION, vec![], Payment::from_pool());
    assert_eq!(small.stack.len(), 1);
    let creature = cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool());
    assert_eq!(creature.stack.len(), 1);
    let three = cast_x(&s, P0, &BLAZE, to_face.clone(), 3, Payment::from_pool());
    assert_eq!(three.stack.len(), 1);
    let s = cast_x(&s, P0, &BLAZE, to_face.clone(), 4, Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let ids = composers(&s);
    assert_eq!(ids.len(), 2);
    let token = *ids
        .iter()
        .find(|id| s.object(**id).unwrap().card.is_token)
        .unwrap();
    assert_eq!(pt(&s, token), (2, 2), "counters aren't copied");
    // Both trigger for the next one.
    let s = resolve_stack(&s);
    let s = cast_x(&s, P0, &BLAZE, to_face, 4, Payment::from_pool());
    assert_eq!(s.stack.len(), 3);
}

/// Its activated ability covers every creature with that name, later ones
/// too, and only this turn; combat damage draws a card.
#[test]
fn leitmotif_composer_makes_its_name_unblockable() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[LEITMOTIF_COMPOSER, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[BLAZE])
            .unknown_library(P0, 5),
        P0,
    )
    .build();
    let composer = bf(&s, P0, &LEITMOTIF_COMPOSER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s =
        resolve_top(&use_ability(&s, P0, &LEITMOTIF_COMPOSER, "can't be blocked", vec![]).unwrap());
    let hand = s.player(P0).hand.len();
    let s = attack(&to_declare_attackers(&s), P0, &[composer, bears], P1);
    let s = to_declare_blockers(&s);
    let blocks = |blocker, attacker| {
        apply(
            &s,
            GameAction::declare_blockers(P1, vec![BlockDeclaration { blocker, attacker }]).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blocks(giant, composer).is_err());
    assert!(blocks(giant, bears).is_ok());
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    assert_eq!(s.player(P1).life, 16);
}

#[test]
fn leitmotif_composer_covers_a_copy_made_later() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[LEITMOTIF_COMPOSER, CONCORDANT_CROSSROADS])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[BLAZE]),
        P0,
    )
    .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s =
        resolve_top(&use_ability(&s, P0, &LEITMOTIF_COMPOSER, "can't be blocked", vec![]).unwrap());
    let s = cast_x(
        &s,
        P0,
        &BLAZE,
        vec![Target::Player(P1)],
        4,
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    let ids = composers(&s);
    assert_eq!(ids.len(), 2);
    let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &ids, P1));
    for attacker in ids {
        let block = vec![BlockDeclaration {
            blocker: giant,
            attacker,
        }];
        let action = GameAction::declare_blockers(P1, block).build();
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
}

fn nexus(modes: Vec<usize>, targets: &[&OracleId]) -> Result<GameState, InvalidAction> {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, SOL_RING, FOREST])
            .battlefield(P1, &[HILL_GIANT])
            .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
            .counters(P0, &GRIZZLY_BEARS, CounterKind::from_key("charge"), 1)
            .hand(P0, &[NEXUS_MENTALITY])
            .unknown_library(P0, 9),
        P0,
    )
    .build();
    let targets = targets
        .iter()
        .map(|c| {
            Target::Object(
                s.find_on_battlefield(P0, c)
                    .or(s.find_on_battlefield(P1, c))
                    .unwrap(),
            )
        })
        .collect();
    let card = s.find_in_hand(P0, &NEXUS_MENTALITY).unwrap();
    let action = GameAction::cast(P0, card)
        .targets(targets)
        .payment(Payment::from_pool());
    let action = match modes[..] {
        [one] => action.mode(Some(one)),
        _ => action.modes(modes),
    };
    apply(&s, action.build(), &ApplyFlags::NONE)
}

/// Nexus Mentality: every kind of counter moves; or they all go and each is
/// a card; both only with a commander (which no game here has).
#[test]
fn nexus_mentality_modes() {
    let s = resolve_top(&nexus(vec![0], &[&GRIZZLY_BEARS, &SOL_RING]).unwrap());
    let ring = bf(&s, P0, &SOL_RING);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(s.object(ring).unwrap().counters.values().sum::<u32>(), 3);
    assert_eq!(pt(&s, bears), (2, 2));
    assert!(s.player(P0).hand.is_empty());

    let s = resolve_top(&nexus(vec![1], &[&GRIZZLY_BEARS]).unwrap());
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
    assert_eq!(s.player(P0).hand.len(), 3);

    assert!(nexus(vec![0, 1], &[&GRIZZLY_BEARS, &SOL_RING, &GRIZZLY_BEARS]).is_err());
}

#[test]
fn nexus_mentality_targets_two_different_nonland_permanents_you_control() {
    for bad in [&GRIZZLY_BEARS, &HILL_GIANT, &FOREST] {
        assert!(nexus(vec![0], &[&GRIZZLY_BEARS, bad]).is_err());
    }
    assert!(nexus(vec![1], &[&HILL_GIANT]).is_err());
    assert!(nexus(vec![1], &[&FOREST]).is_err());
    // With no counters it draws nothing.
    let s = resolve_top(&nexus(vec![1], &[&SOL_RING]).unwrap());
    assert!(s.player(P0).hand.is_empty());
}

/// Owlin Spiralmancer: the first spell with {X} each turn may be copied, with
/// the same X and new targets; not the second.
#[test]
fn owlin_spiralmancer_copies_the_first_x_spell() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[OWLIN_SPIRALMANCER])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[BLAZE, BLAZE, LIGHTNING_BOLT]),
        P0,
    )
    .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let to_face = vec![Target::Player(P1)];
    // No {X}: no trigger, and it isn't the first spell with one.
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        to_face.clone(),
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let s = cast_x(&s, P0, &BLAZE, to_face.clone(), 3, Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let asked = resolve_top(&s);
    // Declined: only the original.
    let no = resolve_stack(&option(&asked, P0, 0));
    assert_eq!(no.player(P1).life, 20 - 3 - 3);
    let yes = option(&asked, P0, 1);
    assert!(matches!(
        yes.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::NewTargets { .. },
            ..
        })
    ));
    let yes = resolve_stack(&choose_targets(&yes, P0, vec![Target::Object(giant)]));
    assert!(yes.find_on_battlefield(P1, &HILL_GIANT).is_none(), "X is 3");
    assert_eq!(yes.player(P1).life, 20 - 3 - 3);
    let s = cast_x(&yes, P0, &BLAZE, to_face, 1, Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "the second this turn");
}

/// Ruling: a spell with {X} cast before it was on the battlefield was the
/// turn's first.
#[test]
fn owlin_spiralmancer_counts_spells_cast_before_it() {
    let s = plenty(
        Scenario::new().hand(P0, &[OWLIN_SPIRALMANCER, BLAZE, BLAZE]),
        P0,
    )
    .mana(P0, ManaType::Red, 9)
    .build();
    let to_face = vec![Target::Player(P1)];
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &BLAZE,
        to_face.clone(),
        1,
        Payment::from_pool(),
    ));
    let s = play(&s, P0, &OWLIN_SPIRALMANCER, vec![]);
    let s = cast_x(&s, P0, &BLAZE, to_face, 1, Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

/// A copied permanent spell becomes a token, with the same X.
#[test]
fn owlin_spiralmancer_copies_a_permanent_spell() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[OWLIN_SPIRALMANCER])
            .hand(P0, &[ENDLESS_ONE]),
        P0,
    )
    .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &ENDLESS_ONE,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let s = resolve_stack(&option(&s, P0, 1));
    let ones: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Endless One")
        .map(|o| o.id)
        .collect();
    assert_eq!(ones.len(), 2);
    for id in ones {
        assert_eq!(pt(&s, id), (3, 3));
    }
}
