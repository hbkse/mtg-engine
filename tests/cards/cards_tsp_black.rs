//! Behaviour tests for the black Time Spiral (TSP) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Demonic Collusion: buyback by discarding two cards; it finds a card and
/// returns to hand.
#[test]
fn demonic_collusion_buyback_discards_two() {
    let s = Scenario::new()
        .hand(P0, &[DEMONIC_COLLUSION, ISLAND, ISLAND])
        .library(P0, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Black, 5)
        .build();
    let collusion = s.find_in_hand(P0, &DEMONIC_COLLUSION).unwrap();
    let mut p = Payment::from_pool();
    p.additional = vec![AdditionalCost::Buyback];
    p.additional.extend(
        s.player(P0)
            .hand
            .iter()
            .filter(|c| **c != collusion)
            .map(|c| AdditionalCost::Discard(*c)),
    );
    let s = cast(&s, P0, &DEMONIC_COLLUSION, vec![], p);
    let mut s = resolve_top(&s);
    if s.pending.is_some() {
        let elves = s.player(P0).library.clone();
        s = choose(&s, P0, elves);
    }
    assert!(s.find_in_hand(P0, &DEMONIC_COLLUSION).is_some());
    assert!(s.find_in_hand(P0, &LLANOWAR_ELVES).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn flashback() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    }
}

fn discarding(cards: &[ObjectId]) -> Payment {
    Payment {
        additional: cards.iter().map(|c| AdditionalCost::Discard(*c)).collect(),
        ..Payment::from_pool()
    }
}

fn libraries() -> Scenario {
    Scenario::new()
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
}

/// Mindlash Sliver: "All Slivers have '{1}, Sacrifice this permanent: Each
/// player discards a card.'" Every player's Slivers, each activated by its
/// own controller.
#[test]
fn mindlash_sliver_lets_every_sliver_sacrifice_to_make_each_player_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[MINDLASH_SLIVER])
        .battlefield(P1, &[SHADOW_SLIVER])
        .hand(P0, &[FOREST])
        .hand(P1, &[ISLAND])
        .mana(P0, ManaType::Black, 1)
        .build();
    let mine = bf(&s, P0, &MINDLASH_SLIVER);
    let theirs = bf(&s, P1, &SHADOW_SLIVER);
    let i = ability_index(&s, theirs, "Each player discards");
    assert!(
        activate(&s, P0, theirs, i, vec![], Payment::from_pool()).is_err(),
        "only its controller activates it"
    );
    let i = ability_index(&s, mine, "Each player discards");
    let s = settle(&activate(&s, P0, mine, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &MINDLASH_SLIVER).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P1, &ISLAND).is_some());

    // The opponent's own Sliver has it too: P1 sacrifices their Shadow Sliver.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MINDLASH_SLIVER])
        .battlefield(P1, &[SHADOW_SLIVER])
        .hand(P0, &[FOREST])
        .hand(P1, &[ISLAND])
        .mana(P1, ManaType::Black, 1)
        .build();
    let theirs = bf(&s, P1, &SHADOW_SLIVER);
    let i = ability_index(&s, theirs, "Each player discards");
    let s = settle(&activate(&s, P1, theirs, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P1, &SHADOW_SLIVER).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P1, &ISLAND).is_some());
}

/// Plague Sliver: "All Slivers have 'At the beginning of your upkeep, this
/// permanent deals 1 damage to you.'" Each Sliver hurts its own controller
/// (ruling), at that controller's upkeep.
#[test]
fn plague_sliver_hurts_each_slivers_controller_on_their_upkeep() {
    let s = libraries()
        .battlefield(P0, &[PLAGUE_SLIVER])
        .battlefield(P1, &[SHADOW_SLIVER])
        .step(Step::End)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    assert_eq!(s.stack.len(), 1, "only P1's Sliver triggers on P1's upkeep");
    let s = settle(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 19));
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 19));
}

/// Vampiric Sliver: "All Sliver creatures have 'Whenever a creature dealt
/// damage by this creature this turn dies, put a +1/+1 counter on this
/// creature.'" Another Sliver gets the counter for its own kill; a creature
/// that wasn't dealt damage by a Sliver gives nothing.
#[test]
fn vampiric_sliver_grows_slivers_whose_victims_die() {
    let s = libraries()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VAMPIRIC_SLIVER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let v = bf(&s, P0, &VAMPIRIC_SLIVER);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_blockers(&attack(&s, P0, &[v], P1));
    let s = block(&s, P1, bears, v);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(
        s.object(v).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(s.power(v), Some(4));

    // A different Sliver of yours gets the ability and the counter.
    let s = libraries()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VAMPIRIC_SLIVER, BATTLE_SLIVER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let v = bf(&s, P0, &VAMPIRIC_SLIVER);
    let battle = bf(&s, P0, &BATTLE_SLIVER);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_blockers(&attack(&s, P0, &[battle], P1));
    let s = block(&s, P1, bears, battle);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert_eq!(
        s.object(battle)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(
        s.object(v).unwrap().counter(&CounterKind::PlusOnePlusOne),
        0
    );

    // A creature no Sliver dealt damage to doesn't count.
    let s = Scenario::new()
        .battlefield(P0, &[VAMPIRIC_SLIVER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let v = bf(&s, P0, &VAMPIRIC_SLIVER);
    assert_eq!(
        s.object(v).unwrap().counter(&CounterKind::PlusOnePlusOne),
        0
    );
}

/// Sangrophage: "At the beginning of your upkeep, tap this creature unless
/// you pay 2 life."
#[test]
fn sangrophage_taps_unless_you_pay_two_life() {
    let upkeep = || {
        let s = libraries()
            .active_player(P1)
            .turn(2)
            .step(Step::End)
            .battlefield(P0, &[SANGROPHAGE])
            .build();
        let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
        resolve_top(&s)
    };
    let s = upkeep();
    let id = bf(&s, P0, &SANGROPHAGE);
    let s = pay(&s, P0, Some(Payment::default()));
    assert!(!s.object(id).unwrap().tapped);
    assert_eq!(s.player(P0).life, 18);
    let s = upkeep();
    let id = bf(&s, P0, &SANGROPHAGE);
    let s = pay(&s, P0, None);
    assert!(s.object(id).unwrap().tapped);
    assert_eq!(s.player(P0).life, 20);
}

/// Viscid Lemures: "{0}: This creature gets -1/-0 and gains swampwalk until
/// end of turn." Unblockable against a player with a Swamp.
#[test]
fn viscid_lemures_gains_swampwalk_for_minus_one_power() {
    let build = || {
        libraries()
            .battlefield(P0, &[VISCID_LEMURES])
            .battlefield(P1, &[SWAMP, GRIZZLY_BEARS])
            .build()
    };
    let s = build();
    let l = bf(&s, P0, &VISCID_LEMURES);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, l, "{0}:");
    let s = settle(&activate(&s, P0, l, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.power(l), Some(3));
    let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[l], P1));
    assert!(
        try_declare_blocks(&s, P1, &[(bears, l)]).is_err(),
        "swampwalk"
    );
    // Without it, the Bears may block.
    let s = build();
    let l = bf(&s, P0, &VISCID_LEMURES);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[l], P1));
    assert!(try_declare_blocks(&s, P1, &[(bears, l)]).is_ok());
}

/// Nether Traitor: "Whenever another creature is put into your graveyard from
/// the battlefield, you may pay {B}. If you do, return this card from your
/// graveyard to the battlefield." Only your creatures; a creature that dies
/// with it doesn't trigger it (ruling).
#[test]
fn nether_traitor_returns_when_your_creature_dies() {
    let bolt_your_bears = || {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .graveyard(P0, &[NETHER_TRAITOR])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 1)
            .mana(P0, ManaType::Black, 1)
            .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        resolve_top(&cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        ))
    };
    let s = resolve_top(&bolt_your_bears());
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &NETHER_TRAITOR).is_some());
    // Declining leaves it in the graveyard.
    let s = resolve_top(&bolt_your_bears());
    let s = pay(&s, P0, None);
    assert!(s.find_in_graveyard(P0, &NETHER_TRAITOR).is_some());
    // The opponent's creature isn't put into your graveyard.
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P0, &[NETHER_TRAITOR])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert!(s.find_in_graveyard(P0, &NETHER_TRAITOR).is_some());
    // On the battlefield together with another creature that dies at the same
    // time, it wasn't in the graveyard first: no trigger.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[NETHER_TRAITOR, GRIZZLY_BEARS])
        .hand(P1, &[WRATH_OF_GOD])
        .mana(P1, ManaType::White, 4)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = settle(&cast(&s, P1, &WRATH_OF_GOD, vec![], Payment::from_pool()));
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert!(s.find_in_graveyard(P0, &NETHER_TRAITOR).is_some());
    assert!(s.find_on_battlefield(P0, &NETHER_TRAITOR).is_none());
}

/// Nightshade Assassin: "When this creature enters, you may reveal X black
/// cards in your hand. If you do, target creature gets -X/-X until end of
/// turn." X and the cards are chosen as the ability resolves; only black cards.
#[test]
fn nightshade_assassin_reveals_black_cards_for_minus_x() {
    let build = || {
        Scenario::new()
            .hand(P0, &[NIGHTSHADE_ASSASSIN, MINDSTAB, SUDDEN_DEATH, FOREST])
            .battlefield(P1, &[HILL_GIANT])
            .mana(P0, ManaType::Black, 4)
            .build()
    };
    let enter = |s: &GameState| {
        let s = resolve_top(&cast(
            s,
            P0,
            &NIGHTSHADE_ASSASSIN,
            vec![],
            Payment::from_pool(),
        ));
        let giant = bf(&s, P1, &HILL_GIANT);
        let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
        resolve_top(&s)
    };
    let s = enter(&build());
    let mindstab = s.find_in_hand(P0, &MINDSTAB).unwrap();
    let sudden = s.find_in_hand(P0, &SUDDEN_DEATH).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only black cards"
    );
    let s = choose(&s, P0, vec![mindstab, sudden]);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(1), Some(1)));
    assert!(
        s.find_in_hand(P0, &MINDSTAB).is_some(),
        "revealing moves nothing"
    );
    // Revealing none: -0/-0.
    let s = enter(&build());
    let s = choose(&s, P0, vec![]);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(3), Some(3)));
    // One card kills a 1-toughness creature.
    let s = Scenario::new()
        .hand(P0, &[NIGHTSHADE_ASSASSIN, MINDSTAB])
        .battlefield(P1, &[STRONGHOLD_RATS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let rats = bf(&s, P1, &STRONGHOLD_RATS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &NIGHTSHADE_ASSASSIN,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(rats)]);
    let s = resolve_top(&s);
    let mindstab = s.find_in_hand(P0, &MINDSTAB).unwrap();
    let s = choose(&s, P0, vec![mindstab]);
    assert!(s.find_in_graveyard(P1, &STRONGHOLD_RATS).is_some());
}

/// Nightshade Assassin: a target that became illegal means no reveal at all
/// (ruling).
#[test]
fn nightshade_assassin_reveals_nothing_when_its_target_is_gone() {
    let s = Scenario::new()
        .hand(P0, &[NIGHTSHADE_ASSASSIN, MINDSTAB, LIGHTNING_BOLT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &NIGHTSHADE_ASSASSIN,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.pending.is_none(), "no cards are asked for");
    assert!(s.stack.is_empty());
}

/// Nightshade Assassin: madness {1}{B}.
#[test]
fn nightshade_assassin_can_be_cast_for_its_madness_cost() {
    let s = Scenario::new()
        .permanent(P0, discarder())
        .hand(P0, &[NIGHTSHADE_ASSASSIN])
        .mana(P0, ManaType::Black, 2)
        .build();
    let card = s.find_in_hand(P0, &NIGHTSHADE_ASSASSIN).unwrap();
    let d = s.find_on_battlefield_named(P0, "Discarder").unwrap();
    let s = activate(&s, P0, d, 0, vec![], discarding(&[card])).unwrap();
    let card = exiled(&s, &NIGHTSHADE_ASSASSIN);
    let s = resolve_top(&s);
    let s = cast_from(
        &s,
        P0,
        card,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Madness),
            ..Payment::from_pool()
        },
    )
    .unwrap();
    assert_eq!(s.stack.len(), 2, "the spell above the Discarder's ability");
}

/// Phthisis: destroy target creature; its controller loses life equal to its
/// power plus toughness (as it last existed; never a negative amount);
/// suspend 5-{1}{B}. A target gone as it resolves means no life is lost.
#[test]
fn phthisis_destroys_and_costs_its_controller_power_plus_toughness() {
    let s = Scenario::new()
        .hand(P0, &[PHTHISIS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 7)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = settle(&cast(
        &s,
        P0,
        &PHTHISIS,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(s.player(P1).life, 14, "3 + 3");

    // Suspend 5.
    let s = Scenario::new()
        .hand(P0, &[PHTHISIS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let card = s.find_in_hand(P0, &PHTHISIS).unwrap();
    let s = act(
        &s,
        GameAction::suspend(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    let card = exiled(&s, &PHTHISIS);
    assert_eq!(s.object(card).unwrap().counter(&CounterKind::time()), 5);

    // A negative total: your own Lemures at -4/3 costs you nothing.
    let mut s = Scenario::new()
        .battlefield(P0, &[VISCID_LEMURES])
        .hand(P0, &[PHTHISIS])
        .mana(P0, ManaType::Black, 7)
        .build();
    let l = bf(&s, P0, &VISCID_LEMURES);
    let i = ability_index(&s, l, "{0}:");
    for _ in 0..8 {
        s = settle(&activate(&s, P0, l, i, vec![], Payment::default()).unwrap());
    }
    assert_eq!((s.power(l), s.toughness(l)), (Some(-4), Some(3)));
    let s = settle(&cast(
        &s,
        P0,
        &PHTHISIS,
        vec![Target::Object(l)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &VISCID_LEMURES).is_some());
    assert_eq!(s.player(P0).life, 20, "-4 + 3 is negative: nothing lost");

    // An indestructible target survives but its controller still loses life.
    let tough = CardDefinition::creature(OracleId::new("test-tough"), "Tough", "{3}", &[], 2, 4)
        .with_keywords(&[Keyword::Indestructible]);
    let s = Scenario::new()
        .permanent(P1, tough)
        .hand(P0, &[PHTHISIS])
        .mana(P0, ManaType::Black, 7)
        .build();
    let t = s.find_on_battlefield_named(P1, "Tough").unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &PHTHISIS,
        vec![Target::Object(t)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield_named(P1, "Tough").is_some());
    assert_eq!(s.player(P1).life, 14);

    // The target gone before it resolves: no life is lost.
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[PHTHISIS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 7)
        .mana(P1, ManaType::Red, 1)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = cast(
        &s,
        P0,
        &PHTHISIS,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(s.player(P1).life, 20);
}

/// Pit Keeper: "if you have four or more creature cards in your graveyard,
/// you may return target creature card from your graveyard to your hand."
#[test]
fn pit_keeper_needs_four_creature_cards_in_your_graveyard() {
    let enter = |gy: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[PIT_KEEPER])
            .graveyard(P0, gy)
            .mana(P0, ManaType::Black, 2)
            .build();
        resolve_top(&cast(&s, P0, &PIT_KEEPER, vec![], Payment::from_pool()))
    };
    // Three creature cards and a land: no trigger.
    let s = enter(&[GRIZZLY_BEARS, GRIZZLY_BEARS, HILL_GIANT, FOREST]);
    assert!(s.stack.is_empty() && s.pending.is_none());
    // Four: return one, or decline.
    let gy = [GRIZZLY_BEARS, GRIZZLY_BEARS, HILL_GIANT, STRONGHOLD_RATS];
    let s = enter(&gy);
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    let s = enter(&gy);
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_none());
}

/// Premature Burial: "Destroy target nonblack creature that entered since
/// your last turn ended." A creature from before your last turn ended, or a
/// black one, can't be targeted.
#[test]
fn premature_burial_targets_recent_nonblack_creatures() {
    // Turn 1 (P0): Grizzly Bears enters. Turn 2 (P1): Hill Giant and Stronghold
    // Rats enter. Turn 3 (P0): the Bears are older than your last turn's end.
    let s = libraries()
        .step(Step::PrecombatMain)
        .hand(P0, &[GRIZZLY_BEARS, PREMATURE_BURIAL])
        .hand(P1, &[HILL_GIANT, STRONGHOLD_RATS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain && s.priority == Some(P1)
    });
    let s = Scenario::new()
        .mana(P1, ManaType::Red, 4)
        .mana(P1, ManaType::Black, 3)
        .add_to(&s);
    let s = settle(&cast(&s, P1, &HILL_GIANT, vec![], Payment::from_pool()));
    let s = settle(&cast(
        &s,
        P1,
        &STRONGHOLD_RATS,
        vec![],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority == Some(P0)
    });
    let s = Scenario::new().mana(P0, ManaType::Black, 2).add_to(&s);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let rats = bf(&s, P1, &STRONGHOLD_RATS);
    let go = |t: ObjectId| {
        try_cast(
            &s,
            P0,
            &PREMATURE_BURIAL,
            vec![Target::Object(t)],
            Payment::from_pool(),
        )
    };
    assert!(go(bears).is_err(), "entered before your last turn ended");
    assert!(go(rats).is_err(), "black");
    let s = settle(&go(giant).unwrap());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Psychotic Episode: target player reveals their hand and the top card of
/// their library; you choose a card revealed this way, which that player puts
/// on the bottom of their library. Madness {1}{B}.
#[test]
fn psychotic_episode_puts_a_revealed_card_on_the_bottom() {
    let build = || {
        Scenario::new()
            .hand(P0, &[PSYCHOTIC_EPISODE])
            .hand(P1, &[FOREST, ISLAND])
            .library(P1, &[HILL_GIANT, GRIZZLY_BEARS, SWAMP])
            .mana(P0, ManaType::Black, 3)
            .build()
    };
    let s = build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PSYCHOTIC_EPISODE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(
        s.player(P1).library.len(),
        4,
        "the Forest went to the library"
    );
    let bottom = *s.player(P1).library.last().unwrap();
    assert_eq!(s.object(bottom).unwrap().card.name, "Forest");
    // Its owner saw the top card revealed too (701.20a).
    assert!(s.knows(s.player(P1).library[0], P1));
    // The top card of the library can be the one chosen.
    let s = build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PSYCHOTIC_EPISODE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let top = s.player(P1).library[0];
    let s = choose(&s, P0, vec![top]);
    let bottom = *s.player(P1).library.last().unwrap();
    assert_eq!(s.object(bottom).unwrap().card.name, "Hill Giant");
    assert_eq!(s.player(P1).hand.len(), 2);
    // A card from elsewhere (the second card of the library) isn't offered.
    let s = build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PSYCHOTIC_EPISODE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let second = s.player(P1).library[1];
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![second]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    // Madness.
    let s = Scenario::new()
        .permanent(P0, discarder())
        .hand(P0, &[PSYCHOTIC_EPISODE])
        .hand(P1, &[FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let card = s.find_in_hand(P0, &PSYCHOTIC_EPISODE).unwrap();
    let d = s.find_on_battlefield_named(P0, "Discarder").unwrap();
    let s = activate(&s, P0, d, 0, vec![], discarding(&[card])).unwrap();
    let card = exiled(&s, &PSYCHOTIC_EPISODE);
    let s = resolve_top(&s);
    let s = cast_from(
        &s,
        P0,
        card,
        vec![Target::Player(P1)],
        Payment {
            alternative: Some(AlternativeCost::Madness),
            ..Payment::from_pool()
        },
    )
    .unwrap();
    assert!(s.stack.len() >= 2);
}

/// Mindstab: target player discards three cards (their choice); suspend
/// 4-{B}.
#[test]
fn mindstab_makes_a_player_discard_three_cards() {
    let s = Scenario::new()
        .hand(P0, &[MINDSTAB])
        .hand(P1, &[FOREST, ISLAND, SWAMP, HILL_GIANT])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MINDSTAB,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let keep = s.find_in_hand(P1, &HILL_GIANT).unwrap();
    let discard: Vec<ObjectId> = s
        .player(P1)
        .hand
        .iter()
        .copied()
        .filter(|c| *c != keep)
        .collect();
    let s = choose(&s, P1, discard);
    assert_eq!(s.player(P1).hand, vec![keep]);
    assert_eq!(s.player(P1).graveyard.len(), 3);
    // With fewer cards, they all go.
    let s = Scenario::new()
        .hand(P0, &[MINDSTAB])
        .hand(P1, &[FOREST, ISLAND])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &MINDSTAB,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.player(P1).hand.is_empty());
    // Suspend 4 for {B}.
    let s = Scenario::new()
        .hand(P0, &[MINDSTAB])
        .mana(P0, ManaType::Black, 1)
        .build();
    let card = s.find_in_hand(P0, &MINDSTAB).unwrap();
    let info = queries::cast_info(&s, card, false).unwrap();
    assert_eq!(info.suspend.as_deref(), Some("{B}"));
    let s = act(
        &s,
        GameAction::suspend(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    let card = exiled(&s, &MINDSTAB);
    assert_eq!(s.object(card).unwrap().counter(&CounterKind::time()), 4);
}

/// Sengir Nosferatu: flying; "{1}{B}, Exile this creature: Create a 1/2 black
/// Bat creature token with flying. It has '{1}{B}, Sacrifice this token:
/// Return an exiled card named Sengir Nosferatu to the battlefield under its
/// owner's control.'" Rulings: it needn't be the same card, or the same owner.
#[test]
fn sengir_nosferatu_exiles_itself_for_a_bat_that_brings_one_back() {
    let s = Scenario::new()
        .battlefield(P0, &[SENGIR_NOSFERATU])
        .exile(P1, &[SENGIR_NOSFERATU])
        .mana(P0, ManaType::Black, 4)
        .build();
    let mine = bf(&s, P0, &SENGIR_NOSFERATU);
    let i = ability_index(&s, mine, "Exile this creature");
    let s = settle(&activate(&s, P0, mine, i, vec![], Payment::from_pool()).unwrap());
    let bat = s
        .permanents()
        .find(|o| o.card.name == "Bat Token")
        .map(|o| o.id)
        .expect("a Bat token");
    assert_eq!((s.power(bat), s.toughness(bat)), (Some(1), Some(2)));
    assert!(s.has_keyword(bat, Keyword::Flying));
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
    // The Bat returns the opponent's exiled Nosferatu under its owner's control.
    let i = ability_index(&s, bat, "Sacrifice this creature");
    let s = activate(&s, P0, bat, i, vec![], Payment::from_pool()).unwrap();
    let theirs = exiled_owned_by(&s, P1)[0];
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![theirs]);
    assert_eq!(
        s.find_on_battlefield(P1, &SENGIR_NOSFERATU).map(|_| ()),
        Some(())
    );
    assert!(s.find_on_battlefield(P0, &SENGIR_NOSFERATU).is_none());
    assert_eq!(exiled_owned_by(&s, P0).len(), 1, "mine is still exiled");
}

/// Skittering Monstrosity: "When you cast a creature spell, sacrifice this
/// creature." Not for other spells, nor the opponent's creatures; it resolves
/// even if the spell is countered (ruling).
#[test]
fn skittering_monstrosity_is_sacrificed_when_you_cast_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SKITTERING_MONSTROSITY])
        .hand(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "no trigger for a noncreature spell");
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &SKITTERING_MONSTROSITY).is_some());
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &SKITTERING_MONSTROSITY).is_some());
    // The opponent's creature spell doesn't trigger it.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SKITTERING_MONSTROSITY])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

/// Skulking Knight: flanking; "When this creature becomes the target of a
/// spell or ability, sacrifice it."
#[test]
fn skulking_knight_flanks_and_is_sacrificed_when_targeted() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SKULKING_KNIGHT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let knight = bf(&s, P0, &SKULKING_KNIGHT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_blockers(&attack(&s, P0, &[knight], P1));
    let s = settle(&block(&s, P1, bears, knight));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(1), Some(1)));
    // Targeted by its own controller's spell: sacrificed, the spell fizzles.
    let s = Scenario::new()
        .battlefield(P0, &[SKULKING_KNIGHT])
        .hand(P0, &[TRAITORS_CLUTCH])
        .mana(P0, ManaType::Black, 5)
        .build();
    let knight = bf(&s, P0, &SKULKING_KNIGHT);
    let s = cast(
        &s,
        P0,
        &TRAITORS_CLUTCH,
        vec![Target::Object(knight)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the trigger is above the spell");
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &SKULKING_KNIGHT).is_some());
}

/// Strangling Soot: destroy target creature with toughness 3 or less;
/// flashback {5}{R}.
#[test]
fn strangling_soot_destroys_small_creatures_and_has_flashback() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, SENGIR_NOSFERATU])
        .hand(P0, &[STRANGLING_SOOT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let big = bf(&s, P1, &SENGIR_NOSFERATU);
    assert!(
        try_cast(
            &s,
            P0,
            &STRANGLING_SOOT,
            vec![Target::Object(big)],
            Payment::from_pool()
        )
        .is_err(),
        "toughness 4"
    );
    let s = settle(&cast(
        &s,
        P0,
        &STRANGLING_SOOT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    // Flashback from the graveyard: exiled afterwards.
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P0, &[STRANGLING_SOOT])
        .mana(P0, ManaType::Red, 6)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let soot = s.find_in_graveyard(P0, &STRANGLING_SOOT).unwrap();
    let s = settle(&cast_from(&s, P0, soot, vec![Target::Object(bears)], flashback()).unwrap());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(!exiled_owned_by(&s, P0).is_empty());
}

/// Stronghold Overseer: flying and shadow; "{B}{B}: Creatures with shadow get
/// +1/+0 until end of turn and creatures without shadow get -1/-0 until end of
/// turn." Only the creatures there as it resolves.
#[test]
fn stronghold_overseer_pumps_shadow_creatures_and_shrinks_the_rest() {
    let s = Scenario::new()
        .battlefield(P0, &[STRONGHOLD_OVERSEER])
        .battlefield(P1, &[STRONGHOLD_RATS, GRIZZLY_BEARS])
        .hand(P0, &[BOGARDAN_RAGER])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 6)
        .build();
    let o = bf(&s, P0, &STRONGHOLD_OVERSEER);
    let rats = bf(&s, P1, &STRONGHOLD_RATS);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, o, "Creatures with shadow get");
    let s = settle(&activate(&s, P0, o, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(o), Some(6));
    assert_eq!(s.power(rats), Some(3));
    assert_eq!(s.power(bears), Some(1));
    assert_eq!(s.toughness(bears), Some(2));
    // A creature that arrives later isn't affected (611.2c).
    let s = settle(&cast(&s, P0, &BOGARDAN_RAGER, vec![], Payment::from_pool()));
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(bears)])
    } else {
        s
    };
    let s = settle(&s);
    let rager = bf(&s, P0, &BOGARDAN_RAGER);
    assert_eq!(s.power(rager), Some(3));
}

/// Sudden Death: split second; target creature gets -4/-4 until end of turn.
#[test]
fn sudden_death_shrinks_a_creature_and_cant_be_responded_to() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, STRONGHOLD_OVERSEER])
        .hand(P0, &[SUDDEN_DEATH, SUDDEN_DEATH])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 6)
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let big = bf(&s, P1, &STRONGHOLD_OVERSEER);
    let s = cast(
        &s,
        P0,
        &SUDDEN_DEATH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err(),
        "split second"
    );
    let s = act(&s, GameAction::pass(P1));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let s = settle(&cast(
        &s,
        P0,
        &SUDDEN_DEATH,
        vec![Target::Object(big)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(big), s.toughness(big)), (Some(1), Some(1)));
}

/// Sudden Spoiling: split second; until end of turn, creatures target player
/// controls lose all abilities and have base power and toughness 0/2 (only
/// those on the battlefield as it resolves).
#[test]
fn sudden_spoiling_makes_their_creatures_vanilla_zero_two() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[STRONGHOLD_OVERSEER])
        .hand(P0, &[SUDDEN_SPOILING])
        .hand(P1, &[BOGARDAN_RAGER])
        .mana(P0, ManaType::Black, 3)
        .mana(P1, ManaType::Red, 6)
        .build();
    let big = bf(&s, P1, &STRONGHOLD_OVERSEER);
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &SUDDEN_SPOILING,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(big), s.toughness(big)), (Some(0), Some(2)));
    assert!(!s.has_keyword(big, Keyword::Flying));
    assert!(!s.has_keyword(big, Keyword::Shadow));
    assert_eq!(s.power(mine), Some(2), "only the target player's creatures");
    // A creature they cast afterwards is unaffected.
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&cast(&s, P1, &BOGARDAN_RAGER, vec![], Payment::from_pool()));
    let s = if s.pending.is_some() {
        choose_targets(&s, P1, vec![Target::Object(mine)])
    } else {
        s
    };
    let s = settle(&s);
    let rager = bf(&s, P1, &BOGARDAN_RAGER);
    assert_eq!((s.power(rager), s.toughness(rager)), (Some(3), Some(4)));
    assert!(s.has_keyword(rager, Keyword::Flash));
}

/// Traitor's Clutch: target creature gets +1/+0, becomes black and gains
/// shadow until end of turn; flashback {1}{B}.
#[test]
fn traitors_clutch_pumps_blackens_and_grants_shadow() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[TRAITORS_CLUTCH])
        .mana(P0, ManaType::Black, 7)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &TRAITORS_CLUTCH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::Shadow));
    let colors = s.characteristics(bears).unwrap().colors;
    assert_eq!(colors, vec![Color::Black]);
    // Flashback: again, then it's exiled.
    let clutch = s.find_in_graveyard(P0, &TRAITORS_CLUTCH).unwrap();
    let s = settle(&cast_from(&s, P0, clutch, vec![Target::Object(bears)], flashback()).unwrap());
    assert_eq!(s.power(bears), Some(4));
    assert!(s.find_in_graveyard(P0, &TRAITORS_CLUTCH).is_none());
    assert!(!exiled_owned_by(&s, P0).is_empty());
    // It ends with the turn.
    let s = libraries().step(Step::End).add_to(&s);
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(s.power(bears), Some(2));
    assert!(!s.has_keyword(bears, Keyword::Shadow));
}

/// Trespasser il-Vec: "Discard a card: This creature gains shadow until end of
/// turn." A creature with shadow can be blocked only by creatures with shadow.
#[test]
fn trespasser_il_vec_gains_shadow_by_discarding() {
    let build = || {
        libraries()
            .battlefield(P0, &[TRESPASSER_IL_VEC])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[FOREST, ISLAND])
            .build()
    };
    let s = build();
    let t = bf(&s, P0, &TRESPASSER_IL_VEC);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, t, "gains shadow");
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = settle(&activate(&s, P0, t, i, vec![], discarding(&[forest])).unwrap());
    assert!(s.has_keyword(t, Keyword::Shadow));
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    // Again: more instances are redundant but allowed (ruling).
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let s = settle(&activate(&s, P0, t, i, vec![], discarding(&[island])).unwrap());
    let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[t], P1));
    assert!(try_declare_blocks(&s, P1, &[(bears, t)]).is_err());
    // Without shadow, it's blockable.
    let s = build();
    let t = bf(&s, P0, &TRESPASSER_IL_VEC);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[t], P1));
    assert!(try_declare_blocks(&s, P1, &[(bears, t)]).is_ok());
    // With no card to discard it can't be activated.
    let s = libraries().battlefield(P0, &[TRESPASSER_IL_VEC]).build();
    let t = bf(&s, P0, &TRESPASSER_IL_VEC);
    assert!(activate(&s, P0, t, i, vec![], Payment::default()).is_err());
}

/// Urborg Syphon-Mage: "{2}{B}, {T}, Discard a card: Each other player loses 2
/// life. You gain life equal to the life lost this way."
#[test]
fn urborg_syphon_mage_drains_two_for_a_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[URBORG_SYPHON_MAGE])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let m = bf(&s, P0, &URBORG_SYPHON_MAGE);
    let i = ability_index(&s, m, "Each other player loses 2 life");
    assert!(
        activate(&s, P0, m, i, vec![], Payment::from_pool()).is_err(),
        "the discard is part of the cost"
    );
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = settle(&activate(&s, P0, m, i, vec![], discarding(&[forest])).unwrap());
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
    assert!(s.object(m).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

fn settle_stack(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..30 {
        match s.pending.clone() {
            Some(Decision::EffectChoice {
                player,
                choice:
                    EffectChoice::ChooseObjects {
                        candidates, count, ..
                    },
                ..
            }) => {
                s = choose(
                    &s,
                    player,
                    candidates[..count.min(candidates.len())].to_vec(),
                )
            }
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::Discard { count, .. },
                ..
            }) => {
                let hand = s.player(player).hand[..count].to_vec();
                s = choose(&s, player, hand);
            }
            Some(Decision::EffectChoice {
                player,
                choice:
                    EffectChoice::Sacrifice {
                        count, candidates, ..
                    },
                ..
            }) => s = choose(&s, player, candidates[..count].to_vec()),
            None if !s.stack.is_empty() => s = resolve_top(&s),
            _ => break,
        }
    }
    s
}

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

/// Discards `card` from P0's hand with the test Discarder, for madness.
fn discard_for_madness(sc: Scenario, card: &OracleId) -> GameState {
    let s = sc.permanent(P0, discarder()).build();
    let c = s.find_in_hand(P0, card).unwrap();
    let d = s.find_on_battlefield_named(P0, "Discarder").unwrap();
    let s = activate(
        &s,
        P0,
        d,
        0,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(c)],
            ..Payment::default()
        },
    )
    .unwrap();
    resolve_top(&s)
}

fn cast_madness(s: &GameState, targets: Vec<Target>) -> GameState {
    let card = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { card, .. },
            ..
        }) => *card,
        other => panic!("no madness offer: {other:?}"),
    };
    act(
        s,
        GameAction::cast(P0, card)
            .targets(targets)
            .payment(Payment {
                alternative: Some(AlternativeCost::Madness),
                ..Payment::from_pool()
            })
            .build(),
    )
}

/// Basal Sliver: all Slivers have "Sacrifice this permanent: Add {B}{B}",
/// whoever controls them.
#[test]
fn basal_sliver_gives_every_sliver_a_sacrifice_for_mana_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[BASAL_SLIVER])
        .battlefield(P1, &[SIDEWINDER_SLIVER, GRIZZLY_BEARS])
        .active_player(P1)
        .build();
    let theirs = bf(&s, P1, &SIDEWINDER_SLIVER);
    let i = s
        .abilities_of(theirs)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .expect("a granted mana ability");
    let s = activate(&s, P1, theirs, i, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P1).mana_pool.get(ManaType::Black), 2);
    assert!(
        s.find_on_battlefield(P1, &SIDEWINDER_SLIVER).is_none(),
        "sacrificed"
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Call to the Netherworld: return target black creature card from your
/// graveyard to your hand; madness {0}.
#[test]
fn call_to_the_netherworld_returns_a_black_creature_card() {
    let s = Scenario::new()
        .hand(P0, &[CALL_TO_THE_NETHERWORLD])
        .graveyard(P0, &[WALKING_CORPSE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let corpse = s.find_in_graveyard(P0, &WALKING_CORPSE).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &CALL_TO_THE_NETHERWORLD,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "not black"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &CALL_TO_THE_NETHERWORLD,
        vec![Target::Object(corpse)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &WALKING_CORPSE).is_some());
}

#[test]
fn call_to_the_netherworld_is_cast_for_free_with_madness() {
    let sc = Scenario::new()
        .hand(P0, &[CALL_TO_THE_NETHERWORLD])
        .graveyard(P0, &[WALKING_CORPSE]);
    let s = discard_for_madness(sc, &CALL_TO_THE_NETHERWORLD);
    let corpse = s.find_in_graveyard(P0, &WALKING_CORPSE).unwrap();
    let s = settle_stack(&cast_madness(&s, vec![Target::Object(corpse)]));
    assert!(s.find_in_hand(P0, &WALKING_CORPSE).is_some());
}

/// Corpulent Corpse: fear; suspend 5—{B}.
#[test]
fn corpulent_corpse_has_fear_and_suspend_five() {
    let s = Scenario::new()
        .hand(P0, &[CORPULENT_CORPSE])
        .mana(P0, ManaType::Black, 1)
        .build();
    let c = s.find_in_hand(P0, &CORPULENT_CORPSE).unwrap();
    let s = act(
        &s,
        GameAction::suspend(P0, c)
            .payment(Payment::from_pool())
            .build(),
    );
    let card = exiled(&s, &CORPULENT_CORPSE);
    assert_eq!(s.object(card).unwrap().counter(&CounterKind::time()), 5);
    let s = Scenario::new().battlefield(P0, &[CORPULENT_CORPSE]).build();
    assert!(s.has_keyword(bf(&s, P0, &CORPULENT_CORPSE), Keyword::Fear));
}

/// Curse of the Cabal: target player sacrifices half their permanents (rounded
/// down).
#[test]
fn curse_of_the_cabal_makes_a_player_sacrifice_half_their_permanents() {
    for (count, sacrificed) in [(5usize, 2usize), (1, 0)] {
        let theirs = vec![GRIZZLY_BEARS; count];
        let s = Scenario::new()
            .hand(P0, &[CURSE_OF_THE_CABAL])
            .battlefield(P1, &theirs)
            .mana(P0, ManaType::Black, 10)
            .build();
        let s = cast(
            &s,
            P0,
            &CURSE_OF_THE_CABAL,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        let s = settle_stack(&s);
        assert_eq!(
            s.find_all_on_battlefield(P1, &GRIZZLY_BEARS).len(),
            count - sacrificed
        );
    }
}

/// "At the beginning of each player's upkeep, if this card is suspended, that
/// player may sacrifice a permanent. If the player does, put two time counters
/// on this card."
#[test]
fn curse_of_the_cabal_gains_counters_when_a_player_sacrifices_in_their_upkeep() {
    for yes in [1usize, 0] {
        let s = Scenario::new()
            .hand(P0, &[CURSE_OF_THE_CABAL])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .library(P0, &[FOREST; 10])
            .library(P1, &[FOREST; 10])
            .mana(P0, ManaType::Black, 4)
            .build();
        let c = s.find_in_hand(P0, &CURSE_OF_THE_CABAL).unwrap();
        let s = act(
            &s,
            GameAction::suspend(P0, c)
                .payment(Payment::from_pool())
                .build(),
        );
        let s = advance_until(&s, |s| {
            s.turn.active_player == P1 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
        });
        let mut s = resolve_top(&s);
        if s.pending.is_some() {
            let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
            s = choose(&s, P1, if yes == 1 { vec![bears] } else { vec![] });
        }
        let s = settle_stack(&s);
        let card = exiled(&s, &CURSE_OF_THE_CABAL);
        assert_eq!(
            s.object(card).unwrap().counter(&CounterKind::time()),
            if yes == 1 { 4 } else { 2 }
        );
        assert_eq!(
            s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
            yes == 1
        );
    }
}

/// Cyclopean Giant: when it dies, target land becomes a Swamp and the Giant is
/// exiled.
#[test]
fn cyclopean_giant_turns_a_land_into_a_swamp_and_exiles_itself() {
    let s = Scenario::new()
        .hand(P1, &[SHOCK])
        .battlefield(P0, &[CYCLOPEAN_GIANT])
        .battlefield(P1, &[FOREST])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let giant = bf(&s, P0, &CYCLOPEAN_GIANT);
    let forest = bf(&s, P1, &FOREST);
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(forest)])
    } else {
        s
    };
    let s = settle_stack(&s);
    let c = s.characteristics(forest).unwrap();
    assert!(c.has_subtype("Swamp") && !c.has_subtype("Forest"));
    assert!(s.find_in_graveyard(P0, &CYCLOPEAN_GIANT).is_none());
    exiled(&s, &CYCLOPEAN_GIANT);
}

/// Dark Withering: destroy target nonblack creature; madness {B}.
#[test]
fn dark_withering_destroys_a_nonblack_creature() {
    let s = Scenario::new()
        .hand(P0, &[DARK_WITHERING])
        .battlefield(P1, &[HILL_GIANT, WALKING_CORPSE])
        .mana(P0, ManaType::Black, 6)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let corpse = bf(&s, P1, &WALKING_CORPSE);
    assert!(
        try_cast(
            &s,
            P0,
            &DARK_WITHERING,
            vec![Target::Object(corpse)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &DARK_WITHERING,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

#[test]
fn dark_withering_is_cast_for_b_with_madness() {
    let sc = Scenario::new()
        .hand(P0, &[DARK_WITHERING])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 1);
    let s = discard_for_madness(sc, &DARK_WITHERING);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = settle_stack(&cast_madness(&s, vec![Target::Object(giant)]));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Deathspore Thallid: a spore counter each upkeep; remove three for a
/// Saproling; sacrifice a Saproling for -1/-1.
#[test]
fn deathspore_thallid_grows_spores_and_makes_saprolings() {
    let s = Scenario::new()
        .battlefield(P0, &[DEATHSPORE_THALLID])
        .library(P0, &[FOREST; 6])
        .library(P1, &[FOREST; 6])
        .build();
    let t = bf(&s, P0, &DEATHSPORE_THALLID);
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = settle_stack(&s);
    let spore = CounterKind::Named("spore".to_string());
    assert_eq!(s.object(t).unwrap().counter(&spore), 1);
}

#[test]
fn deathspore_thallid_trades_spores_for_saprolings_and_saprolings_for_shrinking() {
    let spore = CounterKind::Named("spore".to_string());
    let s = Scenario::new()
        .battlefield(P0, &[DEATHSPORE_THALLID])
        .counters(P0, &DEATHSPORE_THALLID, spore.clone(), 3)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let t = bf(&s, P0, &DEATHSPORE_THALLID);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, t, "Create a 1/1 green Saproling");
    let s = settle_stack(&activate(&s, P0, t, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.object(t).unwrap().counter(&spore), 0);
    let sap = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Saproling Token")
        .unwrap()
        .id;
    let j = ability_index(&s, t, "Sacrifice a Saproling");
    let s = settle_stack(
        &activate(
            &s,
            P0,
            t,
            j,
            vec![Target::Object(bears)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(sap)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!(pt(&s, bears), (Some(1), Some(1)));
}

/// Dread Return: return target creature card from your graveyard to the
/// battlefield; flashback—sacrifice three creatures.
#[test]
fn dread_return_reanimates_and_has_a_sacrifice_flashback() {
    let s = Scenario::new()
        .hand(P0, &[DREAD_RETURN])
        .graveyard(P0, &[HILL_GIANT])
        .battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DREAD_RETURN,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    // Flashback: put the Giant back and sacrifice three creatures.
    let s = Scenario::new()
        .graveyard(P0, &[DREAD_RETURN, AIR_ELEMENTAL])
        .battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS, GRIZZLY_BEARS])
        .build();
    let card = s.find_in_graveyard(P0, &DREAD_RETURN).unwrap();
    let air = s.find_in_graveyard(P0, &AIR_ELEMENTAL).unwrap();
    let bears = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let pay = |ids: &[ObjectId]| Payment {
        alternative: Some(AlternativeCost::Flashback),
        additional: ids.iter().map(|b| AdditionalCost::Sacrifice(*b)).collect(),
        ..Payment::default()
    };
    assert!(
        cast_from(&s, P0, card, vec![Target::Object(air)], pay(&bears[..2])).is_err(),
        "three, not two"
    );
    let s = resolve_top(&cast_from(&s, P0, card, vec![Target::Object(air)], pay(&bears)).unwrap());
    assert!(s.find_on_battlefield(P0, &AIR_ELEMENTAL).is_some());
    assert!(bears.iter().all(|b| s.object(*b).is_none()));
    exiled(&s, &DREAD_RETURN);
}

/// Drudge Reavers: flash; {B}: regenerate this creature.
#[test]
fn drudge_reavers_regenerates_and_has_flash() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[DRUDGE_REAVERS])
        .hand(P1, &[SHOCK, SHOCK])
        .mana(P0, ManaType::Black, 5)
        .mana(P1, ManaType::Red, 2)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = settle_stack(&cast(&s, P0, &DRUDGE_REAVERS, vec![], Payment::from_pool()));
    let d = bf(&s, P0, &DRUDGE_REAVERS);
    let i = ability_index(&s, d, "Regenerate this creature");
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&activate(&s, P0, d, i, vec![], Payment::from_pool()).unwrap());
    let s = settle_stack(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(d)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &DRUDGE_REAVERS).is_some(),
        "regenerated"
    );
}

/// Endrek Sahr: whenever you cast a creature spell, create X 1/1 Thrulls, X
/// its mana value; with seven or more Thrulls, sacrifice it.
#[test]
fn endrek_sahr_makes_thrulls_equal_to_the_spells_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[ENDREK_SAHR_MASTER_BREEDER])
        .hand(P0, &[GRIZZLY_BEARS, SHOCK])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s2 = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s2.stack.len(), 1, "not a creature spell");
    let s = settle_stack(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let thrulls = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Thrull Token")
        .count();
    assert_eq!(thrulls, 2);
    let t = s
        .permanents()
        .find(|o| o.card.name == "Thrull Token")
        .unwrap()
        .id;
    assert_eq!(pt(&s, t), (Some(1), Some(1)));
}

#[test]
fn endrek_sahr_is_sacrificed_with_seven_thrulls() {
    let thrull = || CardDefinition::creature_token("Thrull", &[Color::Black], &["Thrull"], 1, 1);
    // A Bears spell makes two more.
    for (start, stays) in [(4, true), (5, false)] {
        let mut sc = Scenario::new()
            .battlefield(P0, &[ENDREK_SAHR_MASTER_BREEDER])
            .hand(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 2);
        for _ in 0..start {
            sc = sc.permanent(P0, thrull());
        }
        let s = sc.build();
        let s = settle_stack(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
        assert_eq!(
            s.find_on_battlefield(P0, &ENDREK_SAHR_MASTER_BREEDER)
                .is_some(),
            stays
        );
    }
}

/// Evil Eye of Urborg: non-Eye creatures you control can't attack; whenever it
/// becomes blocked by a creature, destroy that creature.
#[test]
fn evil_eye_of_urborg_stops_other_creatures_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[EVIL_EYE_OF_URBORG, GRIZZLY_BEARS])
        .build();
    let eye = bf(&s, P0, &EVIL_EYE_OF_URBORG);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(try_declare_attack(&s, P0, &[bears], P1).is_err());
    assert!(try_declare_attack(&s, P0, &[eye], P1).is_ok());
}

#[test]
fn evil_eye_of_urborg_destroys_a_creature_that_blocks_it() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[EVIL_EYE_OF_URBORG])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let eye = bf(&s, P0, &EVIL_EYE_OF_URBORG);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P0, &[eye], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, giant, eye);
    let s = settle_stack(&s);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Faceless Devourer: shadow; when it enters, exile another target creature
/// with shadow; when it leaves, return the exiled card.
#[test]
fn faceless_devourer_exiles_a_shadow_creature_until_it_leaves() {
    let s = Scenario::new()
        .hand(P0, &[FACELESS_DEVOURER, SHOCK])
        .battlefield(P1, &[ZEALOT_IL_VEC, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let zealot = bf(&s, P1, &ZEALOT_IL_VEC);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(&s, P0, &FACELESS_DEVOURER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "no shadow"
    );
    let s = settle_stack(&choose_targets(&s, P0, vec![Target::Object(zealot)]));
    assert!(s.find_on_battlefield(P1, &ZEALOT_IL_VEC).is_none());
    let d = bf(&s, P0, &FACELESS_DEVOURER);
    assert!(s.has_keyword(d, Keyword::Shadow));
    let s = settle_stack(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(d)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P1, &ZEALOT_IL_VEC).is_some(),
        "returned to its owner"
    );
}

/// Fallen Ideal: enchanted creature has flying and "Sacrifice a creature: +2/+1
/// until end of turn"; it returns to hand when put into a graveyard.
#[test]
fn fallen_ideal_grants_flying_and_a_sacrifice_pump() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .attached(P0, &FALLEN_IDEAL, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    assert!(s.has_keyword(bears, Keyword::Flying));
    let i = ability_index(&s, bears, "Sacrifice a creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bears,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(giant)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!(pt(&s, bears), (Some(4), Some(3)));
}

#[test]
fn fallen_ideal_returns_to_hand_when_the_creature_dies() {
    let s = Scenario::new()
        .hand(P0, &[SHOCK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &FALLEN_IDEAL, P0, &GRIZZLY_BEARS)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle_stack(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &FALLEN_IDEAL).is_some());
}

/// Feebleness: flash; enchanted creature gets -2/-1.
#[test]
fn feebleness_shrinks_a_creature_and_has_flash() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[FEEBLENESS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = act(&s, GameAction::pass(P1));
    let s = settle_stack(&cast(
        &s,
        P0,
        &FEEBLENESS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bears), (Some(0), Some(1)));
}

/// Gorgon Recluse: whenever it blocks or becomes blocked by a nonblack creature,
/// destroy that creature at end of combat.
#[test]
fn gorgon_recluse_destroys_nonblack_blockers_at_end_of_combat() {
    for (blocker, dies) in [(HILL_GIANT, true), (NECROSKITTER, false)] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GORGON_RECLUSE])
            .battlefield(P1, std::slice::from_ref(&blocker))
            .build();
        let g = bf(&s, P0, &GORGON_RECLUSE);
        let b = bf(&s, P1, &blocker);
        let s = attack(&s, P0, &[g], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        let s = settle_stack(&block(&s, P1, b, g));
        let s = advance_until(&s, |s| {
            s.turn.step == Step::EndOfCombat && s.priority.is_some()
        });
        let s = settle_stack(&s);
        assert_eq!(
            s.find_in_graveyard(P1, &blocker).is_some(),
            dies,
            "{blocker}"
        );
    }
}

#[test]
fn gorgon_recluse_destroys_a_nonblack_creature_it_blocks() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GORGON_RECLUSE])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let g = bf(&s, P0, &GORGON_RECLUSE);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P1, &[giant], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = settle_stack(&block(&s, P0, g, giant));
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && s.priority.is_some()
    });
    let s = settle_stack(&s);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Haunting Hymn: target player discards two cards; four if you cast it during
/// your main phase.
#[test]
fn haunting_hymn_discards_two_or_four() {
    for (outside_main, discards) in [(true, 2usize), (false, 4)] {
        let mut sc = Scenario::new()
            .hand(P0, &[HAUNTING_HYMN])
            .unknown_hand(P1, 6)
            .mana(P0, ManaType::Black, 6);
        if outside_main {
            sc = sc.active_player(P1);
        }
        let s = sc.build();
        let s = if outside_main {
            act(&s, GameAction::pass(P1))
        } else {
            s
        };
        let s = settle_stack(&cast(
            &s,
            P0,
            &HAUNTING_HYMN,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ));
        assert_eq!(s.player(P1).hand.len(), 6 - discards);
    }
}

/// Liege of the Pit: at your upkeep sacrifice another creature; if you can't,
/// it deals 7 damage to you. Morph {B}{B}{B}{B}.
#[test]
fn liege_of_the_pit_sacrifices_another_creature_or_hurts_you() {
    let s = Scenario::new()
        .battlefield(P0, &[LIEGE_OF_THE_PIT, GRIZZLY_BEARS])
        .library(P0, &[FOREST; 6])
        .library(P1, &[FOREST; 6])
        .build();
    let liege = bf(&s, P0, &LIEGE_OF_THE_PIT);
    assert!(s.has_keyword(liege, Keyword::Flying) && s.has_keyword(liege, Keyword::Trample));
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = settle_stack(&s);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).life, 20);
    let s = Scenario::new()
        .battlefield(P0, &[LIEGE_OF_THE_PIT])
        .library(P0, &[FOREST; 6])
        .library(P1, &[FOREST; 6])
        .build();
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = settle_stack(&s);
    assert_eq!(s.player(P0).life, 13, "alone: 7 damage to you");
}

#[test]
fn liege_of_the_pit_turns_face_up_for_four_black() {
    let s = Scenario::new()
        .hand(P0, &[LIEGE_OF_THE_PIT])
        .mana(P0, ManaType::Black, 7)
        .build();
    let c = s.find_in_hand(P0, &LIEGE_OF_THE_PIT).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, c)
            .payment(Payment {
                alternative: Some(AlternativeCost::Morph),
                ..Payment::from_pool()
            })
            .build(),
    );
    let s = resolve_top(&s);
    let id = *s.battlefield.last().unwrap();
    assert!(s.object(id).unwrap().face_down);
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id)
            .payment(Payment {
                alternative: Some(AlternativeCost::Morph),
                ..Payment::from_pool()
            })
            .build(),
    );
    assert!(!s.object(id).unwrap().face_down);
    assert_eq!(pt(&s, id), (Some(7), Some(7)));
}

/// Lim-Dûl the Necromancer: whenever an opponent's creature dies, you may pay
/// {1}{B} to return it under your control as a Zombie in addition; {1}{B}:
/// regenerate target Zombie.
#[test]
fn lim_dul_returns_an_opponents_dead_creature_as_a_zombie() {
    for pay_it in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[SHOCK])
            .battlefield(P0, &[LIM_DUL_THE_NECROMANCER])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Black, 2)
            .build();
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let s = cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        );
        let mut s = resolve_top(&s);
        s = resolve_top(&s);
        if s.pending.is_some() {
            s = pay(&s, P0, pay_it.then(Payment::from_pool));
        }
        let s = settle_stack(&s);
        let back = s.find_on_battlefield(P0, &GRIZZLY_BEARS);
        assert_eq!(back.is_some(), pay_it);
        if let Some(b) = back {
            let c = s.characteristics(b).unwrap();
            assert!(c.has_subtype("Zombie") && c.has_subtype("Bear"));
        }
    }
}

#[test]
fn lim_dul_regenerates_a_zombie() {
    let s = Scenario::new()
        .hand(P1, &[SHOCK])
        .battlefield(P0, &[LIM_DUL_THE_NECROMANCER, CORPULENT_CORPSE])
        .mana(P0, ManaType::Black, 2)
        .mana(P1, ManaType::Red, 3)
        .active_player(P1)
        .build();
    let lim = bf(&s, P0, &LIM_DUL_THE_NECROMANCER);
    let corpse = bf(&s, P0, &CORPULENT_CORPSE);
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, lim, "Regenerate target Zombie");
    assert!(
        activate(
            &s,
            P0,
            lim,
            i,
            vec![Target::Object(lim)],
            Payment::from_pool()
        )
        .is_err(),
        "Lim-Dul isn't a Zombie"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            lim,
            i,
            vec![Target::Object(corpse)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = settle_stack(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(corpse)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &CORPULENT_CORPSE).is_some());
}

/// Living End: suspend 3; each player exiles their graveyard's creature cards,
/// sacrifices all creatures, then puts the exiled cards onto the battlefield.
#[test]
fn living_end_swaps_graveyard_creatures_for_battlefield_creatures() {
    let s = Scenario::new()
        .hand(P0, &[LIVING_END])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[WALKING_CORPSE])
        .graveyard(P0, &[HILL_GIANT])
        .graveyard(P1, &[AIR_ELEMENTAL, SHOCK])
        .library(P0, &[FOREST; 12])
        .library(P1, &[FOREST; 12])
        .mana(P0, ManaType::Black, 4)
        .build();
    let card = s.find_in_hand(P0, &LIVING_END).unwrap();
    assert!(cast_from(&s, P0, card, vec![], Payment::default()).is_err());
    let mut s = act(
        &s,
        GameAction::suspend(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    for left in (0..3).rev() {
        let turn = s.turn.number;
        s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.number > turn && !s.stack.is_empty()
        });
        s = resolve_top(&s);
        let c = exiled(&s, &LIVING_END);
        assert_eq!(s.object(c).unwrap().counter(&CounterKind::time()), left);
    }
    let s = resolve_top(&s);
    let c = exiled(&s, &LIVING_END);
    let s = settle_stack(&cast_from(&s, P0, c, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(
        s.find_on_battlefield(P1, &AIR_ELEMENTAL).is_some(),
        "under its owner's control"
    );
    assert!(
        s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some(),
        "sacrificed"
    );
    assert!(s.find_in_graveyard(P1, &WALKING_CORPSE).is_some());
    assert!(
        s.find_in_graveyard(P1, &SHOCK).is_some(),
        "noncreature cards stay"
    );
}

/// Mana Skimmer: flying; whenever it deals damage to a player, tap target land
/// that player controls; it doesn't untap during its controller's next untap
/// step.
#[test]
fn mana_skimmer_taps_a_land_that_stays_tapped_through_the_next_untap() {
    let s = Scenario::new()
        .battlefield(P0, &[MANA_SKIMMER])
        .battlefield(P1, &[FOREST, ISLAND])
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let skimmer = bf(&s, P0, &MANA_SKIMMER);
    let forest = bf(&s, P1, &FOREST);
    let island = bf(&s, P1, &ISLAND);
    assert!(s.has_keyword(skimmer, Keyword::Flying));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[skimmer], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = choose_targets(&s, P0, vec![Target::Object(forest)]);
    let s = settle_stack(&s);
    assert!(s.object(forest).unwrap().tapped);
    assert!(!s.object(island).unwrap().tapped);
    // P1's next untap step: the Forest stays tapped.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(s.object(forest).unwrap().tapped);
    // The untap step after that untaps it.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.number >= 4 && s.turn.step == Step::Upkeep
    });
    assert!(!s.object(forest).unwrap().tapped);
}

#[test]
fn lim_dul_brings_in_a_zombie() {
    // Rule 611.2e: "it's a Zombie" applies as it enters, so Wayward Servant
    // sees a Zombie enter.
    let s = Scenario::new()
        .hand(P0, &[SHOCK])
        .battlefield(P0, &[LIM_DUL_THE_NECROMANCER, WAYWARD_SERVANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    let s = cast(&s, P0, &SHOCK, vec![bears], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    let s = resolve_stack(&pay(&s, P0, Some(Payment::from_pool())));
    bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(s.player(P1).life, 19);
}
