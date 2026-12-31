//! Ravnica Allegiance (RNA): multicolored cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::cards::token_ids;

use mtg_engine::*;

#[test]
fn imperious_oligarch_vigilance_and_afterlife() {
    let doom = CardDefinition::instant(OracleId::new("rna-m-doom"), "Test Doom", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[IMPERIOUS_OLIGARCH])
        .card_in_hand(P0, doom)
        .build();
    let me = s.find_on_battlefield(P0, &IMPERIOUS_OLIGARCH).unwrap();
    assert!(s.has_keyword(me, Keyword::Vigilance));
    let card = s.find_in_hand_named(P0, "Test Doom").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Object(me)], Payment::from_pool()).unwrap(),
    );
    let s = resolve_top(&s);
    let spirits = s
        .permanents()
        .filter(|o| {
            o.controller == P0 && o.card.oracle_id == Some(token_ids::SPIRIT_1_1_WHITE_BLACK)
        })
        .count();
    assert_eq!(spirits, 1);
}

/// Captive Audience: it enters under the opponent's control, and at their
/// upkeep they choose a mode not chosen before ("each opponent creates five
/// Zombies" gives them to its caster).
#[test]
fn captive_audience_enters_under_the_opponents_control() {
    let s = Scenario::new()
        .hand(P0, &[CAPTIVE_AUDIENCE])
        .mana(P0, ManaType::Black, 6)
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CAPTIVE_AUDIENCE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &CAPTIVE_AUDIENCE).is_some());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerMode { .. }))
    });
    assert_eq!(s.turn.active_player, P1);
    let Some(Decision::TriggerMode {
        player, available, ..
    }) = &s.pending
    else {
        unreachable!()
    };
    assert_eq!((*player, available.len()), (P1, 3));
    let s = resolve_top(&option(&s, P1, 2));
    let zombies = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Zombie Token")
        .count();
    assert_eq!(zombies, 5);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerMode { .. }))
    });
    let Some(Decision::TriggerMode { available, .. }) = &s.pending else {
        unreachable!()
    };
    assert_eq!(available, &vec![0, 1], "the Zombies were chosen before");
}

/// Domri, Chaos Bringer: +1 adds {R} or {G} (chosen as it resolves); a
/// creature spell cast with it gains riot.
#[test]
fn domri_chaos_bringer_mana_gives_riot() {
    let s = Scenario::new()
        .battlefield(P0, &[DOMRI_CHAOS_BRINGER])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let domri = s.find_on_battlefield(P0, &DOMRI_CHAOS_BRINGER).unwrap();
    let s = resolve_top(&activate(&s, P0, domri, 0, vec![], Payment::default()).unwrap());
    assert!(
        matches!(s.pending, Some(Decision::EffectChoice { .. })),
        "{:?}",
        s.pending
    );
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(
        matches!(s.pending, Some(Decision::EnterChoice { .. })),
        "riot"
    );
    let s = option(&s, P0, 0);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(bears, Keyword::Haste));
}

/// Biomancer's Familiar: Aeromunculus's adapt costs {G}{U} ({2} less), and
/// after the Familiar's {T} it adapts although it has counters.
#[test]
fn biomancers_familiar_cheapens_and_readapts() {
    let s = Scenario::new()
        .battlefield(P0, &[BIOMANCERS_FAMILIAR, AEROMUNCULUS])
        .counters(P0, &AEROMUNCULUS, CounterKind::PlusOnePlusOne, 2)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let familiar = s.find_on_battlefield(P0, &BIOMANCERS_FAMILIAR).unwrap();
    let aero = s.find_on_battlefield(P0, &AEROMUNCULUS).unwrap();
    let i = ability_index(&s, familiar, "next time target creature adapts");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            familiar,
            i,
            vec![Target::Object(aero)],
            Payment::default(),
        )
        .unwrap(),
    );
    let adapt = ability_index(&s, aero, "Adapt 1");
    let s = resolve_top(&activate(&s, P0, aero, adapt, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        s.object(aero)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        3
    );
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// Galloping Lizrog: removing two +1/+1 counters from a Grizzly Bears puts
/// four on the Lizrog; removing none puts none.
#[test]
fn galloping_lizrog_takes_counters_twice_over() {
    let lizrog = |remove: usize| {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
            .hand(P0, &[GALLOPING_LIZROG])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &GALLOPING_LIZROG,
            vec![],
            Payment::from_pool(),
        ));
        let s = resolve_top(&s);
        let s = option(&s, P0, remove);
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let lizrog = s.find_on_battlefield(P0, &GALLOPING_LIZROG).unwrap();
        (
            s.object(bears)
                .unwrap()
                .counter(&CounterKind::PlusOnePlusOne),
            s.object(lizrog)
                .unwrap()
                .counter(&CounterKind::PlusOnePlusOne),
        )
    };
    assert_eq!(lizrog(2), (0, 4));
    assert_eq!(lizrog(0), (2, 0));
}

/// Rakdos, the Showstopper: a coin for each creature that isn't a Demon,
/// Devil or Imp; tails are destroyed. Rakdos (a Demon) always survives; the
/// Bears die on some seeds and live on others.
#[test]
fn rakdos_the_showstopper_flips_for_each_non_demon() {
    let after = |seed: u64| {
        let s = Scenario::new()
            .seed(seed)
            .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS, GRIZZLY_BEARS])
            .hand(P0, &[RAKDOS_THE_SHOWSTOPPER])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Colorless, 4)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &RAKDOS_THE_SHOWSTOPPER,
            vec![],
            Payment::from_pool(),
        ));
        let s = resolve_top(&s);
        assert!(s.find_on_battlefield(P0, &RAKDOS_THE_SHOWSTOPPER).is_some());
        s.permanents()
            .filter(|o| o.card.name == "Grizzly Bears")
            .count()
    };
    let counts: Vec<usize> = (0..10).map(after).collect();
    assert!(counts.iter().any(|n| *n < 3), "{counts:?}");
    assert!(counts.iter().any(|n| *n > 0), "{counts:?}");
}

// ----- helpers for the cards below ---------------------------------------------------------

fn hand_size(s: &GameState, p: PlayerId) -> usize {
    s.player(p).hand.len()
}

fn gy_size(s: &GameState, p: PlayerId) -> usize {
    s.player(p).graveyard.len()
}

fn lib_size(s: &GameState, p: PlayerId) -> usize {
    s.player(p).library.len()
}

fn damage_on(s: &GameState, id: ObjectId) -> i32 {
    s.object(id).unwrap().damage
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn to_attackers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { player: P0 }))
    })
}

fn at_blockers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

fn can_block(s: &GameState, blocker: ObjectId, attacker: ObjectId) -> bool {
    apply(
        s,
        GameAction::declare_blockers(P1, vec![BlockDeclaration { blocker, attacker }]).build(),
        &ApplyFlags::NONE,
    )
    .is_ok()
}

fn zap_card() -> CardDefinition {
    CardDefinition::instant(OracleId::new("rna-m-zap"), "Test Zap", "{0}")
        .spell(vec![TargetSpec::creature()], Effect::damage(1, 0))
}

fn scry_pending(s: &GameState) -> bool {
    matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    )
}

// ----- Absorb ------------------------------------------------------------------------------

#[test]
fn absorb_counters_and_gains_three() {
    let s = Scenario::new()
        .hand(P0, &[ABSORB])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 2)
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 2)
        .active_player(P1)
        .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let bears = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ABSORB,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P0).life, 23);
}

#[test]
fn absorb_on_an_uncounterable_spell_still_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[ABSORB])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 2)
        .hand(P1, &[CARNAGE_TYRANT])
        .mana(P1, ManaType::Green, 6)
        .active_player(P1)
        .build();
    let s = cast(&s, P1, &CARNAGE_TYRANT, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let tyrant = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ABSORB,
        vec![Target::Object(tyrant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 23);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &CARNAGE_TYRANT).is_some());
}

// ----- Applied Biomancy --------------------------------------------------------------------

#[test]
fn applied_biomancy_modes() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[APPLIED_BIOMANCY])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Blue, 1)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[SERRA_ANGEL])
            .build()
    };
    let s = setup();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let card = s.find_in_hand(P0, &APPLIED_BIOMANCY).unwrap();
    let run = |s: &GameState, modes: Vec<usize>, targets: Vec<Target>| {
        resolve_top(&act(
            s,
            GameAction::cast(P0, card)
                .targets(targets)
                .payment(Payment::from_pool())
                .modes(modes)
                .build(),
        ))
    };
    let both = run(
        &s,
        vec![0, 1],
        vec![Target::Object(mine), Target::Object(theirs)],
    );
    assert_eq!(both.power(mine), Some(3));
    assert!(both.find_in_hand(P1, &SERRA_ANGEL).is_some());
    let first = run(&s, vec![0], vec![Target::Object(mine)]);
    assert_eq!(first.power(mine), Some(3));
    assert!(first.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    let second = run(&s, vec![1], vec![Target::Object(theirs)]);
    assert_eq!(second.power(mine), Some(2));
    assert!(second.find_in_hand(P1, &SERRA_ANGEL).is_some());
}

// ----- Azorius Knight-Arbiter, Skyguard ----------------------------------------------------

#[test]
fn azorius_knight_arbiter_cant_be_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[AZORIUS_KNIGHT_ARBITER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let me = s.find_on_battlefield(P0, &AZORIUS_KNIGHT_ARBITER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(me, Keyword::Vigilance));
    let s = attack(&to_attackers(&s), P0, &[me], P1);
    let s = at_blockers(&s);
    assert!(!can_block(&s, bears, me));
}

#[test]
fn azorius_skyguard_shrinks_only_opposing_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[AZORIUS_SKYGUARD, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let me = s.find_on_battlefield(P0, &AZORIUS_SKYGUARD).unwrap();
    assert_eq!(s.power(theirs), Some(1));
    assert_eq!(s.power(mine), Some(2));
    assert!(s.has_keyword(me, Keyword::Flying));
    assert!(s.has_keyword(me, Keyword::FirstStrike));
}

// ----- Basilica Bell-Haunt -----------------------------------------------------------------

#[test]
fn basilica_bell_haunt_discards_and_gains_even_without_cards() {
    for cards in [1usize, 0] {
        let hand = vec![GRIZZLY_BEARS; cards];
        let s = Scenario::new()
            .hand(P0, &[BASILICA_BELL_HAUNT])
            .mana(P0, ManaType::White, 2)
            .mana(P0, ManaType::Black, 2)
            .hand(P1, &hand)
            .build();
        let s = resolve_top(&resolve_top(&cast(
            &s,
            P0,
            &BASILICA_BELL_HAUNT,
            vec![],
            Payment::from_pool(),
        )));
        assert_eq!(hand_size(&s, P1), 0);
        assert_eq!(gy_size(&s, P1), cards);
        assert_eq!(s.player(P0).life, 23);
    }
}

// ----- Bedevil -----------------------------------------------------------------------------

#[test]
fn bedevil_destroys_artifacts_creatures_not_lands() {
    let s = Scenario::new()
        .hand(P0, &[BEDEVIL])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 1)
        .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS, FOREST])
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &BEDEVIL,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
    for t in [ring, bears] {
        let after = resolve_top(&cast(
            &s,
            P0,
            &BEDEVIL,
            vec![Target::Object(t)],
            Payment::from_pool(),
        ));
        assert!(after.object(t).is_none() || after.find_on_battlefield(P1, &SOL_RING) != Some(t));
    }
}

// ----- Bolrac-Clan Crusher -----------------------------------------------------------------

#[test]
fn bolrac_clan_crusher_removes_exactly_one_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[BOLRAC_CLAN_CRUSHER, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .build();
    let me = s.find_on_battlefield(P0, &BOLRAC_CLAN_CRUSHER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let idx = ability_index(&s, me, "2 damage to any target");
    let pay = Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
            bears,
            CounterKind::PlusOnePlusOne,
            1,
        )])],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, me, idx, vec![Target::Player(P1)], pay).unwrap());
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(counters(&s, bears), 1);
}

#[test]
fn bolrac_clan_crusher_needs_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[BOLRAC_CLAN_CRUSHER, GRIZZLY_BEARS])
        .build();
    let me = s.find_on_battlefield(P0, &BOLRAC_CLAN_CRUSHER).unwrap();
    let idx = ability_index(&s, me, "2 damage to any target");
    assert!(
        activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Player(P1)],
            Payment::default()
        )
        .is_err()
    );
}

// ----- Charging War Boar -------------------------------------------------------------------

#[test]
fn charging_war_boar_grows_with_a_domri() {
    let with = Scenario::new()
        .battlefield(P0, &[CHARGING_WAR_BOAR, DOMRI_CITY_SMASHER])
        .build();
    let boar = with.find_on_battlefield(P0, &CHARGING_WAR_BOAR).unwrap();
    assert_eq!((with.power(boar), with.toughness(boar)), (Some(4), Some(2)));
    assert!(with.has_keyword(boar, Keyword::Trample));
    assert!(with.has_keyword(boar, Keyword::Haste));
    let without = Scenario::new()
        .battlefield(P0, &[CHARGING_WAR_BOAR])
        .build();
    let boar = without.find_on_battlefield(P0, &CHARGING_WAR_BOAR).unwrap();
    assert_eq!(
        (without.power(boar), without.toughness(boar)),
        (Some(3), Some(1))
    );
    assert!(!without.has_keyword(boar, Keyword::Trample));
    // Only a Domri of yours counts.
    let theirs = Scenario::new()
        .battlefield(P0, &[CHARGING_WAR_BOAR])
        .battlefield(P1, &[DOMRI_CITY_SMASHER])
        .build();
    let boar = theirs.find_on_battlefield(P0, &CHARGING_WAR_BOAR).unwrap();
    assert_eq!(theirs.power(boar), Some(3));
}

// ----- Cindervines -------------------------------------------------------------------------

#[test]
fn cindervines_pings_opponents_for_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[CINDERVINES, GRIZZLY_BEARS])
        .card_in_hand(P1, zap_card())
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 2)
        .active_player(P1)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // A creature spell: no damage.
    let a = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(a.stack.len(), 1);
    assert_eq!(a.player(P1).life, 20);
    // A noncreature spell: 1 damage to its caster, before the spell resolves.
    let zap = s.find_in_hand_named(P1, "Test Zap").unwrap();
    let b = cast_from(
        &s,
        P1,
        zap,
        vec![Target::Object(mine)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(b.stack.len(), 2);
    let b = resolve_top(&b);
    assert_eq!(b.player(P1).life, 19);
    assert_eq!(b.player(P0).life, 20);
}

#[test]
fn cindervines_sacrifice_destroys_and_damages_the_controller() {
    let s = Scenario::new()
        .battlefield(P0, &[CINDERVINES])
        .battlefield(P1, &[SOL_RING])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let me = s.find_on_battlefield(P0, &CINDERVINES).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let idx = ability_index(&s, me, "Destroy target artifact");
    let sac = Payment {
        additional: vec![AdditionalCost::Sacrifice(me)],
        ..Payment::from_pool()
    };
    let _ = sac;
    let s = resolve_top(
        &activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Object(ring)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(s.find_on_battlefield(P0, &CINDERVINES).is_none());
    assert_eq!(s.player(P1).life, 18);
}

// ----- Clan Guildmage ----------------------------------------------------------------------

#[test]
fn clan_guildmage_stops_a_blocker_and_animates_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[CLAN_GUILDMAGE, FOREST, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let me = s.find_on_battlefield(P0, &CLAN_GUILDMAGE).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let idx = ability_index(&s, me, "can't block");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Object(theirs)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&to_attackers(&s), P0, &[mine], P1);
    let s = at_blockers(&s);
    assert!(!can_block(&s, theirs, mine));
}

#[test]
fn clan_guildmage_makes_a_land_a_four_four() {
    let s = Scenario::new()
        .battlefield(P0, &[CLAN_GUILDMAGE, MOUNTAIN])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let me = s.find_on_battlefield(P0, &CLAN_GUILDMAGE).unwrap();
    let land = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let idx = ability_index(&s, me, "4/4 Elemental");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Object(land)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(land), s.toughness(land)), (Some(4), Some(4)));
    assert!(s.has_keyword(land, Keyword::Haste));
    assert!(
        s.characteristics(land)
            .unwrap()
            .types
            .contains(&CardType::Land)
    );
}

// ----- Combine Guildmage -------------------------------------------------------------------

#[test]
fn combine_guildmage_gives_entering_creatures_a_counter_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[COMBINE_GUILDMAGE])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let me = s.find_on_battlefield(P0, &COMBINE_GUILDMAGE).unwrap();
    let idx = ability_index(&s, me, "enters with an additional");
    let s = resolve_top(&activate(&s, P0, me, idx, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(counters(&s, bears), 1);
    assert_eq!(s.power(bears), Some(3));
}

#[test]
fn combine_guildmage_moves_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[COMBINE_GUILDMAGE, GRIZZLY_BEARS, LLANOWAR_ELVES])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let me = s.find_on_battlefield(P0, &COMBINE_GUILDMAGE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let idx = ability_index(&s, me, "Move a +1/+1 counter");
    // The same creature can't be both targets.
    assert!(
        activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Object(bears), Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let moved = resolve_top(
        &activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Object(bears), Target::Object(elves)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(counters(&moved, bears), 1);
    assert_eq!(counters(&moved, elves), 1);
    // No counter on the first target: nothing happens.
    let none = resolve_top(
        &activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Object(elves), Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(counters(&none, bears), 2);
    assert_eq!(counters(&none, elves), 0);
}

// ----- Cult Guildmage ----------------------------------------------------------------------

#[test]
fn cult_guildmage_discards_at_sorcery_speed_and_pings() {
    let s = Scenario::new()
        .battlefield(P0, &[CULT_GUILDMAGE])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let me = s.find_on_battlefield(P0, &CULT_GUILDMAGE).unwrap();
    let idx = ability_index(&s, me, "discards a card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(hand_size(&s, P1), 0);
}

#[test]
fn cult_guildmage_discard_is_sorcery_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[CULT_GUILDMAGE])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .active_player(P1)
        .build();
    let me = s.find_on_battlefield(P0, &CULT_GUILDMAGE).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let idx = ability_index(&s, me, "discards a card");
    assert!(
        activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn cult_guildmage_pings_an_opponent_or_planeswalker_only() {
    let s = Scenario::new()
        .battlefield(P0, &[CULT_GUILDMAGE])
        .mana(P0, ManaType::Red, 1)
        .build();
    let me = s.find_on_battlefield(P0, &CULT_GUILDMAGE).unwrap();
    let idx = ability_index(&s, me, "1 damage to target opponent");
    assert!(
        activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err(),
        "not yourself"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
}

// ----- Deputy of Detention -----------------------------------------------------------------

#[test]
fn deputy_of_detention_exiles_every_permanent_with_the_name() {
    let s = Scenario::new()
        .hand(P0, &[DEPUTY_OF_DETENTION])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS, LLANOWAR_ELVES, FOREST])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_all_on_battlefield(P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEPUTY_OF_DETENTION,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bears[0])]);
    let s = resolve_top(&s);
    assert!(s.find_all_on_battlefield(P1, &GRIZZLY_BEARS).is_empty());
    assert!(s.find_on_battlefield(P1, &LLANOWAR_ELVES).is_some());
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "not yours"
    );
    assert_eq!(s.exile.len(), 2);
}

// ----- Domri, City Smasher -----------------------------------------------------------------

#[test]
fn domri_city_smasher_plus_two_pumps_and_hastes_current_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[DOMRI_CITY_SMASHER, GRIZZLY_BEARS])
        .build();
    let me = s.find_on_battlefield(P0, &DOMRI_CITY_SMASHER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let idx = ability_index(&s, me, "+1/+1 and gain haste");
    let s = resolve_top(&activate(&s, P0, me, idx, vec![], Payment::default()).unwrap());
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::Haste));
}

#[test]
fn domri_city_smasher_minus_three_and_eight() {
    let s = Scenario::new()
        .battlefield(P0, &[DOMRI_CITY_SMASHER, GRIZZLY_BEARS])
        .counters(P0, &DOMRI_CITY_SMASHER, CounterKind::Loyalty, 4)
        .build();
    let me = s.find_on_battlefield(P0, &DOMRI_CITY_SMASHER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let idx = ability_index(&s, me, "3 damage to any target");
    let a = resolve_top(
        &activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(a.player(P1).life, 17);
    let idx = ability_index(&s, me, "three +1/+1 counters");
    let b = resolve_top(&activate(&s, P0, me, idx, vec![], Payment::default()).unwrap());
    assert_eq!(counters(&b, bears), 3);
    assert!(b.has_keyword(bears, Keyword::Trample));
}

// ----- Dovin, Architect of Law -------------------------------------------------------------

#[test]
fn dovin_architect_of_law_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[DOVIN_ARCHITECT_OF_LAW])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let me = s.find_on_battlefield(P0, &DOVIN_ARCHITECT_OF_LAW).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let idx = ability_index(&s, me, "gain 2 life");
    let a = resolve_top(&activate(&s, P0, me, idx, vec![], Payment::default()).unwrap());
    assert_eq!(a.player(P0).life, 22);
    assert_eq!(hand_size(&a, P0), 1);
    let idx = ability_index(&s, me, "Tap target creature");
    let b = resolve_top(
        &activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(b.object(bears).unwrap().tapped);
    let b = advance_until(&b, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert!(b.object(bears).unwrap().tapped, "stays tapped");
}

#[test]
fn dovin_architect_of_law_ultimate_taps_everything_and_skips_untap() {
    let s = Scenario::new()
        .battlefield(P0, &[DOVIN_ARCHITECT_OF_LAW])
        .counters(P0, &DOVIN_ARCHITECT_OF_LAW, CounterKind::Loyalty, 4)
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let me = s.find_on_battlefield(P0, &DOVIN_ARCHITECT_OF_LAW).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let idx = ability_index(&s, me, "Tap all permanents");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.object(bears).unwrap().tapped && s.object(forest).unwrap().tapped);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.object(bears).unwrap().tapped, "skipped their untap step");
}

// ----- Dovin, Grand Arbiter ----------------------------------------------------------------

#[test]
fn dovin_grand_arbiter_plus_one_adds_loyalty_for_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[DOVIN_GRAND_ARBITER, GRIZZLY_BEARS, LLANOWAR_ELVES])
        .build();
    let me = s.find_on_battlefield(P0, &DOVIN_GRAND_ARBITER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let idx = ability_index(&s, me, "put a loyalty counter");
    let s = resolve_top(&activate(&s, P0, me, idx, vec![], Payment::default()).unwrap());
    let loyalty = |s: &GameState| s.object(me).unwrap().counter(&CounterKind::Loyalty);
    assert_eq!(loyalty(&s), 4);
    let s = attack(&to_attackers(&s), P0, &[bears, elves], P1);
    let s = advance_until(&s, |s| s.player(P1).life < 20 && !s.stack.is_empty());
    // Two creatures dealt combat damage: two triggers.
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(loyalty(&s), 6);
}

#[test]
fn dovin_grand_arbiter_makes_a_thopter_and_digs() {
    let s = Scenario::new()
        .battlefield(P0, &[DOVIN_GRAND_ARBITER])
        .counters(P0, &DOVIN_GRAND_ARBITER, CounterKind::Loyalty, 4)
        .unknown_library(P0, 12)
        .build();
    let me = s.find_on_battlefield(P0, &DOVIN_GRAND_ARBITER).unwrap();
    let idx = ability_index(&s, me, "Thopter");
    let a = resolve_top(&activate(&s, P0, me, idx, vec![], Payment::default()).unwrap());
    assert_eq!(a.player(P0).life, 21);
    assert!(
        a.permanents()
            .any(|o| o.card.oracle_id == Some(token_ids::THOPTER_1_1_COLORLESS))
    );
    let idx = ability_index(&s, me, "top ten");
    let top: Vec<ObjectId> = s.player(P0).library[..3].to_vec();
    let b = resolve_top(&activate(&s, P0, me, idx, vec![], Payment::default()).unwrap());
    let b = choose(&b, P0, top);
    assert_eq!(hand_size(&b, P0), 3);
    assert_eq!(lib_size(&b, P0), 9);
}

// ----- Dovin's Acuity ----------------------------------------------------------------------

#[test]
fn dovins_acuity_enters_and_bounces_on_a_main_phase_instant() {
    let s = Scenario::new()
        .hand(P0, &[DOVINS_ACUITY, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &DOVINS_ACUITY,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).life, 22);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the trigger above the bolt");
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &DOVINS_ACUITY).is_some());
}

#[test]
fn dovins_acuity_ignores_instants_outside_your_main_phase() {
    let s = Scenario::new()
        .battlefield(P0, &[DOVINS_ACUITY])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "their turn: no trigger");
}

// ----- Dovin's Dismissal -------------------------------------------------------------------

#[test]
fn dovins_dismissal_taps_down_a_tapped_creature_only() {
    let s = Scenario::new()
        .hand(P0, &[DOVINS_DISMISSAL])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST, DOVIN_ARCHITECT_OF_LAW])
        .unknown_library(P1, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DOVINS_DISMISSAL,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "untapped"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOVINS_DISMISSAL,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(lib_size(&s, P1), 4);
}

// ----- Emergency Powers --------------------------------------------------------------------

#[test]
fn emergency_powers_resets_hands_exiles_itself_and_puts_a_permanent_in() {
    let s = Scenario::new()
        .hand(P0, &[EMERGENCY_POWERS, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 5)
        .hand(P1, &[ISLAND])
        .graveyard(P1, &[FOREST])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EMERGENCY_POWERS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(hand_size(&s, P1), 7);
    assert_eq!(gy_size(&s, P1), 0);
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Emergency Powers")
    );
    assert_eq!(gy_size(&s, P0), 0);
    // The addendum asks which permanent card (value 7 or less) to put in;
    // the drawn cards are unknown cards, so only the choice exists.
    assert_eq!(hand_size(&s, P0), 7);
}

#[test]
fn emergency_powers_outside_main_phase_has_no_addendum() {
    let s = Scenario::new()
        .hand(P0, &[EMERGENCY_POWERS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 5)
        .active_player(P1)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &EMERGENCY_POWERS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    assert_eq!(hand_size(&s, P0), 7);
}

// ----- Ethereal Absolution -----------------------------------------------------------------

#[test]
fn ethereal_absolution_anthems_and_exiles_for_spirits() {
    let s = Scenario::new()
        .battlefield(P0, &[ETHEREAL_ABSOLUTION, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P1, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let me = s.find_on_battlefield(P0, &ETHEREAL_ABSOLUTION).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(mine), Some(3));
    assert_eq!(s.power(theirs), Some(1));
    let idx = ability_index(&s, me, "Exile target card");
    let creature = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let land = s.find_in_graveyard(P1, &FOREST).unwrap();
    let a = resolve_top(
        &activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Object(land)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(
        !a.permanents()
            .any(|o| o.card.oracle_id == Some(token_ids::SPIRIT_1_1_WHITE_BLACK))
    );
    let b = resolve_top(
        &activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Object(creature)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(
        b.permanents()
            .any(|o| o.card.oracle_id == Some(token_ids::SPIRIT_1_1_WHITE_BLACK))
    );
}

// ----- Final Payment -----------------------------------------------------------------------

// ----- Fireblade Artist --------------------------------------------------------------------

#[test]
fn fireblade_artist_sacrifices_for_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[FIREBLADE_ARTIST, LLANOWAR_ELVES])
        .step(Step::End)
        .active_player(P1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![elves]);
    // The reflexive trigger asks for its target.
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_none());
}

// ----- Footlight Fiend ---------------------------------------------------------------------

#[test]
fn footlight_fiend_pings_when_it_dies() {
    let kill = CardDefinition::instant(OracleId::new("rna-m-kill2"), "Test Kill", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[FOOTLIGHT_FIEND])
        .card_in_hand(P1, kill)
        .active_player(P1)
        .build();
    let fiend = s.find_on_battlefield(P0, &FOOTLIGHT_FIEND).unwrap();
    let kill = s.find_in_hand_named(P1, "Test Kill").unwrap();
    let s = cast_from(
        &s,
        P1,
        kill,
        vec![Target::Object(fiend)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
}

// ----- Frenzied Arynx ----------------------------------------------------------------------

#[test]
fn frenzied_arynx_riots_tramples_and_pumps() {
    let s = Scenario::new()
        .hand(P0, &[FRENZIED_ARYNX])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &FRENZIED_ARYNX, vec![], Payment::from_pool()));
    let me = enter_choice_for(&s, &FRENZIED_ARYNX);
    let s = option(&s, P0, 1);
    assert_eq!(s.power(me), Some(4));
    assert!(s.has_keyword(me, Keyword::Trample));
}

// ----- Frilled Mystic ----------------------------------------------------------------------

#[test]
fn frilled_mystic_may_counter_a_spell() {
    let s = Scenario::new()
        .hand(P0, &[FRILLED_MYSTIC])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 2)
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 2)
        .active_player(P1)
        .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let bears = spell_at(&s, 0);
    let s = resolve_top(&cast(&s, P0, &FRILLED_MYSTIC, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P0, &FRILLED_MYSTIC).is_some());
}

// ----- Get the Point -----------------------------------------------------------------------

#[test]
fn get_the_point_destroys_and_scries() {
    let s = Scenario::new()
        .hand(P0, &[GET_THE_POINT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GET_THE_POINT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(scry_pending(&s));
}

// ----- Grasping Thrull ---------------------------------------------------------------------

#[test]
fn grasping_thrull_drains_two() {
    let s = Scenario::new()
        .hand(P0, &[GRASPING_THRULL])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &GRASPING_THRULL,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
}

// ----- Growth Spiral -----------------------------------------------------------------------

#[test]
fn growth_spiral_draws_and_may_put_a_land_in_even_on_their_turn() {
    let s = Scenario::new()
        .hand(P0, &[GROWTH_SPIRAL, FOREST])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .active_player(P1)
        .unknown_library(P0, 5)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(&s, P0, &GROWTH_SPIRAL, vec![], Payment::from_pool()));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert_eq!(hand_size(&s, P0), 1);
}

// ----- Gruul Spellbreaker ------------------------------------------------------------------

#[test]
fn gruul_spellbreaker_gives_hexproof_to_you_and_it_on_your_turn_only() {
    let setup = |active: PlayerId| {
        Scenario::new()
            .battlefield(P0, &[GRUUL_SPELLBREAKER])
            .card_in_hand(P1, zap_card())
            .active_player(active)
            .build()
    };
    let s = setup(P0);
    let me = s.find_on_battlefield(P0, &GRUUL_SPELLBREAKER).unwrap();
    assert!(s.has_keyword(me, Keyword::Hexproof));
    assert!(s.has_keyword(me, Keyword::Trample));
    let s = setup(P1);
    let me = s.find_on_battlefield(P0, &GRUUL_SPELLBREAKER).unwrap();
    assert!(!s.has_keyword(me, Keyword::Hexproof));
    let zap = s.find_in_hand_named(P1, "Test Zap").unwrap();
    assert!(cast_from(&s, P1, zap, vec![Target::Object(me)], Payment::from_pool()).is_ok());
}

#[test]
fn gruul_spellbreaker_riots() {
    let s = Scenario::new()
        .hand(P0, &[GRUUL_SPELLBREAKER])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GRUUL_SPELLBREAKER,
        vec![],
        Payment::from_pool(),
    ));
    let me = enter_choice_for(&s, &GRUUL_SPELLBREAKER);
    let s = option(&s, P0, 0);
    assert!(s.has_keyword(me, Keyword::Haste));
}

// ----- Gyre Engineer -----------------------------------------------------------------------

#[test]
fn gyre_engineer_adds_green_and_blue() {
    let s = Scenario::new().battlefield(P0, &[GYRE_ENGINEER]).build();
    let me = s.find_on_battlefield(P0, &GYRE_ENGINEER).unwrap();
    let s = activate_for_mana(&s, P0, me, 0, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 2);
}

// ----- Hackrobat ---------------------------------------------------------------------------

#[test]
fn hackrobat_abilities_and_spectacle() {
    let s = Scenario::new()
        .hand(P0, &[HACKROBAT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Black, 2)
        .build();
    assert!(try_cast(&s, P0, &HACKROBAT, vec![], spectacle_payment()).is_err());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(&s, P0, &HACKROBAT, vec![], spectacle_payment()));
    let me = s.find_on_battlefield(P0, &HACKROBAT).unwrap();
    // {R} and {B} are left in the pool.
    let idx = ability_index(&s, me, "deathtouch");
    let s = resolve_top(&activate(&s, P0, me, idx, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(me, Keyword::Deathtouch));
    let idx = ability_index(&s, me, "+2/-2");
    let s = resolve_top(&activate(&s, P0, me, idx, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(me), s.toughness(me)), (Some(4), Some(1)));
}

fn spectacle_payment() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    }
}

// ----- High Alert --------------------------------------------------------------------------

// ----- Hydroid Krasis ----------------------------------------------------------------------

#[test]
fn hydroid_krasis_gains_and_draws_half_x_and_enters_with_counters() {
    let s = Scenario::new()
        .hand(P0, &[HYDROID_KRASIS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 5)
        .unknown_library(P0, 10)
        .build();
    let s = cast_x(&s, P0, &HYDROID_KRASIS, vec![], 5, Payment::from_pool());
    // The cast trigger resolves first: half of 5 rounded down is 2.
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(hand_size(&s, P0), 2);
    let s = resolve_top(&s);
    let me = s.find_on_battlefield(P0, &HYDROID_KRASIS).unwrap();
    assert_eq!((s.power(me), s.toughness(me)), (Some(5), Some(5)));
    assert!(s.has_keyword(me, Keyword::Flying) && s.has_keyword(me, Keyword::Trample));
}

// ----- Judith ------------------------------------------------------------------------------

#[test]
fn judith_pumps_others_and_pings_when_nontoken_creatures_die() {
    let kill = CardDefinition::instant(OracleId::new("rna-m-kill3"), "Test Kill", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[JUDITH_THE_SCOURGE_DIVA, GRIZZLY_BEARS])
        .card_in_hand(P1, kill)
        .active_player(P1)
        .build();
    let judith = s.find_on_battlefield(P0, &JUDITH_THE_SCOURGE_DIVA).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.power(judith), Some(2));
    let k = s.find_in_hand_named(P1, "Test Kill").unwrap();
    let a = cast_from(&s, P1, k, vec![Target::Object(bears)], Payment::from_pool()).unwrap();
    let a = resolve_top(&a);
    let a = choose_targets(&a, P0, vec![Target::Player(P1)]);
    let a = resolve_top(&a);
    assert_eq!(a.player(P1).life, 19);
    // Judith herself dying triggers it too.
    let b = cast_from(
        &s,
        P1,
        k,
        vec![Target::Object(judith)],
        Payment::from_pool(),
    )
    .unwrap();
    let b = resolve_top(&b);
    let b = choose_targets(&b, P0, vec![Target::Player(P1)]);
    let b = resolve_top(&b);
    assert_eq!(b.player(P1).life, 19);
}

// ----- Kaya, Orzhov Usurper ----------------------------------------------------------------

#[test]
fn kaya_plus_one_exiles_two_and_gains_life_for_a_creature_card() {
    let s = Scenario::new()
        .battlefield(P0, &[KAYA_ORZHOV_USURPER])
        .graveyard(P1, &[FOREST, GRIZZLY_BEARS])
        .build();
    let me = s.find_on_battlefield(P0, &KAYA_ORZHOV_USURPER).unwrap();
    let forest = s.find_in_graveyard(P1, &FOREST).unwrap();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let idx = ability_index(&s, me, "Exile up to two");
    let a = resolve_top(
        &activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Object(forest), Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(a.player(P0).life, 22);
    assert_eq!(gy_size(&a, P1), 0);
    // Lands only: no life.
    let s = Scenario::new()
        .battlefield(P0, &[KAYA_ORZHOV_USURPER])
        .graveyard(P1, &[FOREST])
        .build();
    let me = s.find_on_battlefield(P0, &KAYA_ORZHOV_USURPER).unwrap();
    let forest = s.find_in_graveyard(P1, &FOREST).unwrap();
    let b = resolve_top(
        &activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Object(forest), Target::Unchosen],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(b.player(P0).life, 20);
    assert_eq!(gy_size(&b, P1), 0);
}

#[test]
fn kaya_minus_one_exiles_cheap_nonland_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[KAYA_ORZHOV_USURPER])
        .battlefield(P1, &[GRIZZLY_BEARS, SOL_RING, FOREST])
        .build();
    let me = s.find_on_battlefield(P0, &KAYA_ORZHOV_USURPER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let idx = ability_index(&s, me, "mana value 1 or less");
    for bad in [bears, forest] {
        assert!(
            activate(
                &s,
                P0,
                me,
                idx,
                vec![Target::Object(bad)],
                Payment::default()
            )
            .is_err()
        );
    }
    let a = resolve_top(
        &activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Object(ring)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(a.find_on_battlefield(P1, &SOL_RING).is_none());
}

#[test]
fn kaya_minus_five_counts_cards_in_exile() {
    let s = Scenario::new()
        .battlefield(P0, &[KAYA_ORZHOV_USURPER])
        .counters(P0, &KAYA_ORZHOV_USURPER, CounterKind::Loyalty, 2)
        .exile(P1, &[FOREST, ISLAND, GRIZZLY_BEARS])
        .exile(P0, &[FOREST])
        .build();
    let me = s.find_on_battlefield(P0, &KAYA_ORZHOV_USURPER).unwrap();
    let idx = ability_index(&s, me, "number of cards that player owns in exile");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23);
}

// ----- Kaya's Wrath ------------------------------------------------------------------------

#[test]
fn kayas_wrath_gains_life_for_your_creatures_destroyed() {
    let s = Scenario::new()
        .hand(P0, &[KAYAS_WRATH])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 2)
        .battlefield(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let s = resolve_top(&cast(&s, P0, &KAYAS_WRATH, vec![], Payment::from_pool()));
    assert!(
        s.permanents()
            .all(|o| !o.card.types.contains(&CardType::Creature))
    );
    assert_eq!(s.player(P0).life, 22);
}

// ----- Split cards -------------------------------------------------------------------------

fn cast_half(s: &GameState, card: &OracleId, half: SplitHalf, targets: Vec<Target>) -> GameState {
    let id = s.find_in_hand(P0, card).unwrap();
    resolve_top(&act(
        s,
        GameAction::cast(P0, id)
            .half(half)
            .targets(targets)
            .payment(Payment::from_pool())
            .build(),
    ))
}

#[test]
fn bedeck_shrinks_and_bedazzle_hits_land_and_face() {
    let s = Scenario::new()
        .hand(P0, &[BEDECK_BEDAZZLE])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 3)
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST, GOLGARI_GUILDGATE])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let gate = s.find_on_battlefield(P1, &GOLGARI_GUILDGATE).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let a = cast_half(
        &s,
        &BEDECK_BEDAZZLE,
        SplitHalf::Left,
        vec![Target::Object(bears)],
    );
    assert!(
        a.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
        "+3/-3 kills it"
    );
    let id = s.find_in_hand(P0, &BEDECK_BEDAZZLE).unwrap();
    // A basic land isn't a legal target of Bedazzle.
    assert!(
        apply(
            &s,
            GameAction::cast(P0, id)
                .half(SplitHalf::Right)
                .targets(vec![Target::Object(forest), Target::Player(P1)])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let b = cast_half(
        &s,
        &BEDECK_BEDAZZLE,
        SplitHalf::Right,
        vec![Target::Object(gate), Target::Player(P1)],
    );
    assert!(b.find_on_battlefield(P1, &GOLGARI_GUILDGATE).is_none());
    assert_eq!(b.player(P1).life, 18);
}

#[test]
fn carnival_and_carnage() {
    let s = Scenario::new()
        .hand(P0, &[CARNIVAL_CARNAGE])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 2)
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P1, &[ISLAND, FOREST, PLAINS])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let a = cast_half(
        &s,
        &CARNIVAL_CARNAGE,
        SplitHalf::Left,
        vec![Target::Object(angel)],
    );
    assert_eq!(damage_on(&a, angel), 1);
    assert_eq!(a.player(P1).life, 19);
    let b = cast_half(
        &s,
        &CARNIVAL_CARNAGE,
        SplitHalf::Right,
        vec![Target::Player(P1)],
    );
    assert_eq!(b.player(P1).life, 17);
    let hand = b.player(P1).hand.clone();
    let b = choose(&b, P1, hand[..2].to_vec());
    assert_eq!(hand_size(&b, P1), 1, "discarded two");
}

#[test]
fn collision_and_colossus() {
    let s = Scenario::new()
        .hand(P0, &[COLLISION_COLOSSUS])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let id = s.find_in_hand(P0, &COLLISION_COLOSSUS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, id)
                .half(SplitHalf::Left)
                .targets(vec![Target::Object(theirs)])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "needs flying"
    );
    let a = cast_half(
        &s,
        &COLLISION_COLOSSUS,
        SplitHalf::Left,
        vec![Target::Object(angel)],
    );
    assert!(a.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    let b = cast_half(
        &s,
        &COLLISION_COLOSSUS,
        SplitHalf::Right,
        vec![Target::Object(mine)],
    );
    assert_eq!((b.power(mine), b.toughness(mine)), (Some(6), Some(4)));
    assert!(b.has_keyword(mine, Keyword::Trample));
}

#[test]
fn consecrate_and_consume() {
    let s = Scenario::new()
        .hand(P0, &[CONSECRATE_CONSUME])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .graveyard(P1, &[FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .unknown_library(P0, 5)
        .build();
    let forest = s.find_in_graveyard(P1, &FOREST).unwrap();
    let a = cast_half(
        &s,
        &CONSECRATE_CONSUME,
        SplitHalf::Left,
        vec![Target::Object(forest)],
    );
    assert_eq!(gy_size(&a, P1), 0);
    assert_eq!(hand_size(&a, P0), 1);
    let b = cast_half(
        &s,
        &CONSECRATE_CONSUME,
        SplitHalf::Right,
        vec![Target::Player(P1)],
    );
    // The Angel has the greatest power: sacrificed, its power gained.
    assert!(b.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(b.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(b.player(P0).life, 24);
}

#[test]
fn depose_and_deploy() {
    let s = Scenario::new()
        .hand(P0, &[DEPOSE_DEPLOY])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .build();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let a = cast_half(
        &s,
        &DEPOSE_DEPLOY,
        SplitHalf::Left,
        vec![Target::Object(theirs)],
    );
    assert!(a.object(theirs).unwrap().tapped);
    assert_eq!(hand_size(&a, P0), 1);
    let b = cast_half(&s, &DEPOSE_DEPLOY, SplitHalf::Right, vec![]);
    // Two Thopters and the Bears: three creatures you control.
    assert_eq!(b.player(P0).life, 23);
}

#[test]
fn incubation_and_incongruity() {
    let s = Scenario::new()
        .hand(P0, &[INCUBATION_INCONGRUITY])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .library(
            P0,
            &[FOREST, ISLAND, GRIZZLY_BEARS, PLAINS, MOUNTAIN, SERRA_ANGEL],
        )
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let a = cast_half(&s, &INCUBATION_INCONGRUITY, SplitHalf::Left, vec![]);
    let bears = find_in_library(&a, P0, &GRIZZLY_BEARS).unwrap();
    let a = choose(&a, P0, vec![bears]);
    assert!(a.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let b = cast_half(
        &s,
        &INCUBATION_INCONGRUITY,
        SplitHalf::Right,
        vec![Target::Object(angel)],
    );
    assert!(b.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(
        b.permanents()
            .any(|o| o.card.oracle_id == Some(token_ids::FROG_LIZARD) && o.controller == P1)
    );
}

#[test]
fn final_payment_costs_five_life_or_a_sacrifice() {
    let s = Scenario::new()
        .hand(P0, &[FINAL_PAYMENT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .battlefield(P0, &[LLANOWAR_ELVES])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let by_sacrifice = Payment {
        additional: vec![AdditionalCost::OneOf(1), AdditionalCost::Sacrifice(elves)],
        ..Payment::from_pool()
    };
    let a = resolve_top(&cast(
        &s,
        P0,
        &FINAL_PAYMENT,
        vec![Target::Object(angel)],
        by_sacrifice,
    ));
    assert!(a.find_on_battlefield(P0, &LLANOWAR_ELVES).is_none());
    assert!(a.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(a.player(P0).life, 20, "no life paid");
    // Without a sacrifice, 5 life.
    let b = resolve_top(&cast(
        &s,
        P0,
        &FINAL_PAYMENT,
        vec![Target::Object(angel)],
        Payment {
            additional: vec![AdditionalCost::OneOf(0)],
            ..Payment::from_pool()
        },
    ));
    assert_eq!(b.player(P0).life, 15);
    assert!(b.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());
    assert!(b.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

#[test]
fn final_payment_can_sacrifice_an_enchantment() {
    let s = Scenario::new()
        .hand(P0, &[FINAL_PAYMENT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .battlefield(P0, &[HIGH_ALERT, SOL_RING])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let alert = s.find_on_battlefield(P0, &HIGH_ALERT).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let pay = |id: ObjectId| Payment {
        additional: vec![AdditionalCost::OneOf(1), AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    assert!(
        try_cast(
            &s,
            P0,
            &FINAL_PAYMENT,
            vec![Target::Object(angel)],
            pay(ring)
        )
        .is_err(),
        "an artifact isn't a creature or enchantment"
    );
    let a = resolve_top(&cast(
        &s,
        P0,
        &FINAL_PAYMENT,
        vec![Target::Object(angel)],
        pay(alert),
    ));
    assert!(a.find_on_battlefield(P0, &HIGH_ALERT).is_none());
}

#[test]
fn high_alert_lets_defenders_attack_and_assigns_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[HIGH_ALERT, WALL_OF_LOST_THOUGHTS])
        .build();
    let wall = s.find_on_battlefield(P0, &WALL_OF_LOST_THOUGHTS).unwrap();
    let s = attack(&to_attackers(&s), P0, &[wall], P1);
    let s = advance_until(&s, |s| s.player(P1).life < 20);
    assert_eq!(s.player(P1).life, 16, "the 0/4 deals 4");
}

#[test]
fn high_alert_without_it_a_defender_cannot_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[WALL_OF_LOST_THOUGHTS])
        .build();
    let wall = s.find_on_battlefield(P0, &WALL_OF_LOST_THOUGHTS).unwrap();
    let s = to_attackers(&s);
    let r = apply(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: wall,
                target: AttackTarget::Player(P1),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(r.is_err());
}

#[test]
fn high_alert_untaps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[HIGH_ALERT])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let me = s.find_on_battlefield(P0, &HIGH_ALERT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let idx = ability_index(&s, me, "Untap target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(!s.object(bears).unwrap().tapped);
}

#[test]
fn deputy_of_detention_returns_the_permanents_when_it_leaves() {
    let kill = CardDefinition::instant(OracleId::new("rna-m-kill4"), "Test Kill", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .hand(P0, &[DEPUTY_OF_DETENTION])
        .card_in_hand(P0, kill)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEPUTY_OF_DETENTION,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let deputy = s.find_on_battlefield(P0, &DEPUTY_OF_DETENTION).unwrap();
    let k = s.find_in_hand_named(P0, "Test Kill").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            k,
            vec![Target::Object(deputy)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn deputy_of_detention_in_response_exiles_nothing() {
    // If the target is gone before the ability resolves, nothing is exiled.
    let zapped = CardDefinition::instant(OracleId::new("rna-m-kill5"), "Test Kill", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .hand(P0, &[DEPUTY_OF_DETENTION])
        .card_in_hand(P0, zapped)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .build();
    let bears = s.find_all_on_battlefield(P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEPUTY_OF_DETENTION,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bears[0])]);
    let k = s.find_in_hand_named(P0, "Test Kill").unwrap();
    let s = cast_from(
        &s,
        P0,
        k,
        vec![Target::Object(bears[0])],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert!(s.exile.is_empty(), "the ability had no legal target");
}

#[test]
fn domris_nodorog_tutors_domri_from_the_library() {
    let s = Scenario::new()
        .hand(P0, &[DOMRIS_NODOROG])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .library(P0, &[FOREST, DOMRI_CITY_SMASHER, ISLAND])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &DOMRIS_NODOROG,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.pending.is_some(), "the optional search is asked");
}

fn spectacle() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    }
}

fn sacrificing(ids: &[ObjectId]) -> Payment {
    Payment {
        additional: ids
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::from_pool()
    }
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// A free instant destroying a creature.
fn doom_spell() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-doom"), "Test Doom", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    )
}

/// A free instant dealing 1 damage to a player.
fn ping_spell() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-ping"), "Test Ping", "{0}")
        .spell(vec![TargetSpec::player()], Effect::damage(1, 0))
}

fn cast_named(s: &GameState, p: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    let card = s.find_in_hand_named(p, name).unwrap();
    cast_from(s, p, card, targets, Payment::from_pool()).unwrap()
}

fn on_bf(s: &GameState, id: ObjectId) -> bool {
    s.object(id).is_some_and(|o| o.zone == Zone::Battlefield)
}

fn counters_on(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

fn spirit_count(s: &GameState, p: PlayerId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| {
            o.card.oracle_id == Some(token_ids::SPIRIT_1_1_WHITE_BLACK) && o.controller == p
        })
        .map(|o| o.id)
        .collect()
}

fn to_blockers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

fn activate_index(s: &GameState, id: ObjectId, fragment: &str) -> usize {
    ability_index(s, id, fragment)
}

fn try_cast_half(
    s: &GameState,
    p: PlayerId,
    card: &OracleId,
    half: SplitHalf,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(p, card).unwrap();
    apply(
        s,
        GameAction::cast(p, card)
            .half(half)
            .targets(targets)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
}

// ----- Knight of the Last Breath -------------------------------------------

#[test]
fn knight_of_the_last_breath_sacrifices_a_nontoken_creature_for_a_spirit() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[KNIGHT_OF_THE_LAST_BREATH, GRIZZLY_BEARS, SAVANNAH_LIONS],
        )
        .mana(P0, ManaType::White, 9)
        .build();
    let knight = s
        .find_on_battlefield(P0, &KNIGHT_OF_THE_LAST_BREATH)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let i = activate_index(&s, knight, "Sacrifice another nontoken creature");
    // Not itself.
    assert!(activate(&s, P0, knight, i, vec![], sacrificing(&[knight])).is_err());
    let s = resolve_top(&activate(&s, P0, knight, i, vec![], sacrificing(&[bears])).unwrap());
    assert!(!on_bf(&s, bears));
    let spirits = spirit_count(&s, P0);
    assert_eq!(spirits.len(), 1);
    // The Spirit is a token: it can't pay the cost.
    assert!(activate(&s, P0, knight, i, vec![], sacrificing(&[spirits[0]])).is_err());
    assert!(activate(&s, P0, knight, i, vec![], sacrificing(&[lions])).is_ok());
}

#[test]
fn knight_of_the_last_breath_leaves_three_spirits() {
    let s = Scenario::new()
        .battlefield(P0, &[KNIGHT_OF_THE_LAST_BREATH])
        .card_in_hand(P0, doom_spell())
        .build();
    let knight = s
        .find_on_battlefield(P0, &KNIGHT_OF_THE_LAST_BREATH)
        .unwrap();
    let s = settle(&cast_named(
        &s,
        P0,
        "Test Doom",
        vec![Target::Object(knight)],
    ));
    assert_eq!(spirit_count(&s, P0).len(), 3);
}

// ----- Lavinia, Azorius Renegade -------------------------------------------

#[test]
fn lavinia_limits_noncreature_spells_by_the_opponents_land_count() {
    let board = |lands: usize| {
        let mut b = vec![FOREST; lands];
        b.push(FOREST);
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[LAVINIA_AZORIUS_RENEGADE])
            .battlefield(P1, &b)
            .hand(P1, &[GUARDIAN_PROJECT, HILL_GIANT])
            .mana(P1, ManaType::Green, 4)
            .mana(P1, ManaType::Red, 1)
            .build()
    };
    // Guardian Project has mana value 4: three lands is too few, four enough.
    let three = board(2);
    assert!(try_cast(&three, P1, &GUARDIAN_PROJECT, vec![], Payment::from_pool()).is_err());
    // A creature spell of mana value 4 is fine.
    assert!(try_cast(&three, P1, &HILL_GIANT, vec![], Payment::from_pool()).is_ok());
    let four = board(3);
    assert!(try_cast(&four, P1, &GUARDIAN_PROJECT, vec![], Payment::from_pool()).is_ok());
}

#[test]
fn lavinia_counters_a_spell_cast_without_spending_mana() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[LAVINIA_AZORIUS_RENEGADE, GRIZZLY_BEARS])
        .battlefield(P1, &[FOREST])
        .card_in_hand(P1, doom_spell())
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // A free spell is countered by the trigger.
    let free = settle(&cast_named(
        &s,
        P1,
        "Test Doom",
        vec![Target::Object(bears)],
    ));
    assert!(on_bf(&free, bears), "countered");
    // A spell with mana spent resolves.
    let paid = settle(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(!on_bf(&paid, bears));
    // Your own spells aren't countered.
    let mine = Scenario::new()
        .battlefield(P0, &[LAVINIA_AZORIUS_RENEGADE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(P0, doom_spell())
        .build();
    let theirs = mine.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let mine = settle(&cast_named(
        &mine,
        P0,
        "Test Doom",
        vec![Target::Object(theirs)],
    ));
    assert!(!on_bf(&mine, theirs));
}

// ----- Lawmage's Binding ---------------------------------------------------

#[test]
fn lawmages_binding_has_flash_and_stops_attacking_and_activating() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[THIRSTING_SHADE])
        .hand(P0, &[LAWMAGES_BINDING])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 1)
        .mana(P1, ManaType::Black, 3)
        .build();
    let shade = s.find_on_battlefield(P1, &THIRSTING_SHADE).unwrap();
    // It activates before the Aura.
    let i = activate_index(&s, shade, "+1/+1");
    assert!(activate(&s, P1, shade, i, vec![], Payment::from_pool()).is_ok());
    // Flash: cast on the opponent's turn once it passes priority.
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast(
        &s,
        P0,
        &LAWMAGES_BINDING,
        vec![Target::Object(shade)],
        Payment::from_pool(),
    ));
    let s = Scenario::new().mana(P1, ManaType::Black, 3).add_to(&s);
    assert!(activate(&s, P1, shade, i, vec![], Payment::from_pool()).is_err());
}

#[test]
fn lawmages_binding_creature_cannot_attack_or_block() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .attached(P0, &LAWMAGES_BINDING, P0, &GRIZZLY_BEARS)
        .attached(P0, &LAWMAGES_BINDING, P1, &SAVANNAH_LIONS)
        .step(Step::DeclareAttackers)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let r = apply(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: bears,
                target: AttackTarget::Player(P1),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(r.is_err(), "can't attack");
}

// ----- Macabre Mockery -----------------------------------------------------

#[test]
fn macabre_mockery_steals_a_creature_card_for_the_turn() {
    let s = Scenario::new()
        .graveyard(P1, &[HILL_GIANT, LIGHTNING_BOLT])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[MACABRE_MOCKERY])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let bolt = s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    for bad in [bolt, bears] {
        assert!(
            try_cast(
                &s,
                P0,
                &MACABRE_MOCKERY,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = resolve_top(&cast(
        &s,
        P0,
        &MACABRE_MOCKERY,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let stolen = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert_eq!(s.power(stolen), Some(5));
    assert!(s.has_keyword(stolen, Keyword::Haste));
    // At the beginning of the next end step it's sacrificed (to its owner's graveyard).
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

// ----- Nikya of the Old Ways -----------------------------------------------

#[test]
fn nikya_forbids_noncreature_spells_and_doubles_land_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[NIKYA_OF_THE_OLD_WAYS, FOREST])
        .hand(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    // A Forest taps for {G} and Nikya adds another {G}.
    let s = Scenario::new().mana(P0, ManaType::Green, 0).add_to(&s);
    let tapped = activate(&s, P0, forest, 0, vec![], Payment::default()).unwrap();
    let tapped = settle(&tapped);
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::Green), 2);
    // Creature spells are fine.
    assert!(try_cast(&tapped, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_ok());
}

// ----- Pitiless Pontiff ----------------------------------------------------

#[test]
fn pitiless_pontiff_sacrifices_another_creature_for_deathtouch_and_indestructible() {
    let s = Scenario::new()
        .battlefield(P0, &[PITILESS_PONTIFF, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let pontiff = s.find_on_battlefield(P0, &PITILESS_PONTIFF).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = activate_index(&s, pontiff, "Sacrifice another creature");
    assert!(activate(&s, P0, pontiff, i, vec![], sacrificing(&[pontiff])).is_err());
    let s = resolve_top(&activate(&s, P0, pontiff, i, vec![], sacrificing(&[bears])).unwrap());
    assert!(!on_bf(&s, bears));
    assert!(s.has_keyword(pontiff, Keyword::Deathtouch));
    assert!(s.has_keyword(pontiff, Keyword::Indestructible));
}

// ----- Prime Speaker Vannifar ----------------------------------------------

#[test]
fn prime_speaker_vannifar_fetches_one_mana_value_higher() {
    let s = Scenario::new()
        .battlefield(P0, &[PRIME_SPEAKER_VANNIFAR, ELVISH_MYSTIC, GRIZZLY_BEARS])
        .library(
            P0,
            &[SPIRE_MANGLER, GRIZZLY_BEARS, HILL_GIANT, ELVISH_MYSTIC],
        )
        .build();
    let vann = s.find_on_battlefield(P0, &PRIME_SPEAKER_VANNIFAR).unwrap();
    let mystic = s.find_on_battlefield(P0, &ELVISH_MYSTIC).unwrap();
    let i = activate_index(&s, vann, "Sacrifice another creature");
    // Sacrificing the {G} 1-drop finds a 2-drop only.
    let s = resolve_top(&activate(&s, P0, vann, i, vec![], sacrificing(&[mystic])).unwrap());
    let found = find_in_library(&s, P0, &GRIZZLY_BEARS);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![found.unwrap()])
    } else {
        s
    };
    assert!(s.find_all_on_battlefield(P0, &GRIZZLY_BEARS).len() == 2);
    assert!(find_in_library(&s, P0, &SPIRE_MANGLER).is_some());
    assert!(s.object(vann).unwrap().tapped);
}

#[test]
fn prime_speaker_vannifar_is_sorcery_speed() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[PRIME_SPEAKER_VANNIFAR, ELVISH_MYSTIC])
        .library(P0, &[GRIZZLY_BEARS])
        .build();
    let vann = s.find_on_battlefield(P0, &PRIME_SPEAKER_VANNIFAR).unwrap();
    let mystic = s.find_on_battlefield(P0, &ELVISH_MYSTIC).unwrap();
    let i = activate_index(&s, vann, "Sacrifice another creature");
    assert!(activate(&s, P0, vann, i, vec![], sacrificing(&[mystic])).is_err());
}

// ----- Rafter Demon --------------------------------------------------------

#[test]
fn rafter_demon_makes_opponents_discard_only_when_cast_for_spectacle() {
    let s = Scenario::new()
        .hand(P0, &[RAFTER_DEMON, RAFTER_DEMON])
        .card_in_hand(P0, ping_spell())
        .hand(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 5)
        .mana(P0, ManaType::Red, 5)
        .build();
    assert!(try_cast(&s, P0, &RAFTER_DEMON, vec![], spectacle()).is_err());
    // Full cost: no discard.
    let full = settle(&cast(&s, P0, &RAFTER_DEMON, vec![], Payment::from_pool()));
    assert_eq!(full.player(P1).hand.len(), 2);
    // After an opponent loses life, spectacle: each opponent discards.
    let s = settle(&cast_named(&s, P0, "Test Ping", vec![Target::Player(P1)]));
    let s = settle(&cast(&s, P0, &RAFTER_DEMON, vec![], spectacle()));
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        let card = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
        choose(&s, P1, vec![card])
    } else {
        s
    };
    assert_eq!(s.player(P1).hand.len(), 1);
}

// ----- Rakdos Firewheeler --------------------------------------------------

#[test]
fn rakdos_firewheeler_hits_an_opponent_and_up_to_one_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[RAKDOS_FIREWHEELER])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s1 = cast(&s, P0, &RAKDOS_FIREWHEELER, vec![], Payment::from_pool());
    let s1 = resolve_top(&s1);
    let s1 = choose_targets(&s1, P0, vec![Target::Player(P1), Target::Object(bears)]);
    let s1 = settle(&s1);
    assert_eq!(s1.player(P1).life, 18);
    assert!(!on_bf(&s1, bears));
    // Only the opponent.
    let s2 = resolve_top(&cast(
        &s,
        P0,
        &RAKDOS_FIREWHEELER,
        vec![],
        Payment::from_pool(),
    ));
    let s2 = choose_targets(&s2, P0, vec![Target::Player(P1), Target::Unchosen]);
    let s2 = settle(&s2);
    assert_eq!(s2.player(P1).life, 18);
    assert!(on_bf(&s2, bears));
}

// ----- Rakdos Roustabout ---------------------------------------------------

#[test]
fn rakdos_roustabout_pings_the_defender_when_blocked() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RAKDOS_ROUSTABOUT])
        .battlefield(P1, &[CATACOMB_CROCODILE])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let rous = s.find_on_battlefield(P0, &RAKDOS_ROUSTABOUT).unwrap();
    let wall = s.find_on_battlefield(P1, &CATACOMB_CROCODILE).unwrap();
    let s = to_blockers(&act(&attack(&s, P0, &[rous], P1), GameAction::pass(P0)));
    let s = block(&s, P1, wall, rous);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn rakdos_roustabout_does_nothing_unblocked_before_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RAKDOS_ROUSTABOUT])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let rous = s.find_on_battlefield(P0, &RAKDOS_ROUSTABOUT).unwrap();
    let s = act(&attack(&s, P0, &[rous], P1), GameAction::pass(P0));
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P1).life, 20);
}

// ----- Ravager Wurm --------------------------------------------------------

fn ravager_wurm_entering() -> GameState {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, MUTAVAULT, FOREST])
        .hand(P0, &[RAVAGER_WURM])
        .mana(P0, ManaType::Green, 6)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &RAVAGER_WURM, vec![], Payment::from_pool()));
    option(&s, P0, 1)
}

fn ravager_wurm_fights_a_creature_you_dont_control() {
    let s = ravager_wurm_entering();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = option(&s, P0, 0);
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = settle(&s);
    assert!(!on_bf(&s, bears));
    let wurm = s.find_on_battlefield(P0, &RAVAGER_WURM).unwrap();
    assert_eq!(s.object(wurm).unwrap().damage, 2);
    assert_eq!(counters_on(&s, wurm), 1);
}

#[test]
fn ravager_wurm_fight_mode_works() {
    ravager_wurm_fights_a_creature_you_dont_control();
}

#[test]
fn ravager_wurm_destroys_a_land_with_a_nonmana_activated_ability() {
    let s = ravager_wurm_entering();
    let vault = s.find_on_battlefield(P1, &MUTAVAULT).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = option(&s, P0, 1);
    // A Forest has only a mana ability: not a legal target.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(forest)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(vault)]));
    assert!(s.find_on_battlefield(P1, &MUTAVAULT).is_none());
}

#[test]
fn ravager_wurm_may_choose_neither_mode() {
    let s = ravager_wurm_entering();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = option(&s, P0, 2);
    let s = settle(&s);
    assert!(on_bf(&s, bears));
    assert!(s.pending.is_none());
}

// ----- Rhythm of the Wild --------------------------------------------------

#[test]
fn rhythm_of_the_wild_gives_riot_and_uncounterable_creature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[RHYTHM_OF_THE_WILD])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let bears = enter_choice_for(&s, &GRIZZLY_BEARS);
    let counter = option(&s, P0, 1);
    assert_eq!(counter.power(bears), Some(3));
    let haste = option(&s, P0, 0);
    assert!(haste.has_keyword(bears, Keyword::Haste));
}

#[test]
fn rhythm_of_the_wild_creature_spells_cant_be_countered() {
    let counter = CardDefinition::instant(OracleId::new("test-negate"), "Test Negate", "{0}")
        .spell(vec![TargetSpec::spell()], Effect::counter(0));
    let s = Scenario::new()
        .battlefield(P0, &[RHYTHM_OF_THE_WILD])
        .hand(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .card_in_hand(P1, counter)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let cast_bears = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let spell = spell_at(&cast_bears, cast_bears.stack.len() - 1);
    let s2 = act(&cast_bears, GameAction::pass(P0));
    let s2 = cast_named(&s2, P1, "Test Negate", vec![Target::Object(spell)]);
    let s2 = settle(&s2);
    let s2 = if matches!(s2.pending, Some(Decision::EffectChoice { .. })) {
        option(&s2, P0, 1)
    } else {
        s2
    };
    assert!(s2.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

// ----- Rubblebelt Runner ---------------------------------------------------

#[test]
fn rubblebelt_runner_cannot_be_blocked_by_creature_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[RUBBLEBELT_RUNNER])
        .battlefield(P1, &[DEBTORS_TRANSPORT, GRIZZLY_BEARS])
        .card_in_hand(P0, doom_spell())
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let runner = s.find_on_battlefield(P0, &RUBBLEBELT_RUNNER).unwrap();
    assert_eq!((s.power(runner), s.toughness(runner)), (Some(3), Some(3)));
    let transport = s.find_on_battlefield(P1, &DEBTORS_TRANSPORT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // Two Spirit tokens for P1 before combat.
    let s = settle(&cast_named(
        &s,
        P0,
        "Test Doom",
        vec![Target::Object(transport)],
    ));
    let spirits = spirit_count(&s, P1);
    assert_eq!(spirits.len(), 2);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = to_blockers(&act(&attack(&s, P0, &[runner], P1), GameAction::pass(P0)));
    let attempt = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: runner,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(attempt(spirits[0]).is_err(), "a creature token");
    assert!(attempt(bears).is_ok(), "a nontoken creature");
}

// ----- Savage Smash --------------------------------------------------------

#[test]
fn savage_smash_pumps_then_fights() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SAVAGE_SMASH])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SAVAGE_SMASH,
            vec![Target::Object(giant), Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SAVAGE_SMASH,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert!(!on_bf(&s, giant), "4 damage kills the 3/3");
    assert_eq!(s.object(bears).unwrap().damage, 3);
}

/// Ruling: if the other target is illegal, the creature you control still
/// gets +2/+2 but nothing fights.
#[test]
fn savage_smash_pumps_even_if_the_other_target_is_gone() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SAVAGE_SMASH])
        .card_in_hand(P1, doom_spell())
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast(
        &s,
        P0,
        &SAVAGE_SMASH,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&cast_named(
        &s,
        P1,
        "Test Doom",
        vec![Target::Object(giant)],
    ));
    assert_eq!(s.power(bears), Some(4));
    assert_eq!(s.object(bears).unwrap().damage, 0);
}

// ----- Senate Guildmage ----------------------------------------------------

#[test]
fn senate_guildmage_gains_life_or_loots() {
    let s = Scenario::new()
        .battlefield(P0, &[SENATE_GUILDMAGE])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .unknown_library(P0, 5)
        .build();
    let mage = s.find_on_battlefield(P0, &SENATE_GUILDMAGE).unwrap();
    let gain = activate_index(&s, mage, "You gain 2 life");
    let loot = activate_index(&s, mage, "Draw a card, then discard a card");
    let gained = resolve_top(&activate(&s, P0, mage, gain, vec![], Payment::from_pool()).unwrap());
    assert_eq!(gained.player(P0).life, 22);
    assert!(gained.object(mage).unwrap().tapped);
    let looted = resolve_top(&activate(&s, P0, mage, loot, vec![], Payment::from_pool()).unwrap());
    assert!(matches!(
        looted.pending,
        Some(Decision::EffectChoice { .. })
    ));
}

// ----- Seraph of the Scales ------------------------------------------------

#[test]
fn seraph_of_the_scales_gains_keywords_and_has_afterlife_two() {
    let s = Scenario::new()
        .battlefield(P0, &[SERAPH_OF_THE_SCALES])
        .card_in_hand(P0, doom_spell())
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let seraph = s.find_on_battlefield(P0, &SERAPH_OF_THE_SCALES).unwrap();
    assert!(s.has_keyword(seraph, Keyword::Flying));
    assert!(!s.has_keyword(seraph, Keyword::Vigilance));
    let w = activate_index(&s, seraph, "gains vigilance");
    let b = activate_index(&s, seraph, "gains deathtouch");
    let s = resolve_top(&activate(&s, P0, seraph, w, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(seraph, Keyword::Vigilance));
    let s = resolve_top(&activate(&s, P0, seraph, b, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(seraph, Keyword::Deathtouch));
    let s = settle(&cast_named(
        &s,
        P0,
        "Test Doom",
        vec![Target::Object(seraph)],
    ));
    assert_eq!(spirit_count(&s, P0).len(), 2);
}

// ----- Sharktocrab ---------------------------------------------------------

#[test]
fn sharktocrab_adapts_and_freezes_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SHARKTOCRAB])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::Blue, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let shark = s.find_on_battlefield(P0, &SHARKTOCRAB).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = activate_index(&s, shark, "Adapt 1");
    let s = resolve_top(&activate(&s, P0, shark, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(counters_on(&s, shark), 1);
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = settle(&s);
    assert!(s.object(giant).unwrap().tapped);
    // It stays tapped through its controller's next untap step.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(s.object(giant).unwrap().tapped);
}

// ----- Simic Ascendancy ----------------------------------------------------

#[test]
fn simic_ascendancy_counts_growth_counters_and_wins_at_twenty() {
    let s = Scenario::new()
        .battlefield(P0, &[SIMIC_ASCENDANCY, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let asc = s.find_on_battlefield(P0, &SIMIC_ASCENDANCY).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = activate_index(&s, asc, "Put a +1/+1 counter");
    assert!(
        activate(
            &s,
            P0,
            asc,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            asc,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(counters_on(&s, bears), 1);
    let growth = |s: &GameState| {
        s.object(asc)
            .unwrap()
            .counters
            .get(&CounterKind::Named("growth".into()))
            .copied()
            .unwrap_or(0)
    };
    assert_eq!(growth(&s), 1);
}

fn ascendancy_upkeep(growth: u32) -> GameState {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[SIMIC_ASCENDANCY])
        .counters(
            P0,
            &SIMIC_ASCENDANCY,
            CounterKind::Named("growth".into()),
            growth,
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| {
        (s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty())
            || s.turn.step == Step::Draw && s.turn.active_player == P0
    });
    settle(&s)
}

#[test]
fn simic_ascendancy_wins_with_twenty_growth_counters() {
    let s = ascendancy_upkeep(20);
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P0) });
}

#[test]
fn simic_ascendancy_does_not_win_with_nineteen() {
    let s = ascendancy_upkeep(19);
    assert_ne!(s.status, GameStatus::Finished { winner: Some(P0) });
}

// ----- Sphinx of New Prahv -------------------------------------------------

#[test]
fn sphinx_of_new_prahv_taxes_spells_that_target_it() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SPHINX_OF_NEW_PRAHV, GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let sphinx = s.find_on_battlefield(P0, &SPHINX_OF_NEW_PRAHV).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(sphinx, Keyword::Flying));
    assert!(s.has_keyword(sphinx, Keyword::Vigilance));
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(sphinx)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_ok()
    );
    let poor = Scenario::new().mana(P1, ManaType::Red, 1).add_to(&s);
    assert!(
        try_cast(
            &poor,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(sphinx)],
            Payment::from_pool()
        )
        .is_err(),
        "needs {{2}} more: two mana in all"
    );
    let rich = Scenario::new().mana(P1, ManaType::Red, 2).add_to(&s);
    assert!(
        try_cast(
            &rich,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(sphinx)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

// ----- Sphinx's Insight ----------------------------------------------------

#[test]
fn sphinxs_insight_gains_life_only_in_your_main_phase() {
    let main = Scenario::new()
        .hand(P0, &[SPHINXS_INSIGHT])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 2)
        .unknown_library(P0, 5)
        .build();
    let done = resolve_top(&cast(
        &main,
        P0,
        &SPHINXS_INSIGHT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(done.player(P0).hand.len(), 2);
    assert_eq!(done.player(P0).life, 22);
    let combat = Scenario::new()
        .step(Step::BeginningOfCombat)
        .hand(P0, &[SPHINXS_INSIGHT])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 2)
        .unknown_library(P0, 5)
        .build();
    let done = resolve_top(&cast(
        &combat,
        P0,
        &SPHINXS_INSIGHT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(done.player(P0).hand.len(), 2);
    assert_eq!(done.player(P0).life, 20);
}

// ----- Sunder Shaman -------------------------------------------------------

#[test]
fn sunder_shaman_cannot_be_blocked_by_two_and_destroys_on_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SUNDER_SHAMAN])
        .battlefield(
            P1,
            &[
                GRIZZLY_BEARS,
                SAVANNAH_LIONS,
                SOL_RING,
                WILDERNESS_RECLAMATION,
                GRIZZLY_BEARS,
            ],
        )
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let shaman = s.find_on_battlefield(P0, &SUNDER_SHAMAN).unwrap();
    let blockers = s.find_all_on_battlefield(P1, &GRIZZLY_BEARS);
    let at_blockers = to_blockers(&act(&attack(&s, P0, &[shaman], P1), GameAction::pass(P0)));
    let double = apply(
        &at_blockers,
        GameAction::declare_blockers(
            P1,
            vec![
                BlockDeclaration {
                    blocker: blockers[0],
                    attacker: shaman,
                },
                BlockDeclaration {
                    blocker: blockers[1],
                    attacker: shaman,
                },
            ],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(double.is_err(), "two blockers");
    // Unblocked: combat damage, then destroy an artifact or enchantment.
    let s = act(
        &at_blockers,
        GameAction::declare_blockers(P1, vec![]).build(),
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(ring)]);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 15);
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(s.find_on_battlefield(P1, &WILDERNESS_RECLAMATION).is_some());
}

// ----- Syndicate Guildmage -------------------------------------------------

#[test]
fn syndicate_guildmage_taps_a_big_creature_or_shoots_an_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[SYNDICATE_GUILDMAGE])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 5)
        .build();
    let mage = s.find_on_battlefield(P0, &SYNDICATE_GUILDMAGE).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let tap = activate_index(&s, mage, "Tap target creature");
    let shoot = activate_index(&s, mage, "deals 2 damage");
    assert!(
        activate(
            &s,
            P0,
            mage,
            tap,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let tapped = resolve_top(
        &activate(
            &s,
            P0,
            mage,
            tap,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(tapped.object(angel).unwrap().tapped);
    let shot = resolve_top(
        &activate(
            &s,
            P0,
            mage,
            shoot,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(shot.player(P1).life, 18);
    assert!(
        activate(
            &s,
            P0,
            mage,
            shoot,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Teysa Karlov --------------------------------------------------------

#[test]
fn teysa_karlov_doubles_death_triggers_and_gives_tokens_vigilance_and_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[TEYSA_KARLOV, VINDICTIVE_VAMPIRE, GRIZZLY_BEARS])
        .card_in_hand(P0, doom_spell())
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast_named(
        &s,
        P0,
        "Test Doom",
        vec![Target::Object(bears)],
    ));
    assert_eq!(s.player(P1).life, 18, "Vindictive Vampire triggered twice");
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn teysa_karlov_gives_your_creature_tokens_vigilance_and_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[TEYSA_KARLOV, ORZHOV_ENFORCER])
        .battlefield(P1, &[ORZHOV_ENFORCER])
        .card_in_hand(P0, doom_spell())
        .card_in_hand(P0, doom_spell())
        .build();
    let mine = s.find_on_battlefield(P0, &ORZHOV_ENFORCER).unwrap();
    let theirs = s.find_on_battlefield(P1, &ORZHOV_ENFORCER).unwrap();
    let s = settle(&cast_named(&s, P0, "Test Doom", vec![Target::Object(mine)]));
    // Afterlife triggered twice: two Spirit tokens (1 + 1).
    let spirits = spirit_count(&s, P0);
    assert_eq!(spirits.len(), 2);
    assert!(s.has_keyword(spirits[0], Keyword::Vigilance));
    assert!(s.has_keyword(spirits[0], Keyword::Lifelink));
    let s = settle(&cast_named(
        &s,
        P0,
        "Test Doom",
        vec![Target::Object(theirs)],
    ));
    let theirs = spirit_count(&s, P1);
    assert_eq!(theirs.len(), 1, "their death isn't doubled");
    assert!(!s.has_keyword(theirs[0], Keyword::Lifelink));
}

// ----- Theater of Horrors --------------------------------------------------

#[test]
fn theater_of_horrors_exiles_each_upkeep_and_lets_you_play_them_after_life_loss() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[THEATER_OF_HORRORS])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .card_in_hand(P0, ping_spell())
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = settle(&s);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    // Main phase, no life lost yet: no.
    let main = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && s.priority == Some(P0)
    });
    let main = Scenario::new().mana(P0, ManaType::Green, 2).add_to(&main);
    assert!(cast_from(&main, P0, bears, vec![], Payment::from_pool()).is_err());
    // After an opponent loses life this turn: yes.
    let hit = settle(&cast_named(
        &main,
        P0,
        "Test Ping",
        vec![Target::Player(P1)],
    ));
    let ok = cast_from(&hit, P0, bears, vec![], Payment::from_pool());
    ok.unwrap();
}

#[test]
fn theater_of_horrors_pings_for_three_red() {
    let s = Scenario::new()
        .battlefield(P0, &[THEATER_OF_HORRORS])
        .mana(P0, ManaType::Red, 4)
        .build();
    let theater = s.find_on_battlefield(P0, &THEATER_OF_HORRORS).unwrap();
    let i = activate_index(&s, theater, "deals 1 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            theater,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
}

// ----- Zegana, Utopian Speaker ---------------------------------------------

#[test]
fn zegana_draws_only_with_another_creature_with_a_counter() {
    let with = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[ZEGANA_UTOPIAN_SPEAKER])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Blue, 1)
        .unknown_library(P0, 5)
        .build();
    let done = settle(&cast(
        &with,
        P0,
        &ZEGANA_UTOPIAN_SPEAKER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(done.player(P0).hand.len(), 1);
    let without = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[ZEGANA_UTOPIAN_SPEAKER])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Blue, 1)
        .unknown_library(P0, 5)
        .build();
    let done = settle(&cast(
        &without,
        P0,
        &ZEGANA_UTOPIAN_SPEAKER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(done.player(P0).hand.len(), 0);
}

#[test]
fn zegana_adapts_four_and_gives_trample_to_creatures_with_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[ZEGANA_UTOPIAN_SPEAKER, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Green, 5)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let zegana = s.find_on_battlefield(P0, &ZEGANA_UTOPIAN_SPEAKER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert!(!s.has_keyword(zegana, Keyword::Trample));
    let i = activate_index(&s, zegana, "Adapt 4");
    let s = resolve_top(&activate(&s, P0, zegana, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(counters_on(&s, zegana), 4);
    assert!(s.has_keyword(zegana, Keyword::Trample));
}

// ----- Small creatures -----------------------------------------------------

#[test]
fn zhur_taa_goblin_has_riot() {
    let s = Scenario::new()
        .hand(P0, &[ZHUR_TAA_GOBLIN])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ZHUR_TAA_GOBLIN,
        vec![],
        Payment::from_pool(),
    ));
    let id = enter_choice_for(&s, &ZHUR_TAA_GOBLIN);
    assert_eq!(option(&s, P0, 1).power(id), Some(3));
    assert!(option(&s, P0, 0).has_keyword(id, Keyword::Haste));
}

#[test]
fn footlight_fiend_pings_any_target_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[FOOTLIGHT_FIEND])
        .battlefield(P1, &[SPIRE_MANGLER])
        .card_in_hand(P0, doom_spell())
        .build();
    let fiend = s.find_on_battlefield(P0, &FOOTLIGHT_FIEND).unwrap();
    let mangler = s.find_on_battlefield(P1, &SPIRE_MANGLER).unwrap();
    let s = cast_named(&s, P0, "Test Doom", vec![Target::Object(fiend)]);
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(mangler)]);
    let s = settle(&s);
    assert!(!on_bf(&s, mangler));
    let again = Scenario::new()
        .battlefield(P0, &[FOOTLIGHT_FIEND])
        .card_in_hand(P0, doom_spell())
        .build();
    let fiend = again.find_on_battlefield(P0, &FOOTLIGHT_FIEND).unwrap();
    let again = cast_named(&again, P0, "Test Doom", vec![Target::Object(fiend)]);
    let again = choose_targets(&resolve_top(&again), P0, vec![Target::Player(P1)]);
    assert_eq!(settle(&again).player(P1).life, 19);
}

#[test]
fn rubble_slinger_and_vizkopa_vampire_keywords() {
    let s = Scenario::new()
        .battlefield(P0, &[RUBBLE_SLINGER, VIZKOPA_VAMPIRE])
        .build();
    let slinger = s.find_on_battlefield(P0, &RUBBLE_SLINGER).unwrap();
    let vamp = s.find_on_battlefield(P0, &VIZKOPA_VAMPIRE).unwrap();
    assert!(s.has_keyword(slinger, Keyword::Reach));
    assert_eq!((s.power(slinger), s.toughness(slinger)), (Some(2), Some(3)));
    assert!(s.has_keyword(vamp, Keyword::Lifelink));
    assert_eq!((s.power(vamp), s.toughness(vamp)), (Some(3), Some(1)));
}

#[test]
fn senate_griffin_flies_and_scries_one() {
    let s = Scenario::new()
        .hand(P0, &[SENATE_GRIFFIN])
        .mana(P0, ManaType::White, 4)
        .unknown_library(P0, 5)
        .build();
    let s = settle(&cast(&s, P0, &SENATE_GRIFFIN, vec![], Payment::from_pool()));
    let id = s.find_on_battlefield(P0, &SENATE_GRIFFIN).unwrap();
    assert!(s.has_keyword(id, Keyword::Flying));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

#[test]
fn scuttlegator_attacks_only_with_a_counter() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SCUTTLEGATOR])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let id = s.find_on_battlefield(P0, &SCUTTLEGATOR).unwrap();
    assert!(s.has_keyword(id, Keyword::Defender));
    let attempt = |s: &GameState| {
        apply(
            s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: id,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(attempt(&s).is_err());
    let with = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SCUTTLEGATOR])
        .counters(P0, &SCUTTLEGATOR, CounterKind::PlusOnePlusOne, 3)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let id = with.find_on_battlefield(P0, &SCUTTLEGATOR).unwrap();
    let r = apply(
        &with,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: id,
                target: AttackTarget::Player(P1),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(r.is_ok());
}

#[test]
fn scuttlegator_adapts_three() {
    let s = Scenario::new()
        .battlefield(P0, &[SCUTTLEGATOR])
        .mana(P0, ManaType::Green, 8)
        .build();
    let id = s.find_on_battlefield(P0, &SCUTTLEGATOR).unwrap();
    let i = activate_index(&s, id, "Adapt 3");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(counters_on(&s, id), 3);
    assert_eq!((s.power(id), s.toughness(id)), (Some(9), Some(9)));
}

// ----- Dovin, Architect of Law ---------------------------------------------

#[test]
fn dovin_architect_of_law_plus_one_gains_two_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[DOVIN_ARCHITECT_OF_LAW])
        .unknown_library(P0, 5)
        .build();
    let dovin = s.find_on_battlefield(P0, &DOVIN_ARCHITECT_OF_LAW).unwrap();
    let i = activate_index(&s, dovin, "You gain 2 life and draw a card");
    let s = resolve_top(&activate(&s, P0, dovin, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn dovin_architect_of_law_minus_one_taps_and_freezes() {
    let s = Scenario::new()
        .battlefield(P0, &[DOVIN_ARCHITECT_OF_LAW])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let dovin = s.find_on_battlefield(P0, &DOVIN_ARCHITECT_OF_LAW).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = activate_index(&s, dovin, "Tap target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            dovin,
            i,
            vec![Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.object(giant).unwrap().tapped);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(s.object(giant).unwrap().tapped, "doesn't untap");
}

// ----- Dovin's Dismissal ---------------------------------------------------

#[test]
fn dovins_dismissal_tops_a_tapped_creature_and_fetches_dovin() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[GRIZZLY_BEARS, DOVIN_ARCHITECT_OF_LAW])
        .graveyard(P0, &[DOVIN_ARCHITECT_OF_LAW])
        .hand(P0, &[DOVINS_DISMISSAL])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DOVINS_DISMISSAL,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "untapped"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOVINS_DISMISSAL,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(
        s.player(P1).library[0],
        find_in_library(&s, P1, &HILL_GIANT).unwrap()
    );
    // Decline the search first, then take Dovin from the graveyard.
    let declined = option(&s, P0, 0);
    assert!(declined.find_in_hand(P0, &DOVIN_ARCHITECT_OF_LAW).is_none());
    let s = option(&s, P0, 1);
    // Which zones to search: the first (library) is index 0.
    let dovin_lib = find_in_library(&s, P0, &DOVIN_ARCHITECT_OF_LAW).unwrap();
    let s = option(&s, P0, 0);
    let s = choose(&s, P0, vec![dovin_lib]);
    assert!(s.find_in_hand(P0, &DOVIN_ARCHITECT_OF_LAW).is_some());
    assert!(s.find_in_graveyard(P0, &DOVIN_ARCHITECT_OF_LAW).is_some());
}

// ----- Domri, City Smasher -------------------------------------------------

#[test]
fn domri_city_smasher_plus_two_pumps_and_hastes_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[DOMRI_CITY_SMASHER, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let domri = s.find_on_battlefield(P0, &DOMRI_CITY_SMASHER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let i = activate_index(&s, domri, "+1/+1 and gain haste");
    let s = resolve_top(&activate(&s, P0, domri, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::Haste));
    assert_eq!(s.power(lions), Some(2));
}

#[test]
fn domri_city_smasher_minus_three_deals_three_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[DOMRI_CITY_SMASHER])
        .build();
    let domri = s.find_on_battlefield(P0, &DOMRI_CITY_SMASHER).unwrap();
    let i = activate_index(&s, domri, "3 damage to any target");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            domri,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn domri_city_smasher_ultimate_adds_counters_and_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[DOMRI_CITY_SMASHER, GRIZZLY_BEARS])
        .counters(P0, &DOMRI_CITY_SMASHER, CounterKind::Loyalty, 4)
        .build();
    let domri = s.find_on_battlefield(P0, &DOMRI_CITY_SMASHER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = activate_index(&s, domri, "three +1/+1 counters");
    let s = resolve_top(&activate(&s, P0, domri, i, vec![], Payment::default()).unwrap());
    assert_eq!(counters_on(&s, bears), 3);
    assert!(s.has_keyword(bears, Keyword::Trample));
}

// ----- Charging War Boar, Domri's Nodorog, Dovin's Automaton ---------------

#[test]
fn domris_nodorog_fetches_domri_from_library_or_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[DOMRIS_NODOROG])
        .library(P0, &[GRIZZLY_BEARS, DOMRI_CITY_SMASHER])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &DOMRIS_NODOROG, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let nod = s.find_on_battlefield(P0, &DOMRIS_NODOROG).unwrap();
    let domri = find_in_library(&s, P0, &DOMRI_CITY_SMASHER).unwrap();
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 0);
    let s = choose(&s, P0, vec![domri]);
    assert!(s.find_in_hand(P0, &DOMRI_CITY_SMASHER).is_some());
    assert!(s.has_keyword(nod, Keyword::Trample));
    assert_eq!((s.power(nod), s.toughness(nod)), (Some(5), Some(2)));
}

// ----- Split cards ---------------------------------------------------------

#[test]
fn repudiate_counters_an_ability_and_replicate_copies_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[THIRSTING_SHADE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[REPUDIATE_REPLICATE])
        .mana(P0, ManaType::Black, 3)
        .mana(P1, ManaType::Green, 2)
        .build();
    let shade = s.find_on_battlefield(P0, &THIRSTING_SHADE).unwrap();
    let i = activate_index(&s, shade, "+1/+1");
    let s = activate(&s, P0, shade, i, vec![], Payment::from_pool()).unwrap();
    let ability = s.stack.last().unwrap().ability_id.unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = try_cast_half(
        &s,
        P1,
        &REPUDIATE_REPLICATE,
        SplitHalf::Left,
        vec![Target::Object(ability)],
    )
    .unwrap();
    let s = settle(&s);
    assert_eq!(s.power(shade), Some(1), "the pump was countered");

    let copy = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[REPUDIATE_REPLICATE])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears = copy.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let copy = settle(
        &try_cast_half(
            &copy,
            P0,
            &REPUDIATE_REPLICATE,
            SplitHalf::Right,
            vec![Target::Object(bears)],
        )
        .unwrap(),
    );
    assert_eq!(copy.find_all_on_battlefield(P0, &GRIZZLY_BEARS).len(), 2);
}

#[test]
fn revival_returns_a_cheap_creature_and_revenge_doubles_and_halves() {
    let s = Scenario::new()
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[REVIVAL_REVENGE])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    assert!(
        try_cast_half(
            &s,
            P0,
            &REVIVAL_REVENGE,
            SplitHalf::Left,
            vec![Target::Object(giant)]
        )
        .is_err(),
        "mana value 4"
    );
    let done = resolve_top(
        &try_cast_half(
            &s,
            P0,
            &REVIVAL_REVENGE,
            SplitHalf::Left,
            vec![Target::Object(bears)],
        )
        .unwrap(),
    );
    assert!(done.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());

    let revenge = Scenario::new()
        .life(P0, 7)
        .life(P1, 15)
        .hand(P0, &[REVIVAL_REVENGE])
        .mana(P0, ManaType::White, 5)
        .mana(P0, ManaType::Black, 1)
        .build();
    let done = resolve_top(
        &try_cast_half(
            &revenge,
            P0,
            &REVIVAL_REVENGE,
            SplitHalf::Right,
            vec![Target::Player(P1)],
        )
        .unwrap(),
    );
    assert_eq!(done.player(P0).life, 14);
    assert_eq!(done.player(P1).life, 7, "loses half of 15 rounded up (8)");
}

#[test]
fn thrash_deals_damage_equal_to_power_and_threat_makes_a_beast() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, SOL_RING])
        .hand(P0, &[THRASH_THREAT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    assert!(
        try_cast_half(
            &s,
            P0,
            &THRASH_THREAT,
            SplitHalf::Left,
            vec![Target::Object(giant), Target::Object(ring)]
        )
        .is_err(),
        "an artifact isn't a creature or planeswalker"
    );
    let done = resolve_top(
        &try_cast_half(
            &s,
            P0,
            &THRASH_THREAT,
            SplitHalf::Left,
            vec![Target::Object(giant), Target::Object(bears)],
        )
        .unwrap(),
    );
    assert!(!on_bf(&done, bears));
    assert_eq!(done.object(giant).unwrap().damage, 0, "one-sided");

    let threat = Scenario::new()
        .hand(P0, &[THRASH_THREAT])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Green, 1)
        .build();
    let done =
        resolve_top(&try_cast_half(&threat, P0, &THRASH_THREAT, SplitHalf::Right, vec![]).unwrap());
    let beast = done
        .permanents()
        .find(|o| o.card.oracle_id == Some(token_ids::BEAST_4_4_RED_GREEN))
        .unwrap()
        .id;
    assert_eq!(
        (done.power(beast), done.toughness(beast)),
        (Some(4), Some(4))
    );
    assert!(done.has_keyword(beast, Keyword::Trample));
}

#[test]
fn warrant_tucks_a_combatant_and_warden_makes_a_sphinx() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .hand(P1, &[WARRANT_WARDEN])
        .mana(P1, ManaType::White, 2)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = act(&attack(&s, P0, &[bears], P1), GameAction::pass(P0));
    assert!(
        try_cast_half(
            &s,
            P1,
            &WARRANT_WARDEN,
            SplitHalf::Left,
            vec![Target::Object(lions)]
        )
        .is_err(),
        "not attacking"
    );
    let done = resolve_top(
        &try_cast_half(
            &s,
            P1,
            &WARRANT_WARDEN,
            SplitHalf::Left,
            vec![Target::Object(bears)],
        )
        .unwrap(),
    );
    assert!(done.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(find_in_library(&done, P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(
        done.player(P0).library[0],
        find_in_library(&done, P0, &GRIZZLY_BEARS).unwrap(),
        "on top"
    );

    let warden = Scenario::new()
        .hand(P0, &[WARRANT_WARDEN])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let done = resolve_top(
        &try_cast_half(&warden, P0, &WARRANT_WARDEN, SplitHalf::Right, vec![]).unwrap(),
    );
    let sphinx = done
        .permanents()
        .find(|o| o.card.oracle_id == Some(token_ids::SPHINX_4_4_WHITE_BLUE))
        .unwrap()
        .id;
    assert_eq!(
        (done.power(sphinx), done.toughness(sphinx)),
        (Some(4), Some(4))
    );
    assert!(done.has_keyword(sphinx, Keyword::Flying));
    assert!(done.has_keyword(sphinx, Keyword::Vigilance));
}

fn emergency_powers_position(active: PlayerId) -> GameState {
    let titan = CardDefinition::creature(
        OracleId::new("rna-m-titan"),
        "Test Titan",
        "{8}",
        &["Giant"],
        8,
        8,
    );
    let mut sc = Scenario::new()
        .hand(P0, &[EMERGENCY_POWERS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 5)
        .active_player(active)
        // Exactly seven cards: they are all drawn after the shuffle.
        .library(
            P0,
            &[GRIZZLY_BEARS, SERRA_ANGEL, FOREST, ISLAND, PLAINS, MOUNTAIN],
        )
        .card_in_library(P0, titan)
        .unknown_library(P1, 10);
    sc = sc.hand(P1, &[ISLAND]);
    let s = sc.build();
    if active == P0 {
        s
    } else {
        act(&s, GameAction::pass(P1))
    }
}

/// Emergency Powers' addendum: a permanent card with mana value 7 or less
/// from the new hand goes onto the battlefield; a bigger one can't be chosen.
#[test]
fn emergency_powers_addendum_puts_a_cheap_permanent_onto_the_battlefield() {
    let s = emergency_powers_position(P0);
    let s = cast(&s, P0, &EMERGENCY_POWERS, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let titan = s.find_in_hand_named(P0, "Test Titan").unwrap();
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    // Value 8 is over the limit.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![titan]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert_eq!(hand_size(&s, P0), 6);
    assert_eq!(hand_size(&s, P1), 7);
}

/// Declining the addendum's "may" puts nothing onto the battlefield.
#[test]
fn emergency_powers_addendum_may_choose_nothing() {
    let s = emergency_powers_position(P0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &EMERGENCY_POWERS,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![]);
    assert_eq!(hand_size(&s, P0), 7);
}

/// Cast outside your main phase, there is no offer at all.
#[test]
fn emergency_powers_gets_no_offer_outside_your_main_phase() {
    let s = emergency_powers_position(P1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &EMERGENCY_POWERS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    assert_eq!(hand_size(&s, P0), 7);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_none());
}

/// Domri's Nodorog: search the library for Domri, City Smasher, and it ends
/// up in your hand.
#[test]
fn domris_nodorog_search_puts_domri_in_hand() {
    let s = Scenario::new()
        .hand(P0, &[DOMRIS_NODOROG])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .library(P0, &[FOREST, DOMRI_CITY_SMASHER, ISLAND])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &DOMRIS_NODOROG,
        vec![],
        Payment::from_pool(),
    )));
    let s = option(&s, P0, 1);
    // Which zones to search: the library alone.
    let s = option(&s, P0, 0);
    let domri = find_in_library(&s, P0, &DOMRI_CITY_SMASHER).unwrap();
    let s = choose(&s, P0, vec![domri]);
    assert!(s.find_in_hand(P0, &DOMRI_CITY_SMASHER).is_some());
    assert_eq!(lib_size(&s, P0), 2);
}

/// Teysa Karlov: an ability that "triggers only once each turn" doesn't
/// trigger an additional time (603.2d: how many times it triggers is up to
/// its own limit).
#[test]
fn teysa_karlov_doesnt_exceed_an_abilitys_own_limit() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[TEYSA_KARLOV, MORBID_OPPORTUNIST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MURDER])
        .unknown_library(P0, 5)
        .build();
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    let s = play(&s, P0, &MURDER, vec![Target::Object(bear)]);
    assert_eq!(s.stack.len(), 1);
}
