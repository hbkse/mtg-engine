//! Behaviour tests for the white Time Spiral "Timeshifted" (TSB) cards: each
//! test casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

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

/// Akroma, Angel of Wrath: flying, first strike, vigilance, trample, haste,
/// protection from black and from red.
#[test]
fn akroma_has_every_keyword_and_protection() {
    let s = Scenario::new()
        .battlefield(P0, &[AKROMA_ANGEL_OF_WRATH])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let akroma = bf(&s, P0, &AKROMA_ANGEL_OF_WRATH);
    for k in [
        Keyword::Flying,
        Keyword::FirstStrike,
        Keyword::Vigilance,
        Keyword::Trample,
        Keyword::Haste,
    ] {
        assert!(s.has_keyword(akroma, k), "{k:?}");
    }
    assert_eq!((s.power(akroma), s.toughness(akroma)), (Some(6), Some(6)));
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[AKROMA_ANGEL_OF_WRATH])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let akroma = bf(&s, P0, &AKROMA_ANGEL_OF_WRATH);
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Object(akroma)],
            Payment::from_pool()
        )
        .is_err(),
        "protection from red"
    );
}

/// Auratog: "Sacrifice an enchantment: +2/+2 until end of turn."
#[test]
fn auratog_sacrifices_an_enchantment_for_a_pump() {
    let s = Scenario::new()
        .battlefield(P0, &[AURATOG, SACRED_MESA])
        .build();
    let atog = bf(&s, P0, &AURATOG);
    let mesa = bf(&s, P0, &SACRED_MESA);
    let i = ability_index(&s, atog, "Sacrifice an enchantment");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            atog,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(mesa)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!((s.power(atog), s.toughness(atog)), (Some(3), Some(4)));
    assert!(s.find_in_graveyard(P0, &SACRED_MESA).is_some());
    assert!(
        activate(&s, P0, atog, i, vec![], Payment::default()).is_err(),
        "nothing left to sacrifice"
    );
}

/// Defiant Vanguard: when it blocks, at end of combat destroy it and all
/// creatures it blocked this turn (even if it already died in combat).
#[test]
fn defiant_vanguard_destroys_what_it_blocked_at_end_of_combat() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DEFIANT_VANGUARD])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let vanguard = bf(&s, P0, &DEFIANT_VANGUARD);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = to_declare_blockers(&attack(&s, P1, &[giant], P0));
    let s = try_declare_blocks(&s, P0, &[(vanguard, giant)]).unwrap();
    let s = settle(&s);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert!(s.object(giant).is_none(), "the creature it blocked dies");
    assert!(s.object(vanguard).is_none());
}

/// Defiant Vanguard: it and what it blocked are destroyed at once, so "one or
/// more creatures die" (Blood Spatter Analysis) triggers once (rules 608.2f,
/// 603.2c).
#[test]
fn defiant_vanguard_destroys_all_at_once() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DEFIANT_VANGUARD, BLOOD_SPATTER_ANALYSIS])
        .battlefield(P1, &[SILKENFIST_FIGHTER])
        .unknown_library(P0, 5)
        .build();
    let vanguard = bf(&s, P0, &DEFIANT_VANGUARD);
    let fighter = bf(&s, P1, &SILKENFIST_FIGHTER);
    let s = to_declare_blockers(&attack(&s, P1, &[fighter], P0));
    let s = try_declare_blocks(&s, P0, &[(vanguard, fighter)]).unwrap();
    let s = settle(&s);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && !s.stack.is_empty()
    });
    assert!(s.object(vanguard).is_some() && s.object(fighter).is_some());
    let s = settle(&s);
    assert!(s.object(vanguard).is_none() && s.object(fighter).is_none());
    let analysis = s.object(bf(&s, P0, &BLOOD_SPATTER_ANALYSIS)).unwrap();
    let bloodstain = CounterKind::Named("bloodstain".into());
    assert_eq!(analysis.counter(&bloodstain), 1, "one trigger");
}

/// Defiant Vanguard: a changeling instant is a Rebel card, but no permanent
/// card.
#[test]
fn defiant_vanguard_finds_only_permanent_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[DEFIANT_VANGUARD])
        .library(P0, &[CRIB_SWAP, AMROU_SCOUT])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let vanguard = bf(&s, P0, &DEFIANT_VANGUARD);
    let i = ability_index(&s, vanguard, "Search your library");
    let s = resolve_top(&activate(&s, P0, vanguard, i, vec![], Payment::from_pool()).unwrap());
    let swap = find_in_library(&s, P0, &CRIB_SWAP).unwrap();
    let chosen = apply(
        &s,
        GameAction::ChooseObjects {
            player: P0,
            objects: vec![swap],
        },
        &ApplyFlags::NONE,
    );
    assert!(chosen.is_err());
}

/// Defiant Vanguard: "{5}, {T}: Search your library for a Rebel permanent
/// card with mana value 4 or less, put it onto the battlefield."
#[test]
fn defiant_vanguard_searches_for_a_rebel() {
    let s = Scenario::new()
        .battlefield(P0, &[DEFIANT_VANGUARD])
        .library(P0, &[GRIZZLY_BEARS, AMROU_SCOUT])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let vanguard = bf(&s, P0, &DEFIANT_VANGUARD);
    let i = ability_index(&s, vanguard, "Search your library");
    let s = resolve_top(&activate(&s, P0, vanguard, i, vec![], Payment::from_pool()).unwrap());
    let scout = find_in_library(&s, P0, &AMROU_SCOUT).unwrap();
    let s = choose(&s, P0, vec![scout]);
    assert!(s.find_on_battlefield(P0, &AMROU_SCOUT).is_some());
}

fn draw_with_renewal(top: OracleId, second: OracleId) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[ENDURING_RENEWAL])
        .library(P0, &[top, second, FOREST, FOREST])
        .unknown_library(P1, 10)
        .build();
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Draw);
    settle(&s)
}

/// Enduring Renewal: "If you would draw a card, reveal the top card of your
/// library instead. If it's a creature card, put it into your graveyard.
/// Otherwise, draw a card." A noncreature card is drawn (the replacement
/// doesn't loop).
#[test]
fn enduring_renewal_draws_a_noncreature_and_mills_a_creature() {
    let s = draw_with_renewal(FOREST, HILL_GIANT);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let s = draw_with_renewal(HILL_GIANT, FOREST);
    assert!(s.player(P0).hand.is_empty(), "the creature isn't drawn");
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
}

/// Enduring Renewal: "Whenever a creature is put into your graveyard from the
/// battlefield, return it to your hand."
#[test]
fn enduring_renewal_returns_creatures_that_die() {
    let s = Scenario::new()
        .battlefield(P0, &[ENDURING_RENEWAL, GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
}

/// Essence Sliver: "Whenever a Sliver deals damage, its controller gains that
/// much life": yours and the opponent's.
#[test]
fn essence_sliver_gains_life_for_each_slivers_controller() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ESSENCE_SLIVER])
        .battlefield(P1, &[TWO_HEADED_SLIVER])
        .build();
    let sliver = bf(&s, P0, &ESSENCE_SLIVER);
    // Essence Sliver is 3/3; Two-Headed Sliver gives menace to all Slivers.
    let s = hit_unblocked(&s, sliver);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23, "3 damage dealt, 3 life gained");
}

/// Honorable Passage: prevent the next damage from a source of your choice;
/// from a red source, it deals that much damage to the source's controller.
#[test]
fn honorable_passage_reflects_red_damage() {
    let run = |attacker: OracleId| {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P1, std::slice::from_ref(&attacker))
            .hand(P0, &[HONORABLE_PASSAGE])
            .mana(P0, ManaType::White, 2)
            .build();
        let a = s.find_on_battlefield(P1, &attacker).unwrap();
        let s = attack(&s, P1, &[a], P0);
        let s = act(&s, GameAction::pass(P1));
        let s = cast(
            &s,
            P0,
            &HONORABLE_PASSAGE,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let s = choose(&s, P0, vec![a]);
        let s = settle(&s);
        advance_until(&s, |s| s.turn.step == Step::EndOfCombat)
    };
    let red = run(HILL_GIANT);
    assert_eq!(red.player(P0).life, 20, "damage prevented");
    assert_eq!(red.player(P1).life, 17, "reflected");
    let green = run(GRIZZLY_BEARS);
    assert_eq!(green.player(P0).life, 20);
    assert_eq!(green.player(P1).life, 20, "not red: no reflection");
}
/// Honorable Passage: a spell is a source too: a red Shock on the stack can be
/// chosen, its damage is prevented and dealt to the spell's controller.
#[test]
fn honorable_passage_can_choose_a_red_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[SHOCK])
        .hand(P0, &[HONORABLE_PASSAGE])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::White, 2)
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
    let s = cast(
        &s,
        P0,
        &HONORABLE_PASSAGE,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![shock]);
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 20, "prevented");
    assert_eq!(s.player(P1).life, 18, "dealt to the spell's controller");
}

/// Honorable Passage: "any target" is a target: the shield protects only
/// the target chosen, so the chosen source's damage to another player or
/// creature isn't prevented.
#[test]
fn honorable_passage_protects_only_its_target() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[SHOCK])
        .hand(P0, &[HONORABLE_PASSAGE])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let shock = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    // The shield is on the Bears, not on P0.
    let s = cast(
        &s,
        P0,
        &HONORABLE_PASSAGE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![shock]);
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 18, "the damage to P0 isn't prevented");
    assert_eq!(
        s.player(P1).life,
        20,
        "nothing was prevented: no reflection"
    );
}

/// Icatian Javelineers: enters with a javelin counter; "{T}, Remove a
/// javelin counter: It deals 1 damage to any target."
#[test]
fn icatian_javelineers_throws_one_javelin() {
    let s = Scenario::new()
        .hand(P0, &[ICATIAN_JAVELINEERS])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &ICATIAN_JAVELINEERS,
        vec![],
        Payment::from_pool(),
    ));
    let jav = bf(&s, P0, &ICATIAN_JAVELINEERS);
    let javelin = CounterKind::Named("javelin".into());
    assert_eq!(s.object(jav).unwrap().counter(&javelin), 1);
    // Entered this turn: summoning sick, so use a Scenario copy for the tap.
    let s = Scenario::new()
        .battlefield(P0, &[ICATIAN_JAVELINEERS])
        .counters(P0, &ICATIAN_JAVELINEERS, javelin.clone(), 1)
        .build();
    let jav = bf(&s, P0, &ICATIAN_JAVELINEERS);
    let i = ability_index(&s, jav, "javelin counter");
    let s = resolve_top(
        &activate(&s, P0, jav, i, vec![Target::Player(P1)], Payment::default()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.object(jav).unwrap().counter(&javelin), 0);
}

/// Moorish Cavalry has trample; Squire is a vanilla 1/2.
#[test]
fn moorish_cavalry_and_squire() {
    let s = Scenario::new()
        .battlefield(P0, &[MOORISH_CAVALRY, SQUIRE])
        .build();
    let cav = bf(&s, P0, &MOORISH_CAVALRY);
    let squire = bf(&s, P0, &SQUIRE);
    assert!(s.has_keyword(cav, Keyword::Trample));
    assert_eq!((s.power(cav), s.toughness(cav)), (Some(3), Some(3)));
    assert_eq!((s.power(squire), s.toughness(squire)), (Some(1), Some(2)));
}

fn sacred_mesa(sacrifice_pegasus: bool) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[SACRED_MESA])
        .mana(P0, ManaType::White, 2)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let mesa = bf(&s, P0, &SACRED_MESA);
    let i = ability_index(&s, mesa, "Pegasus creature token");
    let s = resolve_top(&activate(&s, P0, mesa, i, vec![], Payment::from_pool()).unwrap());
    let pegasus = s
        .battlefield
        .iter()
        .copied()
        .find(|b| s.object(*b).is_some_and(|o| o.card.name == "Pegasus Token"))
        .expect("a Pegasus");
    assert!(s.has_keyword(pegasus, Keyword::Flying));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 1 && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    if sacrifice_pegasus {
        choose(&s, P0, vec![pegasus])
    } else {
        choose(&s, P0, vec![])
    }
}

/// Sacred Mesa: at your upkeep, sacrifice it unless you sacrifice a Pegasus.
#[test]
fn sacred_mesa_costs_a_pegasus_each_upkeep() {
    let kept = sacred_mesa(true);
    assert!(kept.find_on_battlefield(P0, &SACRED_MESA).is_some());
    assert!(!kept.battlefield.iter().any(|b| {
        kept.object(*b)
            .is_some_and(|o| o.card.name == "Pegasus Token")
    }));
    let lost = sacred_mesa(false);
    assert!(lost.find_on_battlefield(P0, &SACRED_MESA).is_none());
}

/// Soltari Priest: protection from red; shadow (only shadow creatures can
/// block it).
#[test]
fn soltari_priest_has_shadow_and_protection_from_red() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SOLTARI_PRIEST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let priest = bf(&s, P0, &SOLTARI_PRIEST);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_blockers(&attack(&s, P0, &[priest], P1));
    assert!(try_declare_blocks(&s, P1, &[(bears, priest)]).is_err());
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SOLTARI_PRIEST])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let priest = bf(&s, P0, &SOLTARI_PRIEST);
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Object(priest)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Witch Hunter: "{T}: 1 damage to target player or planeswalker";
/// "{1}{W}{W}, {T}: Return target creature an opponent controls to its
/// owner's hand."
#[test]
fn witch_hunter_pings_players_and_bounces_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[WITCH_HUNTER, WITCH_HUNTER, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 3)
        .build();
    let hunters = s.find_all_on_battlefield(P0, &WITCH_HUNTER);
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let ping = ability_index(&s, hunters[0], "1 damage");
    let bounce = ability_index(&s, hunters[1], "Return target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            hunters[0],
            ping,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
    assert!(
        activate(
            &s,
            P0,
            hunters[1],
            bounce,
            vec![Target::Object(mine)],
            Payment::from_pool()
        )
        .is_err(),
        "only an opponent's creature"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            hunters[1],
            bounce,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
}

/// Zhalfirin Commander: flanking; "{1}{W}{W}: Target Knight creature gets
/// +1/+1 until end of turn."
#[test]
fn zhalfirin_commander_flanks_and_pumps_knights() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ZHALFIRIN_COMMANDER, MOORISH_CAVALRY, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 3)
        .build();
    let commander = bf(&s, P0, &ZHALFIRIN_COMMANDER);
    let cavalry = bf(&s, P0, &MOORISH_CAVALRY);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P0, &[commander], P1);
    let i = ability_index(&s, commander, "Target Knight creature");
    assert!(
        activate(
            &s,
            P0,
            commander,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "not a Knight"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            commander,
            i,
            vec![Target::Object(cavalry)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(cavalry), s.toughness(cavalry)), (Some(4), Some(4)));
    let s = to_declare_blockers(&s);
    let s = try_declare_blocks(&s, P1, &[(giant, commander)]).unwrap();
    let s = settle(&s);
    assert_eq!(
        (s.power(giant), s.toughness(giant)),
        (Some(2), Some(2)),
        "-1/-1 flanking"
    );
}

// ----- Valor -----

/// Valor in your graveyard with a Plains: creatures you control have first
/// strike (rule 113.6b); an opponent's don't.
#[test]
fn valor_gives_first_strike_from_the_graveyard_with_a_plains() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, PLAINS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P0, &[VALOR])
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(mine, Keyword::FirstStrike));
    assert!(!s.has_keyword(theirs, Keyword::FirstStrike));
}

/// Without a Plains, or on the battlefield, Valor gives nothing (it has
/// first strike itself).
#[test]
fn valor_needs_the_graveyard_and_a_plains() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .graveyard(P0, &[VALOR])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!s.has_keyword(bears, Keyword::FirstStrike));
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, PLAINS, VALOR])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let valor = s.find_on_battlefield(P0, &VALOR).unwrap();
    assert!(!s.has_keyword(bears, Keyword::FirstStrike));
    assert!(s.has_keyword(valor, Keyword::FirstStrike));
}

/// Defiant Vanguard: with two blocking pairs, only the creature it blocked
/// is destroyed at end of combat; the other pair is untouched.
#[test]
fn defiant_vanguard_leaves_another_blocking_pair_alone() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DEFIANT_VANGUARD, WALL_OF_DENIAL])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let vanguard = bf(&s, P0, &DEFIANT_VANGUARD);
    let wall = bf(&s, P0, &WALL_OF_DENIAL);
    let giant = bf(&s, P1, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_blockers(&attack(&s, P1, &[giant, bears], P0));
    let s = try_declare_blocks(&s, P0, &[(vanguard, bears), (wall, giant)]).unwrap();
    let s = settle(&s);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.object(bears).is_none(), "the creature it blocked dies");
    assert!(
        s.object(giant).is_some(),
        "another pair's attacker survives"
    );
    assert!(s.object(wall).is_some(), "another pair's blocker survives");
    assert!(s.object(vanguard).is_none());
}
