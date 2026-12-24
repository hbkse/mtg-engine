//! Strixhaven: School of Mages (STX): green cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

/// Answers trigger targets with `target`, resolves the stack until it is
/// empty or a decision other than trigger targets is pending.
fn drain(mut s: GameState, p: PlayerId, target: Option<Target>) -> GameState {
    loop {
        if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            s = choose_targets(&s, p, target.into_iter().collect());
        } else if s.pending.is_none() && !s.stack.is_empty() {
            s = resolve_top(&s);
        } else {
            return s;
        }
    }
}

// ----- Honor Troll -----------------------------------------------------------------------

/// Honor Troll: gaining life gains one more; at 25 or more life it is 4/4.
#[test]
fn honor_troll_adds_a_life_and_grows_at_twenty_five() {
    let s = Scenario::new()
        .hand(P0, &[SPRINGMANE_CERVIN])
        .battlefield(P0, &[HONOR_TROLL])
        .mana(P0, ManaType::Green, 3)
        .build();
    let troll = s.find_on_battlefield(P0, &HONOR_TROLL).unwrap();
    assert!(s.has_keyword(troll, Keyword::Vigilance));
    assert_eq!(pt(&s, troll), (Some(2), Some(3)));
    let s = drain(
        resolve_top(&cast(
            &s,
            P0,
            &SPRINGMANE_CERVIN,
            vec![],
            Payment::from_pool(),
        )),
        P0,
        None,
    );
    // 2 life from the Cervin, plus 1.
    assert_eq!(s.player(P0).life, 23);

    let s = Scenario::new()
        .battlefield(P0, &[HONOR_TROLL])
        .life(P0, 25)
        .build();
    let troll = s.find_on_battlefield(P0, &HONOR_TROLL).unwrap();
    assert_eq!(pt(&s, troll), (Some(4), Some(4)));
}

// ----- Karok Wrangler --------------------------------------------------------------------

/// Karok Wrangler: magecraft puts a +1/+1 counter on a creature you control;
/// casting a spell and copying it each trigger it (rule 707.10).
#[test]
fn karok_wrangler_puts_a_counter_when_you_cast_or_copy() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, FORK])
        .battlefield(P0, &[KAROK_WRANGLER, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    // Only your own creatures are legal.
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(giant)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    assert_eq!(s.stack.len(), 2);
    let bolt = spell_at(&s, 0);
    let s = cast(
        &s,
        P0,
        &FORK,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    );
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    // The copy of Bolt is on the stack and triggered it again.
    let s = drain(s, P0, Some(Target::Object(bears)));
    // Fork's copy: keep the target.
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = drain(s, P0, Some(Target::Object(bears)));
    assert_eq!(plus(&s, bears), 3);
}

// ----- Leyline Invocation ----------------------------------------------------------------

#[test]
fn leyline_invocation_makes_a_fractal_with_a_counter_per_land() {
    let s = Scenario::new()
        .hand(P0, &[LEYLINE_INVOCATION])
        .battlefield(P0, &[FOREST, FOREST, ISLAND])
        .battlefield(P1, &[MOUNTAIN])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LEYLINE_INVOCATION,
        vec![],
        Payment::from_pool(),
    ));
    let fractal = s.find_on_battlefield_named(P0, "Fractal Token").unwrap();
    assert_eq!(plus(&s, fractal), 3, "only your lands");
    assert_eq!(pt(&s, fractal), (Some(3), Some(3)));
}

// ----- Mage Duel -------------------------------------------------------------------------

#[test]
fn mage_duel_pumps_and_fights() {
    let s = Scenario::new()
        .hand(P0, &[MAGE_DUEL])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    // Both targets are required: the second must be one you don't control.
    assert!(
        try_cast(
            &s,
            P0,
            &MAGE_DUEL,
            vec![Target::Object(bears), Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &MAGE_DUEL,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
    ));
    // 3/4 Bears fight the 3/3 Giant: the Giant dies, the Bears survive.
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(pt(&s, bears), (Some(3), Some(4)));
    assert_eq!(s.object(bears).unwrap().damage, 3);
}

#[test]
fn mage_duel_costs_two_less_after_another_instant_or_sorcery() {
    let s = Scenario::new()
        .hand(P0, &[MAGE_DUEL, LIGHTNING_BOLT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let targets = vec![Target::Object(bears), Target::Object(giant)];
    // {G} alone is not enough without a spell cast before it...
    assert!(try_cast(&s, P0, &MAGE_DUEL, targets.clone(), Payment::from_pool()).is_err());
    // ...with Lightning Bolt cast first, it costs {G}.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = cast(&s, P0, &MAGE_DUEL, targets, Payment::from_pool());
    assert!(s.player(P0).mana_pool.is_empty());
}

// ----- Master Symmetrist -----------------------------------------------------------------

#[test]
fn master_symmetrist_gives_trample_to_creatures_with_power_equal_to_toughness() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MASTER_SYMMETRIST, GRIZZLY_BEARS, SERRA_ANGEL])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let sym = s.find_on_battlefield(P0, &MASTER_SYMMETRIST).unwrap();
    assert!(s.has_keyword(sym, Keyword::Reach));
    let s = attack(&s, P0, &[bears, angel, sym], P1);
    let s = drain(s, P0, None);
    // Bears 2/2 and Symmetrist 4/4 qualify; the 4/4 Angel is a 4/4 too.
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert!(s.has_keyword(sym, Keyword::Trample));
    assert!(s.has_keyword(angel, Keyword::Trample));
}

#[test]
fn master_symmetrist_skips_unequal_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MASTER_SYMMETRIST, HILL_GIANT, SPINED_KAROK])
        .build();
    let karok = s.find_on_battlefield(P0, &SPINED_KAROK).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = attack(&s, P0, &[karok, giant], P1);
    let s = drain(s, P0, None);
    // Spined Karok 2/4 doesn't qualify; Hill Giant 3/3 does.
    assert!(!s.has_keyword(karok, Keyword::Trample));
    assert!(s.has_keyword(giant, Keyword::Trample));
}

// ----- Overgrown Arch --------------------------------------------------------------------

#[test]
fn overgrown_arch_gains_life_and_learns() {
    let s = Scenario::new()
        .battlefield(P0, &[OVERGROWN_ARCH])
        .sideboard(P0, &[ENVIRONMENTAL_SCIENCES])
        .mana(P0, ManaType::Green, 2)
        .build();
    let arch = s.find_on_battlefield(P0, &OVERGROWN_ARCH).unwrap();
    assert!(s.has_keyword(arch, Keyword::Defender));
    let i = ability_index(&s, arch, "You gain 1 life");
    let s = resolve_top(&activate(&s, P0, arch, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 21);
    // Sacrifice: learn, with an empty hand, fetches the Lesson.
    let i = ability_index(&s, arch, "Learn");
    let s = resolve_top(&activate(&s, P0, arch, i, vec![], Payment::from_pool()).unwrap());
    let s = option(&s, P0, 0);
    assert!(s.find_on_battlefield(P0, &OVERGROWN_ARCH).is_none());
    assert!(s.find_in_hand(P0, &ENVIRONMENTAL_SCIENCES).is_some());
}

// ----- Professor of Zoomancy -------------------------------------------------------------

#[test]
fn professor_of_zoomancy_makes_a_pest_that_gains_life_when_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[PROFESSOR_OF_ZOOMANCY, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = drain(
        resolve_top(&cast(
            &s,
            P0,
            &PROFESSOR_OF_ZOOMANCY,
            vec![],
            Payment::from_pool(),
        )),
        P0,
        None,
    );
    let pest = s.find_on_battlefield_named(P0, "Pest Token").unwrap();
    assert_eq!(pt(&s, pest), (Some(1), Some(1)));
    let s = drain(
        resolve_top(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(pest)],
            Payment::from_pool(),
        )),
        P0,
        None,
    );
    assert_eq!(s.player(P0).life, 21);
}

// ----- Reckless Amplimancer --------------------------------------------------------------

#[test]
fn reckless_amplimancer_doubles_power_and_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[RECKLESS_AMPLIMANCER])
        .mana(P0, ManaType::Green, 5)
        .build();
    let amp = s.find_on_battlefield(P0, &RECKLESS_AMPLIMANCER).unwrap();
    let i = ability_index(&s, amp, "Double");
    let s = resolve_top(&activate(&s, P0, amp, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, amp), (Some(4), Some(4)));
}

// ----- Scurrid Colony --------------------------------------------------------------------

#[test]
fn scurrid_colony_grows_with_eight_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[SCURRID_COLONY, FOREST, FOREST, FOREST, FOREST])
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .build();
    let colony = s.find_on_battlefield(P0, &SCURRID_COLONY).unwrap();
    assert!(s.has_keyword(colony, Keyword::Reach));
    assert_eq!(pt(&s, colony), (Some(2), Some(2)), "seven lands");
    let s = Scenario::new()
        .battlefield(P0, &[SCURRID_COLONY, FOREST, FOREST, FOREST, FOREST])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST])
        .battlefield(P1, &[FOREST, FOREST])
        .build();
    let colony = s.find_on_battlefield(P0, &SCURRID_COLONY).unwrap();
    assert_eq!(pt(&s, colony), (Some(4), Some(4)), "eight lands");
}

// ----- Spined Karok and Springmane Cervin ------------------------------------------------

#[test]
fn spined_karok_is_a_two_four() {
    let s = Scenario::new().battlefield(P0, &[SPINED_KAROK]).build();
    let karok = s.find_on_battlefield(P0, &SPINED_KAROK).unwrap();
    assert_eq!(pt(&s, karok), (Some(2), Some(4)));
}

// ----- Tangletrap ------------------------------------------------------------------------

#[test]
fn tangletrap_hits_a_flier_or_destroys_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[TANGLETRAP])
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT, ORNITHOPTER])
        .mana(P0, ManaType::Green, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let orni = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    // Mode 1: only a creature with flying.
    assert!(
        try_cast_mode(&s, vec![Target::Object(giant)], 0).is_err(),
        "no flying"
    );
    let hit = resolve_top(&cast_mode(
        &s,
        P0,
        &TANGLETRAP,
        vec![Target::Object(angel)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(hit.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    // Mode 2: an artifact.
    let destroyed = resolve_top(&cast_mode(
        &s,
        P0,
        &TANGLETRAP,
        vec![Target::Object(orni)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(destroyed.find_in_graveyard(P1, &ORNITHOPTER).is_some());
    assert!(destroyed.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

fn try_cast_mode(
    s: &GameState,
    targets: Vec<Target>,
    mode: usize,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &TANGLETRAP).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(targets)
            .payment(Payment::from_pool())
            .mode(mode)
            .build(),
        &ApplyFlags::NONE,
    )
}

// ----- Verdant Mastery -------------------------------------------------------------------

fn mastery(alt: bool) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[VERDANT_MASTERY])
        .library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN, PLAINS, FOREST])
        .mana(P0, ManaType::Green, if alt { 4 } else { 6 })
        .build();
    let payment = if alt {
        Payment {
            alternative: Some(AlternativeCost::Printed),
            ..Payment::from_pool()
        }
    } else {
        Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &VERDANT_MASTERY, vec![], payment));
    // Search for four of the basic lands.
    let picks = vec![
        find_in_library(&s, P0, &ISLAND).unwrap(),
        find_in_library(&s, P0, &SWAMP).unwrap(),
        find_in_library(&s, P0, &MOUNTAIN).unwrap(),
        find_in_library(&s, P0, &PLAINS).unwrap(),
    ];
    choose(&s, P0, picks)
}

/// Verdant Mastery at full price: two of the four lands enter tapped under
/// your control and the other two go to your hand.
#[test]
fn verdant_mastery_puts_two_onto_the_battlefield_and_the_rest_into_hand() {
    let s = mastery(false);
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("{other:?}"),
    };
    let s = choose(&s, P0, candidates[..2].to_vec());
    let mine: Vec<&GameObject> = s.permanents().filter(|o| o.controller == P0).collect();
    assert_eq!(mine.len(), 2);
    assert!(mine.iter().all(|o| o.tapped));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P1).hand.len(), 0);
    assert!(s.permanents().all(|o| o.controller == P0));
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Verdant Mastery for {3}{G}: one land goes tapped to the opponent, two to
/// you, the last into your hand.
#[test]
fn verdant_mastery_cheaply_gives_an_opponent_a_land() {
    let s = mastery(true);
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("{other:?}"),
    };
    let given = candidates[0];
    let given_name = s.object(given).unwrap().card.name.clone();
    let s = choose(&s, P0, vec![given]);
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("{other:?}"),
    };
    assert_eq!(candidates.len(), 3);
    assert!(!candidates.contains(&given));
    let s = choose(&s, P0, candidates[..2].to_vec());
    let theirs: Vec<&GameObject> = s.permanents().filter(|o| o.controller == P1).collect();
    assert_eq!(theirs.len(), 1);
    assert!(theirs[0].tapped);
    assert_eq!(theirs[0].card.name, given_name);
    let mine: Vec<&GameObject> = s.permanents().filter(|o| o.controller == P0).collect();
    assert_eq!(mine.len(), 2);
    assert!(mine.iter().all(|o| o.tapped));
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Augmenter Pugilist // Echoing Equation --------------------------------------------

#[test]
fn augmenter_pugilist_gets_five_with_eight_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[AUGMENTER_PUGILIST_ECHOING_EQUATION])
        .battlefield(
            P0,
            &[FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST],
        )
        .build();
    let pug = s
        .find_on_battlefield(P0, &AUGMENTER_PUGILIST_ECHOING_EQUATION)
        .unwrap();
    assert!(s.has_keyword(pug, Keyword::Trample));
    assert_eq!(pt(&s, pug), (Some(3), Some(3)), "seven lands");
    let s = Scenario::new()
        .battlefield(P0, &[AUGMENTER_PUGILIST_ECHOING_EQUATION])
        .battlefield(
            P0,
            &[
                FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST,
            ],
        )
        .build();
    let pug = s
        .find_on_battlefield(P0, &AUGMENTER_PUGILIST_ECHOING_EQUATION)
        .unwrap();
    assert_eq!(pt(&s, pug), (Some(8), Some(8)), "eight lands");
}

/// Echoing Equation: each other creature you control becomes a copy of the
/// target, except it isn't legendary, until end of turn.
#[test]
fn echoing_equation_copies_a_creature_onto_the_others_without_legend() {
    let s = Scenario::new()
        .hand(P0, &[AUGMENTER_PUGILIST_ECHOING_EQUATION])
        .battlefield(P0, &[BLEX_VEXING_PEST_SEARCH_FOR_BLEX, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let blex = s
        .find_on_battlefield(P0, &BLEX_VEXING_PEST_SEARCH_FOR_BLEX)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        try_cast_back_face(
            &s,
            P0,
            &AUGMENTER_PUGILIST_ECHOING_EQUATION,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature you control"
    );
    let s = resolve_top(
        &try_cast_back_face(
            &s,
            P0,
            &AUGMENTER_PUGILIST_ECHOING_EQUATION,
            vec![Target::Object(blex)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(face_name(&s, bears), "Blex, Vexing Pest");
    assert!(
        !s.characteristics(bears)
            .unwrap()
            .supertypes
            .contains(&Supertype::Legendary)
    );
    assert!(
        s.characteristics(blex)
            .unwrap()
            .supertypes
            .contains(&Supertype::Legendary)
    );
    assert_eq!(face_name(&s, giant), "Hill Giant");
    // The spell resolved into the graveyard, front face up (712.6a).
    let card = s
        .find_in_graveyard(P0, &AUGMENTER_PUGILIST_ECHOING_EQUATION)
        .unwrap();
    assert_eq!(face_name(&s, card), "Augmenter Pugilist");
}

// ----- Blex, Vexing Pest // Search for Blex ----------------------------------------------

#[test]
fn blex_pumps_other_pests_and_gains_four_when_it_dies() {
    let s = Scenario::new()
        .hand(P1, &[LIGHTNING_BOLT])
        .active_player(P1)
        .battlefield(P0, &[BLEX_VEXING_PEST_SEARCH_FOR_BLEX, GRIZZLY_BEARS])
        .permanent(
            P0,
            cards::token(&cards::token_ids::INSECT_1_1_GREEN).unwrap(),
        )
        .mana(P1, ManaType::Red, 1)
        .build();
    let blex = s
        .find_on_battlefield(P0, &BLEX_VEXING_PEST_SEARCH_FOR_BLEX)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let insect = s.find_on_battlefield_named(P0, "Insect Token").unwrap();
    assert_eq!(pt(&s, insect), (Some(2), Some(2)));
    assert_eq!(pt(&s, bears), (Some(2), Some(2)));
    assert_eq!(pt(&s, blex), (Some(3), Some(2)), "not itself");
    let s = drain(
        cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(blex)],
            Payment::from_pool(),
        ),
        P0,
        None,
    );
    let s = resolve_top_if_stack(s);
    assert!(
        s.find_in_graveyard(P0, &BLEX_VEXING_PEST_SEARCH_FOR_BLEX)
            .is_some()
    );
    assert_eq!(s.player(P0).life, 24);
    assert_eq!(pt(&s, insect), (Some(1), Some(1)));
}

fn resolve_top_if_stack(mut s: GameState) -> GameState {
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

#[test]
fn search_for_blex_takes_any_number_of_five_and_costs_three_life_each() {
    let build = || {
        Scenario::new()
            .hand(P0, &[BLEX_VEXING_PEST_SEARCH_FOR_BLEX])
            .library(
                P0,
                &[FOREST, ISLAND, SWAMP, MOUNTAIN, PLAINS, GRIZZLY_BEARS],
            )
            .mana(P0, ManaType::Black, 4)
            .build()
    };
    let s = build();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    let s = resolve_top(
        &try_cast_back_face(
            &s,
            P0,
            &BLEX_VEXING_PEST_SEARCH_FOR_BLEX,
            vec![],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = choose(&s, P0, vec![forest, swamp]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).life, 14, "3 life for each card taken");
    assert_eq!(s.player(P0).graveyard.len(), 4, "3 left over and the spell");
    assert_eq!(s.player(P0).library.len(), 1);

    // Taking none costs nothing.
    let s = build();
    let s = resolve_top(
        &try_cast_back_face(
            &s,
            P0,
            &BLEX_VEXING_PEST_SEARCH_FOR_BLEX,
            vec![],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P0).graveyard.len(), 6);
}

// ----- Kianne, Dean of Substance // Imbraham, Dean of Theory ------------------------------

fn study_counter() -> CounterKind {
    CounterKind::Named("study".into())
}

#[test]
fn kianne_exiles_the_top_card_and_studies_nonlands() {
    for (top, land) in [(FOREST, true), (HILL_GIANT, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[KIANNE_DEAN_OF_SUBSTANCE_IMBRAHAM_DEAN_OF_THEORY])
            .library(P0, &[top.clone(), GRIZZLY_BEARS])
            .build();
        let kianne = s
            .find_on_battlefield(P0, &KIANNE_DEAN_OF_SUBSTANCE_IMBRAHAM_DEAN_OF_THEORY)
            .unwrap();
        let i = ability_index(&s, kianne, "Exile the top card");
        let s = resolve_top(&activate(&s, P0, kianne, i, vec![], Payment::from_pool()).unwrap());
        if land {
            assert!(s.find_in_hand(P0, &FOREST).is_some());
            assert!(s.exile.is_empty());
        } else {
            let card = exiled(&s, &HILL_GIANT);
            assert_eq!(s.object(card).unwrap().counter(&study_counter()), 1);
            assert!(s.player(P0).hand.is_empty());
        }
    }
}

#[test]
fn kianne_makes_a_fractal_for_each_different_mana_value_among_studied_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[KIANNE_DEAN_OF_SUBSTANCE_IMBRAHAM_DEAN_OF_THEORY])
        .exile(
            P0,
            &[BEAR_CUB, GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL, FOREST],
        )
        .exile(P1, &[LIGHTNING_BOLT])
        .counters(P0, &BEAR_CUB, study_counter(), 1)
        .counters(P0, &GRIZZLY_BEARS, study_counter(), 1)
        .counters(P0, &HILL_GIANT, study_counter(), 1)
        .counters(P0, &FOREST, study_counter(), 1)
        .counters(P1, &LIGHTNING_BOLT, study_counter(), 1)
        .mana(P0, ManaType::Green, 5)
        .build();
    let kianne = s
        .find_on_battlefield(P0, &KIANNE_DEAN_OF_SUBSTANCE_IMBRAHAM_DEAN_OF_THEORY)
        .unwrap();
    let i = ability_index(&s, kianne, "Create a 0/0");
    let s = resolve_top(&activate(&s, P0, kianne, i, vec![], Payment::from_pool()).unwrap());
    let fractal = s.find_on_battlefield_named(P0, "Fractal Token").unwrap();
    // Mana values 2 and 4 among nonland studied cards you own (the Angel has
    // no counter, the Forest is a land, the Bolt is the opponent's).
    assert_eq!(plus(&s, fractal), 2);
}

#[test]
fn imbraham_exiles_x_cards_and_returns_one_studied_card_to_hand() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[KIANNE_DEAN_OF_SUBSTANCE_IMBRAHAM_DEAN_OF_THEORY])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let imbraham = s
        .find_on_battlefield(P0, &KIANNE_DEAN_OF_SUBSTANCE_IMBRAHAM_DEAN_OF_THEORY)
        .unwrap();
    assert_eq!(face_name(&s, imbraham), "Imbraham, Dean of Theory");
    assert!(s.has_keyword(imbraham, Keyword::Flying));
    let i = ability_index(&s, imbraham, "Exile the top X");
    let s = resolve_top(&activate_x(&s, P0, imbraham, i, vec![], Payment::from_pool(), 2).unwrap());
    let giant = exiled(&s, &HILL_GIANT);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    assert_eq!(s.object(giant).unwrap().counter(&study_counter()), 1);
    assert_eq!(s.object(bears).unwrap().counter(&study_counter()), 1);
    assert_eq!(s.player(P0).library.len(), 1);
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.exile.len(), 1);
}

fn hand_has(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_in_hand(p, card).is_some()
}

/// Accomplished Alchemist.
#[test]
fn accomplished_alchemist_taps_for_any_color_or_for_the_life_gained() {
    let s = Scenario::new()
        .battlefield(P0, &[ACCOMPLISHED_ALCHEMIST])
        .build();
    let alchemist = s.find_on_battlefield(P0, &ACCOMPLISHED_ALCHEMIST).unwrap();
    let one = activate_for_mana(&s, P0, alchemist, 0, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(one.player(P0).mana_pool.get(ManaType::Red), 1);
    // After gaining 3 life, the second ability adds three.
    let s = Scenario::new()
        .battlefield(P0, &[ACCOMPLISHED_ALCHEMIST, GOLDEN_EGG])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let alchemist = s.find_on_battlefield(P0, &ACCOMPLISHED_ALCHEMIST).unwrap();
    let egg = s.find_on_battlefield(P0, &GOLDEN_EGG).unwrap();
    let life = ability_index(&s, egg, "You gain 3 life");
    let s = resolve_top(&activate(&s, P0, egg, life, vec![], Payment::from_pool()).unwrap());
    let three =
        activate_for_mana(&s, P0, alchemist, 1, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(three.player(P0).mana_pool.get(ManaType::Blue), 3);
}

/// Basic Conjuration.
#[test]
fn basic_conjuration_takes_a_creature_from_the_top_six_and_gains_three() {
    let s = Scenario::new()
        .hand(P0, &[BASIC_CONJURATION])
        .library(
            P0,
            &[
                ISLAND,
                FOREST,
                SERRA_ANGEL,
                MOUNTAIN,
                BEAR_CUB,
                SWAMP,
                PLAINS,
            ],
        )
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BASIC_CONJURATION,
        vec![],
        Payment::from_pool(),
    ));
    let angel = s.player(P0).library[2];
    let cub = s.player(P0).library[4];
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![s.player(P0).library[0]]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature card"
    );
    let _ = cub;
    let s = choose(&s, P0, vec![angel]);
    assert!(hand_has(&s, P0, &SERRA_ANGEL));
    assert_eq!(s.player(P0).life, 23);
    assert_eq!(s.player(P0).library.len(), 6);
}

/// Bayou Groff.
#[test]
fn bayou_groff_needs_a_sacrificed_creature_or_three_more_mana() {
    let s = Scenario::new()
        .hand(P0, &[BAYOU_GROFF])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 5)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let pay_mana = resolve_top(&cast(&s, P0, &BAYOU_GROFF, vec![], Payment::from_pool()));
    assert!(pay_mana.find_on_battlefield(P0, &BAYOU_GROFF).is_some());
    assert!(pay_mana.find_on_battlefield(P0, &BEAR_CUB).is_some());
    let mut cheap = s.clone();
    cheap.player_mut(P0).mana_pool = Default::default();
    cheap.player_mut(P0).mana_pool.add(ManaType::Green, 2);
    let sac = Payment {
        additional: vec![AdditionalCost::Sacrifice(cub)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&cheap, P0, &BAYOU_GROFF, vec![], sac));
    assert!(s.find_on_battlefield(P0, &BAYOU_GROFF).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// Big Play.
#[test]
fn big_play_pumps_gives_reach_and_adds_a_counter() {
    let s = Scenario::new()
        .hand(P0, &[BIG_PLAY])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BIG_PLAY,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(5), Some(5)));
    assert!(s.has_keyword(cub, Keyword::Reach));
}

/// Bookwurm.
#[test]
fn bookwurm_gains_three_draws_and_goes_back_into_the_library() {
    let s = Scenario::new()
        .hand(P0, &[BOOKWURM])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Green, 8)
        .build();
    let s = resolve_top(&cast(&s, P0, &BOOKWURM, vec![], Payment::from_pool()));
    let worm = s.find_on_battlefield(P0, &BOOKWURM).unwrap();
    assert!(s.has_keyword(worm, Keyword::Trample));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn bookwurm_returns_third_from_the_top_from_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[BOOKWURM])
        .library(P0, &[ISLAND, FOREST, MOUNTAIN, SWAMP])
        .mana(P0, ManaType::Green, 3)
        .build();
    let worm = s.find_in_graveyard(P0, &BOOKWURM).unwrap();
    let index = ability_index(&s, worm, "third from the top");
    let s = resolve_top(&activate(&s, P0, worm, index, vec![], Payment::from_pool()).unwrap());
    let third = s.player(P0).library[2];
    assert_eq!(
        s.object(third).unwrap().card.oracle_id.as_ref(),
        Some(&BOOKWURM)
    );
}

/// Charge Through.
#[test]
fn charge_through_gives_trample_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[CHARGE_THROUGH])
        .battlefield(P0, &[BEAR_CUB])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Green, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHARGE_THROUGH,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(cub, Keyword::Trample));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Containment Breach.
#[test]
fn containment_breach_destroys_and_makes_a_pest_for_a_cheap_permanent() {
    for (target, pest) in [(SOL_RING, true), (SERRA_ANGEL, false)] {
        let s = Scenario::new()
            .hand(P0, &[CONTAINMENT_BREACH])
            .battlefield(P1, std::slice::from_ref(&target))
            .battlefield(P1, &[BEAR_CUB])
            .mana(P0, ManaType::Green, 3)
            .build();
        let victim = s.find_on_battlefield(P1, &target).unwrap();
        let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        if pest {
            assert!(
                try_cast(
                    &s,
                    P0,
                    &CONTAINMENT_BREACH,
                    vec![Target::Object(cub)],
                    Payment::from_pool()
                )
                .is_err(),
                "an artifact or enchantment"
            );
            let s = resolve_top(&cast(
                &s,
                P0,
                &CONTAINMENT_BREACH,
                vec![Target::Object(victim)],
                Payment::from_pool(),
            ));
            assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
            assert!(s.find_on_battlefield_named(P0, "Pest Token").is_some());
        }
    }
}

#[test]
fn containment_breach_makes_no_pest_for_an_expensive_permanent() {
    let s = Scenario::new()
        .hand(P0, &[CONTAINMENT_BREACH])
        .battlefield(P1, &[PROPAGANDA])
        .mana(P0, ManaType::Green, 3)
        .build();
    let propaganda = s.find_on_battlefield(P1, &PROPAGANDA).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONTAINMENT_BREACH,
        vec![Target::Object(propaganda)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &PROPAGANDA).is_some());
    assert!(
        s.find_on_battlefield_named(P0, "Pest Token").is_none(),
        "mana value 3"
    );
}

/// Devouring Tendrils.
#[test]
fn devouring_tendrils_bites_and_gains_two_when_the_permanent_dies() {
    let s = Scenario::new()
        .hand(P0, &[DEVOURING_TENDRILS])
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEVOURING_TENDRILS,
        vec![Target::Object(angel), Target::Object(cub)],
        Payment::from_pool(),
    ));
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).life, 22);
}

/// Dragonsguard Elite.
#[test]
fn dragonsguard_elite_grows_on_magecraft_and_doubles_its_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[DRAGONSGUARD_ELITE])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 6)
        .build();
    let elite = s.find_on_battlefield(P0, &DRAGONSGUARD_ELITE).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.power(elite), Some(3));
    let s = Scenario::new()
        .battlefield(P0, &[DRAGONSGUARD_ELITE])
        .counters(P0, &DRAGONSGUARD_ELITE, CounterKind::PlusOnePlusOne, 3)
        .mana(P0, ManaType::Green, 6)
        .build();
    let elite = s.find_on_battlefield(P0, &DRAGONSGUARD_ELITE).unwrap();
    let index = ability_index(&s, elite, "Double the number");
    let s = resolve_top(&activate(&s, P0, elite, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(elite), Some(8), "six counters on a 2/2");
}

/// Emergent Sequence.
#[test]
fn emergent_sequence_fetches_a_land_that_becomes_a_fractal_creature() {
    let s = Scenario::new()
        .hand(P0, &[EMERGENT_SEQUENCE, FOREST])
        .library(P0, &[BEAR_CUB, ISLAND])
        .mana(P0, ManaType::Green, 2)
        .build();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = play_land_card(&s, forest);
    let s = resolve_top(&cast(
        &s,
        P0,
        &EMERGENT_SEQUENCE,
        vec![],
        Payment::from_pool(),
    ));
    let s = match s.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => choose(&s, P0, candidates),
        _ => s,
    };
    let island = find_on_battlefield_any(&s, "Island");
    let c = s.characteristics(island).unwrap();
    assert!(c.is_land() && c.is_creature() && c.has_subtype("Fractal"));
    assert_eq!(
        (s.power(island), s.toughness(island)),
        (Some(2), Some(2)),
        "a counter for the played Forest and the fetched Island"
    );
    assert!(s.object(island).unwrap().tapped);
}

fn play_land_card(s: &GameState, card: ObjectId) -> GameState {
    act(s, GameAction::play_land(P0, card).build())
}

fn find_on_battlefield_any(s: &GameState, name: &str) -> ObjectId {
    s.find_on_battlefield_named(P0, name).unwrap_or_else(|| {
        panic!(
            "no {name}: {:?} pending {:?}",
            s.permanents()
                .map(|o| o.card.name.clone())
                .collect::<Vec<_>>(),
            s.pending
        )
    })
}

/// Exponential Growth.
#[test]
fn exponential_growth_doubles_power_x_times() {
    let s = Scenario::new()
        .hand(P0, &[EXPONENTIAL_GROWTH])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 8)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let card = s.find_in_hand(P0, &EXPONENTIAL_GROWTH).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .x(3)
            .targets(vec![Target::Object(cub)])
            .payment(Payment::from_pool())
            .build(),
    ));
    assert_eq!(s.power(cub), Some(16), "2 doubled three times");
    assert_eq!(s.toughness(cub), Some(2));
}

/// Field Trip.
#[test]
fn field_trip_fetches_a_tapped_forest_and_learns() {
    let s = Scenario::new()
        .hand(P0, &[FIELD_TRIP])
        .library(P0, &[ISLAND, FOREST])
        .sideboard(P0, &[EXPANDED_ANATOMY])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &FIELD_TRIP, vec![], Payment::from_pool()));
    let forest = find_in_library(&s, P0, &FOREST);
    let s = if let Some(forest) = forest {
        choose(&s, P0, vec![forest])
    } else {
        s
    };
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(forest).unwrap().tapped);
    let s = option(&s, P0, 0);
    assert!(hand_has(&s, P0, &EXPANDED_ANATOMY));
}

/// Fortifying Draught.
#[test]
fn fortifying_draught_gains_two_and_pumps_by_the_life_gained_this_turn() {
    let s = Scenario::new()
        .hand(P0, &[FORTIFYING_DRAUGHT])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FORTIFYING_DRAUGHT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 22);
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(4)));
}

/// Gnarled Professor.
#[test]
fn gnarled_professor_tramples_and_learns() {
    let s = Scenario::new()
        .hand(P0, &[GNARLED_PROFESSOR])
        .sideboard(P0, &[EXPANDED_ANATOMY])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GNARLED_PROFESSOR,
        vec![],
        Payment::from_pool(),
    ));
    let professor = s.find_on_battlefield(P0, &GNARLED_PROFESSOR).unwrap();
    assert!(s.has_keyword(professor, Keyword::Trample));
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(hand_has(&s, P0, &EXPANDED_ANATOMY));
}

// ----- Fractal Summoning, Golden Ratio, Manifestation Sage, Needlethorn Drake -----

/// Fractal Summoning: a Lesson; a Fractal with X +1/+1 counters.
#[test]
fn fractal_summoning_makes_an_x_x_fractal() {
    let s = Scenario::new()
        .hand(P0, &[FRACTAL_SUMMONING])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let id = s.find_in_hand(P0, &FRACTAL_SUMMONING).unwrap();
    assert!(s.characteristics(id).unwrap().has_subtype("Lesson"));
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &FRACTAL_SUMMONING,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let f = s.find_on_battlefield_named(P0, "Fractal Token").unwrap();
    assert_eq!((s.power(f), s.toughness(f)), (Some(3), Some(3)));
}

#[test]
fn fractal_summoning_with_x_zero_dies() {
    let s = Scenario::new()
        .hand(P0, &[FRACTAL_SUMMONING])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &FRACTAL_SUMMONING,
        vec![],
        0,
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield_named(P0, "Fractal Token").is_none());
}

/// Golden Ratio: a card for each different power among your creatures.
#[test]
fn golden_ratio_draws_per_distinct_power() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS, KARGAN_WARLEADER])
        .battlefield(P1, &[AKOUM_WARRIOR_AKOUM_TEETH])
        .hand(P0, &[GOLDEN_RATIO])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &GOLDEN_RATIO, vec![], Payment::from_pool()));
    // Powers 2, 2 and 3: two different (the opponent's 4 doesn't count).
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Manifestation Sage: a Fractal with a counter for each card in your hand.
#[test]
fn manifestation_sage_counts_the_cards_in_hand() {
    let s = Scenario::new()
        .hand(P0, &[MANIFESTATION_SAGE, FOREST, FOREST, SHOCK])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &MANIFESTATION_SAGE,
        vec![],
        Payment::from_pool(),
    )));
    let f = s.find_on_battlefield_named(P0, "Fractal Token").unwrap();
    assert_eq!((s.power(f), s.toughness(f)), (Some(3), Some(3)));
    let sage = s.find_on_battlefield(P0, &MANIFESTATION_SAGE).unwrap();
    assert_eq!(s.power(sage), Some(2));
}

/// Needlethorn Drake: flying and deathtouch.
#[test]
fn needlethorn_drake_has_flying_and_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[NEEDLETHORN_DRAKE])
        .build();
    let d = s.find_on_battlefield(P0, &NEEDLETHORN_DRAKE).unwrap();
    assert!(s.has_keyword(d, Keyword::Flying));
    assert!(s.has_keyword(d, Keyword::Deathtouch));
    assert_eq!((s.power(d), s.toughness(d)), (Some(1), Some(1)));
}

// ----- Ecological Appreciation -----------------------------------------------------------

/// Ecological Appreciation: four creature cards found in the library and
/// graveyard; the opponent picks two (one from each zone), which are
/// shuffled into the library; only the other two enter.
#[test]
fn ecological_appreciation_puts_the_rest_onto_the_battlefield() {
    let s = Scenario::new()
        .hand(P0, &[ECOLOGICAL_APPRECIATION])
        .library(P0, &[BEAR_CUB, SAVANNAH_LIONS, FOREST])
        .graveyard(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .mana(P0, ManaType::Green, 5)
        .build();
    let card = s.find_in_hand(P0, &ECOLOGICAL_APPRECIATION).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .x(2)
            .payment(Payment::from_pool())
            .build(),
    ));
    let cub = s.player(P0).library[0];
    let lions = s.player(P0).library[1];
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_in_graveyard(P0, &LLANOWAR_ELVES).unwrap();
    let s = choose(&s, P0, vec![cub, lions, bears, elves]);
    let s = choose(&s, P1, vec![cub, bears]);
    let s = advance_until(&s, |s| s.pending.is_none() && s.stack.is_empty());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(
        s.player(P0).library.len(),
        3,
        "Bear Cub, Grizzly Bears, Forest"
    );
    assert!(s.player(P0).graveyard.is_empty());
    assert!(
        s.exile
            .iter()
            .any(|id| { s.object(*id).unwrap().card.oracle_id == Some(ECOLOGICAL_APPRECIATION) })
    );
}
