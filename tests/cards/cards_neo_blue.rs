//! Kamigawa: Neon Dynasty, blue cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Acquisition Octopus: "Whenever this creature or equipped creature deals
/// combat damage to a player, draw a card" — as a creature and attached.
#[test]
fn acquisition_octopus_draws_as_creature_and_as_equipment() {
    let s = Scenario::new()
        .battlefield(P0, &[ACQUISITION_OCTOPUS])
        .unknown_library(P0, 3)
        .build();
    let octopus = s.find_on_battlefield(P0, &ACQUISITION_OCTOPUS).unwrap();
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&hit_unblocked(&s, octopus));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).hand.len(), hand + 1);

    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &ACQUISITION_OCTOPUS, P0, &BEAR_CUB)
        .unknown_library(P0, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&hit_unblocked(&s, bear));
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

/// Armguard Familiar: the equipped creature gets +2/+1 and has ward {2}.
#[test]
fn armguard_familiar_gives_ward_and_a_boost() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &ARMGUARD_FAMILIAR, P0, &BEAR_CUB)
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[LIGHTNING_BOLT])
        .active_player(P1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let base = Scenario::new().battlefield(P0, &[BEAR_CUB]).build();
    let plain = base.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(bear), Some(base.power(plain).unwrap() + 2));
    assert_eq!(s.toughness(bear), Some(base.toughness(plain).unwrap() + 1));
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    // Ward {2}: the Bolt is countered unless P1 pays {2}, which it can't.
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::tap(&[mountain]),
    );
    let s = advance_until(&s, |s| s.stack.is_empty() || s.pending.is_some());
    let s = if s.pending.is_some() {
        pay(&s, P1, None)
    } else {
        s
    };
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.object(bear).map(|o| o.damage), Some(0));
}

/// The Reality Chip: while attached to a creature, you may play the top
/// card of your library; not while it's a creature itself.
#[test]
fn the_reality_chip_plays_from_the_top_only_while_attached() {
    let play_top = |s: &GameState| {
        let top = s.player(P0).library[0];
        apply(s, GameAction::play_land(P0, top).build(), &ApplyFlags::NONE)
    };
    let alone = Scenario::new()
        .battlefield(P0, &[THE_REALITY_CHIP])
        .library(P0, &[FOREST, MOUNTAIN])
        .build();
    assert!(play_top(&alone).is_err());
    let attached = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &THE_REALITY_CHIP, P0, &BEAR_CUB)
        .library(P0, &[FOREST, MOUNTAIN])
        .build();
    let s = play_top(&attached).unwrap();
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// March of Swirling Mist: "Up to X target creatures phase out", {2} less
/// for each blue card exiled from hand: X = 2 for {U} with one card exiled.
#[test]
fn march_of_swirling_mist_phases_out_up_to_x_creatures() {
    let s = Scenario::new()
        .hand(P0, &[MARCH_OF_SWIRLING_MIST, OPT])
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB, LLANOWAR_ELVES])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let march = s.find_in_hand(P0, &MARCH_OF_SWIRLING_MIST).unwrap();
    let opt = s.find_in_hand(P0, &OPT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let cast = |targets: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::cast(P0, march)
                .targets(targets.into_iter().map(Target::Object).collect())
                .x(2)
                .payment(Payment {
                    additional: vec![AdditionalCost::Exile(opt)],
                    ..Payment::from_pool()
                })
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast(vec![bears, cub, elves]).is_err(), "at most X");
    let s = resolve_top(&cast(vec![bears, cub]).unwrap());
    assert!(s.object(bears).unwrap().phased_out.is_some());
    assert!(s.object(cub).unwrap().phased_out.is_some());
    assert!(s.object(elves).unwrap().phased_out.is_none());
}

/// Disruption Protocol: "As an additional cost to cast this spell, tap an
/// untapped artifact you control or pay {1}. Counter target spell."
#[test]
fn disruption_protocol_counters_a_spell_tapping_an_artifact() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .hand(P0, &[DISRUPTION_PROTOCOL])
        .battlefield(P0, &[ORNITHOPTER])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let shock = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let ornithopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let s = cast(
        &s,
        P0,
        &DISRUPTION_PROTOCOL,
        vec![Target::Object(shock)],
        Payment {
            additional: vec![AdditionalCost::Tap(vec![ornithopter])],
            ..Payment::from_pool()
        },
    );
    assert!(s.object(ornithopter).unwrap().tapped);
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).life, 20);
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some());
}

// ----- helpers ----------------------------------------------------------------

/// P0's Islands.
fn islands(s: &GameState) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|id| {
            let o = s.object(*id).unwrap();
            o.controller == P0 && o.card.name == "Island"
        })
        .collect()
}

/// P0 attacks with a Bear Cub that nobody blocks, then activates `ninja`'s
/// ninjutsu from the hand (paying with every Island) returning the Cub, and
/// resolves it: the state right after the Ninja entered tapped and attacking.
fn ninjutsu_in(
    ninja: &OracleId,
    island_count: usize,
    also_attacking: &[OracleId],
    setup: impl FnOnce(Scenario) -> Scenario,
) -> GameState {
    let mut scenario = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P0, also_attacking)
        .hand(P0, std::slice::from_ref(ninja));
    for _ in 0..island_count {
        scenario = scenario.battlefield(P0, &[ISLAND]);
    }
    let s = setup(scenario).build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let mut attackers = vec![cub];
    for other in also_attacking {
        attackers.push(s.find_on_battlefield(P0, other).unwrap());
    }
    let s = attack(&s, P0, &attackers, P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    let card = s.find_in_hand(P0, ninja).unwrap();
    let index = ability_index(&s, card, "Ninjutsu");
    let tapped = islands(&s);
    let s = activate(
        &s,
        P0,
        card,
        index,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Return(cub)],
            ..Payment::tap(&tapped)
        },
    )
    .unwrap();
    resolve_top(&s)
}

// ----- Network Disruptor ------------------------------------------------------

/// Network Disruptor: when it enters, tap target permanent (any permanent).
#[test]
fn network_disruptor_taps_a_permanent_on_entering() {
    for (theirs, label) in [(GRIZZLY_BEARS, "creature"), (ISLAND, "land")] {
        let s = Scenario::new()
            .hand(P0, &[NETWORK_DISRUPTOR])
            .mana(P0, ManaType::Blue, 1)
            .battlefield(P1, std::slice::from_ref(&theirs))
            .build();
        let target = s.find_on_battlefield(P1, &theirs).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &NETWORK_DISRUPTOR,
            vec![],
            Payment::from_pool(),
        ));
        let s = choose_targets(&s, P0, vec![Target::Object(target)]);
        let s = resolve_top(&s);
        assert!(s.object(target).unwrap().tapped, "{label} tapped");
        let disruptor = s.find_on_battlefield(P0, &NETWORK_DISRUPTOR).unwrap();
        assert!(s.has_keyword(disruptor, Keyword::Flying));
        assert!(
            s.characteristics(disruptor)
                .unwrap()
                .has_type(CardType::Artifact)
        );
    }
}

// ----- Moonsnare Specialist ---------------------------------------------------

/// Moonsnare Specialist: its enters trigger returns up to one target
/// creature to its owner's hand: one chosen, or none.
#[test]
fn moonsnare_specialist_returns_up_to_one_creature() {
    let s = Scenario::new()
        .hand(P0, &[MOONSNARE_SPECIALIST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MOONSNARE_SPECIALIST,
        vec![],
        Payment::from_pool(),
    ));
    let none = choose_targets(&s, P0, vec![]);
    let none = resolve_top(&none);
    assert!(none.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
}

/// Moonsnare Specialist: ninjutsu {2}{U} puts it in tapped and attacking,
/// and its enters trigger bounces a creature.
#[test]
fn moonsnare_specialist_ninjutsu_then_bounces() {
    let s = ninjutsu_in(&MOONSNARE_SPECIALIST, 3, &[], |sc| {
        sc.battlefield(P1, &[GRIZZLY_BEARS])
    });
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let specialist = s.find_on_battlefield(P0, &MOONSNARE_SPECIALIST).unwrap();
    assert_eq!(
        s.object(specialist).unwrap().attacking,
        Some(AttackTarget::Player(P1))
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
}

// ----- Moonfolk Puzzlemaker ---------------------------------------------------

/// Moonfolk Puzzlemaker: scry 1 whenever it becomes tapped (attacking taps
/// it), but not when another creature becomes tapped.
#[test]
fn moonfolk_puzzlemaker_scries_when_it_becomes_tapped() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MOONFOLK_PUZZLEMAKER, BEAR_CUB])
        .library(P0, &[MOUNTAIN, FOREST, ISLAND])
        .build();
    let puzzlemaker = s.find_on_battlefield(P0, &MOONFOLK_PUZZLEMAKER).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let other = attack(&s, P0, &[cub], P1);
    assert!(other.stack.is_empty(), "another creature tapping is not it");
    let s = attack(&s, P0, &[puzzlemaker], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(s.player(P0).library.len(), 3);
    assert_ne!(s.player(P0).library[0], top, "bottomed");
}

// ----- Skyswimmer Koi ---------------------------------------------------------

/// Skyswimmer Koi: whenever an artifact you control enters, you may draw a
/// card; if you do, discard a card. A creature that isn't an artifact, or the
/// opponent's artifact, doesn't trigger it.
#[test]
fn skyswimmer_koi_loots_when_an_artifact_enters() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[SKYSWIMMER_KOI])
            .hand(P0, &[SOL_RING, BEAR_CUB])
            .mana(P0, ManaType::Colorless, 1)
            .mana(P0, ManaType::Green, 2)
            .unknown_library(P0, 3)
    };
    let s = setup().build();
    let s = resolve_top(&cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1);
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&s);
    let asked = option(&s, P0, 1);
    assert_eq!(asked.player(P0).hand.len(), hand + 1, "drew");
    let cub = asked.find_in_hand(P0, &BEAR_CUB).unwrap();
    let asked = choose(&asked, P0, vec![cub]);
    assert_eq!(asked.player(P0).hand.len(), hand);
    assert!(asked.find_in_graveyard(P0, &BEAR_CUB).is_some());
    // Declined: nothing drawn, nothing discarded.
    let declined = option(&s, P0, 0);
    assert_eq!(declined.player(P0).hand.len(), hand);
    assert!(declined.find_in_graveyard(P0, &BEAR_CUB).is_none());
    // A creature that isn't an artifact doesn't trigger it.
    let s = setup().build();
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
    // The opponent's artifact doesn't either.
    let s = Scenario::new()
        .battlefield(P0, &[SKYSWIMMER_KOI])
        .hand(P1, &[SOL_RING])
        .mana(P1, ManaType::Colorless, 1)
        .active_player(P1)
        .build();
    let s = resolve_top(&cast(&s, P1, &SOL_RING, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
}

// ----- Short Circuit ----------------------------------------------------------

/// Short Circuit: flash; an enchanted creature gets -3/-0 and loses flying.
#[test]
fn short_circuit_shrinks_and_grounds_a_creature() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .hand(P0, &[SHORT_CIRCUIT])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let before = s.power(angel).unwrap();
    assert!(s.has_keyword(angel, Keyword::Flying));
    // Flash: it's cast in the upkeep.
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHORT_CIRCUIT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(angel), Some(before - 3));
    assert!(!s.has_keyword(angel, Keyword::Flying));
    assert!(
        s.has_keyword(angel, Keyword::Vigilance),
        "other keywords stay"
    );
}

/// Short Circuit: on a noncreature artifact it does nothing until that is a
/// creature (a crewed Vehicle gets -3/-0); it can't enchant a land.
#[test]
fn short_circuit_works_only_while_the_permanent_is_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[DRAGONFLY_SUIT, BEAR_CUB, ISLAND])
        .attached(P0, &SHORT_CIRCUIT, P0, &DRAGONFLY_SUIT)
        .build();
    let suit = s.find_on_battlefield(P0, &DRAGONFLY_SUIT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.characteristics(suit).unwrap().power, Some(3));
    let i = ability_index(&s, suit, "Crew");
    let crewed = resolve_top(
        &activate(
            &s,
            P0,
            suit,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![bear])],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(crewed.is_creature(suit));
    assert_eq!(crewed.power(suit), Some(0));
    assert_eq!(crewed.toughness(suit), Some(2));
    assert!(!crewed.has_keyword(suit, Keyword::Flying), "loses flying");
    assert!(s.has_keyword(suit, Keyword::Flying), "only as a creature");

    let s = Scenario::new()
        .hand(P0, &[SHORT_CIRCUIT])
        .battlefield(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let land = s.find_on_battlefield(P0, &ISLAND).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SHORT_CIRCUIT,
            vec![Target::Object(land)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Awakened Awareness -----------------------------------------------------

/// Awakened Awareness: X +1/+1 counters on the enchanted permanent, which has
/// base power and toughness 1/1 while it's a creature (the counters still
/// count).
#[test]
fn awakened_awareness_makes_a_creature_one_one_plus_counters() {
    let s = Scenario::new()
        .hand(P0, &[AWAKENED_AWARENESS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast_x(
        &s,
        P0,
        &AWAKENED_AWARENESS,
        vec![Target::Object(giant)],
        2,
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(
        s.object(giant)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(3), Some(3)));
}

/// Awakened Awareness: X = 0 puts no counters (the 3/3 is a 1/1); on a
/// noncreature artifact it still puts the counters, and nothing else changes.
#[test]
fn awakened_awareness_on_zero_and_on_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[AWAKENED_AWARENESS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast_x(
        &s,
        P0,
        &AWAKENED_AWARENESS,
        vec![Target::Object(giant)],
        0,
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(1), Some(1)));

    let s = Scenario::new()
        .hand(P0, &[AWAKENED_AWARENESS])
        .battlefield(P0, &[SOL_RING])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let s = cast_x(
        &s,
        P0,
        &AWAKENED_AWARENESS,
        vec![Target::Object(ring)],
        1,
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(
        s.object(ring)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert!(!s.is_creature(ring));
}

// ----- Tamiyo's Compleation ---------------------------------------------------

/// Tamiyo's Compleation: flash; tap the enchanted creature, which loses all
/// abilities and doesn't untap during its controller's untap step.
#[test]
fn tamiyos_compleation_taps_and_freezes_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[TAMIYOS_COMPLEATION])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast(
        &s,
        P0,
        &TAMIYOS_COMPLEATION,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert!(s.object(angel).unwrap().tapped);
    assert!(!s.has_keyword(angel, Keyword::Flying));
    assert!(!s.has_keyword(angel, Keyword::Vigilance));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    assert!(s.object(angel).unwrap().tapped, "didn't untap");
}

/// Tamiyo's Compleation: an Equipment is tapped and unattached; any other
/// artifact is only tapped, and loses its abilities.
#[test]
fn tamiyos_compleation_unattaches_an_equipment() {
    let s = Scenario::new()
        .hand(P0, &[TAMIYOS_COMPLEATION])
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &ARMGUARD_FAMILIAR, P0, &BEAR_CUB)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let familiar = s.find_on_battlefield(P0, &ARMGUARD_FAMILIAR).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.object(familiar).unwrap().attached_to, Some(bear));
    let s = cast(
        &s,
        P0,
        &TAMIYOS_COMPLEATION,
        vec![Target::Object(familiar)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.object(familiar).unwrap().attached_to, None);
    assert!(s.object(familiar).unwrap().tapped);
    // Not an Equipment: the Sol Ring is tapped, with no unattaching to do.
    let s = Scenario::new()
        .hand(P0, &[TAMIYOS_COMPLEATION])
        .battlefield(P0, &[SOL_RING])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let s = cast(
        &s,
        P0,
        &TAMIYOS_COMPLEATION,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert!(s.object(ring).unwrap().tapped);
    assert!(s.abilities_of(ring).is_empty(), "loses all abilities");
}

// ----- Suit Up ----------------------------------------------------------------

/// Suit Up: a creature becomes a 4/5 artifact creature until end of turn, and
/// you draw a card.
#[test]
fn suit_up_makes_a_creature_an_artifact_four_five() {
    let s = Scenario::new()
        .hand(P0, &[SUIT_UP])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUIT_UP,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(5)));
    assert!(
        s.characteristics(bear)
            .unwrap()
            .has_type(CardType::Artifact)
    );
    assert!(s.is_creature(bear));
    assert_eq!(s.player(P0).hand.len(), hand, "cast one, drew one");
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(2), Some(2)));
    assert!(
        !s.characteristics(bear)
            .unwrap()
            .has_type(CardType::Artifact)
    );
}

/// Suit Up: a noncreature Vehicle becomes a 4/5 artifact creature (not its
/// printed 3/3); another noncreature artifact isn't a legal target.
#[test]
fn suit_up_targets_a_vehicle_but_not_other_artifacts() {
    let s = Scenario::new()
        .hand(P0, &[SUIT_UP])
        .battlefield(P0, &[DRAGONFLY_SUIT, SOL_RING])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .unknown_library(P0, 3)
        .build();
    let suit = s.find_on_battlefield(P0, &DRAGONFLY_SUIT).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SUIT_UP,
            vec![Target::Object(ring)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(!s.is_creature(suit));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUIT_UP,
        vec![Target::Object(suit)],
        Payment::from_pool(),
    ));
    assert!(s.is_creature(suit));
    assert_eq!((s.power(suit), s.toughness(suit)), (Some(4), Some(5)));
}

/// Suit Up: "becomes an artifact creature" keeps the creature's other types
/// and subtypes (rule 205.1b): a land creature stays a land and a Forest.
#[test]
fn suit_up_keeps_a_land_creatures_land_type() {
    let s = Scenario::new()
        .hand(P0, &[SUIT_UP])
        .battlefield(P0, &[DRYAD_ARBOR])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .unknown_library(P0, 3)
        .build();
    let arbor = s.find_on_battlefield(P0, &DRYAD_ARBOR).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUIT_UP,
        vec![Target::Object(arbor)],
        Payment::from_pool(),
    ));
    let c = s.characteristics(arbor).unwrap();
    assert!(c.has_type(CardType::Artifact) && c.has_type(CardType::Creature));
    assert!(c.has_type(CardType::Land), "still a land");
    assert!(c.has_subtype("Forest") && c.has_subtype("Dryad"));
    assert_eq!((s.power(arbor), s.toughness(arbor)), (Some(4), Some(5)));
}

// ----- Essence Capture --------------------------------------------------------

/// Essence Capture: counters a creature spell and puts a +1/+1 counter on up
/// to one creature you control; the counter's target is optional.
#[test]
fn essence_capture_counters_a_creature_spell_and_grows_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS, ESSENCE_CAPTURE])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let with = cast(
        &s,
        P0,
        &ESSENCE_CAPTURE,
        vec![Target::Object(spell), Target::Object(cub)],
        Payment::from_pool(),
    );
    let with = resolve_top(&with);
    assert!(with.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(
        with.object(cub)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    // Up to one: with no creature it only counters.
    let without = resolve_top(&cast(
        &s,
        P0,
        &ESSENCE_CAPTURE,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    assert!(without.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(
        without
            .object(cub)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
}

/// Essence Capture: a noncreature spell isn't a legal target, and the counter
/// goes on a creature you control, not the opponent's.
#[test]
fn essence_capture_refuses_a_noncreature_spell_and_their_creature() {
    let s = Scenario::new()
        .hand(P0, &[SHOCK, GRIZZLY_BEARS, ESSENCE_CAPTURE])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let shocked = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(
        try_cast(
            &shocked,
            P0,
            &ESSENCE_CAPTURE,
            vec![Target::Object(spell_at(&shocked, 0))],
            Payment::from_pool()
        )
        .is_err()
    );
    let bears = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert!(
        try_cast(
            &bears,
            P0,
            &ESSENCE_CAPTURE,
            vec![Target::Object(spell_at(&bears, 0)), Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Planar Incision --------------------------------------------------------

/// Planar Incision: exile a creature, then it returns under its owner's
/// control with a +1/+1 counter (as a new object).
#[test]
fn planar_incision_flickers_a_creature_with_a_counter() {
    let s = Scenario::new()
        .hand(P0, &[PLANAR_INCISION])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PLANAR_INCISION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.object(bears).is_none() || !s.battlefield.contains(&bears));
    let back = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(
        s.object(back)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!((s.power(back), s.toughness(back)), (Some(3), Some(3)));
}

/// Planar Incision: an artifact too (it returns untapped), a token doesn't
/// come back, and a land isn't a legal target.
#[test]
fn planar_incision_handles_artifacts_tokens_and_lands() {
    let s = Scenario::new()
        .hand(P0, &[PLANAR_INCISION])
        .battlefield_tapped(P0, &[SOL_RING])
        .battlefield(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let land = s.find_on_battlefield(P0, &ISLAND).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &PLANAR_INCISION,
            vec![Target::Object(land)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &PLANAR_INCISION,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    let back = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    assert!(!s.object(back).unwrap().tapped);
    assert_eq!(
        s.object(back)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

// ----- Invoke the Winds -------------------------------------------------------

/// Invoke the Winds: gain control of target artifact or creature and untap it
/// (a land isn't a legal target).
#[test]
fn invoke_the_winds_steals_and_untaps() {
    let s = Scenario::new()
        .hand(P0, &[INVOKE_THE_WINDS])
        .battlefield_tapped(P1, &[HILL_GIANT, SOL_RING])
        .battlefield(P1, &[ISLAND])
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let land = s.find_on_battlefield(P1, &ISLAND).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &INVOKE_THE_WINDS,
            vec![Target::Object(land)],
            Payment::from_pool()
        )
        .is_err()
    );
    let stolen = resolve_top(&cast(
        &s,
        P0,
        &INVOKE_THE_WINDS,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(stolen.object(giant).unwrap().controller, P0);
    assert!(!stolen.object(giant).unwrap().tapped);
    let stolen = resolve_top(&cast(
        &s,
        P0,
        &INVOKE_THE_WINDS,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    assert_eq!(stolen.object(ring).unwrap().controller, P0);
    assert!(!stolen.object(ring).unwrap().tapped);
}

// ----- Futurist Operative -----------------------------------------------------

/// Futurist Operative: untapped it's a 3/4 Human Ninja; while tapped it's a
/// 1/1 Human Citizen (no longer a Ninja).
#[test]
fn futurist_operative_is_a_one_one_citizen_while_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[FUTURIST_OPERATIVE])
        .build();
    let op = s.find_on_battlefield(P0, &FUTURIST_OPERATIVE).unwrap();
    assert_eq!((s.power(op), s.toughness(op)), (Some(3), Some(4)));
    assert!(s.characteristics(op).unwrap().has_subtype("Ninja"));
    let s = Scenario::new()
        .battlefield_tapped(P0, &[FUTURIST_OPERATIVE])
        .build();
    let op = s.find_on_battlefield(P0, &FUTURIST_OPERATIVE).unwrap();
    assert_eq!((s.power(op), s.toughness(op)), (Some(1), Some(1)));
    let c = s.characteristics(op).unwrap();
    assert!(c.has_subtype("Human") && c.has_subtype("Citizen"));
    assert!(!c.has_subtype("Ninja"));
}

/// Futurist Operative: attacking taps it, so it can't be blocked; {2}{U}
/// untaps it, back to a 3/4.
#[test]
fn futurist_operative_attacks_unblockably_and_untaps_for_mana() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FUTURIST_OPERATIVE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let op = s.find_on_battlefield(P0, &FUTURIST_OPERATIVE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[op], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bears,
                    attacker: op
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 19, "dealt 1 as a 1/1");

    let s = Scenario::new()
        .battlefield_tapped(P0, &[FUTURIST_OPERATIVE])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .build();
    let op = s.find_on_battlefield(P0, &FUTURIST_OPERATIVE).unwrap();
    let i = ability_index(&s, op, "Untap this creature");
    let s = resolve_top(&activate(&s, P0, op, i, vec![], Payment::tap(&islands(&s))).unwrap());
    assert!(!s.object(op).unwrap().tapped);
    assert_eq!((s.power(op), s.toughness(op)), (Some(3), Some(4)));
}

// ----- Futurist Sentinel ------------------------------------------------------

/// Futurist Sentinel: crew 3 makes it a 6/6 artifact creature; a creature of
/// power 2 can't crew it alone.
#[test]
fn futurist_sentinel_crews_with_power_three() {
    let s = Scenario::new()
        .battlefield(P0, &[FUTURIST_SENTINEL, HILL_GIANT, BEAR_CUB])
        .build();
    let sentinel = s.find_on_battlefield(P0, &FUTURIST_SENTINEL).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(!s.is_creature(sentinel));
    let i = ability_index(&s, sentinel, "Crew");
    let crew = |with: ObjectId| {
        activate(
            &s,
            P0,
            sentinel,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![with])],
                ..Payment::default()
            },
        )
    };
    assert!(crew(cub).is_err(), "power 2 isn't enough");
    let s = resolve_top(&crew(giant).unwrap());
    assert!(s.is_creature(sentinel));
    assert_eq!(
        (s.power(sentinel), s.toughness(sentinel)),
        (Some(6), Some(6))
    );
}

// ----- Mnemonic Sphere --------------------------------------------------------

/// Mnemonic Sphere: {1}{U}, sacrifice it: draw two cards; its channel only
/// works from the hand.
#[test]
fn mnemonic_sphere_sacrifices_to_draw_two() {
    let s = Scenario::new()
        .battlefield(P0, &[MNEMONIC_SPHERE, ISLAND, ISLAND])
        .unknown_library(P0, 4)
        .build();
    let sphere = s.find_on_battlefield(P0, &MNEMONIC_SPHERE).unwrap();
    let hand = s.player(P0).hand.len();
    let i = ability_index(&s, sphere, "Sacrifice this artifact");
    let c = ability_index(&s, sphere, "Channel");
    assert!(
        activate(&s, P0, sphere, c, vec![], Payment::tap(&islands(&s))).is_err(),
        "channel is a from-hand ability"
    );
    let s = resolve_top(&activate(&s, P0, sphere, i, vec![], Payment::tap(&islands(&s))).unwrap());
    assert_eq!(s.player(P0).hand.len(), hand + 2);
    assert!(s.find_in_graveyard(P0, &MNEMONIC_SPHERE).is_some());
}

/// Mnemonic Sphere, channel: {U}, discard it: draw a card.
#[test]
fn mnemonic_sphere_channel_draws_a_card() {
    let s = Scenario::new()
        .hand(P0, &[MNEMONIC_SPHERE])
        .battlefield(P0, &[ISLAND])
        .unknown_library(P0, 4)
        .build();
    let sphere = s.find_in_hand(P0, &MNEMONIC_SPHERE).unwrap();
    let i = ability_index(&s, sphere, "Channel");
    let s = resolve_top(&activate(&s, P0, sphere, i, vec![], Payment::tap(&islands(&s))).unwrap());
    assert!(s.find_in_graveyard(P0, &MNEMONIC_SPHERE).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Moonsnare Prototype ----------------------------------------------------

/// Moonsnare Prototype: {T}, tap an untapped artifact or creature you control:
/// add {C}. It needs that other permanent (it can't tap itself twice).
#[test]
fn moonsnare_prototype_taps_another_permanent_for_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[MOONSNARE_PROTOTYPE, BEAR_CUB])
        .build();
    let prototype = s.find_on_battlefield(P0, &MOONSNARE_PROTOTYPE).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = s
        .abilities_of(prototype)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    assert!(
        activate(&s, P0, prototype, i, vec![], Payment::default()).is_err(),
        "nothing else tapped"
    );
    let s = act(
        &s,
        GameAction::activate(P0, prototype, i)
            .payment(Payment {
                additional: vec![AdditionalCost::Tap(vec![cub])],
                ..Payment::default()
            })
            .build(),
    );
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
    assert!(s.object(cub).unwrap().tapped);
    assert!(s.object(prototype).unwrap().tapped);
}

/// Moonsnare Prototype, channel: {4}{U}, discard it: the owner of target
/// nonland permanent puts it on the top or bottom of their library, their
/// choice.
#[test]
fn moonsnare_prototype_channel_puts_a_permanent_in_its_owners_library() {
    for (option_index, on_top) in [(0, true), (1, false)] {
        let s = Scenario::new()
            .hand(P0, &[MOONSNARE_PROTOTYPE])
            .battlefield(P1, &[HILL_GIANT, ISLAND])
            .unknown_library(P1, 3)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 4)
            .build();
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let land = s.find_on_battlefield(P1, &ISLAND).unwrap();
        let card = s.find_in_hand(P0, &MOONSNARE_PROTOTYPE).unwrap();
        let i = ability_index(&s, card, "Channel");
        assert!(
            activate(
                &s,
                P0,
                card,
                i,
                vec![Target::Object(land)],
                Payment::from_pool()
            )
            .is_err(),
            "a land isn't a legal target"
        );
        let s = resolve_top(
            &activate(
                &s,
                P0,
                card,
                i,
                vec![Target::Object(giant)],
                Payment::from_pool(),
            )
            .unwrap(),
        );
        assert!(matches!(
            s.pending,
            Some(Decision::EffectChoice {
                player: P1,
                choice: EffectChoice::TopOrBottom { .. },
                ..
            })
        ));
        let s = option(&s, P1, option_index);
        assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
        let library = &s.player(P1).library;
        assert_eq!(library.len(), 4);
        let pos = if on_top { 0 } else { 3 };
        assert_eq!(s.object(library[pos]).unwrap().card.name, "Hill Giant");
    }
}

// ----- Saiba Trespassers ------------------------------------------------------

/// Saiba Trespassers, channel: tap up to two target creatures you don't
/// control; they don't untap during their controller's next untap step (a
/// creature of yours isn't a legal target).
#[test]
fn saiba_trespassers_channel_taps_and_freezes_two_creatures() {
    let s = Scenario::new()
        .hand(P0, &[SAIBA_TRESPASSERS])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let card = s.find_in_hand(P0, &SAIBA_TRESPASSERS).unwrap();
    let i = ability_index(&s, card, "Channel");
    assert!(
        activate(
            &s,
            P0,
            card,
            i,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            card,
            i,
            vec![Target::Object(bears), Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(bears).unwrap().tapped && s.object(giant).unwrap().tapped);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    assert!(s.object(bears).unwrap().tapped, "didn't untap");
    assert!(s.object(giant).unwrap().tapped, "didn't untap");
    assert!(!s.object(angel).unwrap().tapped, "not targeted: untapped");
}

/// Saiba Trespassers, channel: "up to two": one target works.
#[test]
fn saiba_trespassers_channel_with_one_target() {
    let s = Scenario::new()
        .hand(P0, &[SAIBA_TRESPASSERS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand(P0, &SAIBA_TRESPASSERS).unwrap();
    let i = ability_index(&s, card, "Channel");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            card,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(bears).unwrap().tapped);
}

// ----- Guardians of Oboro -----------------------------------------------------

/// Guardians of Oboro: modified creatures you control (a counter, Equipment
/// or Aura) can attack as though they didn't have defender: itself with a
/// counter, a Wall with an Equipment attached; not unmodified ones, and not
/// the opponent's.
#[test]
fn guardians_of_oboro_lets_modified_defenders_attack() {
    let attack_with = |s: &GameState, who: ObjectId| {
        apply(
            s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: who,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GUARDIANS_OF_OBORO, WALL_OF_AIR])
        .build();
    let guardians = s.find_on_battlefield(P0, &GUARDIANS_OF_OBORO).unwrap();
    let wall = s.find_on_battlefield(P0, &WALL_OF_AIR).unwrap();
    assert!(attack_with(&s, guardians).is_err());
    assert!(attack_with(&s, wall).is_err());

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GUARDIANS_OF_OBORO, WALL_OF_AIR])
        .counters(P0, &WALL_OF_AIR, CounterKind::PlusOnePlusOne, 1)
        .build();
    let guardians = s.find_on_battlefield(P0, &GUARDIANS_OF_OBORO).unwrap();
    let wall = s.find_on_battlefield(P0, &WALL_OF_AIR).unwrap();
    assert!(attack_with(&s, wall).is_ok(), "a counter modifies it");
    assert!(attack_with(&s, guardians).is_err(), "itself is unmodified");

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GUARDIANS_OF_OBORO])
        .counters(P0, &GUARDIANS_OF_OBORO, CounterKind::PlusOnePlusOne, 1)
        .build();
    let guardians = s.find_on_battlefield(P0, &GUARDIANS_OF_OBORO).unwrap();
    assert!(attack_with(&s, guardians).is_ok(), "itself, modified");

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GUARDIANS_OF_OBORO, WALL_OF_AIR])
        .attached(P0, &ARMGUARD_FAMILIAR, P0, &WALL_OF_AIR)
        .build();
    let wall = s.find_on_battlefield(P0, &WALL_OF_AIR).unwrap();
    assert!(attack_with(&s, wall).is_ok(), "equipped is modified");

    // The opponent's modified Wall (P1's turn) can't attack.
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GUARDIANS_OF_OBORO])
        .battlefield(P1, &[WALL_OF_AIR])
        .counters(P1, &WALL_OF_AIR, CounterKind::PlusOnePlusOne, 1)
        .build();
    let wall = s.find_on_battlefield(P1, &WALL_OF_AIR).unwrap();
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(
                P1,
                vec![AttackDeclaration {
                    attacker: wall,
                    target: AttackTarget::Player(P0),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
}

// ----- Go-Shintai of Lost Wisdom ----------------------------------------------

/// Go-Shintai of Lost Wisdom: at your end step you may pay {1}; when you do,
/// target player mills X cards, X the Shrines you control (itself, and a
/// second Shrine makes it two); declining mills nothing.
#[test]
fn go_shintai_of_lost_wisdom_mills_for_each_shrine() {
    for (other_shrines, expected) in [(0usize, 1usize), (1, 2)] {
        let mut scenario = Scenario::new()
            .step(Step::PostcombatMain)
            .battlefield(P0, &[GO_SHINTAI_OF_LOST_WISDOM, ISLAND])
            .unknown_library(P1, 6)
            .unknown_library(P0, 6);
        if other_shrines > 0 {
            scenario = scenario.battlefield(P0, &[SANCTUM_OF_CALM_WATERS]);
        }
        let s = scenario.build();
        let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
        let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
        let paid = resolve_top(&s);
        let paid = pay(&paid, P0, Some(Payment::tap(&[island])));
        let paid = choose_targets(&paid, P0, vec![Target::Player(P1)]);
        let paid = resolve_top(&paid);
        assert_eq!(paid.player(P1).library.len(), 6 - expected);
        assert_eq!(paid.player(P1).graveyard.len(), expected);
        // Declined: nothing is milled.
        let declined = pay(&resolve_top(&s), P0, None);
        assert_eq!(declined.player(P1).library.len(), 6);
    }
}

/// Go-Shintai of Lost Wisdom: it's a 0/4 flying Shrine, and the player
/// milled may be yourself.
#[test]
fn go_shintai_of_lost_wisdom_can_mill_you() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[GO_SHINTAI_OF_LOST_WISDOM, ISLAND])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let shintai = s
        .find_on_battlefield(P0, &GO_SHINTAI_OF_LOST_WISDOM)
        .unwrap();
    assert!(s.has_keyword(shintai, Keyword::Flying));
    assert_eq!((s.power(shintai), s.toughness(shintai)), (Some(0), Some(4)));
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = pay(&resolve_top(&s), P0, Some(Payment::tap(&[island])));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P0)]));
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

// ----- Moon-Circuit Hacker ----------------------------------------------------

/// Moon-Circuit Hacker, ninjutsu {U}: it entered this turn, so its "may draw a
/// card" trigger draws without the discard; declining draws nothing.
#[test]
fn moon_circuit_hacker_ninjutsu_draws_without_discarding() {
    let s = ninjutsu_in(&MOON_CIRCUIT_HACKER, 1, &[], |sc| sc.unknown_library(P0, 4));
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.stack.len(), 1);
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&s);
    let drew = option(&s, P0, 1);
    assert!(drew.pending.is_none(), "entered this turn: no discard");
    assert_eq!(drew.player(P0).hand.len(), hand + 1);
    let declined = option(&s, P0, 0);
    assert_eq!(declined.player(P0).hand.len(), hand);
}

/// Moon-Circuit Hacker: a Hacker that has been there since earlier makes you
/// discard a card if you draw.
#[test]
fn moon_circuit_hacker_discards_when_it_did_not_just_enter() {
    let s = Scenario::new()
        .battlefield(P0, &[MOON_CIRCUIT_HACKER])
        .hand(P0, &[MOUNTAIN])
        .unknown_library(P0, 4)
        .build();
    let hacker = s.find_on_battlefield(P0, &MOON_CIRCUIT_HACKER).unwrap();
    let mountain = s.find_in_hand(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&hit_unblocked(&s, hacker));
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).hand.len(), 2, "drew");
    let s = choose(&s, P0, vec![mountain]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_graveyard(P0, &MOUNTAIN).is_some());
}

// ----- Prosperous Thief -------------------------------------------------------

/// Prosperous Thief: one Treasure when one or more Ninja or Rogue creatures
/// you control deal combat damage to a player (two at once make one); other
/// creatures don't, and a blocked Ninja doesn't.
#[test]
fn prosperous_thief_makes_a_treasure_for_ninjas_and_rogues() {
    let treasures = |s: &GameState| {
        s.permanents()
            .filter(|o| o.card.name == "Treasure Token" && o.controller == P0)
            .count()
    };
    let go = |p0: &[OracleId], attackers: &[OracleId], blocker: bool| {
        let mut sc = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, p0);
        if blocker {
            sc = sc.battlefield(P1, &[HILL_GIANT]);
        }
        let s = sc.build();
        let ids: Vec<ObjectId> = attackers
            .iter()
            .map(|a| s.find_on_battlefield(P0, a).unwrap())
            .collect();
        let s = attack(&s, P0, &ids, P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        let s = if blocker {
            let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
            block(&s, P1, giant, ids[0])
        } else {
            act(&s, GameAction::declare_blockers(P1, vec![]).build())
        };
        advance_until(&s, |s| {
            s.turn.step == Step::CombatDamage && s.priority.is_some()
                || s.turn.step == Step::EndOfCombat
        })
    };
    // A Ninja hit: one Treasure.
    let s = go(&[PROSPEROUS_THIEF], &[PROSPEROUS_THIEF], false);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(treasures(&resolve_top(&s)), 1);
    // Two Ninjas at once: one Treasure.
    let s = go(
        &[PROSPEROUS_THIEF, NETWORK_DISRUPTOR],
        &[PROSPEROUS_THIEF, NETWORK_DISRUPTOR],
        false,
    );
    assert_eq!(s.stack.len(), 1);
    assert_eq!(treasures(&resolve_top(&s)), 1);
    // Another creature type hitting doesn't.
    let s = go(&[PROSPEROUS_THIEF, BEAR_CUB], &[BEAR_CUB], false);
    assert!(s.stack.is_empty());
    assert_eq!(treasures(&s), 0);
    // A Ninja that's blocked deals its damage to the blocker, not a player.
    let s = go(&[PROSPEROUS_THIEF], &[PROSPEROUS_THIEF], true);
    assert!(s.stack.is_empty());
    assert_eq!(treasures(&s), 0);
}

// ----- Covert Technician ------------------------------------------------------

/// Covert Technician, ninjutsu {1}{U}: when it deals combat damage to a
/// player, you may put an artifact card with mana value no greater than that
/// damage from your hand onto the battlefield (2 damage: the Sol Ring, not
/// the 3-mana Vehicle).
#[test]
fn covert_technician_puts_a_cheap_artifact_onto_the_battlefield() {
    let s = ninjutsu_in(&COVERT_TECHNICIAN, 2, &[], |sc| {
        sc.hand(P0, &[SOL_RING, DRAGONFLY_SUIT])
    });
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.player(P1).life, 18);
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a choice, got {:?}", s.pending);
    };
    let ring = s.find_in_hand(P0, &SOL_RING).unwrap();
    assert_eq!(candidates, &vec![ring], "only the 1-mana artifact");
    let put = choose(&s, P0, vec![ring]);
    assert!(put.find_on_battlefield(P0, &SOL_RING).is_some());
    assert!(put.find_in_hand(P0, &DRAGONFLY_SUIT).is_some());
    let none = choose(&s, P0, vec![]);
    assert!(none.find_in_hand(P0, &SOL_RING).is_some(), "it's a may");
}

// ----- Thousand-Faced Shadow --------------------------------------------------

/// Thousand-Faced Shadow, ninjutsu {2}{U}{U}: entering from your hand
/// attacking, it creates a token copy of another target attacking creature,
/// tapped and attacking.
#[test]
fn thousand_faced_shadow_copies_another_attacker() {
    let s = ninjutsu_in(&THOUSAND_FACED_SHADOW, 4, &[GRIZZLY_BEARS], |sc| sc);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let shadow = s.find_on_battlefield(P0, &THOUSAND_FACED_SHADOW).unwrap();
    // It can't target itself; the Cub went back to hand.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(shadow)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let copies: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Grizzly Bears" && o.controller == P0)
        .map(|o| o.id)
        .collect();
    assert_eq!(copies.len(), 2);
    let token = *copies.iter().find(|id| **id != bears).unwrap();
    assert!(s.object(token).unwrap().card.is_token);
    assert!(s.object(token).unwrap().tapped);
    assert_eq!(
        s.object(token).unwrap().attacking,
        Some(AttackTarget::Player(P1))
    );
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 20 - 1 - 2 - 2);
}

/// Thousand-Faced Shadow: cast normally (not attacking) it makes no copy,
/// even from the hand.
#[test]
fn thousand_faced_shadow_cast_normally_does_nothing() {
    let s = Scenario::new()
        .hand(P0, &[THOUSAND_FACED_SHADOW])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THOUSAND_FACED_SHADOW,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &THOUSAND_FACED_SHADOW).is_some());
    assert!(s.stack.is_empty() && s.pending.is_none());
}

// ----- Reality Heist ----------------------------------------------------------

/// Reality Heist: look at the top seven, take up to two artifact cards, and
/// the rest go to the bottom; it costs {1} less for each artifact you control.
#[test]
fn reality_heist_takes_up_to_two_artifacts() {
    let s = Scenario::new()
        .hand(P0, &[REALITY_HEIST])
        .battlefield(P0, &[SOL_RING, SOL_RING])
        .library(
            P0,
            &[
                MOUNTAIN,
                SOL_RING,
                MOUNTAIN,
                ORNITHOPTER,
                DRAGONFLY_SUIT,
                MOUNTAIN,
                MOUNTAIN,
                FOREST,
                FOREST,
            ],
        )
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    // Two artifacts: {5}{U}{U} costs {2} less, so five mana pays it.
    let cast_it = cast(&s, P0, &REALITY_HEIST, vec![], Payment::from_pool());
    let resolved = resolve_top(&cast_it);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &resolved.pending
    else {
        panic!("expected a choice, got {:?}", resolved.pending);
    };
    assert_eq!(
        candidates.len(),
        3,
        "the three artifacts among the top seven"
    );
    let picked: Vec<ObjectId> = candidates[..2].to_vec();
    let done = choose(&resolved, P0, picked.clone());
    assert_eq!(done.player(P0).hand.len(), 2);
    for id in &done.player(P0).hand {
        let card = &done.object(*id).unwrap().card;
        assert!(card.types.contains(&CardType::Artifact), "{}", card.name);
    }
    assert_eq!(done.player(P0).library.len(), 9 - 2);
    // Any number up to two: none.
    let none = choose(&resolved, P0, vec![]);
    assert!(none.player(P0).hand.is_empty());
    assert_eq!(none.player(P0).library.len(), 9);
    // No artifacts, no discount: five mana isn't enough.
    let s = Scenario::new()
        .hand(P0, &[REALITY_HEIST])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    assert!(try_cast(&s, P0, &REALITY_HEIST, vec![], Payment::from_pool()).is_err());
}

// ----- Replication Specialist -------------------------------------------------

/// Replication Specialist: whenever a nontoken artifact you control enters,
/// you may pay {1}{U}: create a token copy of it. The token doesn't trigger it
/// again, and the opponent's artifacts don't.
#[test]
fn replication_specialist_copies_a_new_artifact_for_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[REPLICATION_SPECIALIST, MOUNTAIN])
        .hand(P0, &[SOL_RING])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = cast(&s, P0, &SOL_RING, vec![], Payment::tap(&[mountain]));
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let rings = |s: &GameState| {
        s.permanents()
            .filter(|o| o.card.name == "Sol Ring" && o.controller == P0)
            .map(|o| o.card.is_token)
            .collect::<Vec<_>>()
    };
    let paid = pay(&s, P0, Some(Payment::from_pool()));
    let mut got = rings(&paid);
    got.sort();
    assert_eq!(got, vec![false, true], "a token copy");
    assert!(paid.stack.is_empty(), "the token doesn't trigger it again");
    let declined = pay(&s, P0, None);
    assert_eq!(rings(&declined), vec![false]);

    let s = Scenario::new()
        .battlefield(P0, &[REPLICATION_SPECIALIST])
        .hand(P1, &[SOL_RING])
        .mana(P1, ManaType::Colorless, 1)
        .active_player(P1)
        .build();
    let s = resolve_top(&cast(&s, P1, &SOL_RING, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
}

// ----- Kairi, the Swirling Sky ------------------------------------------------

/// P0's Kairi dies to Doom Blade (P0 casts it on its own Kairi); returns the
/// state with the death trigger's mode choice pending.
fn kairi_dies(setup: impl FnOnce(Scenario) -> Scenario) -> GameState {
    let s = setup(
        Scenario::new()
            .battlefield(P0, &[KAIRI_THE_SWIRLING_SKY])
            .hand(P0, &[DOOM_BLADE])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 1),
    )
    .build();
    let kairi = s.find_on_battlefield(P0, &KAIRI_THE_SWIRLING_SKY).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOOM_BLADE,
        vec![Target::Object(kairi)],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    s
}

/// Kairi, mode 1: return any number of target nonland permanents with total
/// mana value 6 or less to their owners' hands (a seventh mana value or a
/// land is refused).
#[test]
fn kairi_returns_permanents_with_total_mana_value_six() {
    let s = kairi_dies(|sc| {
        sc.battlefield(P1, &[HILL_GIANT, ISLAND])
            .battlefield(P0, &[BEAR_CUB, SOL_RING])
    });
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let land = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let s = option(&s, P0, 0);
    let refused = |targets: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: targets.into_iter().map(Target::Object).collect(),
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    };
    assert!(refused(vec![giant, cub, ring]), "4 + 2 + 1 = 7");
    assert!(refused(vec![land]), "a land");
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(giant), Target::Object(cub)],
    ));
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
}

/// Kairi, mode 2: mill six, then return up to two instant and/or sorcery
/// cards from your graveyard to your hand.
#[test]
fn kairi_mills_six_and_returns_two_spells() {
    let s = kairi_dies(|sc| {
        sc.library(
            P0,
            &[
                LIGHTNING_BOLT,
                BEAR_CUB,
                OPT,
                MOUNTAIN,
                FOREST,
                COUNTERSPELL,
                SOL_RING,
                SHOCK,
            ],
        )
        .graveyard(P0, &[GIANT_GROWTH])
    });
    let s = option(&s, P0, 1);
    let s = resolve_top(&s);
    // Of the six milled and the one already there, only the instants and
    // sorceries are offered.
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a choice, got {:?}", s.pending);
    };
    let names: Vec<String> = candidates
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert!(names.contains(&"Lightning Bolt".to_string()), "{names:?}");
    assert!(names.contains(&"Giant Growth".to_string()), "{names:?}");
    assert!(!names.contains(&"Bear Cub".to_string()), "{names:?}");
    assert_eq!(s.player(P0).library.len(), 2, "six milled");
    let picked = vec![candidates[0], candidates[1]];
    let done = choose(&s, P0, picked.clone());
    assert_eq!(done.player(P0).hand.len(), 2);
    let none = choose(&s, P0, vec![]);
    assert!(none.player(P0).hand.is_empty());
    // Only up to two.
    let three = apply(
        &s,
        GameAction::ChooseObjects {
            player: P0,
            objects: candidates.iter().copied().take(3).collect(),
        },
        &ApplyFlags::NONE,
    );
    assert!(three.is_err());
}

// ----- Jin-Gitaxias, Progress Tyrant ------------------------------------------

/// Jin-Gitaxias, Progress Tyrant: copy the first artifact, instant or sorcery
/// spell you cast each turn; the second isn't copied, and a creature spell
/// never is.
#[test]
fn jin_gitaxias_progress_tyrant_copies_the_first_spell_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[JIN_GITAXIAS_PROGRESS_TYRANT])
        .hand(P0, &[SHOCK, SHOCK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let first = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let first = resolve_top(&first);
    // The copy may get new targets: the answer keeps the player.
    let first = if first.pending.is_some() {
        choose_targets(&first, P0, vec![Target::Player(P1)])
    } else {
        first
    };
    let first = advance_until(&first, |s| s.stack.is_empty() || s.pending.is_some());
    assert_eq!(first.player(P1).life, 16, "the Shock and its copy");
    // The second Shock this turn isn't copied.
    let second = cast(
        &first,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(second.stack.len(), 1, "no trigger");
    let second = resolve_top(&second);
    assert_eq!(second.player(P1).life, 14);
    // A creature spell isn't copied.
    let bears = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(bears.stack.len(), 1);
}

/// Jin-Gitaxias, Progress Tyrant: an artifact spell's copy becomes a token.
#[test]
fn jin_gitaxias_progress_tyrant_copies_an_artifact_spell_into_a_token() {
    let s = Scenario::new()
        .battlefield(P0, &[JIN_GITAXIAS_PROGRESS_TYRANT])
        .hand(P0, &[SOL_RING])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast(&s, P0, &SOL_RING, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| s.stack.is_empty() || s.pending.is_some());
    let rings: Vec<bool> = s
        .permanents()
        .filter(|o| o.card.name == "Sol Ring")
        .map(|o| o.card.is_token)
        .collect();
    assert_eq!(rings.len(), 2);
    assert!(rings.contains(&true) && rings.contains(&false));
}

/// Jin-Gitaxias, Progress Tyrant: the first artifact, instant or sorcery
/// spell an opponent casts each turn is countered; the second, and a
/// creature spell, aren't.
#[test]
fn jin_gitaxias_progress_tyrant_counters_the_opponents_first_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[JIN_GITAXIAS_PROGRESS_TYRANT])
        .hand(P1, &[SHOCK, SHOCK, GRIZZLY_BEARS])
        .mana(P1, ManaType::Red, 2)
        .mana(P1, ManaType::Green, 2)
        .active_player(P1)
        .build();
    let first = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let first = resolve_top(&first);
    assert_eq!(first.player(P0).life, 20, "countered");
    assert!(first.find_in_graveyard(P1, &SHOCK).is_some());
    let second = cast(
        &first,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(second.stack.len(), 1, "once each turn");
    let second = resolve_top(&second);
    assert_eq!(second.player(P0).life, 18);
    let bears = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(bears.stack.len(), 1, "a creature spell isn't countered");
}

// ----- Mindlink Mech ----------------------------------------------------------

fn crew_mech_with(s: &GameState, mech: ObjectId, with: ObjectId) -> GameState {
    let i = ability_index(s, mech, "Crew");
    activate(
        s,
        P0,
        mech,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Tap(vec![with])],
            ..Payment::default()
        },
    )
    .unwrap()
}

/// Mindlink Mech: crewed for the first time each turn, it becomes a copy of
/// the nonlegendary creature that crewed it, except it's 4/3, a Vehicle
/// artifact too, and has flying (until end of turn).
#[test]
fn mindlink_mech_becomes_a_copy_of_its_crew() {
    let s = Scenario::new()
        .battlefield(P0, &[MINDLINK_MECH, HILL_GIANT])
        .unknown_library(P0, 4)
        .unknown_library(P1, 4)
        .build();
    let mech = s.find_on_battlefield(P0, &MINDLINK_MECH).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = crew_mech_with(&s, mech, giant);
    let s = resolve_top(&s);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert_eq!(s.characteristics(mech).unwrap().name, "Hill Giant");
    assert_eq!((s.power(mech), s.toughness(mech)), (Some(4), Some(3)));
    assert!(s.has_keyword(mech, Keyword::Flying));
    let c = s.characteristics(mech).unwrap();
    assert!(c.has_type(CardType::Artifact) && c.has_type(CardType::Creature));
    assert!(c.has_subtype("Vehicle") && c.has_subtype("Giant"));
    // At end of turn it's a Mindlink Mech again.
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(s.characteristics(mech).unwrap().name, "Mindlink Mech");
    assert!(!s.is_creature(mech));
}

/// Mindlink Mech: crewed by a land that's a creature for the turn, it's a
/// creature only by its crewing, with no power or toughness of its own: 0/0
/// (its ruling).
#[test]
fn mindlink_mech_crewed_by_an_animated_land_dies() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MINDLINK_MECH, TREETOP_VILLAGE])
        .build();
    let mech = bf(&s, P0, &MINDLINK_MECH);
    let village = bf(&s, P0, &TREETOP_VILLAGE);
    let s = use_ability(&s, P0, &TREETOP_VILLAGE, "becomes", vec![]).unwrap();
    let s = resolve_top(&crew_mech_with(&resolve_top(&s), mech, village));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(village)]));
    assert!(s.object(mech).is_none());
}

/// Mindlink Mech: a legendary creature can't be the one it copies, so
/// crewing with one only crews; and only the first crewing each turn
/// triggers it (a second one, with a legal Bear Cub, doesn't).
#[test]
fn mindlink_mech_triggers_only_on_the_first_crewing_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[MINDLINK_MECH, KAIRI_THE_SWIRLING_SKY, BEAR_CUB])
        .build();
    let mech = s.find_on_battlefield(P0, &MINDLINK_MECH).unwrap();
    let kairi = s.find_on_battlefield(P0, &KAIRI_THE_SWIRLING_SKY).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = crew_mech_with(&s, mech, kairi);
    let s = resolve_top(&s);
    assert!(s.stack.is_empty() && s.pending.is_none(), "no legal target");
    assert_eq!(s.characteristics(mech).unwrap().name, "Mindlink Mech");
    assert!(s.is_creature(mech));
    let s = resolve_top(&crew_mech_with(&s, mech, cub));
    assert!(
        s.stack.is_empty() && s.pending.is_none(),
        "not the first time"
    );
    assert_eq!(s.characteristics(mech).unwrap().name, "Mindlink Mech");
}

// ----- Tezzeret, Betrayer of Flesh --------------------------------------------

/// Tezzeret's static ability: the first activated ability of an artifact you
/// activate each turn costs {2} less (only generic mana): the Sphere's
/// {1}{U} costs {U}. Without him it doesn't.
#[test]
fn tezzeret_discounts_the_first_artifact_ability_each_turn() {
    let sphere_cost = |tezzeret: bool, islands_n: usize| {
        let mut sc = Scenario::new().battlefield(P0, &[MNEMONIC_SPHERE]);
        if tezzeret {
            sc = sc.battlefield(P0, &[TEZZERET_BETRAYER_OF_FLESH]);
        }
        for _ in 0..islands_n {
            sc = sc.battlefield(P0, &[ISLAND]);
        }
        let s = sc.unknown_library(P0, 4).build();
        let sphere = s.find_on_battlefield(P0, &MNEMONIC_SPHERE).unwrap();
        let i = ability_index(&s, sphere, "Sacrifice this artifact");
        activate(&s, P0, sphere, i, vec![], Payment::tap(&islands(&s))).is_ok()
    };
    assert!(sphere_cost(true, 1), "{{U}} with Tezzeret");
    assert!(!sphere_cost(true, 0), "still needs the {{U}}");
    assert!(!sphere_cost(false, 1), "{{1}}{{U}} without him");
    assert!(sphere_cost(false, 2));
}

/// Tezzeret: a mana ability is an ability too, so activating the Sol Ring
/// first uses the discount up; an ability of a nonartifact never gets it.
#[test]
fn tezzeret_discount_goes_to_the_first_artifact_ability_even_a_mana_one() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                TEZZERET_BETRAYER_OF_FLESH,
                SOL_RING,
                MNEMONIC_SPHERE,
                ISLAND,
                ISLAND,
            ],
        )
        .battlefield_tapped(P0, &[FUTURIST_OPERATIVE])
        .unknown_library(P0, 4)
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let sphere = s.find_on_battlefield(P0, &MNEMONIC_SPHERE).unwrap();
    let ring_i = s
        .abilities_of(ring)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let sphere_i = ability_index(&s, sphere, "Sacrifice this artifact");
    let one_island = |s: &GameState| vec![islands(s)[0]];
    // Without the Ring first: one Island pays the discounted Sphere.
    assert!(
        activate(
            &s,
            P0,
            sphere,
            sphere_i,
            vec![],
            Payment::tap(&one_island(&s))
        )
        .is_ok()
    );
    // The Ring first: the Sphere is the second artifact ability, full cost.
    let after_ring = act(&s, GameAction::activate(P0, ring, ring_i).build());
    // The Ring's {C}{C} are in the pool, and the full {1}{U} takes one of
    // them (the discounted {U} would leave both).
    assert_eq!(after_ring.player(P0).mana_pool.total(), 2);
    let paid = activate(
        &after_ring,
        P0,
        sphere,
        sphere_i,
        vec![],
        Payment::tap(&one_island(&after_ring)),
    )
    .unwrap();
    assert_eq!(paid.player(P0).mana_pool.total(), 1);
    // A creature's ability isn't an artifact's: Futurist Operative's {2}{U}.
    let op = s.find_on_battlefield(P0, &FUTURIST_OPERATIVE).unwrap();
    let op_i = ability_index(&s, op, "Untap this creature");
    assert!(activate(&s, P0, op, op_i, vec![], Payment::tap(&islands(&s))).is_err());
}

/// Tezzeret +1: draw two cards, then discard two cards unless you discard an
/// artifact card.
#[test]
fn tezzeret_plus_one_loots_unless_you_discard_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[TEZZERET_BETRAYER_OF_FLESH])
        .hand(P0, &[SOL_RING, BEAR_CUB])
        .unknown_library(P0, 5)
        .build();
    let tez = s
        .find_on_battlefield(P0, &TEZZERET_BETRAYER_OF_FLESH)
        .unwrap();
    let i = ability_index(&s, tez, "Draw two cards");
    let s = resolve_top(&activate(&s, P0, tez, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 4);
    let ring = s.find_in_hand(P0, &SOL_RING).unwrap();
    // Discarding the artifact is all: three cards stay.
    let kept = choose(&s, P0, vec![ring]);
    assert_eq!(kept.player(P0).hand.len(), 3);
    assert!(kept.find_in_graveyard(P0, &SOL_RING).is_some());
    assert!(kept.pending.is_none());
    // Discarding none: two cards must go.
    let none = choose(&s, P0, vec![]);
    assert!(matches!(
        none.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Discard { .. },
            ..
        })
    ));
    let two: Vec<ObjectId> = none.player(P0).hand[..2].to_vec();
    let none = choose(&none, P0, two);
    assert_eq!(none.player(P0).hand.len(), 2);
}

/// Tezzeret −2: target artifact becomes an artifact creature, 4/4 if it isn't
/// a Vehicle (a Vehicle keeps its own power and toughness), for good.
#[test]
fn tezzeret_minus_two_animates_an_artifact() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[TEZZERET_BETRAYER_OF_FLESH, SOL_RING, DRAGONFLY_SUIT, ISLAND],
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let tez = s
        .find_on_battlefield(P0, &TEZZERET_BETRAYER_OF_FLESH)
        .unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let suit = s.find_on_battlefield(P0, &DRAGONFLY_SUIT).unwrap();
    let land = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let i = ability_index(&s, tez, "Target artifact becomes");
    assert!(
        activate(
            &s,
            P0,
            tez,
            i,
            vec![Target::Object(land)],
            Payment::default()
        )
        .is_err()
    );
    let on_ring = resolve_top(
        &activate(
            &s,
            P0,
            tez,
            i,
            vec![Target::Object(ring)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(on_ring.is_creature(ring));
    assert_eq!(
        (on_ring.power(ring), on_ring.toughness(ring)),
        (Some(4), Some(4))
    );
    let on_suit = resolve_top(
        &activate(
            &s,
            P0,
            tez,
            i,
            vec![Target::Object(suit)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(on_suit.is_creature(suit));
    assert_eq!(
        (on_suit.power(suit), on_suit.toughness(suit)),
        (Some(3), Some(2))
    );
    // Not until end of turn.
    let later = advance_until(&on_ring, |s| s.turn.number == 3);
    assert!(later.is_creature(ring));
    assert_eq!(
        (later.power(ring), later.toughness(ring)),
        (Some(4), Some(4))
    );
}

/// Tezzeret −6: an emblem with "Whenever an artifact you control becomes
/// tapped, draw a card."
#[test]
fn tezzeret_minus_six_draws_when_your_artifacts_tap() {
    let s = Scenario::new()
        .battlefield(P0, &[TEZZERET_BETRAYER_OF_FLESH, SOL_RING])
        .battlefield(P1, &[SOL_RING])
        .counters(P0, &TEZZERET_BETRAYER_OF_FLESH, CounterKind::Loyalty, 2)
        .unknown_library(P0, 5)
        .build();
    let tez = s
        .find_on_battlefield(P0, &TEZZERET_BETRAYER_OF_FLESH)
        .unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let i = ability_index(&s, tez, "emblem");
    let s = resolve_top(&activate(&s, P0, tez, i, vec![], Payment::default()).unwrap());
    let ring_i = s
        .abilities_of(ring)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let hand = s.player(P0).hand.len();
    let tapped = act(&s, GameAction::activate(P0, ring, ring_i).build());
    assert_eq!(tapped.stack.len(), 1, "the emblem's trigger");
    let tapped = resolve_top(&tapped);
    assert_eq!(tapped.player(P0).hand.len(), hand + 1);
}

// ----- Tameshi, Reality Architect ---------------------------------------------

/// Tameshi: {X}{W}, return a land you control to its owner's hand: return
/// target artifact or enchantment card with mana value X or less from your
/// graveyard to the battlefield, as a sorcery. Returning the land (a
/// noncreature permanent) draws a card, once each turn.
#[test]
fn tameshi_returns_an_artifact_and_draws_for_the_land() {
    let s = Scenario::new()
        .battlefield(P0, &[TAMESHI_REALITY_ARCHITECT, ISLAND, PLAINS])
        .graveyard(P0, &[SOL_RING, DRAGONFLY_SUIT, BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .unknown_library(P0, 5)
        .build();
    let tameshi = s
        .find_on_battlefield(P0, &TAMESHI_REALITY_ARCHITECT)
        .unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let suit = s.find_in_graveyard(P0, &DRAGONFLY_SUIT).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, tameshi, "Return target artifact");
    let go = |target: ObjectId| {
        activate_x(
            &s,
            P0,
            tameshi,
            i,
            vec![Target::Object(target)],
            Payment {
                additional: vec![AdditionalCost::Return(island)],
                ..Payment::from_pool()
            },
            1,
        )
    };
    assert!(go(suit).is_err(), "mana value 3 > X = 1");
    assert!(go(cub).is_err(), "not an artifact or enchantment");
    let hand = s.player(P0).hand.len();
    let s = go(ring).unwrap();
    assert_eq!(s.stack.len(), 2, "the draw trigger above the ability");
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert_eq!(s.player(P0).hand.len(), hand + 2, "Island back, one drawn");
}

/// Tameshi: the draw trigger is once each turn: a second land returned the
/// same turn draws nothing.
#[test]
fn tameshi_draws_only_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[TAMESHI_REALITY_ARCHITECT, ISLAND, PLAINS])
        .graveyard(P0, &[ORNITHOPTER, SOL_RING])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 1)
        .unknown_library(P0, 8)
        .build();
    let tameshi = s
        .find_on_battlefield(P0, &TAMESHI_REALITY_ARCHITECT)
        .unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let ornithopter = s.find_in_graveyard(P0, &ORNITHOPTER).unwrap();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let i = ability_index(&s, tameshi, "Return target artifact");
    let s = activate_x(
        &s,
        P0,
        tameshi,
        i,
        vec![Target::Object(ornithopter)],
        Payment {
            additional: vec![AdditionalCost::Return(island)],
            ..Payment::from_pool()
        },
        0,
    )
    .unwrap();
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).hand.len(), 2, "Island back and a card drawn");
    let s = activate_x(
        &s,
        P0,
        tameshi,
        i,
        vec![Target::Object(ring)],
        Payment {
            additional: vec![AdditionalCost::Return(plains)],
            ..Payment::from_pool()
        },
        1,
    )
    .unwrap();
    assert_eq!(s.stack.len(), 1, "no second draw trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 3, "just the Plains");
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
}

/// Tameshi: a returned creature doesn't draw.
#[test]
fn tameshi_does_not_draw_for_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[TAMESHI_REALITY_ARCHITECT])
        .hand(P0, &[MOONSNARE_SPECIALIST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .unknown_library(P0, 8)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MOONSNARE_SPECIALIST,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.player(P0).hand.is_empty(), "no card drawn");
}

// ----- Anchor to Reality ------------------------------------------------------

/// Anchor to Reality: sacrifice an artifact or creature as an additional cost,
/// search for an Equipment or Vehicle and put it onto the battlefield; scry 2
/// if its mana value is less than the sacrificed permanent's.
#[test]
fn anchor_to_reality_scries_only_if_the_sacrifice_was_worth_more() {
    let setup = |sacrifice: OracleId| {
        Scenario::new()
            .hand(P0, &[ANCHOR_TO_REALITY])
            .battlefield(P0, std::slice::from_ref(&sacrifice))
            .library(P0, &[MOUNTAIN, DRAGONFLY_SUIT, SOL_RING, FOREST])
            .mana(P0, ManaType::Blue, 2)
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let play = |sacrifice: OracleId| {
        let s = setup(sacrifice.clone());
        let victim = s.find_on_battlefield(P0, &sacrifice).unwrap();
        let s = cast(
            &s,
            P0,
            &ANCHOR_TO_REALITY,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(victim)],
                ..Payment::from_pool()
            },
        );
        assert!(s.find_in_graveyard(P0, &sacrifice).is_some(), "sacrificed");
        let s = resolve_top(&s);
        let Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) = &s.pending
        else {
            panic!("expected a search, got {:?}", s.pending);
        };
        assert_eq!(candidates.len(), 1, "only the Vehicle, not the Sol Ring");
        let suit = candidates[0];
        choose(&s, P0, vec![suit])
    };
    // Sacrificing a 4-mana creature: the 3-mana Vehicle is less, so scry 2.
    let s = play(HILL_GIANT);
    assert!(s.find_on_battlefield(P0, &DRAGONFLY_SUIT).is_some());
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    // Sacrificing a 2-mana creature: no scry.
    let s = play(BEAR_CUB);
    assert!(s.find_on_battlefield(P0, &DRAGONFLY_SUIT).is_some());
    assert!(s.pending.is_none());
    // Equal mana value (a 3-mana artifact): not less, no scry.
    let s = play(DRAGONFLY_SUIT);
    assert!(s.pending.is_none());
}

/// Anchor to Reality: without a sacrifice it can't be cast, and the
/// sacrifice must be an artifact or creature.
#[test]
fn anchor_to_reality_needs_an_artifact_or_creature_to_sacrifice() {
    let s = Scenario::new()
        .hand(P0, &[ANCHOR_TO_REALITY])
        .battlefield(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    assert!(
        try_cast(&s, P0, &ANCHOR_TO_REALITY, vec![], Payment::from_pool()).is_err(),
        "no sacrifice named"
    );
    let land = s.find_on_battlefield(P0, &ISLAND).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ANCHOR_TO_REALITY,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(land)],
                ..Payment::from_pool()
            }
        )
        .is_err(),
        "a land isn't an artifact or creature"
    );
}

// ----- Discover the Impossible ------------------------------------------------

/// Discover the Impossible's position: P0 has the spell's mana, with the top
/// five cards of the library fixed.
fn discover_position() -> GameState {
    Scenario::new()
        .hand(P0, &[DISCOVER_THE_IMPOSSIBLE])
        .library(
            P0,
            &[
                SHOCK,
                BEAR_CUB,
                THIRST_FOR_KNOWLEDGE,
                MOUNTAIN,
                LIGHTNING_BOLT,
            ],
        )
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build()
}

/// Discover the Impossible: exile one of the top five face down, the rest to
/// the bottom; an instant with mana value 2 or less may be cast free (here a
/// Shock at the opponent); declining puts it into your hand.
#[test]
fn discover_the_impossible_casts_a_cheap_instant_for_free() {
    let s = discover_position();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISCOVER_THE_IMPOSSIBLE,
        vec![],
        Payment::from_pool(),
    ));
    let shock = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Shock")
        .unwrap();
    let s = choose(&s, P0, vec![shock]);
    let Some(Decision::EffectChoice {
        choice:
            EffectChoice::CastIfAble {
                card,
                free: true,
                optional: true,
                ..
            },
        ..
    }) = &s.pending
    else {
        panic!("expected a free cast offer, got {:?}", s.pending);
    };
    let card = *card;
    assert_eq!(s.player(P0).library.len(), 7, "four went to the bottom");
    // Cast: Shock deals 2 to the opponent; it isn't put into the hand.
    let cast_it = cast_from(&s, P0, card, vec![Target::Player(P1)], free()).unwrap();
    let cast_it = resolve_top(&cast_it);
    assert_eq!(cast_it.player(P1).life, 18);
    assert!(cast_it.find_in_hand(P0, &SHOCK).is_none());
    // Declined: it goes into your hand.
    let declined = option(&s, P0, 0);
    assert!(declined.find_in_hand(P0, &SHOCK).is_some());
    assert_eq!(declined.player(P1).life, 20);
}

/// Discover the Impossible: a noninstant (the Bear Cub) can't be cast and goes
/// straight into your hand.
#[test]
fn discover_the_impossible_puts_a_noninstant_into_your_hand() {
    let s = discover_position();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISCOVER_THE_IMPOSSIBLE,
        vec![],
        Payment::from_pool(),
    ));
    let cub = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Bear Cub")
        .unwrap();
    let s = choose(&s, P0, vec![cub]);
    // Rules 601.2b-c / 601.3: the creature spell isn't an instant, so it
    // can't be cast: it isn't offered, and goes into your hand.
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).library.len(), 7);
}

/// Discover the Impossible: an instant with mana value 3 (the Thirst for
/// Knowledge) can't be cast this way, whatever is offered: it ends up in your
/// hand.
#[test]
fn discover_the_impossible_refuses_an_instant_with_mana_value_three() {
    let s = discover_position();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISCOVER_THE_IMPOSSIBLE,
        vec![],
        Payment::from_pool(),
    ));
    let thirst = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Thirst for Knowledge")
        .unwrap();
    let s = choose(&s, P0, vec![thirst]);
    if let Some(Decision::EffectChoice {
        choice: EffectChoice::CastIfAble { card, .. },
        ..
    }) = &s.pending
    {
        assert!(
            cast_from(&s, P0, *card, vec![], free()).is_err(),
            "mana value 3 is too much"
        );
        let s = option(&s, P0, 0);
        assert!(s.find_in_hand(P0, &THIRST_FOR_KNOWLEDGE).is_some());
    } else {
        assert!(s.find_in_hand(P0, &THIRST_FOR_KNOWLEDGE).is_some());
    }
}

// ----- The Modern Age ---------------------------------------------------------

/// The Modern Age I: draw a card, then discard a card.
#[test]
fn the_modern_age_chapter_one_loots() {
    let s = Scenario::new()
        .hand(P0, &[THE_MODERN_AGE_VECTOR_GLIDER, MOUNTAIN])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .unknown_library(P0, 4)
        .build();
    let mountain = s.find_in_hand(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_MODERN_AGE_VECTOR_GLIDER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "chapter I");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2, "drew");
    let s = choose(&s, P0, vec![mountain]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_graveyard(P0, &MOUNTAIN).is_some());
}

/// The Modern Age II: the same again after the next draw step.
#[test]
fn the_modern_age_chapter_two_loots() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[THE_MODERN_AGE_VECTOR_GLIDER])
        .hand(P0, &[MOUNTAIN])
        .unknown_library(P0, 4)
        .build();
    let mountain = s.find_in_hand(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    assert_eq!(s.player(P0).hand.len(), 2);
    let s = choose(&s, P0, vec![mountain]);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// The Modern Age III: exiled and returned transformed, a 2/3 flying Vector
/// Glider.
#[test]
fn the_modern_age_becomes_vector_glider() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[THE_MODERN_AGE_VECTOR_GLIDER])
        .counters(P0, &THE_MODERN_AGE_VECTOR_GLIDER, CounterKind::lore(), 1)
        .unknown_library(P0, 4)
        .build();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    let glider = s
        .find_on_battlefield(P0, &THE_MODERN_AGE_VECTOR_GLIDER)
        .unwrap();
    assert_eq!(face_name(&s, glider), "Vector Glider");
    assert!(s.is_creature(glider));
    assert!(s.has_keyword(glider, Keyword::Flying));
    assert_eq!((s.power(glider), s.toughness(glider)), (Some(2), Some(3)));
}

// ----- Behold the Unspeakable -------------------------------------------------

/// Behold the Unspeakable I: creatures you don't control get -2/-0 until your
/// next turn; yours, and creatures that arrive later, don't.
#[test]
fn behold_the_unspeakable_chapter_one_shrinks_their_creatures() {
    let s = Scenario::new()
        .hand(P0, &[BEHOLD_THE_UNSPEAKABLE_VISION_OF_THE_UNSPEAKABLE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT, FOREST, FOREST])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BEHOLD_THE_UNSPEAKABLE_VISION_OF_THE_UNSPEAKABLE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.power(giant), Some(1));
    assert_eq!(s.power(cub), Some(2), "yours don't");
    // A creature entering later isn't affected (rule 611.2c).
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    assert_eq!(s.power(giant), Some(1), "still shrunk on their turn");
    let forests: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Forest" && o.controller == P1)
        .map(|o| o.id)
        .collect();
    let s = resolve_top(&cast(
        &s,
        P1,
        &GRIZZLY_BEARS,
        vec![],
        Payment::tap(&forests),
    ));
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(2), "arrived after");
    // It ends when your next turn begins.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    assert_eq!(s.power(giant), Some(3));
}

/// Behold the Unspeakable II: with one or fewer cards in hand, draw four;
/// otherwise scry 2, then draw two.
#[test]
fn behold_the_unspeakable_chapter_two_draws_by_hand_size() {
    let run = |hand: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::Draw)
            .battlefield(P0, &[BEHOLD_THE_UNSPEAKABLE_VISION_OF_THE_UNSPEAKABLE])
            .hand(P0, hand)
            .unknown_library(P0, 10)
            .build();
        resolve_top(&advance_until(&s, |s| !s.stack.is_empty()))
    };
    // Empty hand: draw four, no scry.
    let s = run(&[]);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 4);
    // One card: still draw four.
    let s = run(&[MOUNTAIN]);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 5);
    // Two cards: scry 2, then draw two.
    let s = run(&[MOUNTAIN, MOUNTAIN]);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let s = keep_all(&s);
    assert_eq!(s.player(P0).hand.len(), 4);
}

/// Behold the Unspeakable III: exiled and returned transformed as Vision of
/// the Unspeakable, a flying, trampling creature that gets +1/+1 for each card
/// in your hand.
#[test]
fn behold_the_unspeakable_becomes_vision_of_the_unspeakable() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[BEHOLD_THE_UNSPEAKABLE_VISION_OF_THE_UNSPEAKABLE])
        .counters(
            P0,
            &BEHOLD_THE_UNSPEAKABLE_VISION_OF_THE_UNSPEAKABLE,
            CounterKind::lore(),
            1,
        )
        .hand(P0, &[MOUNTAIN, MOUNTAIN, FOREST])
        .unknown_library(P0, 4)
        .build();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    let vision = s
        .find_on_battlefield(P0, &BEHOLD_THE_UNSPEAKABLE_VISION_OF_THE_UNSPEAKABLE)
        .unwrap();
    assert_eq!(face_name(&s, vision), "Vision of the Unspeakable");
    assert!(s.is_creature(vision));
    assert!(s.has_keyword(vision, Keyword::Flying));
    assert!(s.has_keyword(vision, Keyword::Trample));
    assert_eq!((s.power(vision), s.toughness(vision)), (Some(3), Some(3)));
    // The hand size moves it: one fewer card, one smaller.
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let land = s.player(P0).hand[0];
    let s = give_card_away(&s, land);
    assert_eq!((s.power(vision), s.toughness(vision)), (Some(2), Some(2)));
}

/// Plays the land `land` from P0's hand (a card leaves the hand).
fn give_card_away(s: &GameState, land: ObjectId) -> GameState {
    act(s, GameAction::play_land(P0, land).build())
}

/// Tezzeret −2: "becomes an artifact creature" keeps the artifact's other
/// types (rule 205.1b): an artifact land stays a land.
#[test]
fn tezzeret_minus_two_keeps_an_artifact_lands_land_type() {
    let s = Scenario::new()
        .battlefield(P0, &[TEZZERET_BETRAYER_OF_FLESH, DARKSTEEL_CITADEL])
        .build();
    let tez = s
        .find_on_battlefield(P0, &TEZZERET_BETRAYER_OF_FLESH)
        .unwrap();
    let citadel = s.find_on_battlefield(P0, &DARKSTEEL_CITADEL).unwrap();
    let i = ability_index(&s, tez, "Target artifact becomes");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            tez,
            i,
            vec![Target::Object(citadel)],
            Payment::default(),
        )
        .unwrap(),
    );
    let c = s.characteristics(citadel).unwrap();
    assert!(c.has_type(CardType::Artifact) && c.has_type(CardType::Creature));
    assert!(c.has_type(CardType::Land), "still a land");
    assert_eq!((s.power(citadel), s.toughness(citadel)), (Some(4), Some(4)));
}

// ----- Inventive Iteration // Living Breakthrough -----------------------------

/// Chapter I: return up to one target creature or planeswalker to its
/// owner's hand.
#[test]
fn inventive_iteration_chapter_one_bounces_a_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[INVENTIVE_ITERATION_LIVING_BREAKTHROUGH])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVENTIVE_ITERATION_LIVING_BREAKTHROUGH,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
}

fn inventive_iteration_chapter_two(graveyard: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[INVENTIVE_ITERATION_LIVING_BREAKTHROUGH])
        .graveyard(P0, graveyard)
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    resolve_top(&s)
}

/// Chapter II: return an artifact card from your graveyard to your hand.
#[test]
fn inventive_iteration_chapter_two_returns_an_artifact_card() {
    let s = inventive_iteration_chapter_two(&[ORNITHOPTER, GRIZZLY_BEARS]);
    let s = match s.pending {
        Some(_) => {
            let thopter = s.find_in_graveyard(P0, &ORNITHOPTER).unwrap();
            choose(&s, P0, vec![thopter])
        }
        None => s,
    };
    assert!(s.find_in_hand(P0, &ORNITHOPTER).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).library.len(), 3, "no card drawn");
}

/// Chapter II: if you can't return an artifact card, draw a card.
#[test]
fn inventive_iteration_chapter_two_draws_without_an_artifact_card() {
    let s = inventive_iteration_chapter_two(&[GRIZZLY_BEARS]);
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    // The first turn has no draw (rule 103.8a): this is the chapter's.
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Chapter III: exiled and returned transformed as Living Breakthrough, a
/// 3/3 flying enchantment creature.
#[test]
fn inventive_iteration_becomes_living_breakthrough() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[INVENTIVE_ITERATION_LIVING_BREAKTHROUGH])
        .counters(
            P0,
            &INVENTIVE_ITERATION_LIVING_BREAKTHROUGH,
            CounterKind::lore(),
            1,
        )
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .build();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    let breakthrough = s
        .find_on_battlefield(P0, &INVENTIVE_ITERATION_LIVING_BREAKTHROUGH)
        .unwrap();
    assert_eq!(face_name(&s, breakthrough), "Living Breakthrough");
    assert!(s.is_creature(breakthrough));
    assert!(s.has_keyword(breakthrough, Keyword::Flying));
    assert_eq!(
        (s.power(breakthrough), s.toughness(breakthrough)),
        (Some(3), Some(3))
    );
}

/// Living Breakthrough: after you cast a spell, your opponents can't cast
/// spells with its mana value until your next turn; other mana values are
/// fine.
#[test]
fn living_breakthrough_stops_spells_of_the_same_mana_value() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[INVENTIVE_ITERATION_LIVING_BREAKTHROUGH])
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P1, &[MOUNTAIN, FOREST])
        .hand(P1, &[SHOCK, GRIZZLY_BEARS])
        .library(P0, &[ISLAND; 5])
        .library(P1, &[ISLAND; 5])
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the trigger");
    let s = resolve_top(&resolve_top(&s));
    let mut g = Game { s };
    g.advance_to(2, Step::PrecombatMain);
    let mountain = g.s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let forest = g.s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &g.s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::tap(&[mountain])
        )
        .is_err(),
        "Shock has mana value 1"
    );
    try_cast(
        &g.s,
        P1,
        &GRIZZLY_BEARS,
        vec![],
        Payment::tap(&[mountain, forest]),
    )
    .expect("mana value 2");
    // It ends as P0's next turn begins.
    g.advance_to(3, Step::PrecombatMain);
    assert!(
        !g.s.continuous_effects
            .iter()
            .any(|e| matches!(e.kind, ContinuousEffectKind::PlayerAbilities { .. }))
    );
}

// ----- Mirrorshell Crab -----------------------------------------------------------

/// P0 casts `card` (from P0's pool) with these targets, and P1 holds
/// Mirrorshell Crab and {2}{U} to respond.
fn mirrorshell_crab_response(s: &GameState) -> (GameState, ObjectId) {
    let s = apply(s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let crab = s.find_in_hand(P1, &MIRRORSHELL_CRAB).unwrap();
    (s, crab)
}

/// Mirrorshell Crab's channel: counter target spell unless its controller
/// pays {3}: the spell's controller declines and it's countered, or pays
/// and it resolves.
#[test]
fn mirrorshell_crab_channel_counters_a_spell_unless_paid() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 4)
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[MIRRORSHELL_CRAB])
        .mana(P1, ManaType::Blue, 3)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = s.stack[0].source_object();
    let (s, crab) = mirrorshell_crab_response(&s);
    let channel = ability_index(&s, crab, "Channel");
    let s = resolve_top(
        &activate(
            &s,
            P1,
            crab,
            channel,
            vec![Target::Object(bolt)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &MIRRORSHELL_CRAB).is_some());
    let Some(Decision::EffectChoice { player, .. }) = &s.pending else {
        panic!("expected a pay-or-counter decision, got {:?}", s.pending);
    };
    assert_eq!(*player, P0);
    let declined = pay(&s, P0, None);
    assert!(declined.stack.is_empty());
    assert!(declined.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(declined.player(P1).life, 20);
    let paid = resolve_top(&pay(&s, P0, Some(Payment::from_pool())));
    assert_eq!(paid.player(P1).life, 17);
}

/// Mirrorshell Crab's channel targets an ability too; its controller (the
/// ability's) is asked to pay.
#[test]
fn mirrorshell_crab_channel_counters_an_ability_unless_paid() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 3)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[FIEND_HUNTER])
        .hand(P1, &[MIRRORSHELL_CRAB])
        .mana(P1, ManaType::Blue, 3)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &FIEND_HUNTER, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let ability = s.stack[0].ability_id.unwrap();
    let (s, crab) = mirrorshell_crab_response(&s);
    let channel = ability_index(&s, crab, "Channel");
    let s = resolve_top(
        &activate(
            &s,
            P1,
            crab,
            channel,
            vec![Target::Object(ability)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let Some(Decision::EffectChoice { player, .. }) = &s.pending else {
        panic!("expected a pay-or-counter decision, got {:?}", s.pending);
    };
    assert_eq!(*player, P0);
    let s = pay(&s, P0, None);
    assert!(s.stack.is_empty(), "the ability was countered");
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// Mirrorshell Crab is a 5/7 artifact creature with ward {3}.
#[test]
fn mirrorshell_crab_has_ward() {
    let s = Scenario::new().battlefield(P0, &[MIRRORSHELL_CRAB]).build();
    let crab = s.find_on_battlefield(P0, &MIRRORSHELL_CRAB).unwrap();
    assert_eq!((s.power(crab), s.toughness(crab)), (Some(5), Some(7)));
    assert!(
        s.characteristics(crab)
            .unwrap()
            .types
            .contains(&CardType::Artifact)
    );
    ability_index(&s, crab, "Ward {3}");
}
