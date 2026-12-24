//! Behaviour tests for the red Time Spiral (TSP) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Rift Bolt: "Rift Bolt deals 3 damage to any target. Suspend 1—{R}".
/// Rulings: suspending it is a special action any time it could be cast
/// (sorcery timing here) and doesn't use the stack; its target is chosen
/// when it's finally cast, at its owner's next upkeep, without paying its
/// mana cost.
#[test]
fn rift_bolt_is_suspended_for_r_and_cast_free_next_upkeep() {
    let s = Scenario::new()
        .hand(P0, &[RIFT_BOLT])
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bolt = s.find_in_hand(P0, &RIFT_BOLT).unwrap();
    let info = queries::cast_info(&s, bolt, false).unwrap();
    assert_eq!(info.suspend.as_deref(), Some("{R}"));
    let s = act(
        &s,
        GameAction::suspend(P0, bolt)
            .payment(Payment::from_pool())
            .build(),
    );
    assert!(s.stack.is_empty(), "no stack");
    let bolt = exiled(&s, &RIFT_BOLT);
    assert_eq!(s.object(bolt).unwrap().counter(&CounterKind::time()), 1);
    // P0's next upkeep: the counter comes off, then the cast is offered.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 1 && !s.stack.is_empty()
    });
    let s = resolve_top(&resolve_top(&s));
    let bolt = exiled(&s, &RIFT_BOLT);
    let s = resolve_top(&cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap());
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P0, &RIFT_BOLT).is_some());
}

/// Rift Bolt: a sorcery is suspended only when it could be cast: not with
/// a spell on the stack.
#[test]
fn rift_bolt_is_suspended_only_at_sorcery_timing() {
    let s = Scenario::new()
        .hand(P0, &[RIFT_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let rift = s.find_in_hand(P0, &RIFT_BOLT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::suspend(P0, rift)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Aetherflame Wall: "This creature can block creatures with shadow as
/// though they didn't have shadow" (rule 702.28b); a creature without that
/// ability can't (Stronghold Rats has shadow). "{R}: +1/+0".
#[test]
fn aetherflame_wall_blocks_a_creature_with_shadow() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[STRONGHOLD_RATS])
        .battlefield(P1, &[AETHERFLAME_WALL, GRIZZLY_BEARS])
        .build();
    let rats = s.find_on_battlefield(P0, &STRONGHOLD_RATS).unwrap();
    let wall = s.find_on_battlefield(P1, &AETHERFLAME_WALL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = to_declare_blockers(&attack(&s, P0, &[rats], P1));
    assert!(try_declare_blocks(&s, P1, &[(bears, rats)]).is_err());
    let s = try_declare_blocks(&s, P1, &[(wall, rats)]).unwrap();
    assert_eq!(s.object(wall).unwrap().blocking, vec![rats]);
}

/// Reiterate: copies a spell (the copy keeps its target here) and, bought
/// back, returns to hand.
#[test]
fn reiterate_copies_and_returns() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, REITERATE])
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = s.stack[0].source_object();
    let mut p = Payment::from_pool();
    p.additional = vec![AdditionalCost::Buyback];
    let mut s = cast(&s, P0, &REITERATE, vec![Target::Object(bolt)], p);
    for _ in 0..10 {
        if s.stack.is_empty() && s.pending.is_none() {
            break;
        }
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            }) => choose_targets(&s, P0, vec![Target::Player(P1)]),
            _ => resolve_top(&s),
        };
    }
    assert_eq!(s.player(P1).life, 14);
    assert!(s.find_in_hand(P0, &REITERATE).is_some());
}

/// Mogg War Marshal: "Echo {1}{R}"; "When this creature enters or dies,
/// create a 1/1 red Goblin creature token." Ruling (echo): not paying
/// sacrifices it, and its dies ability makes the second Goblin.
#[test]
fn mogg_war_marshal_makes_a_goblin_entering_and_dying() {
    let s = Scenario::new()
        .hand(P0, &[MOGG_WAR_MARSHAL])
        .mana(P0, ManaType::Red, 2)
        .step(Step::PrecombatMain)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = cast(&s, P0, &MOGG_WAR_MARSHAL, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    let goblins = |s: &GameState| {
        s.battlefield
            .iter()
            .filter(|&&b| s.object(b).is_some_and(|o| o.card.name == "Goblin Token"))
            .count()
    };
    assert_eq!(goblins(&s), 1);
    let marshal = s.find_on_battlefield(P0, &MOGG_WAR_MARSHAL).unwrap();
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = pay(&resolve_top(&s), P0, None);
    assert!(s.object(marshal).is_none());
    let s = resolve_top(&s);
    assert_eq!(goblins(&s), 2);
}

/// Firemaw Kavu: "Echo {5}{R}"; "When this creature enters, it deals 2
/// damage to target creature. When this creature leaves the battlefield,
/// it deals 4 damage to target creature." Not paying the echo: the
/// leaves trigger deals 4.
#[test]
fn firemaw_kavu_burns_entering_and_leaving() {
    let s = Scenario::new()
        .hand(P0, &[FIREMAW_KAVU])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Red, 6)
        .step(Step::PrecombatMain)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(&s, P0, &FIREMAW_KAVU, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    assert!(s.object(bears).is_none());
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = pay(&resolve_top(&s), P0, None);
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = resolve_top(&s);
    assert!(s.object(giant).is_none(), "4 damage kills the 3/3");
}

/// Thick-Skinned Goblin: "You may pay {0} rather than pay the echo cost
/// for permanents you control." Mogg War Marshal's echo {1}{R} is paid
/// with {0} (no mana at all) and it stays.
#[test]
fn thick_skinned_goblin_pays_zero_for_echo() {
    let s = Scenario::new()
        .battlefield(P0, &[THICK_SKINNED_GOBLIN])
        .hand(P0, &[MOGG_WAR_MARSHAL])
        .mana(P0, ManaType::Red, 2)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = cast(&s, P0, &MOGG_WAR_MARSHAL, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    let marshal = s.find_on_battlefield(P0, &MOGG_WAR_MARSHAL).unwrap();
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCost { options, .. },
        ..
    }) = &s.pending
    else {
        panic!("echo or {{0}}: {:?}", s.pending)
    };
    assert_eq!(options.len(), 2);
    let s = option(&s, P0, 1);
    let s = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::PayCost { .. },
            ..
        }) => pay(&s, P0, Some(Payment::from_pool())),
        _ => s,
    };
    assert!(s.object(marshal).is_some_and(|o| o.is_on_battlefield()));
}

/// Thick-Skinned Goblin: "{R}: This creature gains protection from red
/// until end of turn": a red Lightning Bolt can't target it.
#[test]
fn thick_skinned_goblin_gains_protection_from_red() {
    let s = Scenario::new()
        .battlefield(P0, &[THICK_SKINNED_GOBLIN])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let goblin = s.find_on_battlefield(P0, &THICK_SKINNED_GOBLIN).unwrap();
    let idx = ability_index(&s, goblin, "{R}:");
    let s = resolve_top(&activate(&s, P0, goblin, idx, vec![], Payment::from_pool()).unwrap());
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let s = Scenario::new().mana(P1, ManaType::Red, 1).add_to(&s);
    assert!(
        apply(
            &s,
            GameAction::cast(P1, bolt)
                .targets(vec![Target::Object(goblin)])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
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

fn libraries() -> Scenario {
    Scenario::new()
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
}

/// Barbed Shocker: trample, haste; "Whenever this creature deals damage to a
/// player, that player discards all the cards in their hand, then draws that
/// many cards." The number drawn is the number discarded, not the damage.
#[test]
fn barbed_shocker_makes_the_damaged_player_discard_and_draw_that_many() {
    let s = Scenario::new()
        .battlefield(P0, &[BARBED_SHOCKER])
        .hand(P1, &[FOREST, ISLAND, SWAMP])
        .library(
            P1,
            &[GRIZZLY_BEARS, HILL_GIANT, STRONGHOLD_RATS, FOREST, FOREST],
        )
        .unknown_library(P0, 5)
        .build();
    let shocker = bf(&s, P0, &BARBED_SHOCKER);
    let s = hit_unblocked(&s, shocker);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P1).graveyard.len(), 3, "all three discarded");
    assert_eq!(s.player(P1).hand.len(), 3, "and three drawn");
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_hand(P1, &FOREST).is_none());
    // An empty hand draws nothing.
    let s = Scenario::new()
        .battlefield(P0, &[BARBED_SHOCKER])
        .library(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .unknown_library(P0, 5)
        .build();
    let shocker = bf(&s, P0, &BARBED_SHOCKER);
    let s = settle(&hit_unblocked(&s, shocker));
    assert!(s.player(P1).hand.is_empty());
    assert_eq!(s.player(P1).library.len(), 2);
    // Damage to a blocker isn't damage to a player.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BARBED_SHOCKER])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, &[FOREST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let shocker = bf(&s, P0, &BARBED_SHOCKER);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = to_declare_blockers(&attack(&s, P0, &[shocker], P1));
    let s = block(&s, P1, giant, shocker);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(s.find_in_hand(P1, &FOREST).is_some());
    assert_eq!(s.player(P1).life, 20);
    // Haste: it attacks the turn it's cast.
    let s = libraries()
        .hand(P0, &[BARBED_SHOCKER])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = settle(&cast(&s, P0, &BARBED_SHOCKER, vec![], Payment::from_pool()));
    let shocker = bf(&s, P0, &BARBED_SHOCKER);
    let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[shocker], P1));
    assert!(s.object(shocker).unwrap().attacking.is_some());
}

/// Basalt Gargoyle: flying; echo {2}{R}; "{R}: This creature gets +0/+1 until
/// end of turn."
#[test]
fn basalt_gargoyle_has_echo_and_a_toughness_pump() {
    let build = || {
        libraries()
            .hand(P0, &[BASALT_GARGOYLE])
            .mana(P0, ManaType::Red, 3)
            .step(Step::PrecombatMain)
            .build()
    };
    let to_echo = || {
        let s = settle(&cast(
            &build(),
            P0,
            &BASALT_GARGOYLE,
            vec![],
            Payment::from_pool(),
        ));
        let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
        resolve_top(&s)
    };
    let s = to_echo();
    let g = bf(&s, P0, &BASALT_GARGOYLE);
    assert!(s.has_keyword(g, Keyword::Flying));
    let s = Scenario::new().mana(P0, ManaType::Red, 3).add_to(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &BASALT_GARGOYLE).is_some());
    // Not paying sacrifices it.
    let s = pay(&to_echo(), P0, None);
    assert!(s.find_in_graveyard(P0, &BASALT_GARGOYLE).is_some());
    // The pump.
    let s = Scenario::new()
        .battlefield(P0, &[BASALT_GARGOYLE])
        .mana(P0, ManaType::Red, 2)
        .build();
    let g = bf(&s, P0, &BASALT_GARGOYLE);
    let i = ability_index(&s, g, "+0/+1");
    let s = resolve_top(&activate(&s, P0, g, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&activate(&s, P0, g, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(g), s.toughness(g)), (Some(3), Some(4)));
}

/// Blazing Blade Askari: flanking; "{2}: This creature becomes colorless until
/// end of turn."
#[test]
fn blazing_blade_askari_flanks_and_becomes_colorless() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BLAZING_BLADE_ASKARI])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let a = bf(&s, P0, &BLAZING_BLADE_ASKARI);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_blockers(&attack(&s, P0, &[a], P1));
    let s = settle(&block(&s, P1, bears, a));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(1), Some(1)));
    // Colorless until end of turn.
    let s = libraries()
        .battlefield(P0, &[BLAZING_BLADE_ASKARI])
        .mana(P0, ManaType::Red, 2)
        .step(Step::PrecombatMain)
        .build();
    let a = bf(&s, P0, &BLAZING_BLADE_ASKARI);
    assert_eq!(s.characteristics(a).unwrap().colors, vec![Color::Red]);
    let i = ability_index(&s, a, "becomes colorless");
    let s = resolve_top(&activate(&s, P0, a, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.characteristics(a).unwrap().colors.is_empty());
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(s.characteristics(a).unwrap().colors, vec![Color::Red]);
}

/// Bogardan Rager: flash; "When this creature enters, target creature gets
/// +4/+0 until end of turn."
#[test]
fn bogardan_rager_has_flash_and_pumps_a_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[BOGARDAN_RAGER, HILL_GIANT])
        .mana(P0, ManaType::Red, 12)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = act(&s, GameAction::pass(P1));
    assert!(
        try_cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()).is_err(),
        "no flash on the opponent's turn"
    );
    let s = resolve_top(&cast(&s, P0, &BOGARDAN_RAGER, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = settle(&s);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(6), Some(2)));
    let rager = bf(&s, P0, &BOGARDAN_RAGER);
    assert_eq!((s.power(rager), s.toughness(rager)), (Some(3), Some(4)));
}

// ----- Time Spiral red: Bonesplitter Sliver to Two-Headed Sliver -----

fn goblins(s: &GameState, p: PlayerId) -> usize {
    s.battlefield
        .iter()
        .filter(|&&b| {
            s.object(b)
                .is_some_and(|o| o.card.name == "Goblin Token" && o.controller == p)
        })
        .count()
}

/// Bonesplitter Sliver: "All Sliver creatures get +2/+0": its own, the
/// opponent's, and not a non-Sliver. Ruling: if it is no longer a Sliver it
/// stops affecting itself (here: it affects nothing once it's gone).
#[test]
fn bonesplitter_sliver_pumps_every_sliver() {
    let s = Scenario::new()
        .battlefield(P0, &[BONESPLITTER_SLIVER, GRIZZLY_BEARS])
        .battlefield(P1, &[TWO_HEADED_SLIVER])
        .build();
    let me = bf(&s, P0, &BONESPLITTER_SLIVER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let theirs = bf(&s, P1, &TWO_HEADED_SLIVER);
    assert_eq!((s.power(me), s.toughness(me)), (Some(4), Some(2)));
    assert_eq!((s.power(theirs), s.toughness(theirs)), (Some(3), Some(1)));
    assert_eq!(s.power(bears), Some(2));
}

/// Fury Sliver: "All Sliver creatures have double strike": the
/// opponent's Sliver too, but not a Grizzly Bears.
#[test]
fn fury_sliver_gives_every_sliver_double_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[FURY_SLIVER, GRIZZLY_BEARS])
        .battlefield(P1, &[TWO_HEADED_SLIVER])
        .build();
    assert!(s.has_keyword(bf(&s, P0, &FURY_SLIVER), Keyword::DoubleStrike));
    assert!(s.has_keyword(bf(&s, P1, &TWO_HEADED_SLIVER), Keyword::DoubleStrike));
    assert!(!s.has_keyword(bf(&s, P0, &GRIZZLY_BEARS), Keyword::DoubleStrike));
}

/// Two-Headed Sliver: "All Sliver creatures have menace": a lone blocker
/// can't block an opposing Sliver (702.110b), two can.
#[test]
fn two_headed_sliver_gives_every_sliver_menace() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FURY_SLIVER, TWO_HEADED_SLIVER])
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .build();
    let fury = bf(&s, P0, &FURY_SLIVER);
    assert!(s.has_keyword(fury, Keyword::Menace));
    let bears = s.find_all_on_battlefield(P1, &GRIZZLY_BEARS);
    let s = to_declare_blockers(&attack(&s, P0, &[fury], P1));
    assert!(try_declare_blocks(&s, P1, &[(bears[0], fury)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(bears[0], fury), (bears[1], fury)]).is_ok());
}

/// Sedge Sliver: "All Sliver creatures have 'This creature gets +1/+1 as
/// long as you control a Swamp'" (each Sliver's controller counts), and
/// "All Slivers have '{B}: Regenerate this permanent.'"
#[test]
fn sedge_sliver_gives_swamp_bonus_to_the_swamps_controllers_slivers() {
    let s = Scenario::new()
        .battlefield(P0, &[SEDGE_SLIVER, TWO_HEADED_SLIVER, SWAMP])
        .battlefield(P1, &[TWO_HEADED_SLIVER])
        .build();
    let mine = bf(&s, P0, &TWO_HEADED_SLIVER);
    let theirs = bf(&s, P1, &TWO_HEADED_SLIVER);
    let sedge = bf(&s, P0, &SEDGE_SLIVER);
    assert_eq!((s.power(sedge), s.toughness(sedge)), (Some(3), Some(3)));
    assert_eq!((s.power(mine), s.toughness(mine)), (Some(2), Some(2)));
    assert_eq!((s.power(theirs), s.toughness(theirs)), (Some(1), Some(1)));
}

/// Sedge Sliver: the regeneration granted to the opponent's Sliver works
/// for its controller ({B}), saving it from lethal damage.
#[test]
fn sedge_sliver_lets_an_opponents_sliver_regenerate() {
    let s = Scenario::new()
        .battlefield(P0, &[SEDGE_SLIVER])
        .battlefield(P1, &[TWO_HEADED_SLIVER])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Black, 1)
        .build();
    let theirs = bf(&s, P1, &TWO_HEADED_SLIVER);
    let i = ability_index(&s, theirs, "Regenerate this permanent");
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = activate(&s, P1, theirs, i, vec![], Payment::from_pool()).unwrap();
    let s = settle(&s);
    let theirs = bf(&s, P1, &TWO_HEADED_SLIVER);
    assert!(s.object(theirs).unwrap().tapped, "regenerated: tapped");
}

/// Coal Stoker: "When this creature enters, if you cast it from your hand,
/// add {R}{R}{R}."; it's not a mana ability (ruling: it uses the stack).
#[test]
fn coal_stoker_adds_rrr_only_when_cast_from_hand() {
    let s = Scenario::new()
        .hand(P0, &[COAL_STOKER])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = cast(&s, P0, &COAL_STOKER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "trigger on the stack");
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 0);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 3);
    // Returned from the graveyard instead (not cast): no mana.
    let s = Scenario::new()
        .hand(P0, &[DREAD_RETURN])
        .graveyard(P0, &[COAL_STOKER])
        .mana(P0, ManaType::Black, 4)
        .build();
    let stoker = s.find_in_graveyard(P0, &COAL_STOKER).unwrap();
    let s = cast(
        &s,
        P0,
        &DREAD_RETURN,
        vec![Target::Object(stoker)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &COAL_STOKER).is_some());
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// Empty the Warrens: two Goblins; storm copies it once per spell cast
/// before it (the copies aren't cast: only one prior spell here).
#[test]
fn empty_the_warrens_makes_goblins_and_storms() {
    let s = Scenario::new()
        .hand(P0, &[EMPTY_THE_WARRENS])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &EMPTY_THE_WARRENS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(goblins(&s, P0), 2);
    let s = Scenario::new()
        .hand(P0, &[SHOCK, EMPTY_THE_WARRENS])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = cast(&s, P0, &EMPTY_THE_WARRENS, vec![], Payment::from_pool());
    let s = settle(&s);
    assert_eq!(goblins(&s, P0), 4, "the spell plus one copy");
}

/// Flamecore Elemental: 5/4 with echo {2}{R}{R}: not paying sacrifices it.
#[test]
fn flamecore_elemental_has_echo() {
    let s = Scenario::new()
        .hand(P0, &[FLAMECORE_ELEMENTAL])
        .mana(P0, ManaType::Red, 4)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &FLAMECORE_ELEMENTAL,
        vec![],
        Payment::from_pool(),
    ));
    let id = bf(&s, P0, &FLAMECORE_ELEMENTAL);
    assert_eq!((s.power(id), s.toughness(id)), (Some(5), Some(4)));
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = pay(&resolve_top(&s), P0, None);
    assert!(s.object(id).is_none(), "sacrificed");
    assert!(s.find_in_graveyard(P0, &FLAMECORE_ELEMENTAL).is_some());
}

/// Tectonic Fiend: 7/7, echo {4}{R}{R}; "attacks each combat if able".
#[test]
fn tectonic_fiend_must_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TECTONIC_FIEND, GRIZZLY_BEARS])
        .build();
    let fiend = bf(&s, P0, &TECTONIC_FIEND);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[bears], P1).is_err());
    assert!(try_declare_attack(&s, P0, &[fiend, bears], P1).is_ok());
    let id = fiend;
    assert_eq!((s.power(id), s.toughness(id)), (Some(7), Some(7)));
}

/// Fortune Thief: damage that would reduce your life below 1 reduces it to
/// 1; ruling: other life loss (not damage) can still go lower.
#[test]
fn fortune_thief_keeps_you_at_one_life_from_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[FORTUNE_THIEF])
        .hand(P1, &[SHOCK, SHOCK])
        .life(P0, 2)
        .active_player(P1)
        .mana(P1, ManaType::Red, 2)
        .build();
    let s = settle(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 1, "2 damage from 2 life leaves 1");
    let s = settle(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 1, "stays at 1");
    assert!(s.player(P0).in_game(), "still in the game");
}

/// Fortune Thief: the opponent's life total isn't protected.
#[test]
fn fortune_thief_protects_only_its_controller() {
    let s = Scenario::new()
        .battlefield(P0, &[FORTUNE_THIEF])
        .hand(P0, &[SHOCK])
        .life(P1, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(!s.player(P1).in_game());
}

/// Ironclaw Buzzardiers: "This creature can't block creatures with power
/// 2 or greater": it can block a 1-power creature, not a 2-power one.
#[test]
fn ironclaw_buzzardiers_blocks_only_small_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, MOGG_WAR_MARSHAL])
        .battlefield(P1, &[IRONCLAW_BUZZARDIERS])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let marshal = bf(&s, P0, &MOGG_WAR_MARSHAL);
    let buzz = bf(&s, P1, &IRONCLAW_BUZZARDIERS);
    let s = to_declare_blockers(&attack(&s, P0, &[bears, marshal], P1));
    assert!(try_declare_blocks(&s, P1, &[(buzz, bears)]).is_err());
    let s = try_declare_blocks(&s, P1, &[(buzz, marshal)]).unwrap();
    assert_eq!(s.object(buzz).unwrap().blocking, vec![marshal]);
}

/// Ironclaw Buzzardiers: "{R}: This creature gains flying until end of turn."
#[test]
fn ironclaw_buzzardiers_gains_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[IRONCLAW_BUZZARDIERS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let buzz = bf(&s, P0, &IRONCLAW_BUZZARDIERS);
    assert!(!s.has_keyword(buzz, Keyword::Flying));
    let i = ability_index(&s, buzz, "gains flying");
    let s = resolve_top(&activate(&s, P0, buzz, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(buzz, Keyword::Flying));
}

fn discarding(cards: &[ObjectId]) -> Payment {
    Payment {
        additional: cards.iter().map(|c| AdditionalCost::Discard(*c)).collect(),
        ..Payment::from_pool()
    }
}

/// Flowstone Channeler: "{1}{R}, {T}, Discard a card: Target creature gets
/// +1/-1 and gains haste until end of turn."; the discard is required.
#[test]
fn flowstone_channeler_gives_plus_one_minus_one_and_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[FLOWSTONE_CHANNELER, GRIZZLY_BEARS])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let ch = bf(&s, P0, &FLOWSTONE_CHANNELER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, ch, "Discard a card");
    assert!(
        activate(
            &s,
            P0,
            ch,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "no discard, no ability"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            ch,
            i,
            vec![Target::Object(bears)],
            discarding(&[forest]),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(1)));
    assert!(s.has_keyword(bears, Keyword::Haste));
    assert!(s.object(ch).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// Ghitu Firebreathing: flash; "{R}: Enchanted creature gets +1/+0 until
/// end of turn."
#[test]
fn ghitu_firebreathing_has_flash_and_pumps() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[GHITU_FIREBREATHING])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast(
        &s,
        P0,
        &GHITU_FIREBREATHING,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let aura = bf(&s, P0, &GHITU_FIREBREATHING);
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bears));
}

/// Ghitu Firebreathing (ruling): returning the Aura to hand while the +1/+0
/// ability is on the stack, the creature last enchanted still gets +1/+0.
#[test]
fn ghitu_firebreathing_pump_resolves_after_it_returns_to_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[GHITU_FIREBREATHING])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &GHITU_FIREBREATHING,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let aura = bf(&s, P0, &GHITU_FIREBREATHING);
    let pump = ability_index(&s, aura, "+1/+0");
    let back = ability_index(&s, aura, "Return this Aura");
    let s = activate(&s, P0, aura, pump, vec![], Payment::from_pool()).unwrap();
    let s = activate(&s, P0, aura, back, vec![], Payment::from_pool()).unwrap();
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &GHITU_FIREBREATHING).is_some());
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(2)));
}

/// Goblin Skycutter: sacrifice it: 2 damage to target creature with flying,
/// which loses flying until end of turn. A creature without flying isn't
/// a legal target.
#[test]
fn goblin_skycutter_hits_a_flyer_and_grounds_it() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_SKYCUTTER])
        .battlefield(P1, &[AIR_ELEMENTAL, GRIZZLY_BEARS])
        .build();
    let cutter = bf(&s, P0, &GOBLIN_SKYCUTTER);
    let air = bf(&s, P1, &AIR_ELEMENTAL);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, cutter, "Sacrifice this creature");
    assert!(
        activate(
            &s,
            P0,
            cutter,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            cutter,
            i,
            vec![Target::Object(air)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(air).unwrap().damage, 2);
    assert!(!s.has_keyword(air, Keyword::Flying));
    assert!(s.find_in_graveyard(P0, &GOBLIN_SKYCUTTER).is_some());
}

/// Grapeshot: 1 damage to any target; storm copies it for each spell cast
/// before it, each copy may get a new target.
#[test]
fn grapeshot_storms() {
    let s = Scenario::new()
        .hand(P0, &[SHOCK, GRAPESHOT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18);
    let mut s = cast(
        &s,
        P0,
        &GRAPESHOT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    for _ in 0..10 {
        if s.stack.is_empty() && s.pending.is_none() {
            break;
        }
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            }) => choose_targets(&s, P0, vec![Target::Player(P0)]),
            _ => resolve_top(&s),
        };
    }
    assert_eq!(s.player(P1).life, 17, "the original");
    assert_eq!(s.player(P0).life, 19, "the copy, retargeted");
}

/// Ground Rift: "Target creature without flying can't block this turn"; a
/// creature with flying isn't a legal target.
#[test]
fn ground_rift_stops_a_ground_creature_blocking() {
    let s = Scenario::new()
        .hand(P0, &[GROUND_RIFT])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS, AIR_ELEMENTAL])
        .mana(P0, ManaType::Red, 1)
        .build();
    let air = bf(&s, P1, &AIR_ELEMENTAL);
    assert!(
        try_cast(
            &s,
            P0,
            &GROUND_RIFT,
            vec![Target::Object(air)],
            Payment::from_pool()
        )
        .is_err()
    );
    let bears = s.find_all_on_battlefield(P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = settle(&cast(
        &s,
        P0,
        &GROUND_RIFT,
        vec![Target::Object(bears[0])],
        Payment::from_pool(),
    ));
    let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[giant], P1));
    assert!(try_declare_blocks(&s, P1, &[(bears[0], giant)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(bears[1], giant)]).is_ok());
}

/// Greater Gargadon: suspend 10 for {R}; "Sacrifice an artifact, creature,
/// or land: Remove a time counter from this card. Activate only if this
/// card is suspended."
#[test]
fn greater_gargadon_is_sped_up_by_sacrifices() {
    let s = Scenario::new()
        .hand(P0, &[GREATER_GARGADON])
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST, SOL_RING, MOUNTAIN])
        .mana(P0, ManaType::Red, 1)
        .build();
    let card = s.find_in_hand(P0, &GREATER_GARGADON).unwrap();
    let i = ability_index(&s, card, "Remove a time counter");
    assert!(
        activate(&s, P0, card, i, vec![], Payment::from_pool()).is_err(),
        "not suspended (in hand)"
    );
    let s = act(
        &s,
        GameAction::suspend(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    let g = exiled(&s, &GREATER_GARGADON);
    assert_eq!(s.object(g).unwrap().counter(&CounterKind::time()), 10);
    let mut s = s;
    for (n, victim) in [GRIZZLY_BEARS, FOREST, SOL_RING].iter().enumerate() {
        let id = bf(&s, P0, victim);
        s = resolve_top(
            &activate(
                &s,
                P0,
                g,
                i,
                vec![],
                Payment {
                    additional: vec![AdditionalCost::Sacrifice(id)],
                    ..Payment::default()
                },
            )
            .unwrap(),
        );
        assert_eq!(
            s.object(exiled(&s, &GREATER_GARGADON))
                .unwrap()
                .counter(&CounterKind::time()),
            9 - n as u32
        );
    }
}

/// Ib Halfheart: whenever another Goblin you control becomes blocked,
/// sacrifice it; it deals 4 damage to each creature blocking it.
#[test]
fn ib_halfheart_sacrifices_a_blocked_goblin_to_kill_its_blockers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[IB_HALFHEART_GOBLIN_TACTICIAN, GOBLIN_SKYCUTTER])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let cutter = bf(&s, P0, &GOBLIN_SKYCUTTER);
    let giant = bf(&s, P1, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_blockers(&attack(&s, P0, &[cutter], P1));
    let s = try_declare_blocks(&s, P1, &[(giant, cutter), (bears, cutter)]).unwrap();
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &GOBLIN_SKYCUTTER).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Ib Halfheart: it doesn't trigger for Ib itself becoming blocked, nor
/// for a non-Goblin.
#[test]
fn ib_halfheart_ignores_itself_and_non_goblins() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[IB_HALFHEART_GOBLIN_TACTICIAN, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, HILL_GIANT])
        .build();
    let ib = bf(&s, P0, &IB_HALFHEART_GOBLIN_TACTICIAN);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giants = s.find_all_on_battlefield(P1, &HILL_GIANT);
    let s = to_declare_blockers(&attack(&s, P0, &[ib, bears], P1));
    let s = try_declare_blocks(&s, P1, &[(giants[0], ib), (giants[1], bears)]).unwrap();
    assert!(s.stack.is_empty(), "no trigger");
}

/// Ib Halfheart: "Sacrifice two Mountains: Create two 1/1 red Goblin
/// creature tokens."; one Mountain isn't enough.
#[test]
fn ib_halfheart_sacrifices_mountains_for_goblins() {
    let s = Scenario::new()
        .battlefield(P0, &[IB_HALFHEART_GOBLIN_TACTICIAN, MOUNTAIN, MOUNTAIN])
        .build();
    let ib = bf(&s, P0, &IB_HALFHEART_GOBLIN_TACTICIAN);
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let i = ability_index(&s, ib, "Sacrifice two Mountains");
    let pay = |ids: &[ObjectId]| Payment {
        additional: ids.iter().map(|m| AdditionalCost::Sacrifice(*m)).collect(),
        ..Payment::default()
    };
    assert!(activate(&s, P0, ib, i, vec![], pay(&mountains[..1])).is_err());
    let s = resolve_top(&activate(&s, P0, ib, i, vec![], pay(&mountains)).unwrap());
    assert_eq!(goblins(&s, P0), 2);
    assert!(s.find_all_on_battlefield(P0, &MOUNTAIN).is_empty());
}

/// Ignite Memories: target player reveals a random card from their hand and
/// takes damage equal to its mana value; an empty hand means no damage.
#[test]
fn ignite_memories_damages_for_the_revealed_cards_mana_value() {
    let s = Scenario::new()
        .hand(P0, &[IGNITE_MEMORIES])
        .hand(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &IGNITE_MEMORIES,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 16);
    let s = Scenario::new()
        .hand(P0, &[IGNITE_MEMORIES])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &IGNITE_MEMORIES,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 20);
}

/// Jaya Ballard: "{R}, {T}, Discard a card: Destroy target blue permanent."
#[test]
fn jaya_destroys_a_blue_permanent_only() {
    let s = Scenario::new()
        .battlefield(P0, &[JAYA_BALLARD_TASK_MAGE])
        .battlefield(P1, &[AIR_ELEMENTAL, GRIZZLY_BEARS])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let jaya = bf(&s, P0, &JAYA_BALLARD_TASK_MAGE);
    let air = bf(&s, P1, &AIR_ELEMENTAL);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, jaya, "Destroy target blue permanent");
    assert!(
        activate(
            &s,
            P0,
            jaya,
            i,
            vec![Target::Object(bears)],
            discarding(&[forest])
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            jaya,
            i,
            vec![Target::Object(air)],
            discarding(&[forest]),
        )
        .unwrap(),
    );
    assert!(s.object(air).is_none());
}

/// Jaya Ballard: "{1}{R}, {T}, Discard a card: 3 damage to any target. A
/// creature dealt damage this way can't be regenerated this turn."
#[test]
fn jaya_damage_stops_regeneration() {
    let s = Scenario::new()
        .battlefield(P0, &[JAYA_BALLARD_TASK_MAGE, SEDGE_SLIVER])
        .battlefield(P1, &[TWO_HEADED_SLIVER])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Red, 2)
        .mana(P1, ManaType::Black, 1)
        .build();
    let jaya = bf(&s, P0, &JAYA_BALLARD_TASK_MAGE);
    let theirs = bf(&s, P1, &TWO_HEADED_SLIVER);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, jaya, "deals 3 damage");
    let s = activate(
        &s,
        P0,
        jaya,
        i,
        vec![Target::Object(theirs)],
        discarding(&[forest]),
    )
    .unwrap();
    let s = act(&s, GameAction::pass(P0));
    let r = ability_index(&s, theirs, "Regenerate this permanent");
    let s = activate(&s, P1, theirs, r, vec![], Payment::from_pool()).unwrap();
    let s = settle(&s);
    assert!(
        s.find_on_battlefield(P1, &TWO_HEADED_SLIVER).is_none(),
        "can't regenerate"
    );
}

/// Jaya Ballard: 3 damage to a player.
#[test]
fn jaya_shocks_a_player() {
    let s = Scenario::new()
        .battlefield(P0, &[JAYA_BALLARD_TASK_MAGE])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let jaya = bf(&s, P0, &JAYA_BALLARD_TASK_MAGE);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, jaya, "deals 3 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            jaya,
            i,
            vec![Target::Player(P1)],
            discarding(&[forest]),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
}

/// Jaya Ballard: "{5}{R}{R}, {T}, Discard a card: 6 damage to each creature
/// and each player."
#[test]
fn jaya_sweeps_everything() {
    let s = Scenario::new()
        .battlefield(P0, &[JAYA_BALLARD_TASK_MAGE])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Red, 7)
        .build();
    let jaya = bf(&s, P0, &JAYA_BALLARD_TASK_MAGE);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, jaya, "6 damage");
    let s = settle(&activate(&s, P0, jaya, i, vec![], discarding(&[forest])).unwrap());
    assert_eq!(s.player(P0).life, 14);
    assert_eq!(s.player(P1).life, 14);
    assert!(s.find_in_graveyard(P0, &JAYA_BALLARD_TASK_MAGE).is_some());
    assert!(s.find_in_graveyard(P1, &AIR_ELEMENTAL).is_some());
}

/// Keldon Halberdier: first strike; suspend 4—{R}.
#[test]
fn keldon_halberdier_has_first_strike_and_suspend() {
    let s = Scenario::new()
        .hand(P0, &[KELDON_HALBERDIER])
        .battlefield(P0, &[KELDON_HALBERDIER])
        .mana(P0, ManaType::Red, 1)
        .build();
    let on_bf = bf(&s, P0, &KELDON_HALBERDIER);
    assert!(s.has_keyword(on_bf, Keyword::FirstStrike));
    let card = s.find_in_hand(P0, &KELDON_HALBERDIER).unwrap();
    assert_eq!(
        queries::cast_info(&s, card, false)
            .unwrap()
            .suspend
            .as_deref(),
        Some("{R}")
    );
    let s = act(
        &s,
        GameAction::suspend(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    let id = exiled(&s, &KELDON_HALBERDIER);
    assert_eq!(s.object(id).unwrap().counter(&CounterKind::time()), 4);
}

/// Magus of the Scroll: naming the card it reveals at random from your hand
/// deals 2 damage; naming another card doesn't.
#[test]
fn magus_of_the_scroll_hits_only_when_the_name_matches() {
    let run = |named: &str| {
        let s = Scenario::new()
            .battlefield(P0, &[MAGUS_OF_THE_SCROLL])
            .hand(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Red, 3)
            .build();
        let magus = bf(&s, P0, &MAGUS_OF_THE_SCROLL);
        let i = ability_index(&s, magus, "Choose a card name");
        let s = activate(
            &s,
            P0,
            magus,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap();
        let s = resolve_top(&s);
        let s = name(&s, P0, named);
        settle(&s)
    };
    assert_eq!(run("Grizzly Bears").player(P1).life, 18);
    assert_eq!(run("Hill Giant").player(P1).life, 20);
}

/// Norin the Wary: when a player casts a spell, exile Norin; it returns at
/// the beginning of the next end step.
#[test]
fn norin_the_wary_hides_when_a_spell_is_cast() {
    let s = Scenario::new()
        .battlefield(P0, &[NORIN_THE_WARY])
        .hand(P1, &[SHOCK])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &NORIN_THE_WARY).is_none());
    exiled(&s, &NORIN_THE_WARY);
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &NORIN_THE_WARY).is_some());
}

/// Norin the Wary (ruling): it's exiled if it attacks, and a creature
/// attacking (any player's) also exiles it.
#[test]
fn norin_the_wary_hides_when_a_creature_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[NORIN_THE_WARY, GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&attack(&s, P0, &[bears], P1));
    assert!(s.find_on_battlefield(P0, &NORIN_THE_WARY).is_none());
    exiled(&s, &NORIN_THE_WARY);
}

/// Orcish Cannonade: 2 damage to any target and 3 damage to you, then
/// draw a card.
#[test]
fn orcish_cannonade_hurts_both_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[ORCISH_CANNONADE])
        .mana(P0, ManaType::Red, 3)
        .library(P0, &[FOREST; 3])
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &ORCISH_CANNONADE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 17);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Orcish Cannonade (ruling): an illegal target means it doesn't resolve:
/// no card, and no 3 damage to you.
#[test]
fn orcish_cannonade_fizzles_without_damage_or_draw() {
    let s = Scenario::new()
        .hand(P0, &[ORCISH_CANNONADE])
        .hand(P1, &[SHOCK])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .mana(P1, ManaType::Red, 1)
        .library(P0, &[FOREST; 3])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &ORCISH_CANNONADE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 20);
    assert!(s.player(P0).hand.is_empty());
}

/// Pardic Dragon: "{R}: +1/+0"; suspend 2—{R}{R}; whenever an opponent
/// casts a spell, if it's suspended, that player may put a time counter on
/// it; your own spells don't.
#[test]
fn pardic_dragon_lets_an_opponent_add_time_counters() {
    let run = |accept: bool| {
        let s = Scenario::new()
            .hand(P0, &[PARDIC_DRAGON, SHOCK])
            .hand(P1, &[SHOCK])
            .mana(P0, ManaType::Red, 3)
            .mana(P1, ManaType::Red, 1)
            .build();
        let card = s.find_in_hand(P0, &PARDIC_DRAGON).unwrap();
        let s = act(
            &s,
            GameAction::suspend(P0, card)
                .payment(Payment::from_pool())
                .build(),
        );
        let dragon = exiled(&s, &PARDIC_DRAGON);
        assert_eq!(s.object(dragon).unwrap().counter(&CounterKind::time()), 2);
        // Your own spell: no trigger.
        let s = cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        assert_eq!(s.stack.len(), 1);
        let s = act(&s, GameAction::pass(P0));
        // The opponent's spell: they decide whether to add a counter.
        let s = cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::Optional { .. },
            ..
        }) = &s.pending
        else {
            panic!("expected the opponent's choice: {:?}", s.pending)
        };
        assert_eq!(*player, P1);
        let s = settle(&option(&s, P1, usize::from(accept)));
        let dragon = exiled(&s, &PARDIC_DRAGON);
        s.object(dragon).unwrap().counter(&CounterKind::time())
    };
    assert_eq!(run(true), 3);
    assert_eq!(run(false), 2);
}

/// Pardic Dragon: flying and "{R}: This creature gets +1/+0 until end of
/// turn."
#[test]
fn pardic_dragon_flies_and_firebreathes() {
    let s = Scenario::new()
        .battlefield(P0, &[PARDIC_DRAGON])
        .mana(P0, ManaType::Red, 2)
        .build();
    let d = bf(&s, P0, &PARDIC_DRAGON);
    assert!(s.has_keyword(d, Keyword::Flying));
    let i = ability_index(&s, d, "+1/+0");
    let s = resolve_top(&activate(&s, P0, d, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&activate(&s, P0, d, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(d), s.toughness(d)), (Some(6), Some(4)));
}

/// Plunder: destroy target artifact or land (a creature isn't legal);
/// suspend 4—{1}{R}.
#[test]
fn plunder_destroys_an_artifact_or_land() {
    let s = Scenario::new()
        .hand(P0, &[PLUNDER])
        .battlefield(P1, &[FOREST, SOL_RING, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 10)
        .build();
    let forest = bf(&s, P1, &FOREST);
    let ring = bf(&s, P1, &SOL_RING);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &PLUNDER,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s1 = settle(&cast(
        &s,
        P0,
        &PLUNDER,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert!(s1.object(forest).is_none());
    let s2 = settle(&cast(
        &s,
        P0,
        &PLUNDER,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    assert!(s2.object(ring).is_none());
    let card = s.find_in_hand(P0, &PLUNDER).unwrap();
    assert_eq!(
        queries::cast_info(&s, card, false)
            .unwrap()
            .suspend
            .as_deref(),
        Some("{1}{R}")
    );
}

/// Subterranean Shambler: echo {3}{R}; when it enters or leaves the
/// battlefield it deals 1 damage to each creature without flying.
#[test]
fn subterranean_shambler_pings_ground_creatures_entering_and_leaving() {
    let s = Scenario::new()
        .hand(P0, &[SUBTERRANEAN_SHAMBLER, SHOCK])
        .battlefield(P1, &[GRIZZLY_BEARS, AIR_ELEMENTAL])
        .mana(P0, ManaType::Red, 5)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let air = bf(&s, P1, &AIR_ELEMENTAL);
    let s = settle(&cast(
        &s,
        P0,
        &SUBTERRANEAN_SHAMBLER,
        vec![],
        Payment::from_pool(),
    ));
    let shambler = bf(&s, P0, &SUBTERRANEAN_SHAMBLER);
    assert_eq!(s.object(bears).unwrap().damage, 1);
    assert_eq!(s.object(air).unwrap().damage, 0, "flying");
    assert_eq!(s.object(shambler).unwrap().damage, 1, "itself too");
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(shambler)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &SUBTERRANEAN_SHAMBLER).is_some());
    assert!(s.object(bears).is_none(), "second ping killed the 2/2");
}

/// Sudden Shock: split second; 2 damage to any target.
#[test]
fn sudden_shock_has_split_second() {
    let s = Scenario::new()
        .hand(P0, &[SUDDEN_SHOCK])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Red, 2)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &SUDDEN_SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 18);
}

/// Sulfurous Blast: 3 damage to each creature and each player when cast
/// during your main phase.
#[test]
fn sulfurous_blast_deals_three_in_your_main_phase() {
    let s = Scenario::new()
        .hand(P0, &[SULFUROUS_BLAST])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &SULFUROUS_BLAST,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 17);
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Sulfurous Blast: only 2 damage when cast any other time (here, in the
/// opponent's main phase).
#[test]
fn sulfurous_blast_deals_two_outside_your_main_phase() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[SULFUROUS_BLAST])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast(
        &s,
        P0,
        &SULFUROUS_BLAST,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P1).life, 18);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert_eq!(s.object(giant).unwrap().damage, 2);
}

// ----- Time Spiral red: Undying Rage to Word of Seizing -----

/// Undying Rage: enchanted creature gets +2/+2 and can't block (other
/// creatures still can).
#[test]
fn undying_rage_pumps_and_stops_blocking() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .attached(P0, &UNDYING_RAGE, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bears = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let enchanted = bears
        .iter()
        .copied()
        .find(|b| s.power(*b) == Some(4))
        .expect("one bear is 4/4");
    assert_eq!(s.toughness(enchanted), Some(4));
    let plain = bears.iter().copied().find(|b| *b != enchanted).unwrap();
    let s = to_declare_blockers(&attack(&s, P1, &[giant], P0));
    assert!(try_declare_blocks(&s, P0, &[(enchanted, giant)]).is_err());
    assert!(try_declare_blocks(&s, P0, &[(plain, giant)]).is_ok());
}

/// Undying Rage: when it's put into a graveyard from the battlefield (the
/// enchanted creature died), it returns to its owner's hand.
#[test]
fn undying_rage_returns_to_hand_when_the_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &UNDYING_RAGE, P0, &GRIZZLY_BEARS)
        .hand(P0, &[SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.object(bears).is_some(), "4/4 survives one Shock");
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.object(bears).is_none());
    assert!(s.find_in_hand(P0, &UNDYING_RAGE).is_some());
    assert!(s.find_in_graveyard(P0, &UNDYING_RAGE).is_none());
}

/// Undying Rage (ruling): if its target is illegal on resolution it goes to
/// the graveyard from the stack, so it doesn't return.
#[test]
fn undying_rage_fizzling_stays_in_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[UNDYING_RAGE])
        .hand(P1, &[SHOCK])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &UNDYING_RAGE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &UNDYING_RAGE).is_some());
    assert!(s.find_in_hand(P0, &UNDYING_RAGE).is_none());
}

/// Viashino Bladescout: flash; "When this creature enters, target creature
/// gains first strike until end of turn."
#[test]
fn viashino_bladescout_has_flash_and_grants_first_strike() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[VIASHINO_BLADESCOUT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &VIASHINO_BLADESCOUT,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = settle(&s);
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
    let scout = bf(&s, P0, &VIASHINO_BLADESCOUT);
    assert!(!s.has_keyword(scout, Keyword::FirstStrike));
}

/// Volcanic Awakening: destroy target land; storm copies it for each spell
/// cast before it, each copy with a new target.
#[test]
fn volcanic_awakening_destroys_lands_and_storms() {
    let s = Scenario::new()
        .hand(P0, &[VOLCANIC_AWAKENING, SHOCK])
        .battlefield(P1, &[FOREST, ISLAND])
        .mana(P0, ManaType::Red, 7)
        .build();
    let forest = bf(&s, P1, &FOREST);
    let island = bf(&s, P1, &ISLAND);
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let mut s = cast(
        &s,
        P0,
        &VOLCANIC_AWAKENING,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    );
    for _ in 0..10 {
        if s.stack.is_empty() && s.pending.is_none() {
            break;
        }
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            }) => choose_targets(&s, P0, vec![Target::Object(island)]),
            _ => resolve_top(&s),
        };
    }
    assert!(s.object(forest).is_none());
    assert!(s.object(island).is_none(), "the copy, retargeted");
}

/// Wheel of Fate: no mana cost (so it can't be cast from hand normally);
/// suspend 4—{1}{R}.
#[test]
fn wheel_of_fate_is_suspended_not_cast() {
    let s = Scenario::new()
        .hand(P0, &[WHEEL_OF_FATE])
        .mana(P0, ManaType::Red, 8)
        .build();
    assert!(try_cast(&s, P0, &WHEEL_OF_FATE, vec![], Payment::from_pool()).is_err());
    let card = s.find_in_hand(P0, &WHEEL_OF_FATE).unwrap();
    assert_eq!(
        queries::cast_info(&s, card, false)
            .unwrap()
            .suspend
            .as_deref(),
        Some("{1}{R}")
    );
    let s = act(
        &s,
        GameAction::suspend(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    let id = exiled(&s, &WHEEL_OF_FATE);
    assert_eq!(s.object(id).unwrap().counter(&CounterKind::time()), 4);
}

/// Wheel of Fate: each player discards their hand, then draws seven cards.
#[test]
fn wheel_of_fate_refills_every_hand() {
    let s = Scenario::new()
        .hand(P0, &[WHEEL_OF_FATE, GRIZZLY_BEARS])
        .hand(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 2)
        .unknown_library(P0, 30)
        .unknown_library(P1, 30)
        .build();
    let card = s.find_in_hand(P0, &WHEEL_OF_FATE).unwrap();
    let mut s = act(
        &s,
        GameAction::suspend(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    // Four of P0's upkeeps remove the four time counters.
    let mut turn = s.turn.number;
    for _ in 0..4 {
        s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.number > turn && !s.stack.is_empty()
        });
        turn = s.turn.number;
        s = resolve_top(&s);
    }
    s = resolve_top(&s);
    let wheel = exiled(&s, &WHEEL_OF_FATE);
    let s = settle(&cast_from(&s, P0, wheel, vec![], free()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 7);
    assert_eq!(s.player(P1).hand.len(), 7);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Word of Seizing: split second; untap target permanent, gain control of
/// it until end of turn, and it gains haste.
#[test]
fn word_of_seizing_steals_a_permanent_with_split_second() {
    let s = Scenario::new()
        .hand(P0, &[WORD_OF_SEIZING])
        .hand(P1, &[SHOCK])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 5)
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &WORD_OF_SEIZING,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err(),
        "split second"
    );
    let s = settle(&s);
    let stolen = s.find_on_battlefield(P0, &GRIZZLY_BEARS).expect("mine now");
    assert!(!s.object(stolen).unwrap().tapped);
    assert!(s.has_keyword(stolen, Keyword::Haste));
}

// ----- Conflagrate -----

/// Conflagrate from hand: X damage divided among any number of targets,
/// the division announced as it's cast (ruling: each target gets at least
/// 1); {X}{X}{R} pays X twice.
#[test]
fn conflagrate_divides_x_damage_among_any_number_of_targets() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[CONFLAGRATE])
        .mana(P0, ManaType::Red, 7)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_stack(&cast_x(
        &s,
        P0,
        &CONFLAGRATE,
        vec![
            Target::Object(bears),
            Target::Object(bears),
            Target::Player(P1),
        ],
        3,
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P1).life, 19);
    assert!(s.player(P0).mana_pool.is_empty(), "{{3}}{{3}}{{R}} paid");
}

/// Flashback—{R}{R}, Discard X cards: X is announced for the discard
/// (rules 107.3a, 702.34a), exactly X cards are discarded, the damage is X,
/// and the card is exiled (ruling).
#[test]
fn conflagrate_flashback_discards_x_cards_for_x_damage() {
    let s = Scenario::new()
        .graveyard(P0, &[CONFLAGRATE])
        .hand(P0, &[ISLAND, FOREST, PLAINS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let card = s.find_in_graveyard(P0, &CONFLAGRATE).unwrap();
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let cast = |discards: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Player(P1), Target::Player(P1)])
                .x(2)
                .payment(Payment {
                    alternative: Some(AlternativeCost::Flashback),
                    additional: discards.into_iter().map(AdditionalCost::Discard).collect(),
                    ..Payment::from_pool()
                })
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast(vec![island]).is_err(), "X is 2: two cards");
    let s = resolve_stack(&cast(vec![island, forest]).unwrap());
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_graveyard(P0, &CONFLAGRATE).is_none(), "exiled");
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
}

/// Ruling: if X is 0, Conflagrate has no targets and deals no damage; cast
/// with flashback, nothing is discarded.
#[test]
fn conflagrate_with_x_zero_has_no_targets() {
    let s = Scenario::new()
        .graveyard(P0, &[CONFLAGRATE])
        .hand(P0, &[ISLAND])
        .mana(P0, ManaType::Red, 2)
        .build();
    let card = s.find_in_graveyard(P0, &CONFLAGRATE).unwrap();
    let s = resolve_stack(&act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment {
                alternative: Some(AlternativeCost::Flashback),
                ..Payment::from_pool()
            })
            .build(),
    ));
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.player(P0).hand.len(), 1);
}
