//! Behaviour tests for the white Rise of the Eldrazi (ROE) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn level_up(s: &GameState, id: ObjectId) -> GameState {
    let i = ability_index(s, id, "Level up");
    resolve_top(&activate(s, P0, id, i, vec![], Payment::from_pool()).unwrap())
}

/// Student of Warfare: level 1 is still 1/1; LEVEL 2-6 3/3 first strike;
/// LEVEL 7+ 4/4 double strike. Ruling: the level up ability stays at every
/// level.
#[test]
fn student_of_warfare_levels() {
    let s = Scenario::new()
        .battlefield(P0, &[STUDENT_OF_WARFARE])
        .mana(P0, ManaType::White, 7)
        .build();
    let id = s.find_on_battlefield(P0, &STUDENT_OF_WARFARE).unwrap();
    let s = level_up(&s, id);
    assert_eq!(s.power(id), Some(1));
    let s = level_up(&s, id);
    assert_eq!(s.power(id), Some(3));
    assert!(s.has_keyword(id, Keyword::FirstStrike));
    let mut s = s;
    for _ in 0..5 {
        s = level_up(&s, id);
    }
    assert_eq!((s.power(id), s.toughness(id)), (Some(4), Some(4)));
    assert!(s.has_keyword(id, Keyword::DoubleStrike));
}

/// Student of Warfare ruling: effects that modify P/T (a +1/+1 counter)
/// apply on top of the level's base P/T.
#[test]
fn student_of_warfare_counters_add_to_the_band() {
    let s = Scenario::new()
        .battlefield(P0, &[STUDENT_OF_WARFARE])
        .mana(P0, ManaType::White, 2)
        .counters(P0, &STUDENT_OF_WARFARE, CounterKind::PlusOnePlusOne, 1)
        .build();
    let id = s.find_on_battlefield(P0, &STUDENT_OF_WARFARE).unwrap();
    assert_eq!(s.power(id), Some(2));
    let s = level_up(&level_up(&s, id), id);
    assert_eq!(s.power(id), Some(4));
}

/// Caravan Escort: LEVEL 1-4 2/2; LEVEL 5+ 5/5 first strike.
#[test]
fn caravan_escort_levels() {
    let s = Scenario::new()
        .battlefield(P0, &[CARAVAN_ESCORT])
        .mana(P0, ManaType::Colorless, 10)
        .build();
    let id = s.find_on_battlefield(P0, &CARAVAN_ESCORT).unwrap();
    let mut s = level_up(&s, id);
    assert_eq!(s.power(id), Some(2));
    assert!(!s.has_keyword(id, Keyword::FirstStrike));
    for _ in 0..4 {
        s = level_up(&s, id);
    }
    assert_eq!(s.power(id), Some(5));
    assert!(s.has_keyword(id, Keyword::FirstStrike));
}

/// Eland Umbra: "Enchanted creature gets +0/+4."; "Umbra armor".
/// Rulings: umbra armor destroys the Aura instead and removes all damage
/// from the creature.
#[test]
fn eland_umbra_saves_its_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[ELAND_UMBRA])
        .hand(P1, &[MURDER])
        .mana(P0, ManaType::White, 2)
        .mana(P1, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ELAND_UMBRA,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.toughness(bears), Some(6));
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.object(bears).is_some_and(|o| o.is_on_battlefield()));
    assert!(s.find_on_battlefield(P0, &ELAND_UMBRA).is_none());
    assert_eq!(s.toughness(bears), Some(2));
}

/// Umbra Mystic: "Auras attached to permanents you control have umbra
/// armor." Rulings: it gives umbra armor to Auras an opponent controls
/// attached to your permanents too.
#[test]
fn umbra_mystic_gives_auras_umbra_armor() {
    let s = Scenario::new()
        .battlefield(P0, &[UMBRA_MYSTIC, GRIZZLY_BEARS])
        .hand(P0, &[RANCOR])
        .hand(P1, &[MURDER])
        .mana(P0, ManaType::Green, 1)
        .mana(P1, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RANCOR,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.object(bears).is_some_and(|o| o.is_on_battlefield()));
    assert!(s.find_on_battlefield(P0, &RANCOR).is_none());
}

// ----- Rulings -----------------------------------------------------------------

/// Umbra Mystic (rulings): Auras attached to permanents you control have
/// umbra armor whoever controls the Aura and whatever the permanent is: an
/// opponent's Contaminated Ground on your land saves it from Stone Rain,
/// and is destroyed instead.
#[test]
fn umbra_mystic_protects_a_land_enchanted_by_an_opponents_aura() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[UMBRA_MYSTIC, FOREST])
        .attached(P1, &CONTAMINATED_GROUND, P0, &FOREST)
        .hand(P1, &[STONE_RAIN])
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Colorless, 2)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &STONE_RAIN,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert!(s.object(forest).is_some_and(|o| o.is_on_battlefield()));
    assert!(s.find_in_graveyard(P1, &CONTAMINATED_GROUND).is_some());
}

/// Umbra Mystic (ruling): an Aura you control on an opponent's permanent
/// doesn't get umbra armor.
#[test]
fn umbra_mystic_ignores_your_aura_on_an_opponents_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[UMBRA_MYSTIC])
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &RANCOR, P1, &HILL_GIANT)
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Student of Warfare (ruling): a copy of a leveler copies its level
/// abilities but not its level counters: a Clone of a level-7 Student is a
/// 1/1 without double strike that can level up itself.
#[test]
fn a_copy_of_a_leveler_starts_at_level_zero() {
    let s = Scenario::new()
        .battlefield(P0, &[STUDENT_OF_WARFARE])
        .counters(
            P0,
            &STUDENT_OF_WARFARE,
            CounterKind::Named("level".into()),
            7,
        )
        .hand(P0, &[CLONE])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::White, 2)
        .build();
    let student = s.find_on_battlefield(P0, &STUDENT_OF_WARFARE).unwrap();
    assert!(s.has_keyword(student, Keyword::DoubleStrike));
    let s = resolve_top(&cast(&s, P0, &CLONE, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![student]);
    let clone = s
        .permanents()
        .find(|o| o.id != student && o.card.name == "Student of Warfare")
        .map(|o| o.id)
        .expect("the Clone copies the Student");
    assert_eq!((s.power(clone), s.toughness(clone)), (Some(1), Some(1)));
    assert!(!s.has_keyword(clone, Keyword::DoubleStrike));
    let s = level_up(&level_up(&s, clone), clone);
    assert_eq!(s.power(clone), Some(3));
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn level_counter(n: u32) -> CounterKind {
    let _ = n;
    CounterKind::Named("level".into())
}

/// Affa Guard Hound: flash; when it enters, +0/+3 to a creature, which can
/// save the Bears from a Lightning Bolt cast first.
#[test]
fn affa_guard_hound_saves_a_creature_in_response() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT])
        .hand(P0, &[AFFA_GUARD_HOUND])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let t = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let t = act(&t, GameAction::pass(P1));
    let t = cast(&t, P0, &AFFA_GUARD_HOUND, vec![], Payment::from_pool());
    let t = resolve_top(&t);
    let t = choose_targets(&t, P0, vec![Target::Object(bears)]);
    let t = resolve_stack(&t);
    assert!(t.find_on_battlefield(P0, &AFFA_GUARD_HOUND).is_some());
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(t.object(bears).unwrap().damage, 3);
}

/// Dawnglare Invoker: {8}: tap all creatures target player controls.
#[test]
fn dawnglare_invoker_taps_a_players_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[DAWNGLARE_INVOKER, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SAVANNAH_LIONS])
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let inv = s.find_on_battlefield(P0, &DAWNGLARE_INVOKER).unwrap();
    assert!(s.has_keyword(inv, Keyword::Flying));
    let i = ability_index(&s, inv, "Tap all creatures");
    let t = settle(
        &activate(
            &s,
            P0,
            inv,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    for c in [HILL_GIANT, SAVANNAH_LIONS] {
        let id = t.find_on_battlefield(P1, &c).unwrap();
        assert!(t.object(id).unwrap().tapped);
    }
    let bears = t.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!t.object(bears).unwrap().tapped);
}

/// Deathless Angel: {W}{W}: a creature gains indestructible; in response to
/// Doom Blade it survives.
#[test]
fn deathless_angel_protects_a_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DEATHLESS_ANGEL, GRIZZLY_BEARS])
        .hand(P1, &[DOOM_BLADE])
        .mana(P1, ManaType::Black, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let angel = s.find_on_battlefield(P0, &DEATHLESS_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let t = cast(
        &s,
        P1,
        &DOOM_BLADE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let t = act(&t, GameAction::pass(P1));
    let i = ability_index(&t, angel, "indestructible");
    let t = activate(
        &t,
        P0,
        angel,
        i,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    let t = resolve_stack(&t);
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    // It lasts only this turn.
    let u = advance_until(&t, |s| s.turn.number > t.turn.number);
    assert!(!u.has_keyword(bears, Keyword::Indestructible));
}

/// Emerge Unscathed: protection from the chosen color, then rebound: exiled
/// as it resolves, cast again for free at your next upkeep.
#[test]
fn emerge_unscathed_protects_and_rebounds() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[EMERGE_UNSCATHED, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let t = resolve_top(&cast(
        &s,
        P0,
        &EMERGE_UNSCATHED,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let red = Color::ALL.iter().position(|c| *c == Color::Red).unwrap();
    let t = option(&t, P0, red);
    assert!(
        try_cast(
            &t,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    // Exiled by rebound, not in the graveyard.
    assert!(t.player(P0).graveyard.is_empty());
    assert_eq!(t.exile.len(), 1);
    // At my next upkeep I may cast it again.
    let turn = t.turn.number;
    let u = advance_until(&t, |s| {
        s.turn.number > turn + 1
            && s.turn.active_player == P0
            && s.turn.step == Step::Upkeep
            && (s.pending.is_some() || !s.stack.is_empty())
    });
    let u = settle(&u);
    // The free cast itself: offered, then resolving with a new color
    // choice (blue this time); it goes to the graveyard, not back to exile.
    let u = match u.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { card, .. },
            ..
        }) => cast_from(&u, P0, card, vec![Target::Object(bears)], free()).unwrap(),
        other => panic!("expected a cast offer, got {other:?}"),
    };
    let u = resolve_top(&u);
    let blue = Color::ALL.iter().position(|c| *c == Color::Blue).unwrap();
    let u = option(&u, P0, blue);
    assert!(u.exile.is_empty());
    assert!(u.find_in_graveyard(P0, &EMERGE_UNSCATHED).is_some());
}

/// Guard Duty: the enchanted creature has defender (can't attack).
#[test]
fn guard_duty_gives_defender() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[GUARD_DUTY])
        .mana(P0, ManaType::White, 1)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let t = resolve_top(&cast(
        &s,
        P0,
        &GUARD_DUTY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(t.has_keyword(bears, Keyword::Defender));
    let t = to_declare_attackers(&t);
    assert!(try_declare_attack(&t, P0, &[bears], P1).is_err());
}

/// Harmless Assault: no combat damage from attacking creatures this turn;
/// blockers still deal theirs.
#[test]
fn harmless_assault_prevents_attackers_damage_only() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SAVANNAH_LIONS])
        .hand(P0, &[HARMLESS_ASSAULT])
        .mana(P0, ManaType::White, 4)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let t = attack(&s, P1, &[giant, lions], P0);
    let t = act(&t, GameAction::pass(P1));
    let t = resolve_stack(&cast(
        &t,
        P0,
        &HARMLESS_ASSAULT,
        vec![],
        Payment::from_pool(),
    ));
    let t = to_declare_blockers(&t);
    let t = block(&t, P0, bears, giant);
    let t = advance_until(&t, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(t.player(P0).life, 20, "the unblocked Lions did nothing");
    assert_eq!(t.object(bears).unwrap().damage, 0);
    assert_eq!(t.object(giant).unwrap().damage, 2, "the blocker still hits");
}

/// Hedron-Field Purists: levels 1-4 prevent 1 damage to you or your
/// creatures from each source, level 5+ prevent 2 (not at level 0).
#[test]
fn hedron_field_purists_prevent_damage_by_level() {
    let bolt_life = |level: u32| {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[HEDRON_FIELD_PURISTS, GRIZZLY_BEARS])
            .counters(P0, &HEDRON_FIELD_PURISTS, level_counter(level), level)
            .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 2)
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let t = resolve_top(&cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        ));
        let at_me = 20 - t.player(P0).life;
        let t = resolve_top(&cast(
            &t,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        ));
        (at_me, t.object(bears).map_or(-1, |o| o.damage))
    };
    assert_eq!(bolt_life(0), (3, -1), "the Bears die at level 0");
    assert_eq!(bolt_life(1), (2, -1), "2 damage kills the Bears");
    assert_eq!(bolt_life(5), (1, 1));
    let s = Scenario::new()
        .battlefield(P0, &[HEDRON_FIELD_PURISTS])
        .counters(P0, &HEDRON_FIELD_PURISTS, level_counter(1), 1)
        .build();
    let p = s.find_on_battlefield(P0, &HEDRON_FIELD_PURISTS).unwrap();
    assert_eq!((s.power(p), s.toughness(p)), (Some(1), Some(4)));
    let s = Scenario::new()
        .battlefield(P0, &[HEDRON_FIELD_PURISTS])
        .counters(P0, &HEDRON_FIELD_PURISTS, level_counter(5), 5)
        .build();
    let p = s.find_on_battlefield(P0, &HEDRON_FIELD_PURISTS).unwrap();
    assert_eq!((s.power(p), s.toughness(p)), (Some(2), Some(5)));
}

/// Hyena Umbra: +1/+1 and first strike; umbra armor saves the creature from
/// lethal damage and from destroy effects, destroying the Aura instead.
#[test]
fn hyena_umbra_protects_the_creature() {
    let build = || {
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .attached(P0, &HYENA_UMBRA, P0, &GRIZZLY_BEARS)
            .hand(P1, &[LIGHTNING_BOLT, DOOM_BLADE])
            .mana(P1, ManaType::Red, 1)
            .mana(P1, ManaType::Black, 2)
            .build()
    };
    let s = build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
    // Lethal damage: the Aura goes, the damage is removed.
    let t = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(t.find_on_battlefield(P0, &HYENA_UMBRA).is_none());
    assert_eq!(t.object(bears).unwrap().damage, 0);
    // A destroy effect: likewise.
    let t = resolve_top(&cast(
        &s,
        P1,
        &DOOM_BLADE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(t.find_on_battlefield(P0, &HYENA_UMBRA).is_none());
    // Without the Aura left, the next one kills it.
    let t = resolve_top(&cast(
        &t,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Ikiral Outrider: level 1-3 is a 2/6 with vigilance, level 4+ a 3/10.
#[test]
fn ikiral_outrider_levels() {
    let s = Scenario::new()
        .battlefield(P0, &[IKIRAL_OUTRIDER])
        .mana(P0, ManaType::Colorless, 16)
        .build();
    let id = s.find_on_battlefield(P0, &IKIRAL_OUTRIDER).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(1), Some(2)));
    assert!(!s.has_keyword(id, Keyword::Vigilance));
    let mut s = s;
    for (level, pt) in [(1, (2, 6)), (2, (2, 6)), (3, (2, 6)), (4, (3, 10))] {
        s = level_up(&s, id);
        assert_eq!(
            (s.power(id), s.toughness(id)),
            (Some(pt.0), Some(pt.1)),
            "level {level}"
        );
        assert!(s.has_keyword(id, Keyword::Vigilance));
    }
}

/// Kabira Vindicator: level 2-4 is a 3/6 giving other creatures +1/+1; level
/// 5+ a 4/8 giving +2/+2 (not to itself).
#[test]
fn kabira_vindicator_levels() {
    let s = Scenario::new()
        .battlefield(P0, &[KABIRA_VINDICATOR, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 0)
        .build();
    let k = s.find_on_battlefield(P0, &KABIRA_VINDICATOR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let at = |level: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[KABIRA_VINDICATOR, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .counters(P0, &KABIRA_VINDICATOR, level_counter(level), level)
            .build();
        let k = s.find_on_battlefield(P0, &KABIRA_VINDICATOR).unwrap();
        let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let g = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        ((s.power(k), s.toughness(k)), s.power(b), s.power(g))
    };
    let _ = (k, bears, giant);
    assert_eq!(at(1), ((Some(2), Some(4)), Some(2), Some(3)));
    assert_eq!(at(2), ((Some(3), Some(6)), Some(3), Some(3)));
    assert_eq!(at(4), ((Some(3), Some(6)), Some(3), Some(3)));
    assert_eq!(at(5), ((Some(4), Some(8)), Some(4), Some(3)));
}

/// Knight of Cliffhaven: level 1-3 a 2/3 flier, level 4+ a 4/4 flier with
/// vigilance.
#[test]
fn knight_of_cliffhaven_levels() {
    let at = |level: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[KNIGHT_OF_CLIFFHAVEN])
            .counters(P0, &KNIGHT_OF_CLIFFHAVEN, level_counter(level), level)
            .build();
        let k = s.find_on_battlefield(P0, &KNIGHT_OF_CLIFFHAVEN).unwrap();
        (
            (s.power(k), s.toughness(k)),
            s.has_keyword(k, Keyword::Flying),
            s.has_keyword(k, Keyword::Vigilance),
        )
    };
    assert_eq!(at(0), ((Some(2), Some(2)), false, false));
    assert_eq!(at(1), ((Some(2), Some(3)), true, false));
    assert_eq!(at(3), ((Some(2), Some(3)), true, false));
    assert_eq!(at(4), ((Some(4), Some(4)), true, true));
}

/// Kor Line-Slinger: {T}: tap target creature with power 3 or less.
#[test]
fn kor_line_slinger_taps_small_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[KOR_LINE_SLINGER])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .build();
    let k = s.find_on_battlefield(P0, &KOR_LINE_SLINGER).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, k, "Tap target creature");
    assert!(
        activate(
            &s,
            P0,
            k,
            i,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    let t = settle(
        &activate(
            &s,
            P0,
            k,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(t.object(giant).unwrap().tapped);
}

/// Kor Spiritdancer: +2/+2 for each Aura attached to it (anyone's); casting
/// an Aura spell lets you draw.
#[test]
fn kor_spiritdancer_grows_with_auras_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[KOR_SPIRITDANCER, GRIZZLY_BEARS])
        .attached(P1, &GUARD_DUTY, P0, &KOR_SPIRITDANCER)
        .hand(P0, &[GUARD_DUTY])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::White, 1)
        .build();
    let k = s.find_on_battlefield(P0, &KOR_SPIRITDANCER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // An opponent's Aura counts.
    assert_eq!((s.power(k), s.toughness(k)), (Some(2), Some(4)));
    // Cast an Aura on the Bears: no pump for the Dancer, but a card.
    let t = cast(
        &s,
        P0,
        &GUARD_DUTY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let t = resolve_top(&t);
    let t = option(&t, P0, 1);
    assert_eq!(t.player(P0).hand.len(), 1);
    let t = settle(&t);
    assert_eq!((t.power(k), t.toughness(k)), (Some(2), Some(4)));
    // Declined: no card.
    let u = cast(
        &s,
        P0,
        &GUARD_DUTY,
        vec![Target::Object(k)],
        Payment::from_pool(),
    );
    let u = resolve_top(&u);
    let u = option(&u, P0, 0);
    assert_eq!(u.player(P0).hand.len(), 0);
    let u = settle(&u);
    assert_eq!((u.power(k), u.toughness(k)), (Some(4), Some(6)));
}

/// Lightmine Field: each attacking creature is dealt damage equal to the
/// number of attackers (anyone's attack).
#[test]
fn lightmine_field_damages_attackers() {
    let build = || {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[LIGHTMINE_FIELD, GRIZZLY_BEARS, HILL_GIANT])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build()
    };
    let s = build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let t = settle(&attack(&s, P0, &[bears, giant], P1));
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(t.object(giant).unwrap().damage, 2);
    let t = settle(&attack(&build(), P0, &[giant], P1));
    assert_eq!(t.object(giant).unwrap().damage, 1);
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Linvala, Keeper of Silence: flying; activated abilities of creatures your
/// opponents control can't be activated (yours can).
#[test]
fn linvala_silences_opposing_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[LINVALA_KEEPER_OF_SILENCE, PRODIGAL_PYROMANCER])
        .battlefield(P1, &[PRODIGAL_PYROMANCER, LLANOWAR_ELVES])
        .build();
    let linvala = s
        .find_on_battlefield(P0, &LINVALA_KEEPER_OF_SILENCE)
        .unwrap();
    assert!(s.has_keyword(linvala, Keyword::Flying));
    let mine = s.find_on_battlefield(P0, &PRODIGAL_PYROMANCER).unwrap();
    let theirs = s.find_on_battlefield(P1, &PRODIGAL_PYROMANCER).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    assert!(
        activate(
            &s,
            P1,
            theirs,
            0,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(activate_for_mana(&s, P1, elves, 0, Payment::from_pool(), ManaType::Green).is_err());
    assert!(
        activate(
            &s,
            P0,
            mine,
            0,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Lightmine Field triggers on any player's attack: an opponent's attackers
/// are dealt damage too.
#[test]
fn lightmine_field_hits_the_opponents_attackers() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LIGHTMINE_FIELD])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, SAVANNAH_LIONS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let ids: Vec<ObjectId> = [GRIZZLY_BEARS, HILL_GIANT, SAVANNAH_LIONS]
        .iter()
        .map(|c| s.find_on_battlefield(P1, c).unwrap())
        .collect();
    let t = settle(&attack(&s, P1, &ids, P0));
    // Three attackers: three damage each kills all of them.
    for c in [GRIZZLY_BEARS, HILL_GIANT, SAVANNAH_LIONS] {
        assert!(t.find_on_battlefield(P1, &c).is_none(), "{c}");
    }
}

/// P0's next upkeep (turn 3): the rebound trigger resolves, leaving the
/// free cast of the exiled card pending.
fn rebound_upkeep(s: &GameState) -> GameState {
    let s = advance_until(s, |s| {
        s.turn.active_player == P0 && s.turn.number > 1 && s.turn.step == Step::Upkeep
    });
    assert_eq!(s.stack.len(), 1, "the rebound trigger");
    resolve_top(&s)
}

fn level_kind() -> CounterKind {
    CounterKind::Named("level".into())
}

/// Lone Missionary: "When this creature enters, you gain 4 life."
#[test]
fn lone_missionary_gains_four_life() {
    let s = Scenario::new()
        .hand(P0, &[LONE_MISSIONARY])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &LONE_MISSIONARY,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 24);
    assert!(s.find_on_battlefield(P0, &LONE_MISSIONARY).is_some());
}

/// Luminous Wake: "Whenever enchanted creature attacks or blocks, you gain
/// 4 life."
#[test]
fn luminous_wake_gains_life_when_the_creature_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &LUMINOUS_WAKE, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 24);
}

/// Luminous Wake: it triggers when the enchanted creature blocks, once
/// (ruling), and a creature that isn't enchanted doesn't trigger it.
#[test]
fn luminous_wake_gains_life_when_the_creature_blocks() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .attached(P0, &LUMINOUS_WAKE, P0, &GRIZZLY_BEARS)
        .build();
    let attacker = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &[attacker], P0);
    let s = to_declare_blockers(&s);
    let plain = block(&s, P0, giant, attacker);
    assert!(
        plain.stack.is_empty(),
        "an unenchanted blocker gains nothing"
    );
    let s = block(&s, P0, bears, attacker);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 24);
}

/// Luminous Wake ruling: its controller gains the life, not the controller
/// of the enchanted creature.
#[test]
fn luminous_wake_on_an_opposing_creature_gains_its_controller_life() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &LUMINOUS_WAKE, P1, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &[bears], P0);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 24);
    assert_eq!(s.player(P1).life, 20);
}

/// Makindi Griffin: a 2/4 with flying.
#[test]
fn makindi_griffin_has_flying() {
    let s = Scenario::new().battlefield(P0, &[MAKINDI_GRIFFIN]).build();
    let id = s.find_on_battlefield(P0, &MAKINDI_GRIFFIN).unwrap();
    assert!(s.has_keyword(id, Keyword::Flying));
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(4)));
}

/// Casts `aura` on P0's Grizzly Bears, then has P1 destroy the Bears with
/// Murder: umbra armor destroys the Aura instead and removes all damage.
fn umbra_saves(aura: &OracleId, mana: (ManaType, u32), flash: bool) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, std::slice::from_ref(aura))
        .hand(P1, &[MURDER])
        .mana(P0, mana.0, mana.1)
        .mana(P1, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mut s = resolve_top(&cast(
        &s,
        P0,
        aura,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, aura).is_some());
    if !flash {
        s = act(&s, GameAction::pass(P0));
    }
    let s = resolve_top(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(
        s.object(bears).is_some_and(|o| o.is_on_battlefield()),
        "the creature isn't destroyed"
    );
    assert!(s.find_on_battlefield(P0, aura).is_none(), "the Aura is");
    assert!(s.find_in_graveyard(P0, aura).is_some());
    (s, bears)
}

/// Mammoth Umbra: "Enchanted creature gets +3/+3 and has vigilance."; umbra
/// armor.
#[test]
fn mammoth_umbra_pumps_and_saves_its_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[MAMMOTH_UMBRA])
        .mana(P0, ManaType::White, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MAMMOTH_UMBRA,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
    assert!(s.has_keyword(bears, Keyword::Vigilance));
    let (s, bears) = umbra_saves(&MAMMOTH_UMBRA, (ManaType::White, 5), false);
    assert_eq!(s.toughness(bears), Some(2));
}

/// Umbra armor ruling: lethal damage is removed from the creature too, and
/// the Aura (here with +3/+3 gone) is destroyed instead.
#[test]
fn mammoth_umbra_removes_lethal_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &MAMMOTH_UMBRA, P0, &GRIZZLY_BEARS)
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // 5/5: two Bolts are lethal.
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(bears).unwrap().damage, 3);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.object(bears).is_some_and(|o| o.is_on_battlefield()));
    assert_eq!(s.object(bears).unwrap().damage, 0);
    assert!(s.find_on_battlefield(P0, &MAMMOTH_UMBRA).is_none());
}

/// Near-Death Experience: "At the beginning of your upkeep, if you have
/// exactly 1 life, you win the game."
#[test]
fn near_death_experience_wins_at_exactly_one_life() {
    for (life, wins) in [(1, true), (2, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[NEAR_DEATH_EXPERIENCE])
            .life(P0, life)
            .unknown_library(P0, 4)
            .unknown_library(P1, 4)
            .build();
        let s = advance_until(&s, |s| {
            s.turn.number == 3
                && (s.turn.step == Step::Upkeep || s.player(P1).status == PlayerStatus::Lost)
        });
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        assert_eq!(s.player(P1).status == PlayerStatus::Lost, wins, "{life}");
    }
}

/// Near-Death Experience ruling: the intervening "if" is checked again as
/// the ability resolves: life gained in response means no win.
#[test]
fn near_death_experience_rechecks_as_it_resolves() {
    let gain = CardDefinition::instant(OracleId::new("test-gain"), "Test Gain", "{0}")
        .spell(vec![], Effect::gain_life(3));
    let s = Scenario::new()
        .battlefield(P0, &[NEAR_DEATH_EXPERIENCE])
        .card_in_hand(P0, gain)
        .life(P0, 1)
        .unknown_library(P0, 4)
        .unknown_library(P1, 4)
        .build();
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert_eq!(s.stack.len(), 1, "it triggers on 1 life");
    let card = s.find_in_hand_named(P0, "Test Gain").unwrap();
    let s = cast_from(&s, P0, card, vec![], Payment::default()).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).life, 4);
    assert_ne!(s.player(P1).status, PlayerStatus::Lost);
}

/// Nomads' Assembly: a 1/1 Kor Soldier for each creature you control (the
/// tokens aren't counted before they exist); rebound repeats it at the next
/// upkeep with the creatures then, and the card goes to the graveyard.
#[test]
fn nomads_assembly_rebounds_for_each_creature() {
    let s = Scenario::new()
        .hand(P0, &[NOMADS_ASSEMBLY])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .mana(P0, ManaType::White, 6)
        .build();
    let kor = |s: &GameState| {
        s.battlefield
            .iter()
            .filter(|id| s.object(**id).unwrap().card.name == "Kor Soldier Token")
            .count()
    };
    let s = resolve_top(&cast(
        &s,
        P0,
        &NOMADS_ASSEMBLY,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(kor(&s), 2);
    exiled(&s, &NOMADS_ASSEMBLY);
    let s = rebound_upkeep(&s);
    let card = exiled(&s, &NOMADS_ASSEMBLY);
    let s = resolve_top(&cast_from(&s, P0, card, vec![], free()).unwrap());
    assert_eq!(kor(&s), 2 + 4, "four creatures at the next upkeep");
    assert!(s.find_in_graveyard(P0, &NOMADS_ASSEMBLY).is_some());
}

/// Rebound ruling: a countered / not-from-hand spell doesn't rebound, and a
/// declined cast leaves the card in exile.
#[test]
fn nomads_assembly_from_exile_doesnt_rebound_again() {
    let s = Scenario::new()
        .hand(P0, &[NOMADS_ASSEMBLY])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .library(P1, &[FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NOMADS_ASSEMBLY,
        vec![],
        Payment::from_pool(),
    ));
    let s = rebound_upkeep(&s);
    let s = option(&s, P0, 0);
    // Declined: still in exile, never cast again.
    assert!(s.find_in_graveyard(P0, &NOMADS_ASSEMBLY).is_none());
    exiled(&s, &NOMADS_ASSEMBLY);
}

/// Repel the Darkness: "Tap up to two target creatures. Draw a card."
#[test]
fn repel_the_darkness_taps_two_creatures_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[REPEL_THE_DARKNESS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 3)
        .build();
    let a = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let b = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REPEL_THE_DARKNESS,
        vec![Target::Object(a), Target::Object(b)],
        Payment::from_pool(),
    ));
    assert!(s.object(a).unwrap().tapped && s.object(b).unwrap().tapped);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Repel the Darkness ruling: with zero targets you just draw a card.
#[test]
fn repel_the_darkness_with_no_targets_only_draws() {
    let s = Scenario::new()
        .hand(P0, &[REPEL_THE_DARKNESS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REPEL_THE_DARKNESS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Repel the Darkness ruling: with one target that's illegal as it resolves,
/// the spell doesn't resolve and you don't draw.
#[test]
fn repel_the_darkness_with_its_only_target_gone_doesnt_draw() {
    let s = Scenario::new()
        .hand(P0, &[REPEL_THE_DARKNESS])
        .hand(P1, &[MURDER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 3)
        .mana(P1, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &REPEL_THE_DARKNESS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert!(s.player(P0).hand.is_empty());
}

/// Repel the Darkness ruling: if just one of two targets is illegal, the
/// spell resolves: the other is tapped and you draw.
#[test]
fn repel_the_darkness_with_one_of_two_targets_gone_still_resolves() {
    let s = Scenario::new()
        .hand(P0, &[REPEL_THE_DARKNESS])
        .hand(P1, &[MURDER])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 3)
        .mana(P1, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast(
        &s,
        P0,
        &REPEL_THE_DARKNESS,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert!(s.object(giant).unwrap().tapped);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Soul's Attendant: "Whenever another creature enters, you may gain 1
/// life." Any creature, yours or an opponent's, but not itself; may decline.
#[test]
fn souls_attendant_gains_life_for_other_creatures() {
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS, SOULS_ATTENDANT])
        .hand(P1, &[HILL_GIANT])
        .battlefield(P0, &[SOULS_ATTENDANT])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn souls_attendant_counts_opposing_creatures_and_can_decline() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[HILL_GIANT])
        .battlefield(P0, &[SOULS_ATTENDANT])
        .mana(P1, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(&s, P1, &HILL_GIANT, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P0).life, 20);
}

/// Soul's Attendant: its own entering doesn't trigger it ("another").
#[test]
fn souls_attendant_ignores_itself_entering() {
    let s = Scenario::new()
        .hand(P0, &[SOULS_ATTENDANT])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOULS_ATTENDANT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).life, 20);
}

/// Soulbound Guardians: a 4/5 with defender and flying.
#[test]
fn soulbound_guardians_defends_in_the_air() {
    let s = Scenario::new()
        .battlefield(P0, &[SOULBOUND_GUARDIANS])
        .build();
    let id = s.find_on_battlefield(P0, &SOULBOUND_GUARDIANS).unwrap();
    assert!(s.has_keyword(id, Keyword::Defender) && s.has_keyword(id, Keyword::Flying));
    assert_eq!((s.power(id), s.toughness(id)), (Some(4), Some(5)));
}

/// Stalwart Shield-Bearers: "Other creatures you control with defender get
/// +0/+2": not itself, not creatures without defender, not an opponent's.
#[test]
fn stalwart_shield_bearers_pumps_other_defenders() {
    let s = Scenario::new()
        .battlefield(P0, &[STALWART_SHIELD_BEARERS, WALL_OF_OMENS, GRIZZLY_BEARS])
        .battlefield(P1, &[WALL_OF_OMENS])
        .build();
    let bearers = s.find_on_battlefield(P0, &STALWART_SHIELD_BEARERS).unwrap();
    let wall = s.find_on_battlefield(P0, &WALL_OF_OMENS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let enemy = s.find_on_battlefield(P1, &WALL_OF_OMENS).unwrap();
    assert_eq!(s.toughness(wall), Some(6));
    assert_eq!(s.toughness(bearers), Some(3));
    assert_eq!(s.toughness(bears), Some(2));
    assert_eq!(s.toughness(enemy), Some(4));
}

/// Stalwart Shield-Bearers ruling: it checks defender continually, so
/// another Shield-Bearers pumps this one too (each has defender).
#[test]
fn two_stalwart_shield_bearers_pump_each_other() {
    let s = Scenario::new()
        .battlefield(P0, &[STALWART_SHIELD_BEARERS, STALWART_SHIELD_BEARERS])
        .build();
    for id in s.find_all_on_battlefield(P0, &STALWART_SHIELD_BEARERS) {
        assert_eq!(s.toughness(id), Some(5));
    }
}

/// Survival Cache: gain 2 life, then draw if you have more life than an
/// opponent; rebound.
#[test]
fn survival_cache_draws_only_when_ahead() {
    for (life, draws) in [(20, true), (19, true), (18, false)] {
        let s = Scenario::new()
            .hand(P0, &[SURVIVAL_CACHE])
            .life(P0, life)
            .library(P0, &[FOREST, FOREST])
            .mana(P0, ManaType::White, 3)
            .build();
        let s = resolve_top(&cast(&s, P0, &SURVIVAL_CACHE, vec![], Payment::from_pool()));
        assert_eq!(s.player(P0).life, life + 2);
        assert_eq!(s.player(P0).hand.len(), usize::from(draws), "{life}");
    }
}

#[test]
fn survival_cache_rebounds_at_the_next_upkeep() {
    let s = Scenario::new()
        .hand(P0, &[SURVIVAL_CACHE])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .library(P1, &[FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &SURVIVAL_CACHE, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 22);
    assert!(s.find_in_graveyard(P0, &SURVIVAL_CACHE).is_none());
    let s = rebound_upkeep(&s);
    let card = exiled(&s, &SURVIVAL_CACHE);
    let s = resolve_top(&cast_from(&s, P0, card, vec![], free()).unwrap());
    assert_eq!(s.player(P0).life, 24);
    assert!(s.find_in_graveyard(P0, &SURVIVAL_CACHE).is_some());
}

/// Time of Heroes: "Each creature you control with a level counter on it
/// gets +2/+2": just +2/+2 however many counters (ruling), not creatures
/// without one or an opponent's.
#[test]
fn time_of_heroes_pumps_creatures_with_level_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[TIME_OF_HEROES, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[WALL_OF_OMENS])
        .counters(P0, &GRIZZLY_BEARS, level_kind(), 3)
        .counters(P1, &WALL_OF_OMENS, level_kind(), 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let wall = s.find_on_battlefield(P1, &WALL_OF_OMENS).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(3), Some(3)));
    assert_eq!(s.toughness(wall), Some(4));
}

/// Time of Heroes ruling: it affects any creature with a level counter, not
/// only levelers; a leveler's level 1 gets its +2/+2 on top of its band.
#[test]
fn time_of_heroes_stacks_on_a_leveler() {
    let s = Scenario::new()
        .battlefield(P0, &[TIME_OF_HEROES, TRANSCENDENT_MASTER])
        .counters(P0, &TRANSCENDENT_MASTER, level_kind(), 6)
        .build();
    let id = s.find_on_battlefield(P0, &TRANSCENDENT_MASTER).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(8), Some(8)));
}

/// Transcendent Master: levels 0-5 are a 3/3; LEVEL 6-11 a 6/6 with
/// lifelink; LEVEL 12+ a 9/9 with lifelink and indestructible.
#[test]
fn transcendent_master_level_bands() {
    for (level, pt, lifelink, indestructible) in [
        (0, (3, 3), false, false),
        (5, (3, 3), false, false),
        (6, (6, 6), true, false),
        (11, (6, 6), true, false),
        (12, (9, 9), true, true),
        (15, (9, 9), true, true),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[TRANSCENDENT_MASTER])
            .counters(P0, &TRANSCENDENT_MASTER, level_kind(), level)
            .build();
        let id = s.find_on_battlefield(P0, &TRANSCENDENT_MASTER).unwrap();
        assert_eq!(
            (s.power(id), s.toughness(id)),
            (Some(pt.0), Some(pt.1)),
            "level {level}"
        );
        assert_eq!(s.has_keyword(id, Keyword::Lifelink), lifelink, "{level}");
        assert_eq!(
            s.has_keyword(id, Keyword::Indestructible),
            indestructible,
            "{level}"
        );
    }
}

/// Transcendent Master: level up {1} puts a level counter on it (sorcery
/// speed only), and the up ability stays at every level.
#[test]
fn transcendent_master_levels_up_for_one() {
    let s = Scenario::new()
        .battlefield(P0, &[TRANSCENDENT_MASTER])
        .counters(P0, &TRANSCENDENT_MASTER, level_kind(), 5)
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let id = s.find_on_battlefield(P0, &TRANSCENDENT_MASTER).unwrap();
    let s = level_up(&s, id);
    assert_eq!(s.power(id), Some(6));
    assert!(s.has_keyword(id, Keyword::Lifelink));
    let mut s = s;
    for _ in 0..6 {
        s = level_up(&s, id);
    }
    assert_eq!(s.power(id), Some(9));
    assert!(s.has_keyword(id, Keyword::Indestructible));
}

/// Wall of Omens: defender; "When this creature enters, draw a card."
#[test]
fn wall_of_omens_draws_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[WALL_OF_OMENS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_stack(&cast(&s, P0, &WALL_OF_OMENS, vec![], Payment::from_pool()));
    let wall = s.find_on_battlefield(P0, &WALL_OF_OMENS).unwrap();
    assert!(s.has_keyword(wall, Keyword::Defender));
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Rulings -----------------------------------------------------------------

/// Soul's Attendant (ruling): entering at the same time as another
/// creature, it triggers for that creature.
#[test]
fn souls_attendant_entering_with_another_creature_triggers() {
    let drop_all = CardDefinition::sorcery(OracleId::new("test-drop-all"), "Drop All", "{0}")
        .spell(
            vec![],
            Effect::put_onto_battlefield(Objects::Matching(
                ObjectFilter::card_in_hand()
                    .you_own()
                    .with_type(CardType::Creature),
            )),
        );
    let s = Scenario::new()
        .hand(P0, &[SOULS_ATTENDANT, GRIZZLY_BEARS])
        .card_in_hand(P0, drop_all)
        .build();
    let card = s.find_in_hand_named(P0, "Drop All").unwrap();
    let mut s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    for _ in 0..4 {
        if s.pending.is_some() {
            s = option(&s, P0, 1);
        } else if !s.stack.is_empty() {
            s = resolve_top(&s);
        } else {
            break;
        }
    }
    assert_eq!(s.player(P0).life, 21, "once, for the Bears");
}
