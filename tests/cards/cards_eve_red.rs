//! Eventide (EVE) red cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Flame Jab: "Flame Jab deals 1 damage to any target. Retrace". Ruling:
/// cast from the graveyard by discarding a land card, then back to the
/// graveyard.
#[test]
fn flame_jab_retraced() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .graveyard(P0, &[FLAME_JAB])
        .hand(P0, &[MOUNTAIN])
        .build();
    let spell = s.find_in_graveyard(P0, &FLAME_JAB).unwrap();
    let land = s.find_in_hand(P0, &MOUNTAIN).unwrap();
    let s = cast_from(
        &s,
        P0,
        spell,
        vec![Target::Player(P1)],
        Payment {
            additional: vec![AdditionalCost::Discard(land)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert!(s.find_in_graveyard(P0, &FLAME_JAB).is_some());
    assert!(s.find_in_graveyard(P0, &MOUNTAIN).is_some());
}

/// Flame Jab keeps sorcery timing from the graveyard (ruling).
#[test]
fn flame_jab_retrace_keeps_sorcery_timing() {
    let s = Scenario::new()
        .active_player(P1)
        .mana(P0, ManaType::Red, 1)
        .graveyard(P0, &[FLAME_JAB])
        .hand(P0, &[MOUNTAIN])
        .build();
    let spell = s.find_in_graveyard(P0, &FLAME_JAB).unwrap();
    let land = s.find_in_hand(P0, &MOUNTAIN).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            spell,
            vec![Target::Player(P1)],
            Payment {
                additional: vec![AdditionalCost::Discard(land)],
                ..Payment::from_pool()
            },
        )
        .is_err()
    );
}

/// Heartlash Cinder: "Haste. Chroma — When this creature enters, it gets
/// +X/+0 until end of turn, where X is the number of red mana symbols in
/// the mana costs of permanents you control." Rulings: its own {R} counts,
/// as do hybrid symbols.
#[test]
fn heartlash_cinder_counts_red_symbols() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 2)
        .battlefield(P0, &[HEARTLASH_CINDER])
        .hand(P0, &[HEARTLASH_CINDER])
        .build();
    let s = cast(&s, P0, &HEARTLASH_CINDER, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    let cinders = s.find_all_on_battlefield(P0, &HEARTLASH_CINDER);
    let new = *cinders.iter().max().unwrap();
    // Two Cinders, one {R} each: +2/+0.
    assert_eq!(s.power(new), Some(3));
    assert_eq!(s.toughness(new), Some(1));
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(s.power(new), Some(1));
}

/// Outrage Shaman: "Chroma — When this creature enters, it deals damage to
/// target creature equal to the number of red mana symbols in the mana
/// costs of permanents you control." Ruling: its own {R}{R} count.
#[test]
fn outrage_shaman_deals_damage_per_red_symbol() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 5)
        .battlefield(P0, &[HEARTLASH_CINDER])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[OUTRAGE_SHAMAN])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast(&s, P0, &OUTRAGE_SHAMAN, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = resolve_top(&s);
    // {R}{R} + {R}: 3 damage to the 4/4 Angel.
    assert_eq!(s.object(angel).unwrap().damage, 3);
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn counters_on(s: &GameState, id: ObjectId, kind: CounterKind) -> u32 {
    s.object(id).map(|o| o.counter(&kind)).unwrap_or(0)
}

fn life_of(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

/// Chaotic Backlash: damage to target player equal to twice the number of
/// white and/or blue permanents they control, each counted once.
#[test]
fn chaotic_backlash_counts_their_white_and_blue_permanents() {
    let s = Scenario::new()
        .hand(P0, &[CHAOTIC_BACKLASH])
        .battlefield(P0, &[ELITE_VANGUARD])
        .battlefield(P1, &[ELITE_VANGUARD, AIR_ELEMENTAL, HILL_GIANT])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHAOTIC_BACKLASH,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(life_of(&s, P1), 16, "two permanents, doubled");
}

#[test]
fn chaotic_backlash_counts_a_white_blue_permanent_once() {
    let s = Scenario::new()
        .hand(P0, &[CHAOTIC_BACKLASH])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .permanent(
            P1,
            CardDefinition::creature_token("Both", &[Color::White, Color::Blue], &["Spirit"], 1, 1),
        )
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHAOTIC_BACKLASH,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(life_of(&s, P1), 16);
}

/// Cinder Pyromancer: "{T}: This creature deals 1 damage to target player or
/// planeswalker. Whenever you cast a red spell, you may untap this creature."
#[test]
fn cinder_pyromancer_pings_a_player_but_not_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[CINDER_PYROMANCER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let c = s.find_on_battlefield(P0, &CINDER_PYROMANCER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, c, "1 damage to target player or planeswalker");
    assert!(
        activate(
            &s,
            P0,
            c,
            i,
            vec![Target::Object(bears)],
            Payment::default()
        )
        .is_err()
    );
    let s =
        resolve_top(&activate(&s, P0, c, i, vec![Target::Player(P1)], Payment::default()).unwrap());
    assert_eq!(life_of(&s, P1), 19);
}

#[test]
fn cinder_pyromancer_may_untap_for_red_spells() {
    for yes in [true, false] {
        let s = Scenario::new()
            .battlefield_tapped(P0, &[CINDER_PYROMANCER])
            .hand(P0, &[SHOCK])
            .mana(P0, ManaType::Red, 1)
            .build();
        let c = s.find_on_battlefield(P0, &CINDER_PYROMANCER).unwrap();
        let s = cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let s = option(&s, P0, usize::from(yes));
        assert_eq!(!s.object(c).unwrap().tapped, yes);
    }
}

#[test]
fn cinder_pyromancer_ignores_nonred_spells() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[CINDER_PYROMANCER])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

/// Duergar Cave-Guard: wither, and "{R/W}: +1/+0 until end of turn" paid with
/// either colour.
#[test]
fn duergar_cave_guard_pumps_with_red_or_white() {
    for mana in [ManaType::Red, ManaType::White] {
        let s = Scenario::new()
            .battlefield(P0, &[DUERGAR_CAVE_GUARD])
            .mana(P0, mana, 1)
            .build();
        let d = s.find_on_battlefield(P0, &DUERGAR_CAVE_GUARD).unwrap();
        assert!(s.has_keyword(d, Keyword::Wither));
        let i = ability_index(&s, d, "+1/+0");
        let s = resolve_top(&activate(&s, P0, d, i, vec![], Payment::from_pool()).unwrap());
        assert_eq!((s.power(d), s.toughness(d)), (Some(2), Some(3)));
    }
}

/// Fiery Bombardment: damage equal to the red mana symbols in the sacrificed
/// creature's mana cost.
#[test]
fn fiery_bombardment_counts_red_symbols_in_the_sacrificed_creature() {
    for (creature, damage) in [(STIGMA_LASHER, 2), (HILL_GIANT, 1), (GRIZZLY_BEARS, 0)] {
        let s = Scenario::new()
            .battlefield(P0, &[FIERY_BOMBARDMENT, creature.clone()])
            .mana(P0, ManaType::Red, 2)
            .build();
        let fb = s.find_on_battlefield(P0, &FIERY_BOMBARDMENT).unwrap();
        let c = s.find_on_battlefield(P0, &creature).unwrap();
        let i = ability_index(&s, fb, "Sacrifice a creature");
        let s = resolve_top(
            &activate(
                &s,
                P0,
                fb,
                i,
                vec![Target::Player(P1)],
                Payment {
                    additional: vec![AdditionalCost::Sacrifice(c)],
                    ..Payment::from_pool()
                },
            )
            .unwrap(),
        );
        assert_eq!(life_of(&s, P1), 20 - damage);
        assert!(s.find_on_battlefield(P0, &creature).is_none());
    }
}

/// Hatchet Bully: "{2}{R}, {T}, Put a -1/-1 counter on a creature you control:
/// This creature deals 2 damage to any target."
#[test]
fn hatchet_bully_blights_a_creature_to_deal_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[HATCHET_BULLY, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let b = s.find_on_battlefield(P0, &HATCHET_BULLY).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, b, "deals 2 damage to any target");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            b,
            i,
            vec![Target::Player(P1)],
            Payment {
                additional: vec![AdditionalCost::Blight(bears)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(life_of(&s, P1), 18);
    assert_eq!(counters_on(&s, bears, CounterKind::MinusOneMinusOne), 1);
    assert!(s.object(b).unwrap().tapped);
}

/// Hateflayer: wither, and "{2}{R}, {Q}: damage equal to its power to any
/// target" (only while tapped).
#[test]
fn hateflayer_untaps_to_deal_damage_equal_to_its_power() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[HATEFLAYER])
        .mana(P0, ManaType::Red, 3)
        .build();
    let h = s.find_on_battlefield(P0, &HATEFLAYER).unwrap();
    assert!(s.has_keyword(h, Keyword::Wither));
    let i = ability_index(&s, h, "damage equal to its power");
    let s = resolve_top(
        &activate(&s, P0, h, i, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(life_of(&s, P1), 15);
    assert!(!s.object(h).unwrap().tapped);
}

#[test]
fn hateflayer_cant_pay_q_while_untapped() {
    let s = Scenario::new()
        .battlefield(P0, &[HATEFLAYER])
        .mana(P0, ManaType::Red, 3)
        .build();
    let h = s.find_on_battlefield(P0, &HATEFLAYER).unwrap();
    let i = ability_index(&s, h, "damage equal to its power");
    assert!(activate(&s, P0, h, i, vec![Target::Player(P1)], Payment::from_pool()).is_err());
}

/// Hotheaded Giant: "Haste. Enters with two -1/-1 counters unless you've cast
/// another red spell this turn."
#[test]
fn hotheaded_giant_enters_with_counters_unless_another_red_spell() {
    // No other red spell: two counters.
    let s = Scenario::new()
        .hand(P0, &[HOTHEADED_GIANT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HOTHEADED_GIANT,
        vec![],
        Payment::from_pool(),
    ));
    let g = s.find_on_battlefield(P0, &HOTHEADED_GIANT).unwrap();
    assert_eq!(counters_on(&s, g, CounterKind::MinusOneMinusOne), 2);
    assert!(s.has_keyword(g, Keyword::Haste));
    // Another red spell first: no counters.
    let s = Scenario::new()
        .hand(P0, &[HOTHEADED_GIANT, SHOCK])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &HOTHEADED_GIANT,
        vec![],
        Payment::from_pool(),
    ));
    let g = s.find_on_battlefield(P0, &HOTHEADED_GIANT).unwrap();
    assert_eq!(counters_on(&s, g, CounterKind::MinusOneMinusOne), 0);
    assert_eq!((s.power(g), s.toughness(g)), (Some(4), Some(4)));
}

/// It needn't be cast: put onto the battlefield by Bribery, it still checks
/// whether you've cast a red spell this turn (it can't be itself then).
#[test]
fn hotheaded_giant_put_onto_the_battlefield_checks_red_spells_cast() {
    for (shock_first, counters) in [(false, 2), (true, 0)] {
        let s = Scenario::new()
            .hand(P0, &[BRIBERY, SHOCK])
            .library(P1, &[HOTHEADED_GIANT, FOREST])
            .mana(P0, ManaType::Blue, 5)
            .mana(P0, ManaType::Red, 1)
            .build();
        let giant = find_in_library(&s, P1, &HOTHEADED_GIANT).unwrap();
        let s = if shock_first {
            resolve_top(&cast(
                &s,
                P0,
                &SHOCK,
                vec![Target::Player(P1)],
                Payment::from_pool(),
            ))
        } else {
            s
        };
        let s = cast(
            &s,
            P0,
            &BRIBERY,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let s = choose(&s, P0, vec![giant]);
        let g = s.find_on_battlefield(P0, &HOTHEADED_GIANT).unwrap();
        assert_eq!(counters_on(&s, g, CounterKind::MinusOneMinusOne), counters);
    }
}

/// Impelled Giant: "Tap an untapped red creature you control other than this
/// creature: +X/+0 until end of turn, where X is the tapped creature's power."
#[test]
fn impelled_giant_gets_the_power_of_the_tapped_red_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[IMPELLED_GIANT, HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let ig = s.find_on_battlefield(P0, &IMPELLED_GIANT).unwrap();
    let hill = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(ig, Keyword::Trample));
    let i = ability_index(&s, ig, "Tap an untapped red creature");
    let tap = |c: ObjectId| Payment {
        additional: vec![AdditionalCost::Tap(vec![c])],
        ..Payment::default()
    };
    assert!(
        activate(&s, P0, ig, i, vec![], tap(bears)).is_err(),
        "not red"
    );
    assert!(
        activate(&s, P0, ig, i, vec![], tap(ig)).is_err(),
        "not another creature"
    );
    let s = resolve_top(&activate(&s, P0, ig, i, vec![], tap(hill)).unwrap());
    assert_eq!((s.power(ig), s.toughness(ig)), (Some(6), Some(3)));
    assert!(s.object(hill).unwrap().tapped);
}

/// Puncture Blast: wither, 3 damage to any target.
#[test]
fn puncture_blast_deals_wither_damage_to_creatures() {
    let s = Scenario::new()
        .hand(P0, &[PUNCTURE_BLAST, PUNCTURE_BLAST])
        .battlefield(P1, &[INDOMITABLE_ANCIENTS])
        .mana(P0, ManaType::Red, 6)
        .build();
    let ia = s.find_on_battlefield(P1, &INDOMITABLE_ANCIENTS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PUNCTURE_BLAST,
        vec![Target::Object(ia)],
        Payment::from_pool(),
    ));
    assert_eq!(counters_on(&s, ia, CounterKind::MinusOneMinusOne), 3);
    assert_eq!(s.object(ia).unwrap().damage, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PUNCTURE_BLAST,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(life_of(&s, P1), 17, "ordinary damage to a player");
}

/// Rekindled Flame: 4 damage to any target; from the graveyard it returns to
/// your hand at your upkeep if an opponent has no cards in hand.
#[test]
fn rekindled_flame_deals_four_damage() {
    let s = Scenario::new()
        .hand(P0, &[REKINDLED_FLAME])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REKINDLED_FLAME,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(life_of(&s, P1), 16);
}

#[test]
fn rekindled_flame_returns_when_an_opponent_has_no_cards() {
    for yes in [true, false] {
        let s = Scenario::new()
            .active_player(P1)
            .turn(2)
            .graveyard(P0, &[REKINDLED_FLAME])
            .unknown_library(P0, 6)
            .unknown_library(P1, 6)
            .build();
        let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
        let s = resolve_top(&s);
        let s = option(&s, P0, usize::from(yes));
        assert_eq!(s.find_in_hand(P0, &REKINDLED_FLAME).is_some(), yes);
    }
}

#[test]
fn rekindled_flame_stays_while_every_opponent_has_cards() {
    let s = Scenario::new()
        .active_player(P1)
        .turn(2)
        .graveyard(P0, &[REKINDLED_FLAME])
        .hand(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Draw);
    assert!(s.stack.is_empty(), "no trigger");
    assert!(s.find_in_graveyard(P0, &REKINDLED_FLAME).is_some());
}

/// Stigma Lasher: wither; a player it damages can't gain life for the rest of
/// the game, even once it has left.
#[test]
fn stigma_lasher_stops_the_player_gaining_life() {
    let s = Scenario::new()
        .battlefield(P0, &[STIGMA_LASHER])
        .hand(P1, &[HEALING_SALVE])
        .battlefield(P1, &[PLAINS])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let l = s.find_on_battlefield(P0, &STIGMA_LASHER).unwrap();
    assert!(s.has_keyword(l, Keyword::Wither));
    let s = hit_unblocked(&s, l);
    let s = settle(&s);
    assert_eq!(life_of(&s, P1), 18);
    let plains = s.find_on_battlefield(P1, &PLAINS).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast_mode(
        &s,
        P1,
        &HEALING_SALVE,
        vec![Target::Player(P1)],
        Payment::tap(&[plains]),
        Some(0),
    ));
    assert_eq!(life_of(&s, P1), 18, "the life gain does nothing");
}

/// Thunderblust: haste, trample only while it has a -1/-1 counter, persist.
#[test]
fn thunderblust_has_trample_only_with_a_counter() {
    let s = Scenario::new().battlefield(P0, &[THUNDERBLUST]).build();
    let t = s.find_on_battlefield(P0, &THUNDERBLUST).unwrap();
    assert!(s.has_keyword(t, Keyword::Haste));
    assert!(!s.has_keyword(t, Keyword::Trample));
    let s = Scenario::new()
        .battlefield(P0, &[THUNDERBLUST])
        .counters(P0, &THUNDERBLUST, CounterKind::MinusOneMinusOne, 1)
        .build();
    let t = s.find_on_battlefield(P0, &THUNDERBLUST).unwrap();
    assert!(s.has_keyword(t, Keyword::Trample));
}

#[test]
fn thunderblust_persists_and_then_tramples() {
    let s = Scenario::new()
        .hand(P1, &[SHOCK, SHOCK])
        .battlefield(P0, &[THUNDERBLUST])
        .mana(P1, ManaType::Red, 2)
        .active_player(P1)
        .build();
    let t = s.find_on_battlefield(P0, &THUNDERBLUST).unwrap();
    let s = settle(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(t)],
        Payment::from_pool(),
    ));
    let back = s.find_on_battlefield(P0, &THUNDERBLUST).unwrap();
    assert_eq!(counters_on(&s, back, CounterKind::MinusOneMinusOne), 1);
    assert!(s.has_keyword(back, Keyword::Trample));
    assert_eq!((s.power(back), s.toughness(back)), (Some(6), Some(1)));
}

/// Unwilling Recruit: gain control until end of turn, untap, +X/+0 and haste.
#[test]
fn unwilling_recruit_steals_untaps_and_pumps() {
    let s = Scenario::new()
        .hand(P0, &[UNWILLING_RECRUIT])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .mana(P0, ManaType::Red, 5)
        .build();
    let g = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &UNWILLING_RECRUIT,
        vec![Target::Object(g)],
        2,
        Payment::from_pool(),
    ));
    assert_eq!(s.object(g).unwrap().controller, P0);
    assert!(!s.object(g).unwrap().tapped);
    assert_eq!(s.power(g), Some(5));
    assert!(s.has_keyword(g, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(s.object(g).unwrap().controller, P1, "back at end of turn");
    assert_eq!(s.power(g), Some(3));
}

#[test]
fn unwilling_recruit_can_target_your_own_creature() {
    let s = Scenario::new()
        .hand(P0, &[UNWILLING_RECRUIT])
        .battlefield_tapped(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let g = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &UNWILLING_RECRUIT,
        vec![Target::Object(g)],
        0,
        Payment::from_pool(),
    ));
    assert!(!s.object(g).unwrap().tapped);
}

/// Hatchet Bully's counter is put on as a cost, which Doubling Season
/// ("if an effect would put") doesn't double, unless Vorinclex's effect has
/// already made it two (614.16).
#[test]
fn hatchet_bully_counter_is_doubled_by_doubling_season_only_after_an_effect() {
    for (vorinclex, toughness) in [(false, 5), (true, 2)] {
        let mut s = plenty(Scenario::new(), P0).battlefield(P0, &[HATCHET_BULLY, DOUBLING_SEASON]);
        s = match vorinclex {
            true => s.battlefield(P0, &[VORINCLEX_MONSTROUS_RAIDER]),
            false => s.battlefield(P0, &[COLOSSAL_DREADMAW]),
        };
        let s = s.build();
        let on = match vorinclex {
            true => bf(&s, P0, &VORINCLEX_MONSTROUS_RAIDER),
            false => bf(&s, P0, &COLOSSAL_DREADMAW),
        };
        let bully = bf(&s, P0, &HATCHET_BULLY);
        let i = ability_index(&s, bully, "deals 2 damage");
        let payment = Payment {
            additional: vec![AdditionalCost::Blight(on)],
            ..Payment::from_pool()
        };
        let s = activate(&s, P0, bully, i, vec![Target::Player(P1)], payment).unwrap();
        assert_eq!(pt(&s, on), (toughness, toughness));
    }
}
