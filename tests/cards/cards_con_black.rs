//! Behaviour tests for the black Conflux (CON) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Wretched Banquet: "Destroy target creature if it has the least power or
/// is tied for least power among creatures on the battlefield." A creature
/// tied for least power dies; a bigger one doesn't.
#[test]
fn wretched_banquet_destroys_only_the_least_power() {
    let kill = |victim: &OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
            .hand(P0, &[WRETCHED_BANQUET])
            .mana(P0, ManaType::Black, 1)
            .build();
        let target = s.find_on_battlefield(P1, victim).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &WRETCHED_BANQUET,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ));
        s.object(target).is_none()
    };
    assert!(kill(&GRIZZLY_BEARS), "tied for least power");
    assert!(!kill(&HILL_GIANT));
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Answers every pending yes/no with `yes`, every card choice with all its
/// candidates (or only the first when `first_only`), and resolves the stack.
fn run(s: &GameState, yes: bool) -> GameState {
    let mut s = s.clone();
    for _ in 0..16 {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { candidates, .. },
                ..
            }) => choose(&s, P0, candidates.clone()),
            Some(Decision::TriggerTargets { .. }) => {
                choose_targets(&s, P0, vec![Target::Player(P1)])
            }
            Some(_) => option(&s, P0, usize::from(yes)),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    s
}

/// Absorb Vis: the target loses 4, you gain 4; basic landcycling {1}{B}.
#[test]
fn absorb_vis_drains_and_basic_landcycles() {
    let s = Scenario::new()
        .hand(P0, &[ABSORB_VIS])
        .mana(P0, ManaType::Black, 7)
        .build();
    let t = resolve_top(&cast(
        &s,
        P0,
        &ABSORB_VIS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!((t.player(P0).life, t.player(P1).life), (24, 16));
    let s = Scenario::new()
        .hand(P0, &[ABSORB_VIS])
        .library(P0, &[GRIZZLY_BEARS, SWAMP])
        .mana(P0, ManaType::Black, 2)
        .build();
    let card = s.find_in_hand(P0, &ABSORB_VIS).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let t = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let t = run(&t, true);
    assert!(t.find_in_hand(P0, &SWAMP).is_some());
}

/// Corrupted Roots: enchants only a Forest or Plains; its controller loses
/// 2 life each time the land becomes tapped.
#[test]
fn corrupted_roots_punishes_tapping() {
    let s = Scenario::new()
        .hand(P0, &[CORRUPTED_ROOTS])
        .battlefield(P1, &[FOREST, ISLAND, PLAINS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let forest = bf(&s, P1, &FOREST);
    let island = bf(&s, P1, &ISLAND);
    assert!(
        try_cast(
            &s,
            P0,
            &CORRUPTED_ROOTS,
            vec![Target::Object(island)],
            Payment::from_pool()
        )
        .is_err()
    );
    let t = resolve_top(&cast(
        &s,
        P0,
        &CORRUPTED_ROOTS,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    // The opponent taps it for mana on their own: they lose 2.
    let mut u = t.clone();
    u.priority = Some(P1);
    let u = land_mana_as(&u, P1, forest, ManaType::Green);
    let u = settle(&u);
    assert_eq!(u.player(P1).life, 18);
}

fn land_mana_as(s: &GameState, p: PlayerId, land: ObjectId, color: ManaType) -> GameState {
    let i = s
        .abilities_of(land)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    activate_for_mana(s, p, land, i, Payment::default(), color).unwrap()
}

/// Drag Down: -1/-1 for each basic land type among your lands (two Forests
/// are one type).
#[test]
fn drag_down_counts_basic_land_types() {
    let run = |lands: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, lands)
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[DRAG_DOWN])
            .mana(P0, ManaType::Black, 3)
            .build();
        let giant = bf(&s, P1, &HILL_GIANT);
        let t = resolve_top(&cast(
            &s,
            P0,
            &DRAG_DOWN,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        ));
        t.object(giant)
            .map(|_| (t.power(giant), t.toughness(giant)))
    };
    assert_eq!(run(&[FOREST, FOREST]), Some((Some(2), Some(2))));
    assert_eq!(run(&[FOREST, ISLAND]), Some((Some(1), Some(1))));
    assert_eq!(run(&[FOREST, ISLAND, MOUNTAIN]), None);
}

/// Dreadwing: {1}{U}{R}: +3/+0 and flying until end of turn.
#[test]
fn dreadwing_pumps_and_flies() {
    let s = Scenario::new()
        .battlefield(P0, &[DREADWING])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let d = bf(&s, P0, &DREADWING);
    let t = resolve_top(&activate(&s, P0, d, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!((t.power(d), t.toughness(d)), (Some(4), Some(1)));
    assert!(t.has_keyword(d, Keyword::Flying));
}

/// Extractor Demon: flying; whenever another creature leaves the
/// battlefield you may have a target player mill two; unearth {2}{B}.
#[test]
fn extractor_demon_mills_when_creatures_leave() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[EXTRACTOR_DEMON])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[LIGHTNING_BOLT])
            .library(P1, &[FOREST, FOREST, FOREST, FOREST])
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let s = setup();
    let demon = bf(&s, P0, &EXTRACTOR_DEMON);
    assert!(s.has_keyword(demon, Keyword::Flying));
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let t = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let t = choose_targets(&t, P0, vec![Target::Player(P1)]);
    let t = settle(&t);
    let t = option(&t, P0, 1);
    let t = settle(&t);
    assert_eq!(t.player(P1).library.len(), 2);
    // Declined.
    let t = resolve_top(&cast(
        &setup(),
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let t = choose_targets(&t, P0, vec![Target::Player(P1)]);
    let t = settle(&t);
    let t = option(&t, P0, 0);
    assert_eq!(settle(&t).player(P1).library.len(), 4);
}

/// Extractor Demon unearths for {2}{B} with haste.
#[test]
fn extractor_demon_unearths() {
    let s = Scenario::new()
        .graveyard(P0, &[EXTRACTOR_DEMON])
        .mana(P0, ManaType::Black, 3)
        .build();
    let card = s.find_in_graveyard(P0, &EXTRACTOR_DEMON).unwrap();
    let i = ability_index(&s, card, "Unearth");
    let t = settle(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let d = bf(&t, P0, &EXTRACTOR_DEMON);
    assert!(t.has_keyword(d, Keyword::Haste));
}

/// Fleshformer: five colours: +2/+2 and fear for it, -2/-2 to a target
/// creature; only on your turn; targeting itself nets just fear.
#[test]
fn fleshformer_shrinks_a_target() {
    let setup = |opp_turn: bool| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[FLESHFORMER])
            .battlefield(P1, &[HILL_GIANT])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 1);
        if opp_turn {
            sc = sc.active_player(P1);
        }
        sc.build()
    };
    let s = setup(false);
    let f = bf(&s, P0, &FLESHFORMER);
    let giant = bf(&s, P1, &HILL_GIANT);
    let t = resolve_top(
        &activate(
            &s,
            P0,
            f,
            0,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((t.power(f), t.toughness(f)), (Some(4), Some(4)));
    assert!(t.has_keyword(f, Keyword::Fear));
    assert_eq!((t.power(giant), t.toughness(giant)), (Some(1), Some(1)));
    // Itself: +2/+2 and -2/-2 cancel, leaving fear.
    let t = resolve_top(
        &activate(&s, P0, f, 0, vec![Target::Object(f)], Payment::from_pool()).unwrap(),
    );
    assert_eq!((t.power(f), t.toughness(f)), (Some(2), Some(2)));
    assert!(t.has_keyword(f, Keyword::Fear));
    // Not on the opponent's turn.
    let s = setup(true);
    let f = bf(&s, P0, &FLESHFORMER);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = act(&s, GameAction::pass(P1));
    assert!(
        activate(
            &s,
            P0,
            f,
            0,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Grixis Slavedriver: leaves the battlefield (dying, or exiled after
/// unearth) into a 2/2 Zombie; unearth {3}{B}.
#[test]
fn grixis_slavedriver_leaves_a_zombie() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIXIS_SLAVEDRIVER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let sd = bf(&s, P0, &GRIXIS_SLAVEDRIVER);
    let t = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(sd)],
        Payment::from_pool(),
    ));
    // A 4/4 survives a Bolt: no Zombie yet.
    assert!(t.permanents().all(|o| o.card.name != "Zombie Token"));
    let s = Scenario::new()
        .graveyard(P0, &[GRIXIS_SLAVEDRIVER])
        .mana(P0, ManaType::Black, 4)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let card = s.find_in_graveyard(P0, &GRIXIS_SLAVEDRIVER).unwrap();
    let i = ability_index(&s, card, "Unearth");
    let t = settle(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(t.find_on_battlefield(P0, &GRIXIS_SLAVEDRIVER).is_some());
    let t = advance_until(&t, |s| s.turn.step == Step::End);
    let t = settle(&t);
    assert!(t.find_on_battlefield(P0, &GRIXIS_SLAVEDRIVER).is_none());
    let zombies: Vec<_> = t
        .permanents()
        .filter(|o| o.card.name == "Zombie Token" && o.controller == P0)
        .map(|o| o.id)
        .collect();
    assert_eq!(zombies.len(), 1);
    assert_eq!(
        (t.power(zombies[0]), t.toughness(zombies[0])),
        (Some(2), Some(2))
    );
}

/// Kederekt Parasite: whenever an opponent draws, if you control a red
/// permanent you may deal 1 damage to them; without a red permanent it
/// doesn't trigger.
#[test]
fn kederekt_parasite_pings_drawing_opponents() {
    let setup = |red: bool| {
        let mut mine = vec![KEDEREKT_PARASITE];
        if red {
            mine.push(HILL_GIANT);
        }
        Scenario::new()
            .battlefield(P0, &mine)
            .hand(P0, &[KISS_OF_THE_AMESHA])
            .library(P1, &[FOREST, FOREST, FOREST])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 4)
            .build()
    };
    let go = |s: &GameState, yes: bool| {
        let mut t = resolve_top(&cast(
            s,
            P0,
            &KISS_OF_THE_AMESHA,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ));
        for _ in 0..6 {
            t = match &t.pending {
                Some(_) => option(&t, P0, usize::from(yes)),
                None if !t.stack.is_empty() => resolve_top(&t),
                None => break,
            };
        }
        t
    };
    // Two cards drawn: two pings (27 life after Kiss, then -2).
    let t = go(&setup(true), true);
    assert_eq!(t.player(P1).life, 25);
    // Declined.
    let t = go(&setup(true), false);
    assert_eq!(t.player(P1).life, 27);
    // No red permanent: nothing.
    let t = go(&setup(false), true);
    assert_eq!(t.player(P1).life, 27);
}

/// Nyxathid: 7/7, -1/-1 for each card in the chosen opponent's hand.
#[test]
fn nyxathid_shrinks_with_the_chosen_hand() {
    let s = Scenario::new()
        .hand(P0, &[NYXATHID])
        .hand(P1, &[FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Black, 3)
        .build();
    let mut t = resolve_top(&cast(&s, P0, &NYXATHID, vec![], Payment::from_pool()));
    for _ in 0..4 {
        if t.pending.is_some() {
            t = option(&t, P0, 0);
        }
    }
    let n = bf(&t, P0, &NYXATHID);
    assert_eq!((t.power(n), t.toughness(n)), (Some(4), Some(4)));
    // With one card in the chosen player's hand it's a 6/6.
    let s = Scenario::new()
        .hand(P0, &[NYXATHID])
        .hand(P1, &[FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let mut t = resolve_top(&cast(&s, P0, &NYXATHID, vec![], Payment::from_pool()));
    for _ in 0..4 {
        if t.pending.is_some() {
            t = option(&t, P0, 0);
        }
    }
    let n = bf(&t, P0, &NYXATHID);
    assert_eq!((t.power(n), t.toughness(n)), (Some(6), Some(6)));
}

/// Pestilent Kathari: flying, deathtouch; {2}{R}: first strike.
#[test]
fn pestilent_kathari_gains_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[PESTILENT_KATHARI])
        .mana(P0, ManaType::Red, 3)
        .build();
    let k = bf(&s, P0, &PESTILENT_KATHARI);
    assert!(s.has_keyword(k, Keyword::Flying) && s.has_keyword(k, Keyword::Deathtouch));
    assert!(!s.has_keyword(k, Keyword::FirstStrike));
    let i = ability_index(&s, k, "first strike");
    let t = resolve_top(&activate(&s, P0, k, i, vec![], Payment::from_pool()).unwrap());
    assert!(t.has_keyword(k, Keyword::FirstStrike));
}

/// Rotting Rats: each player discards a card when it enters; unearth {1}{B}.
#[test]
fn rotting_rats_makes_everyone_discard() {
    let s = Scenario::new()
        .hand(P0, &[ROTTING_RATS, FOREST])
        .hand(P1, &[ISLAND])
        .mana(P0, ManaType::Black, 2)
        .build();
    let t = settle(&resolve_top(&cast(
        &s,
        P0,
        &ROTTING_RATS,
        vec![],
        Payment::from_pool(),
    )));
    assert!(t.pending.is_none());
    assert!(t.player(P0).hand.is_empty() && t.player(P1).hand.is_empty());
    assert!(t.find_in_graveyard(P0, &FOREST).is_some());
    assert!(t.find_in_graveyard(P1, &ISLAND).is_some());
    let s = Scenario::new()
        .graveyard(P0, &[ROTTING_RATS])
        .hand(P1, &[ISLAND])
        .mana(P0, ManaType::Black, 2)
        .build();
    let card = s.find_in_graveyard(P0, &ROTTING_RATS).unwrap();
    let i = ability_index(&s, card, "Unearth");
    let t = settle(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let rats = bf(&t, P0, &ROTTING_RATS);
    assert!(t.has_keyword(rats, Keyword::Haste));
    assert!(t.find_in_graveyard(P1, &ISLAND).is_some());
}

/// Salvage Slasher: +1/+0 for each artifact card in your graveyard (not
/// other cards, not an opponent's).
#[test]
fn salvage_slasher_counts_your_artifact_cards() {
    let power = |mine: &[OracleId], theirs: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[SALVAGE_SLASHER])
            .graveyard(P0, mine)
            .graveyard(P1, theirs)
            .build();
        let id = bf(&s, P0, &SALVAGE_SLASHER);
        (s.power(id), s.toughness(id))
    };
    assert_eq!(power(&[], &[]), (Some(1), Some(1)));
    assert_eq!(
        power(&[MARBLE_CHALICE, GRIZZLY_BEARS], &[]),
        (Some(2), Some(1))
    );
    assert_eq!(
        power(&[MARBLE_CHALICE, MARBLE_CHALICE], &[MARBLE_CHALICE]),
        (Some(3), Some(1))
    );
}

/// Scepter of Fugue: {1}{B},{T}: target player discards a card, only during
/// your turn.
#[test]
fn scepter_of_fugue_discards_on_your_turn_only() {
    let setup = |opp_turn: bool| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[SCEPTER_OF_FUGUE])
            .hand(P1, &[FOREST])
            .mana(P0, ManaType::Black, 2);
        if opp_turn {
            sc = sc.active_player(P1);
        }
        sc.build()
    };
    let s = setup(false);
    let sc = bf(&s, P0, &SCEPTER_OF_FUGUE);
    let t = settle(
        &activate(
            &s,
            P0,
            sc,
            0,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(t.player(P1).hand.is_empty());
    let s = act(&setup(true), GameAction::pass(P1));
    assert!(
        activate(
            &s,
            P0,
            sc,
            0,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Sedraxis Alchemist: with a blue permanent, enters and returns a target
/// nonland permanent (not optional); without, nothing happens.
#[test]
fn sedraxis_alchemist_bounces_with_a_blue_permanent() {
    let setup = |blue: bool| {
        let mut mine = vec![];
        if blue {
            mine.push(CLOUDHEATH_DRAKE);
        }
        Scenario::new()
            .battlefield(P0, &mine)
            .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
            .hand(P0, &[SEDRAXIS_ALCHEMIST])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let s = setup(true);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let forest = bf(&s, P1, &FOREST);
    let t = resolve_top(&cast(
        &s,
        P0,
        &SEDRAXIS_ALCHEMIST,
        vec![],
        Payment::from_pool(),
    ));
    // A land isn't a legal target.
    assert!(
        apply(
            &t,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(forest)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let t = settle(&choose_targets(&t, P0, vec![Target::Object(bears)]));
    assert!(t.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    // No blue permanent: no trigger at all.
    let s = setup(false);
    let t = resolve_top(&cast(
        &s,
        P0,
        &SEDRAXIS_ALCHEMIST,
        vec![],
        Payment::from_pool(),
    ));
    assert!(t.pending.is_none() && t.stack.is_empty());
    assert!(t.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Voices from the Void: the target discards a card per basic land type you
/// control.
#[test]
fn voices_from_the_void_discards_by_domain() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, ISLAND])
        .hand(P0, &[VOICES_FROM_THE_VOID])
        .hand(P1, &[GRIZZLY_BEARS, HILL_GIANT, SWAMP])
        .mana(P0, ManaType::Black, 5)
        .build();
    let t = resolve_top(&cast(
        &s,
        P0,
        &VOICES_FROM_THE_VOID,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::Discard { count, .. },
        ..
    }) = t.pending.clone()
    else {
        panic!("expected a discard, got {:?}", t.pending);
    };
    // Two basic land types: two cards.
    assert_eq!((player, count), (P1, 2));
    let picks: Vec<ObjectId> = t.player(P1).hand.iter().copied().take(count).collect();
    let t = choose(&t, P1, picks);
    assert_eq!(t.player(P1).hand.len(), 1);
}

/// Yoke of the Damned: whenever any creature dies, the enchanted creature
/// is destroyed.
#[test]
fn yoke_of_the_damned_destroys_when_a_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[YOKE_OF_THE_DAMNED, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let t = resolve_top(&cast(
        &s,
        P0,
        &YOKE_OF_THE_DAMNED,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P0, &HILL_GIANT).is_some());
    let t = settle(&cast(
        &t,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert!(t.find_on_battlefield(P0, &HILL_GIANT).is_none());
}
