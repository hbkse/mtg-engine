//! Behaviour tests for the blue Gatecrash (GTC) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ----- Helpers ---------------------------------------------------------------

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn attack_with(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    attack(&s, P0, attackers, P1)
}

fn to_declare_blockers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

// ----- Evolve (rule 702.100) --------------------------------------------------

/// Cloudfin Raptor: flying; evolve puts a counter on it whenever a creature
/// with greater power or toughness enters under its controller's control.
#[test]
fn cloudfin_raptor_evolves_only_for_bigger_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[CLOUDFIN_RAPTOR])
        .hand(P0, &[SAVANNAH_LIONS, BEAR_CUB, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Green, 4)
        .build();
    let raptor = s.find_on_battlefield(P0, &CLOUDFIN_RAPTOR).unwrap();
    assert!(s.has_keyword(raptor, Keyword::Flying));
    // A 2/1 has greater power than 0/1.
    let s = settle(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    assert_eq!(counters(&s, raptor), 1);
    assert_eq!(pt(&s, raptor), (Some(1), Some(2)));
    // A 2/2 has greater power and toughness than 1/2.
    let s = settle(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(counters(&s, raptor), 2);
    // Another 2/2 isn't greater than 2/3: no trigger at all.
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(s.stack.is_empty(), "evolve didn't trigger");
    assert_eq!(counters(&s, raptor), 2);
}

/// An opponent's creature doesn't trigger evolve.
#[test]
fn cloudfin_raptor_ignores_an_opponents_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CLOUDFIN_RAPTOR])
        .hand(P1, &[HILL_GIANT])
        .mana(P1, ManaType::Red, 4)
        .build();
    let raptor = s.find_on_battlefield(P0, &CLOUDFIN_RAPTOR).unwrap();
    let s = settle(&cast(&s, P1, &HILL_GIANT, vec![], Payment::from_pool()));
    assert_eq!(counters(&s, raptor), 0);
}

/// Clinging Anemones: defender, evolve; toughness alone may be the greater stat.
#[test]
fn clinging_anemones_evolves_on_greater_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[CLINGING_ANEMONES])
        .hand(P0, &[WALKING_CORPSE, HILL_GIANT])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 4)
        .build();
    let anemones = s.find_on_battlefield(P0, &CLINGING_ANEMONES).unwrap();
    assert!(s.has_keyword(anemones, Keyword::Defender));
    // 2/2: power greater than 1: evolves.
    let s = settle(&cast(&s, P0, &WALKING_CORPSE, vec![], Payment::from_pool()));
    assert_eq!(pt(&s, anemones), (Some(2), Some(5)));
    // 3/3: power 3 > 2: evolves again.
    let s = settle(&cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
    assert_eq!(pt(&s, anemones), (Some(3), Some(6)));
}

// ----- Spells ----------------------------------------------------------------------

/// Enter the Infinite: draw cards equal to the cards in your library, then
/// put a card from your hand on top of your library; no maximum hand size
/// until your next turn.
#[test]
fn enter_the_infinite_draws_the_library_and_puts_one_back() {
    let s = Scenario::new()
        .hand(P0, &[ENTER_THE_INFINITE])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Blue, 12)
        .build();
    assert_eq!(s.max_hand_size(P0), Some(7));
    let s = resolve_top(&cast(
        &s,
        P0,
        &ENTER_THE_INFINITE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 3);
    assert!(s.player(P0).library.is_empty());
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).library.len(), 1);
    assert!(
        s.find_in_hand(P0, &ISLAND).is_none(),
        "on top of the library"
    );
    assert_eq!(s.max_hand_size(P0), None, "no maximum hand size");
}

/// Gridlock: tap X target nonland permanents.
#[test]
fn gridlock_taps_x_nonland_permanents() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, BEAR_CUB, FOREST])
        .hand(P0, &[GRIDLOCK])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &GRIDLOCK,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err(),
        "lands aren't legal targets"
    );
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &GRIDLOCK,
        vec![Target::Object(giant), Target::Object(bear)],
        2,
        Payment::from_pool(),
    ));
    assert!(s.object(giant).unwrap().tapped);
    assert!(s.object(bear).unwrap().tapped);
    assert!(!s.object(forest).unwrap().tapped);
}

/// Rapid Hybridization: destroy target creature (it can't be regenerated);
/// its controller creates a 3/3 green Frog Lizard.
#[test]
fn rapid_hybridization_gives_the_controller_a_frog_lizard() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[RAPID_HYBRIDIZATION])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAPID_HYBRIDIZATION,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let frog = s
        .permanents_controlled_by(P1)
        .into_iter()
        .find(|id| {
            s.object(*id)
                .is_some_and(|o| o.card.name == "Frog Lizard Token")
        })
        .expect("a Frog Lizard for the creature's controller");
    assert_eq!(pt(&s, frog), (Some(3), Some(3)));
    assert!(s.permanents_controlled_by(P0).is_empty());
}

/// It can't be regenerated.
#[test]
fn rapid_hybridization_ignores_regeneration() {
    let s = Scenario::new()
        .battlefield(P0, &[DUTIFUL_THRULL])
        .hand(P0, &[RAPID_HYBRIDIZATION])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let thrull = s.find_on_battlefield(P0, &DUTIFUL_THRULL).unwrap();
    let i = ability_index(&s, thrull, "Regenerate");
    let s = resolve_top(&activate(&s, P0, thrull, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAPID_HYBRIDIZATION,
        vec![Target::Object(thrull)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &DUTIFUL_THRULL).is_none());
    assert!(s.find_in_graveyard(P0, &DUTIFUL_THRULL).is_some());
}

/// Scatter Arc: counter target noncreature spell, draw a card.
#[test]
fn scatter_arc_counters_a_noncreature_spell_and_draws() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT, BEAR_CUB])
        .hand(P0, &[SCATTER_ARC])
        .library(P0, &[FOREST])
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let bolt = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SCATTER_ARC,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20);
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());

    // A creature spell isn't a legal target.
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[BEAR_CUB])
        .hand(P0, &[SCATTER_ARC])
        .mana(P1, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let bear = spell_at(&s, 0);
    assert!(
        try_cast(
            &s,
            P0,
            &SCATTER_ARC,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Spell Rupture: counter target spell unless its controller pays X, the
/// greatest power among creatures you control.
#[test]
fn spell_rupture_taxes_by_the_greatest_power() {
    let setup = || {
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[HILL_GIANT, BEAR_CUB])
            .hand(P1, &[LIGHTNING_BOLT])
            .hand(P0, &[SPELL_RUPTURE])
            .mana(P1, ManaType::Red, 1)
            .mana(P1, ManaType::Colorless, 3)
            .mana(P0, ManaType::Blue, 2)
            .build()
    };
    let cast_rupture = |s: &GameState| {
        let s = cast(
            s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment {
                pool: Some(vec![0]),
                ..Payment::default()
            },
        );
        let s = act(&s, GameAction::pass(P1));
        let bolt = spell_at(&s, 0);
        resolve_top(&cast(
            &s,
            P0,
            &SPELL_RUPTURE,
            vec![Target::Object(bolt)],
            Payment::from_pool(),
        ))
    };
    // X is 3 (the Hill Giant): paying {3} saves the spell...
    let s = cast_rupture(&setup());
    assert!(s.pending.is_some(), "P1 is asked whether to pay");
    let paid = resolve_top(&pay(&s, P1, Some(Payment::from_pool())));
    assert_eq!(paid.player(P0).life, 17);
    // ...declining counters it.
    let declined = pay(&s, P1, None);
    assert_eq!(declined.player(P0).life, 20);
    assert!(declined.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
}

// ----- Creatures ---------------------------------------------------------------------

/// Diluvian Primordial: flying; when it enters, you may cast up to one target
/// instant or sorcery card from an opponent's graveyard without paying its
/// mana cost; that spell is exiled instead of going to a graveyard.
#[test]
fn diluvian_primordial_casts_an_opponents_spell_for_free() {
    let s = Scenario::new()
        .hand(P0, &[DILUVIAN_PRIMORDIAL])
        .graveyard(P1, &[LIGHTNING_BOLT, BEAR_CUB])
        .graveyard(P0, &[SHOCK])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DILUVIAN_PRIMORDIAL,
        vec![],
        Payment::from_pool(),
    ));
    let bolt = s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    let bear = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    for illegal in [bear, shock] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(illegal)],
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "only instants and sorceries in an opponent's graveyard"
        );
    }
    let s = choose_targets(&s, P0, vec![Target::Object(bolt)]);
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastAnyOf { .. },
            ..
        })
    ));
    let bolt = s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_none());
    assert!(!exiled_owned_by(&s, P1).is_empty(), "exiled instead");
}

/// Diluvian Primordial's target is "up to one": it may cast nothing.
#[test]
fn diluvian_primordial_may_choose_no_target() {
    let s = Scenario::new()
        .hand(P0, &[DILUVIAN_PRIMORDIAL])
        .graveyard(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DILUVIAN_PRIMORDIAL,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&choose_targets(&s, P0, vec![Target::Unchosen]));
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
}

/// Frilled Oculus: {1}{G}: +2/+2 until end of turn, once each turn.
#[test]
fn frilled_oculus_pumps_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[FRILLED_OCULUS])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let oculus = s.find_on_battlefield(P0, &FRILLED_OCULUS).unwrap();
    let i = ability_index(&s, oculus, "+2/+2");
    let s = resolve_top(&activate(&s, P0, oculus, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, oculus), (Some(3), Some(5)));
    assert!(
        activate(&s, P0, oculus, i, vec![], Payment::from_pool()).is_err(),
        "only once each turn"
    );
}

/// Incursion Specialist: whenever you cast your second spell each turn, it
/// gets +2/+0 and can't be blocked this turn.
#[test]
fn incursion_specialist_triggers_on_the_second_spell_only() {
    let s = Scenario::new()
        .battlefield(P0, &[INCURSION_SPECIALIST])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT, SHOCK, GIANT_GROWTH])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Green, 1)
        .build();
    let spec = s.find_on_battlefield(P0, &INCURSION_SPECIALIST).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment {
            pool: Some(vec![0]),
            ..Payment::default()
        },
    );
    assert_eq!(s.stack.len(), 1, "the first spell doesn't trigger it");
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment {
            pool: Some(vec![0]),
            ..Payment::default()
        },
    );
    assert_eq!(s.stack.len(), 3, "the trigger goes above the second spell");
    let s = resolve_top(&s);
    assert_eq!(pt(&s, spec), (Some(3), Some(3)));
    // The third spell doesn't trigger it again.
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(spec)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 3);
    // It can't be blocked this turn.
    let s = settle(&s);
    let s = attack_with(&s, &[spec]);
    let s = to_declare_blockers(&s);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let refused = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: giant,
                attacker: spec,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err());
}

/// Keymaster Rogue: can't be blocked; when it enters, return a creature you
/// control to its owner's hand (it may be itself).
#[test]
fn keymaster_rogue_returns_a_creature_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[KEYMASTER_ROGUE])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &KEYMASTER_ROGUE,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &KEYMASTER_ROGUE).is_some());
}

/// Keymaster Rogue's trigger isn't optional: alone, it returns itself.
#[test]
fn keymaster_rogue_returns_itself_when_alone() {
    let s = Scenario::new()
        .hand(P0, &[KEYMASTER_ROGUE])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &KEYMASTER_ROGUE,
        vec![],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        let rogue = s.find_on_battlefield(P0, &KEYMASTER_ROGUE).unwrap();
        choose(&s, P0, vec![rogue])
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &KEYMASTER_ROGUE).is_some());
}

/// Leyline Phantom: when it deals combat damage, return it to its owner's
/// hand, but only if it survived combat.
#[test]
fn leyline_phantom_returns_to_hand_when_it_survives() {
    let s = Scenario::new().battlefield(P0, &[LEYLINE_PHANTOM]).build();
    let phantom = s.find_on_battlefield(P0, &LEYLINE_PHANTOM).unwrap();
    let s = attack_with(&s, &[phantom]);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(s.find_in_hand(P0, &LEYLINE_PHANTOM).is_some());
    assert_eq!(s.player(P1).life, 15);
}

/// A Phantom that dies in the same combat damage step stays dead.
#[test]
fn leyline_phantom_that_dies_isnt_returned() {
    let s = Scenario::new()
        .battlefield(P0, &[LEYLINE_PHANTOM])
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .build();
    let phantom = s.find_on_battlefield(P0, &LEYLINE_PHANTOM).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack_with(&s, &[phantom]);
    let s = to_declare_blockers(&s);
    let s = act(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![
                BlockDeclaration {
                    blocker: angel,
                    attacker: phantom,
                },
                BlockDeclaration {
                    blocker: giant,
                    attacker: phantom,
                },
            ],
        )
        .build(),
    );
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(s.find_on_battlefield(P0, &LEYLINE_PHANTOM).is_none());
    assert!(s.find_in_hand(P0, &LEYLINE_PHANTOM).is_none());
    assert!(s.find_in_graveyard(P0, &LEYLINE_PHANTOM).is_some());
}

/// Mindeye Drake: flying; when it dies, target player mills five cards.
#[test]
fn mindeye_drake_mills_five_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[MINDEYE_DRAKE])
        .hand(P1, &[LIGHTNING_BOLT, SHOCK, LIGHTNING_BOLT])
        .unknown_library(P1, 10)
        .mana(P1, ManaType::Red, 2)
        .active_player(P1)
        .build();
    let drake = s.find_on_battlefield(P0, &MINDEYE_DRAKE).unwrap();
    assert!(s.has_keyword(drake, Keyword::Flying));
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(drake)],
        Payment {
            pool: Some(vec![0]),
            ..Payment::default()
        },
    ));
    let s = resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(drake)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &MINDEYE_DRAKE).is_none());
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert_eq!(s.player(P1).library.len(), 5);
}

/// Realmwright: as it enters choose a basic land type; lands you control are
/// that type in addition to their other types (and not the opponent's).
#[test]
fn realmwright_adds_the_chosen_land_type_to_your_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS])
        .battlefield(P1, &[PLAINS])
        .hand(P0, &[REALMWRIGHT])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let theirs = s.find_on_battlefield(P1, &PLAINS).unwrap();
    let s = settle(&cast(&s, P0, &REALMWRIGHT, vec![], Payment::from_pool()));
    let s = name(&s, P0, "Forest");
    let s = settle(&s);
    let chars = s.characteristics(plains).unwrap();
    assert!(chars.has_subtype("Plains"));
    assert!(chars.has_subtype("Forest"));
    assert!(!s.characteristics(theirs).unwrap().has_subtype("Forest"));
    // The land taps for {G} as well as {W}.
    let green = s
        .characteristics(plains)
        .unwrap()
        .abilities
        .iter()
        .filter(|a| matches!(a, Ability::Activated(x) if x.mana_ability))
        .count();
    assert_eq!(green, 2);
}

/// Sapphire Drake: flying; each creature you control with a +1/+1 counter on
/// it has flying (a creature without one doesn't, nor does an opponent's).
#[test]
fn sapphire_drake_grants_flying_to_creatures_with_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[SAPPHIRE_DRAKE, BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .counters(P1, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(s.has_keyword(bear, Keyword::Flying));
    assert!(!s.has_keyword(bears, Keyword::Flying));
    assert!(!s.has_keyword(giant, Keyword::Flying));
}

/// Simic Fluxmage: {1}{U}, {T}: move a +1/+1 counter from it onto target creature.
#[test]
fn simic_fluxmage_moves_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[SIMIC_FLUXMAGE, BEAR_CUB])
        .counters(P0, &SIMIC_FLUXMAGE, CounterKind::PlusOnePlusOne, 2)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let mage = s.find_on_battlefield(P0, &SIMIC_FLUXMAGE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, mage, "Move a +1/+1 counter");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mage,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(counters(&s, mage), 1);
    assert_eq!(counters(&s, bear), 1);
}

/// Simic Fluxmage evolves too.
#[test]
fn simic_fluxmage_evolves() {
    let s = Scenario::new()
        .battlefield(P0, &[SIMIC_FLUXMAGE])
        .hand(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let mage = s.find_on_battlefield(P0, &SIMIC_FLUXMAGE).unwrap();
    let s = settle(&cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
    assert_eq!(counters(&s, mage), 1);
}

/// Way of the Thief: +2/+2, and can't be blocked as long as you control a Gate.
#[test]
fn way_of_the_thief_pumps_and_is_unblockable_with_a_gate() {
    let without = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[WAY_OF_THE_THIEF])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bear = without.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = without.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &without,
        P0,
        &WAY_OF_THE_THIEF,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bear), (Some(4), Some(4)));
    let blocks = |s: &GameState| {
        let s = attack_with(s, &[bear]);
        let s = to_declare_blockers(&s);
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: giant,
                    attacker: bear,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blocks(&s).is_ok(), "blockable with no Gate");
    let with_gate = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, AZORIUS_GUILDGATE])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[WAY_OF_THE_THIEF])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bear = with_gate.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = with_gate.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &with_gate,
        P0,
        &WAY_OF_THE_THIEF,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = attack_with(&s, &[bear]);
    let s = to_declare_blockers(&s);
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: giant,
                    attacker: bear,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
}

/// Agoraphobia: enchanted creature gets -5/-0; {2}{U}: return it to hand.
#[test]
fn agoraphobia_shrinks_and_returns_to_hand() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[AGORAPHOBIA])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AGORAPHOBIA,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, giant), (Some(-2), Some(3)));
    let aura = s.find_on_battlefield(P0, &AGORAPHOBIA).unwrap();
    let i = ability_index(&s, aura, "Return this Aura");
    let s = resolve_top(&activate(&s, P0, aura, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &AGORAPHOBIA).is_some());
    assert_eq!(pt(&s, giant), (Some(3), Some(3)));
    // Only its controller can activate it.
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[AGORAPHOBIA])
        .mana(P0, ManaType::Blue, 2)
        .mana(P1, ManaType::Blue, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AGORAPHOBIA,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let aura = s.find_on_battlefield(P0, &AGORAPHOBIA).unwrap();
    let i = ability_index(&s, aura, "Return this Aura");
    assert!(activate(&s, P1, aura, i, vec![], Payment::from_pool()).is_err());
}

/// Plenty of blue and black mana.
fn rich(sc: Scenario) -> Scenario {
    sc.mana(P0, ManaType::Blue, 8).mana(P0, ManaType::Black, 8)
}

/// Casts `card` and resolves it up to its encode choice (or a decision of its
/// own before that).
fn cast_spell(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_top(&cast(s, P0, card, targets, Payment::from_pool()))
}

/// Answers the encode choice (rule 702.99a): the card goes encoded on `on`.
fn encode(s: &GameState, on: ObjectId) -> GameState {
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseObjects { .. },
                ..
            })
        ),
        "the encode choice: {:?}",
        s.pending
    );
    choose(s, P0, vec![on])
}

/// `attacker` hits P1; the encoded trigger resolves and its copy is cast
/// free at `targets` and resolves (rule 702.99a).
fn copy_on_hit(s: &GameState, attacker: ObjectId, targets: Vec<Target>) -> GameState {
    let s = resolve_top(&hit_unblocked(s, attacker));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastCopy { copy, .. },
        ..
    }) = &s.pending
    else {
        panic!("cast the copy: {:?}", s.pending);
    };
    let copy = *copy;
    resolve_top(&cast_from(&s, P0, copy, targets, free()).unwrap())
}

fn exiled_named(s: &GameState, name: &str) -> Option<ObjectId> {
    s.exile
        .iter()
        .copied()
        .find(|id| s.object(*id).is_some_and(|o| o.card.name == name))
}

#[test]
fn hands_of_binding_taps_and_freezes_then_again_from_the_copy() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[HANDS_OF_BINDING])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[SERRA_ANGEL, LLANOWAR_ELVES]),
    )
    .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    // Refused: a creature you control.
    assert!(
        try_cast(
            &s,
            P0,
            &HANDS_OF_BINDING,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = encode(
        &cast_spell(&s, &HANDS_OF_BINDING, vec![Target::Object(angel)]),
        bears,
    );
    assert!(s.object(angel).unwrap().tapped);
    let s = copy_on_hit(&s, bears, vec![Target::Object(elves)]);
    assert!(s.object(elves).unwrap().tapped);
    assert!(
        exiled_named(&s, "Hands of Binding").is_some(),
        "still encoded"
    );
}

#[test]
fn last_thoughts_draws_a_card_and_again_from_the_copy() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[LAST_THOUGHTS])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .library(P0, &[FOREST; 4]),
    )
    .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = encode(&cast_spell(&s, &LAST_THOUGHTS, vec![]), bears);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(
        s.player(P0).graveyard.is_empty(),
        "exiled, not in the graveyard"
    );
    let s = copy_on_hit(&s, bears, vec![]);
    assert_eq!(s.player(P0).hand.len(), 2);
}

#[test]
fn stolen_identity_copies_an_artifact_or_creature() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[STOLEN_IDENTITY])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[SOL_RING, PACIFISM]),
    )
    .mana(P0, ManaType::Blue, 4)
    .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let pacifism = s.find_on_battlefield(P1, &PACIFISM).unwrap();
    // Refused: an enchantment that is neither.
    assert!(
        try_cast(
            &s,
            P0,
            &STOLEN_IDENTITY,
            vec![Target::Object(pacifism)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = encode(
        &cast_spell(&s, &STOLEN_IDENTITY, vec![Target::Object(ring)]),
        bears,
    );
    let rings = |s: &GameState| {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Sol Ring")
            .count()
    };
    assert_eq!(rings(&s), 1);
    let s = copy_on_hit(&s, bears, vec![Target::Object(bears)]);
    assert_eq!(
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Grizzly Bears")
            .count(),
        2
    );
}

#[test]
fn voidwalk_exiles_a_creature_until_the_next_end_step() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[VOIDWALK])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[SERRA_ANGEL]),
    )
    .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = encode(
        &cast_spell(&s, &VOIDWALK, vec![Target::Object(angel)]),
        bears,
    );
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    let s = through_end_step(&s);
    assert!(
        s.find_on_battlefield(P1, &SERRA_ANGEL).is_some(),
        "back under its owner's control"
    );
}

// ----- Evolve (rule 702.100) -----

/// Casts `card` from hand and resolves everything it causes.
fn enter(s: &GameState, card: &OracleId) -> GameState {
    let mut s = resolve_top(&cast(s, P0, card, vec![], Payment::from_pool()));
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

#[test]
fn clinging_anemones_evolves_when_a_bigger_creature_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[CLINGING_ANEMONES])
        .hand(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .mana(P0, ManaType::Green, 3)
        .build();
    let me = s.find_on_battlefield(P0, &CLINGING_ANEMONES).unwrap();
    // 1/1 is smaller in power and toughness: no counter.
    let s = enter(&s, &LLANOWAR_ELVES);
    assert_eq!(plus_counters(&s, me), 0);
    // 2/2 has greater power than 1/4.
    let s = enter(&s, &GRIZZLY_BEARS);
    assert_eq!(plus_counters(&s, me), 1);
    assert_eq!((s.power(me), s.toughness(me)), (Some(2), Some(5)));
    assert!(s.has_keyword(me, Keyword::Defender));
}

#[test]
fn cloudfin_raptor_flies_and_evolves() {
    let s = Scenario::new()
        .battlefield(P0, &[CLOUDFIN_RAPTOR])
        .hand(P0, &[LLANOWAR_ELVES])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let me = s.find_on_battlefield(P0, &CLOUDFIN_RAPTOR).unwrap();
    assert!(s.has_keyword(me, Keyword::Flying));
    // An opponent's creature (already there) doesn't count; yours entering does.
    let s = enter(&s, &LLANOWAR_ELVES);
    assert_eq!(plus_counters(&s, me), 1);
}

#[test]
fn simic_fluxmage_moves_its_counter_onto_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SIMIC_FLUXMAGE, SERRA_ANGEL])
        .counters(P0, &SIMIC_FLUXMAGE, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let me = s.find_on_battlefield(P0, &SIMIC_FLUXMAGE).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, me, "Move a +1/+1 counter");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            me,
            i,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(plus_counters(&s, me), 0);
    assert_eq!(plus_counters(&s, angel), 1);
}

// ----- Simic Manipulator -----

fn manipulator_with(counters: u32, theirs: &[OracleId]) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[SIMIC_MANIPULATOR])
        .counters(
            P0,
            &SIMIC_MANIPULATOR,
            CounterKind::PlusOnePlusOne,
            counters,
        )
        .battlefield(P1, theirs)
        .build();
    let me = s.find_on_battlefield(P0, &SIMIC_MANIPULATOR).unwrap();
    (s, me)
}

// "Remove one or more +1/+1 counters": the number removed is announced (X)
// and can't be 0; the target's power is at most X.
#[test]
fn simic_manipulator_steals_a_creature_with_power_up_to_the_counters_removed() {
    let (s, me) = manipulator_with(3, &[GRIZZLY_BEARS, HILL_GIANT]);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let steal = |x: u32, target: ObjectId| {
        activate_x(
            &s,
            P0,
            me,
            1,
            vec![Target::Object(target)],
            Payment::default(),
            x,
        )
    };
    assert!(steal(0, bears).is_err(), "one or more");
    assert!(steal(2, giant).is_err(), "Hill Giant's power is 3");
    assert!(steal(4, giant).is_err(), "only three counters");
    let s = steal(2, bears).unwrap();
    assert_eq!(
        s.object(me).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );
    let s = resolve_top(&s);
    assert_eq!(s.object(bears).unwrap().controller, P0);
}

// Ruling: the power is checked again as it resolves; if it's now greater
// than the counters removed, nothing happens, but the counters stay
// removed.
#[test]
fn simic_manipulator_does_nothing_if_the_targets_power_grew() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[SIMIC_MANIPULATOR])
            .counters(P0, &SIMIC_MANIPULATOR, CounterKind::PlusOnePlusOne, 2)
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[GIANT_GROWTH]),
        P0,
        "{G}",
    )
    .build();
    let me = s.find_on_battlefield(P0, &SIMIC_MANIPULATOR).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = activate_x(
        &s,
        P0,
        me,
        1,
        vec![Target::Object(bears)],
        Payment::default(),
        2,
    )
    .unwrap();
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert_eq!(s.object(bears).unwrap().controller, P1);
    assert_eq!(
        s.object(me).unwrap().counter(&CounterKind::PlusOnePlusOne),
        0,
        "the counters stay removed"
    );
}

// Evolve: a bigger creature entering under your control grows it.
#[test]
fn simic_manipulator_evolves() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[SIMIC_MANIPULATOR])
            .hand(P0, &[GRIZZLY_BEARS]),
        P0,
        "{1}{G}",
    )
    .build();
    let me = s.find_on_battlefield(P0, &SIMIC_MANIPULATOR).unwrap();
    let s = resolve_stack(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(
        s.object(me).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );
}
