//! Behaviour tests for the colorless Mirrodin (MRD) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::rng::Rng;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

fn has(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_on_battlefield(p, card).is_some()
}

fn go(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, p, card, targets, Payment::from_pool())
}

/// Activates the ability `fragment` names, paid from the pool.
fn using(
    s: &GameState,
    p: PlayerId,
    source: ObjectId,
    fragment: &str,
    targets: Vec<Target>,
) -> GameState {
    let i = ability_index(s, source, fragment);
    activate(s, p, source, i, targets, Payment::from_pool()).unwrap_or_else(|e| panic!("{e}"))
}

/// Sacrificing `what` pays for it, the mana from the pool.
fn sacrificing(what: &[ObjectId]) -> Payment {
    Payment {
        additional: what.iter().map(|o| AdditionalCost::Sacrifice(*o)).collect(),
        ..Payment::from_pool()
    }
}

/// Casts the copy the game offers, free.
fn cast_the_copy(s: &GameState, targets: Vec<Target>) -> GameState {
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastCopy { copy, .. },
        ..
    }) = &s.pending
    else {
        panic!("a copy to cast: {:?}", s.pending)
    };
    cast_from(s, P0, *copy, targets, free()).unwrap()
}

/// The game's next coins come up as `coins` (won: `true`).
fn with_coins(s: &GameState, coins: &[bool]) -> GameState {
    let seed = (0..100_000u64)
        .find(|seed| {
            let mut r = Rng::new(*seed);
            coins.iter().all(|won| (r.below(2) == 0) == *won)
        })
        .unwrap();
    let mut s = s.clone();
    s.rng = Rng::new(seed);
    s
}

/// Bosh, Iron Golem: the damage is the mana value the artifact had on the
/// battlefield; a token artifact counts too.
#[test]
fn bosh_throws_an_artifact_for_its_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[BOSH_IRON_GOLEM, THE_HIVE])
        .mana(P0, ManaType::Red, 4)
        .build();
    let (bosh, hive) = (on(&s, P0, &BOSH_IRON_GOLEM), on(&s, P0, &THE_HIVE));
    let i = ability_index(&s, bosh, "Sacrifice an artifact");
    let s = activate(
        &s,
        P0,
        bosh,
        i,
        vec![Target::Player(P1)],
        sacrificing(&[hive]),
    )
    .unwrap();
    assert_eq!(resolve_top(&s).player(P1).life, 15);
}

/// Goblin Charbelcher: the damage is the nonland cards revealed, twice that
/// for a Mountain; everything revealed goes on the bottom.
#[test]
fn goblin_charbelcher_counts_what_it_revealed() {
    for (land, damage) in [(MOUNTAIN, 6), (FOREST, 3)] {
        let s = Scenario::new()
            .battlefield(P0, &[GOBLIN_CHARBELCHER])
            .library(
                P0,
                &[GRIZZLY_BEARS, LIGHTNING_BOLT, HILL_GIANT, land, MURDER],
            )
            .mana(P0, ManaType::Red, 3)
            .build();
        let belcher = on(&s, P0, &GOBLIN_CHARBELCHER);
        let s = resolve_top(&using(&s, P0, belcher, "Reveal", vec![Target::Player(P1)]));
        assert_eq!(s.player(P1).life, 20 - damage);
        let cards = s.player(P0).library[..4].to_vec();
        let s = choose(&s, P0, cards);
        assert_eq!(s.player(P0).library.len(), 5);
        assert_eq!(
            find_in_library(&s, P0, &MURDER),
            Some(s.player(P0).library[0])
        );
    }
}

/// Dead-Iron Sledge destroys the two creatures of the block, wherever the
/// Equipment is as the ability resolves.
#[test]
fn dead_iron_sledge_destroys_both() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT, SAVANNAH_LIONS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &DEAD_IRON_SLEDGE, P0, &HILL_GIANT)
        .hand(P0, &[MAGNETIC_THEFT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = on(&s, P0, &HILL_GIANT);
    let lions = on(&s, P0, &SAVANNAH_LIONS);
    let s = to_declare_blockers(&attack(&s, P0, &[giant], P1));
    let s = block(&s, P1, on(&s, P1, &GRIZZLY_BEARS), giant);
    assert_eq!(s.stack.len(), 1);
    let sledge = on(&s, P0, &DEAD_IRON_SLEDGE);
    let mut s = s;
    // Mana doesn't last from the main phase: cast it with fresh mana.
    s.players[0].mana_pool.add(ManaType::Red, 1);
    let s = go(
        &s,
        P0,
        &MAGNETIC_THEFT,
        vec![Target::Object(sledge), Target::Object(lions)],
    );
    let s = resolve_top(&resolve_top(&s));
    assert!(!has(&s, P0, &HILL_GIANT) && !has(&s, P1, &GRIZZLY_BEARS));
    assert!(has(&s, P0, &SAVANNAH_LIONS));
}

/// Gate to the Aether: the upkeep's player reveals their own top card, and
/// they may put it onto the battlefield, under their control.
#[test]
fn gate_to_the_aether_is_for_each_player() {
    let s = Scenario::new()
        .step(Step::End)
        .battlefield(P0, &[GATE_TO_THE_AETHER])
        .library(P0, &[LIGHTNING_BOLT, FOREST, FOREST, FOREST])
        .library(P1, &[HILL_GIANT, FOREST, FOREST])
        .build();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    let s = option(&s, P1, 1);
    let giant = on(&s, P1, &HILL_GIANT);
    assert_eq!(s.object(giant).unwrap().owner, P1);
    // A Lightning Bolt stays on top, and is drawn.
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.pending, None);
    assert_eq!(
        find_in_library(&s, P0, &LIGHTNING_BOLT),
        Some(s.player(P0).library[0])
    );
}

/// Proteus Staff: an opponent's creature goes on the bottom, and that player
/// reveals until a creature, which enters under their control.
#[test]
fn proteus_staff_on_an_opponents_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[PROTEUS_STAFF])
        .battlefield(P1, &[HILL_GIANT])
        .library(P1, &[LIGHTNING_BOLT, GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let giant = on(&s, P1, &HILL_GIANT);
    let staff = on(&s, P0, &PROTEUS_STAFF);
    let s = resolve_top(&using(
        &s,
        P0,
        staff,
        "Put target creature",
        vec![Target::Object(giant)],
    ));
    assert_eq!(s.pending, None);
    assert!(has(&s, P1, &GRIZZLY_BEARS));
    let library = &s.player(P1).library;
    assert_eq!(library.len(), 3);
    assert_eq!(find_in_library(&s, P1, &FOREST), Some(library[0]));
}

/// Blinkmoth Urn: each player gets their own mana, only while it's untapped.
#[test]
fn blinkmoth_urn_gives_each_player_their_own() {
    let s = Scenario::new()
        .step(Step::End)
        .battlefield(P0, &[BLINKMOTH_URN, ORNITHOPTER])
        .battlefield(P1, &[ORNITHOPTER, ORNITHOPTER, ORNITHOPTER])
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(
        (s.turn.active_player, s.turn.step),
        (P1, Step::PrecombatMain)
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).mana_pool.total(), 3);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// Extraplanar Lens: any player's land of that name makes one more, a
/// triggered mana ability (605.1b).
#[test]
fn extraplanar_lens_doubles_lands_of_the_name() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, SWAMP])
        .battlefield(P1, &[FOREST])
        .hand(P0, &[EXTRAPLANAR_LENS])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let forest = on(&s, P0, &FOREST);
    let s = resolve_top(&go(&s, P0, &EXTRAPLANAR_LENS, vec![]));
    let s = choose_targets(&s, P0, vec![Target::Object(forest)]);
    let s = option(&resolve_top(&s), P0, 1);
    let tap = |s: &GameState, p: PlayerId, land: &OracleId| {
        activate(s, p, on(s, p, land), 0, vec![], Payment::default()).unwrap()
    };
    let s = tap(&s, P0, &FOREST);
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    let s = tap(&s, P0, &SWAMP);
    assert_eq!(s.player(P0).mana_pool.total(), 3);
    let s = tap(&act(&s, GameAction::pass(P0)), P1, &FOREST);
    assert_eq!(s.player(P1).mana_pool.total(), 2);
    assert_eq!(s.stack.len(), 0);
}

/// Tangleroot gives the mana to the player who cast the creature.
#[test]
fn tangleroot_pays_the_caster() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[TANGLEROOT])
        .hand(P1, &[ORNITHOPTER])
        .build();
    let s = resolve_top(&go(&s, P1, &ORNITHOPTER, vec![]));
    assert_eq!(s.player(P1).mana_pool.total(), 1);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// Duplicant has the exiled creature card's size and types, still an
/// artifact Shapeshifter; a "*" is worked out where the card is.
#[test]
fn duplicant_becomes_what_it_took() {
    for (victim, size, kind) in [
        (HILL_GIANT, (3, 3), "Giant"),
        // Tarmogoyf's own ability counts from exile (604.3).
        (TARMOGOYF, (1, 2), "Lhurgoyf"),
    ] {
        let s = Scenario::new()
            .battlefield(P1, std::slice::from_ref(&victim))
            .hand(P0, &[DUPLICANT])
            .graveyard(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Blue, 6)
            .build();
        let target = Target::Object(on(&s, P1, &victim));
        let s = choose_targets(
            &resolve_top(&go(&s, P0, &DUPLICANT, vec![])),
            P0,
            vec![target],
        );
        let it = on(&s, P0, &DUPLICANT);
        assert_eq!((s.power(it), s.toughness(it)), (Some(2), Some(4)));
        let s = option(&resolve_top(&s), P0, 1);
        assert_eq!((s.power(it), s.toughness(it)), (Some(size.0), Some(size.1)));
        let c = s.characteristics(it).unwrap();
        assert!(c.has_subtype(kind) && c.has_subtype("Shapeshifter"));
        assert!(c.has_type(CardType::Artifact));
    }
}

/// Duplicant has the size of the card in exile, not of the permanent it
/// was: no counter counts.
#[test]
fn duplicant_counts_no_counter_of_what_it_took() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .counters(P1, &HILL_GIANT, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[DUPLICANT])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let target = Target::Object(on(&s, P1, &HILL_GIANT));
    let s = choose_targets(
        &resolve_top(&go(&s, P0, &DUPLICANT, vec![])),
        P0,
        vec![target],
    );
    let it = on(&s, P0, &DUPLICANT);
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!((s.power(it), s.toughness(it)), (Some(3), Some(3)));
}

/// Spellweaver Helix: casting a card named as one exiled card copies the
/// other.
#[test]
fn spellweaver_helix_copies_the_other() {
    let s = Scenario::new()
        .hand(P0, &[SPELLWEAVER_HELIX, DIVINATION])
        .graveyard(P1, &[DIVINATION, LAVA_AXE])
        .library(P0, &[FOREST; 5])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let grave = s.player(P1).graveyard.clone();
    let s = resolve_top(&go(&s, P0, &SPELLWEAVER_HELIX, vec![]));
    let s = choose_targets(&s, P0, grave.iter().map(|c| Target::Object(*c)).collect());
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(s.exile.len(), 2);
    let s = resolve_top(&go(&s, P0, &DIVINATION, vec![]));
    let s = option(&s, P0, 1);
    let s = cast_the_copy(&s, vec![Target::Player(P1)]);
    assert_eq!(resolve_top(&s).player(P1).life, 15);
}

/// Timesifter: the greatest mana value takes the extra turn; tied players
/// exile again; a player with no card can't win it.
#[test]
fn timesifter_hands_out_turns() {
    let next_player = |p0: &[OracleId], p1: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::End)
            .battlefield(P0, &[TIMESIFTER])
            .library(P0, p0)
            .library(P1, p1)
            .build();
        let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
        assert_eq!(s.turn.active_player, P1);
        let s = advance_until(&s, |s| s.turn.number == 3);
        (s.turn.active_player, exiled_owned_by(&s, P0).len())
    };
    let f = FOREST;
    assert_eq!(
        next_player(
            &[f.clone(), f.clone()],
            &[HILL_GIANT, f.clone(), f.clone(), f.clone()]
        ),
        (P1, 1)
    );
    assert_eq!(
        next_player(&[HILL_GIANT, f.clone()], &[f.clone(), f.clone(), f.clone()]),
        (P0, 1)
    );
    // Tied at 0, then 4 to 2.
    assert_eq!(
        next_player(
            &[f.clone(), GRIZZLY_BEARS, f.clone()],
            &[f.clone(), HILL_GIANT, f.clone(), f.clone()]
        ),
        (P1, 2)
    );
    // A land beats no card at all.
    assert_eq!(next_player(&[], &[f.clone(), f.clone(), f.clone()]).0, P1);
}

/// Liar's Pendulum: a wrong guess and a revealed hand draw a card.
#[test]
fn liars_pendulum_draws_on_a_wrong_guess() {
    let s = Scenario::new()
        .battlefield(P0, &[LIARS_PENDULUM])
        .hand(P0, &[SWAMP])
        .library(P0, &[FOREST; 3])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let it = on(&s, P0, &LIARS_PENDULUM);
    let s = resolve_top(&using(
        &s,
        P0,
        it,
        "Choose a card name",
        vec![Target::Player(P1)],
    ));
    let s = name(&s, P0, "Swamp");
    let labels = queries::choice_labels(&s);
    assert_eq!(labels.len(), 2);
    assert_ne!(labels[0], labels[1]);
    let drew = |guess: usize, reveal: usize| {
        let s = option(&s, P1, guess);
        option(&s, P0, reveal).player(P0).hand.len() - 1
    };
    let results: Vec<_> = (0..2).map(|g| (drew(g, 1), drew(g, 0))).collect();
    assert!(
        results.contains(&(1, 0)) && results.contains(&(0, 0)),
        "{results:?}: {labels:?}"
    );
}

/// Heartseeker: "Unattach" is the cost, so it stays on the battlefield.
#[test]
fn heartseeker_unattaches_and_destroys() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &HEARTSEEKER, P0, &GRIZZLY_BEARS)
        .build();
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(s.power(bears), Some(4));
    let i = ability_index(&s, bears, "Unattach");
    let giant = Target::Object(on(&s, P1, &HILL_GIANT));
    let s = activate(&s, P0, bears, i, vec![giant], Payment::default()).unwrap();
    assert_eq!(s.power(bears), Some(2), "unattached to pay");
    let s = resolve_top(&s);
    assert!(!has(&s, P1, &HILL_GIANT));
    assert!(has(&s, P0, &HEARTSEEKER));
}

/// Chalice of the Void counts its counters, one for each X, and counters a
/// spell of exactly that mana value.
#[test]
fn chalice_of_the_void_counters_that_mana_value() {
    let s = Scenario::new()
        .hand(P0, &[CHALICE_OF_THE_VOID, LIGHTNING_BOLT, MURDER])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &CHALICE_OF_THE_VOID,
        vec![],
        1,
        Payment {
            ..Payment::from_pool()
        },
    ));
    let chalice = on(&s, P0, &CHALICE_OF_THE_VOID);
    assert_eq!(
        s.object(chalice)
            .unwrap()
            .counter(&CounterKind::Named("charge".into())),
        1
    );
    let bolt = go(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert_eq!(bolt.stack.len(), 2);
    assert_eq!(resolve_stack(&bolt).player(P1).life, 20);
}

/// Isochron Scepter copies the exiled instant each time.
#[test]
fn isochron_scepter_casts_its_card() {
    let s = Scenario::new()
        .hand(P0, &[ISOCHRON_SCEPTER, LIGHTNING_BOLT, MURDER])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&go(&s, P0, &ISOCHRON_SCEPTER, vec![]));
    let s = resolve_top(&s);
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let murder = s.find_in_hand(P0, &MURDER).unwrap();
    let pick = |c| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![c],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(murder).is_err(), "mana value 3");
    let s = pick(bolt).unwrap();
    let scepter = on(&s, P0, &ISOCHRON_SCEPTER);
    let s = resolve_top(&using(&s, P0, scepter, "copy the exiled card", vec![]));
    let s = option(&s, P0, 1);
    let s = cast_the_copy(&s, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

/// Chrome Mox makes only the exiled card's colors, and nothing without one.
#[test]
fn chrome_mox_makes_the_exiled_cards_colors() {
    let s = Scenario::new()
        .hand(P0, &[CHROME_MOX, LIGHTNING_BOLT])
        .build();
    let s = resolve_top(&resolve_top(&go(&s, P0, &CHROME_MOX, vec![])));
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let tap = |s: &GameState, color| {
        let mox = on(s, P0, &CHROME_MOX);
        let i = s
            .abilities_of(mox)
            .iter()
            .position(|a| matches!(a, Ability::Activated(_)))
            .unwrap();
        let paid = Payment {
            additional: vec![AdditionalCost::ManaCombination {
                source: mox,
                ability: i,
                mana: vec![color],
            }],
            ..Payment::default()
        };
        activate(s, P0, mox, i, vec![], paid)
    };
    let with = choose(&s, P0, vec![bolt]);
    assert_eq!(
        tap(&with, ManaType::Red)
            .unwrap()
            .player(P0)
            .mana_pool
            .total(),
        1
    );
    assert!(tap(&with, ManaType::Blue).is_err());
    let without = choose(&s, P0, vec![]);
    assert!(
        tap(&without, ManaType::Red).is_err()
            || tap(&without, ManaType::Red)
                .unwrap()
                .player(P0)
                .mana_pool
                .total()
                == 0
    );
}

/// Myr Incubator: as many tokens as artifact
/// cards exiled.
#[test]
fn myr_incubator_makes_one_for_each_card() {
    let s = Scenario::new()
        .battlefield(P0, &[MYR_INCUBATOR])
        .library(P0, &[ORNITHOPTER, FOREST, ORNITHOPTER, ORNITHOPTER])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let it = on(&s, P0, &MYR_INCUBATOR);
    let s = resolve_top(&using(&s, P0, it, "Search your library", vec![]));
    let found: Vec<_> = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|c| s.object(*c).unwrap().card.name == "Ornithopter")
        .take(2)
        .collect();
    let s = choose(&s, P0, found);
    assert_eq!(s.exile.len(), 2);
    assert_eq!(s.battlefield.len(), 2);
}

/// Krark's Thumb: of two flips, the one you keep counts.
#[test]
fn krarks_thumb_flips_two_for_you() {
    let s = Scenario::new()
        .battlefield(P0, &[KRARKS_THUMB, GOBLIN_ARCHAEOLOGIST])
        .battlefield(P1, &[ORNITHOPTER])
        .mana(P0, ManaType::Red, 1)
        .build();
    let it = on(&s, P0, &GOBLIN_ARCHAEOLOGIST);
    let target = vec![Target::Object(on(&s, P1, &ORNITHOPTER))];
    let s = using(&s, P0, it, "Flip a coin", target);
    let s = resolve_top(&with_coins(&s, &[false, true]));
    let s = option(&s, P0, 0);
    assert!(!has(&s, P1, &ORNITHOPTER) && has(&s, P0, &GOBLIN_ARCHAEOLOGIST));
}

/// Mirror Golem has protection from each of the exiled card's card types.
#[test]
fn mirror_golem_is_protected_from_the_card_types() {
    let s = Scenario::new()
        .hand(P0, &[MIRROR_GOLEM, LIGHTNING_BOLT, MURDER])
        .battlefield(P0, &[SPIKESHOT_GOBLIN])
        .graveyard(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 9)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bolt = Target::Object(s.player(P1).graveyard[0]);
    let s = resolve_top(&go(&s, P0, &MIRROR_GOLEM, vec![]));
    let golem = Target::Object(on(&s, P0, &MIRROR_GOLEM));
    let s = option(&resolve_top(&choose_targets(&s, P0, vec![bolt])), P0, 1);
    assert_eq!(s.exile.len(), 1);
    assert!(try_cast(&s, P0, &MURDER, vec![golem], Payment::from_pool()).is_err());
}

/// Thought Prison: a spell sharing a color or a mana value with the exiled
/// card hurts its caster.
#[test]
fn thought_prison_punishes_the_same_color_or_mana_value() {
    let after = |cast_next: &OracleId| {
        let s = Scenario::new()
            .hand(P0, &[THOUGHT_PRISON, cast_next.clone()])
            .hand(P1, &[HILL_GIANT])
            .mana(P0, ManaType::Red, 11)
            .mana(P0, ManaType::Blue, 1)
            .build();
        let s = resolve_top(&go(&s, P0, &THOUGHT_PRISON, vec![]));
        let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
        let s = option(&resolve_top(&s), P0, 1);
        let s = if s.pending.is_some() {
            let giant = s.find_in_hand(P1, &HILL_GIANT).unwrap();
            choose(&s, P0, vec![giant])
        } else {
            s
        };
        assert_eq!(s.exile.len(), 1);
        let s = go(&s, P0, cast_next, vec![]);
        resolve_stack(&s).player(P0).life
    };
    assert_eq!(after(&GOBLIN_STRIKER), 18);
    assert_eq!(after(&MIRROR_GOLEM), 20);
    assert_eq!(after(&LODESTONE_MYR), 18);
}

/// The opponent's next turn is played by Mindslaver's controller, and only
/// that one.
#[test]
fn mindslaver_controls_a_players_next_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[MINDSLAVER])
        .mana(P0, ManaType::Colorless, 4)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let slaver = s.find_on_battlefield(P0, &MINDSLAVER).unwrap();
    let i = ability_index(&s, slaver, "You control target player");
    let s = activate(
        &s,
        P0,
        slaver,
        i,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(s.find_in_graveyard(P0, &MINDSLAVER).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.decides_for(P1), P1);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert_eq!((s.turn.active_player, s.priority), (P1, Some(P1)));
    assert_eq!((s.decides_for(P1), s.decides_for(P0)), (P0, P0));
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert_eq!(s.decides_for(P1), P1);
}

/// Jinxed Choker: with no charge counter on it, removing one can't be chosen
/// (rule 608.2d), so one is put on it; with one, its controller chooses.
#[test]
fn jinxed_choker_offers_to_remove_a_counter_it_has() {
    let charge = CounterKind::Named("charge".into());
    let s = Scenario::new()
        .battlefield(P0, &[JINXED_CHOKER])
        .mana(P0, ManaType::Black, 6)
        .build();
    let choker = bf(&s, P0, &JINXED_CHOKER);
    let using =
        |s: &GameState| resolve_top(&use_ability(s, P0, &JINXED_CHOKER, "{3}", vec![]).unwrap());
    let s = using(&s);
    assert_eq!(s.pending, None);
    assert_eq!(s.object(choker).unwrap().counter(&charge), 1);
    let s = option(&using(&s), P0, 1);
    assert_eq!(s.object(choker).unwrap().counter(&charge), 0);
}

/// Scythe of the Wretched returns both cards of a melded creature it
/// damaged (731.3c) and is attached to the one that's a creature.
#[test]
fn scythe_of_the_wretched_on_a_melded_creature() {
    let (s, melded) = with_hanweir_melded(
        Scenario::new()
            .battlefield(P1, &[PRODIGAL_SORCERER])
            .attached(P1, &SCYTHE_OF_THE_WRETCHED, P1, &PRODIGAL_SORCERER)
            .hand(P0, &[MURDER]),
    );
    let tim = bf(&s, P1, &PRODIGAL_SORCERER);
    let s = act(&s, GameAction::pass(P0));
    let i = ability_index(&s, tim, "1 damage");
    let on = vec![Target::Object(melded)];
    let s = resolve_top(&activate(&s, P1, tim, i, on.clone(), Payment::default()).unwrap());
    let s = resolve_stack(&play(&s, P0, &MURDER, on));
    let garrison = bf(&s, P1, &HANWEIR_GARRISON);
    assert!(s.find_on_battlefield(P1, &HANWEIR_BATTLEMENTS).is_some());
    let scythe = s.object(bf(&s, P1, &SCYTHE_OF_THE_WRETCHED)).unwrap();
    assert_eq!(scythe.attached_to, Some(garrison));
}
