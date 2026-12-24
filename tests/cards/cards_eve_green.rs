//! Eventide (EVE) green cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Casts `card` from P0's graveyard with retrace, discarding the first
/// Forest in P0's hand, paying from the pool.
fn retrace(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    let spell = s.find_in_graveyard(P0, card).unwrap();
    let land = s.find_in_hand(P0, &FOREST).unwrap();
    cast_from(
        s,
        P0,
        spell,
        targets,
        Payment {
            additional: vec![AdditionalCost::Discard(land)],
            ..Payment::from_pool()
        },
    )
    .unwrap()
}

/// Monstrify: "Target creature gets +4/+4 until end of turn. Retrace".
#[test]
fn monstrify_retraced() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 4)
        .battlefield(P0, &[BEAR_CUB])
        .graveyard(P0, &[MONSTRIFY])
        .hand(P0, &[FOREST])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&retrace(&s, &MONSTRIFY, vec![Target::Object(bear)]));
    assert_eq!(s.power(bear), Some(6));
    assert_eq!(s.toughness(bear), Some(6));
    assert!(s.find_in_graveyard(P0, &MONSTRIFY).is_some());
}

/// Savage Conception: "Create a 3/3 green Beast creature token. Retrace".
#[test]
fn savage_conception_retraced() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 5)
        .graveyard(P0, &[SAVAGE_CONCEPTION])
        .hand(P0, &[FOREST])
        .build();
    let s = resolve_top(&retrace(&s, &SAVAGE_CONCEPTION, vec![]));
    let beast = *s.battlefield.last().unwrap();
    assert_eq!(s.object(beast).unwrap().card.name, "Beast Token");
    assert_eq!(s.power(beast), Some(3));
}

/// Primalcrux: "Trample. Chroma — This creature's power and toughness are
/// each equal to the number of green mana symbols in the mana costs of
/// permanents you control." Rulings: it counts its own symbols on the
/// battlefield, not elsewhere (it isn't a permanent there); hybrid symbols
/// count.
#[test]
fn primalcrux_counts_green_symbols_among_your_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[PRIMALCRUX, KITCHEN_FINKS])
        .battlefield(P1, &[PRIMALCRUX])
        .hand(P0, &[PRIMALCRUX])
        .build();
    let crux = s.find_on_battlefield(P0, &PRIMALCRUX).unwrap();
    assert_eq!(s.power(crux), Some(8));
    assert_eq!(s.toughness(crux), Some(8));
    assert!(s.has_keyword(crux, Keyword::Trample));
    // In the hand it isn't a permanent: only Kitchen Finks counts.
    let in_hand = s.find_in_hand(P0, &PRIMALCRUX).unwrap();
    assert_eq!(s.power(in_hand), Some(8));
}

/// Phosphorescent Feast: "Chroma — Reveal any number of cards in your
/// hand. You gain 2 life for each green mana symbol in those cards' mana
/// costs." Ruling: hybrid symbols count; mana symbols in a text box don't.
#[test]
fn phosphorescent_feast_gains_life_for_revealed_green_symbols() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 5)
        .hand(
            P0,
            &[PHOSPHORESCENT_FEAST, PRIMALCRUX, KITCHEN_FINKS, BEAR_CUB],
        )
        .build();
    let crux = s.find_in_hand(P0, &PRIMALCRUX).unwrap();
    let finks = s.find_in_hand(P0, &KITCHEN_FINKS).unwrap();
    let s = cast(&s, P0, &PHOSPHORESCENT_FEAST, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![crux, finks]);
    // Six plus two green symbols: 16 life. Bear Cub stays unrevealed.
    assert_eq!(s.player(P0).life, 36);
    assert_eq!(s.player(P0).hand.len(), 3);
}

#[test]
fn phosphorescent_feast_may_reveal_nothing() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 5)
        .hand(P0, &[PHOSPHORESCENT_FEAST, PRIMALCRUX])
        .build();
    let s = cast(&s, P0, &PHOSPHORESCENT_FEAST, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.player(P0).life, 20);
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Aerie Ouphes: "Sacrifice this creature: It deals damage equal to its power
/// to target creature with flying. Persist." With no -1/-1 counter it returns
/// before the ability resolves, but the damage uses the power it had (3).
#[test]
fn aerie_ouphes_sacrifices_to_damage_a_flyer_and_persists() {
    let s = Scenario::new()
        .battlefield(P0, &[AERIE_OUPHES])
        .battlefield(P1, &[AIR_ELEMENTAL, GRIZZLY_BEARS])
        .build();
    let o = s.find_on_battlefield(P0, &AERIE_OUPHES).unwrap();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, o, "Sacrifice this creature");
    assert!(
        activate(
            &s,
            P0,
            o,
            i,
            vec![Target::Object(bears)],
            Payment::default()
        )
        .is_err(),
        "no flying"
    );
    let s = activate(&s, P0, o, i, vec![Target::Object(air)], Payment::default()).unwrap();
    let s = settle(&s);
    assert_eq!(s.object(air).unwrap().damage, 3);
    let back = s.find_on_battlefield(P0, &AERIE_OUPHES).unwrap();
    assert_eq!(
        s.object(back)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        1
    );
}

#[test]
fn aerie_ouphes_with_a_counter_does_not_persist() {
    let s = Scenario::new()
        .battlefield(P0, &[AERIE_OUPHES])
        .counters(P0, &AERIE_OUPHES, CounterKind::MinusOneMinusOne, 1)
        .battlefield(P1, &[AIR_ELEMENTAL])
        .build();
    let o = s.find_on_battlefield(P0, &AERIE_OUPHES).unwrap();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let i = ability_index(&s, o, "Sacrifice this creature");
    let s = settle(&activate(&s, P0, o, i, vec![Target::Object(air)], Payment::default()).unwrap());
    assert_eq!(
        s.object(air).unwrap().damage,
        2,
        "its power with the counter"
    );
    assert!(s.find_on_battlefield(P0, &AERIE_OUPHES).is_none());
    assert!(s.find_in_graveyard(P0, &AERIE_OUPHES).is_some());
}

/// Helix Pinnacle: "Shroud. {X}: Put X tower counters on this enchantment."
#[test]
fn helix_pinnacle_collects_tower_counters_and_has_shroud() {
    let s = Scenario::new()
        .battlefield(P0, &[HELIX_PINNACLE, SHINEWEND])
        .battlefield(P1, &[SHINEWEND])
        .mana(P0, ManaType::Green, 3)
        .build();
    let hp = s.find_on_battlefield(P0, &HELIX_PINNACLE).unwrap();
    assert!(s.has_keyword(hp, Keyword::Shroud));
    let i = ability_index(&s, hp, "Put X tower counters");
    let s = resolve_top(&activate_x(&s, P0, hp, i, vec![], Payment::from_pool(), 3).unwrap());
    assert_eq!(
        s.object(hp)
            .unwrap()
            .counter(&CounterKind::Named("tower".to_string())),
        3
    );
}

#[test]
fn helix_pinnacle_cant_be_targeted() {
    let s = Scenario::new()
        .battlefield(P0, &[HELIX_PINNACLE])
        .battlefield(P1, &[SHINEWEND])
        .counters(P1, &SHINEWEND, CounterKind::PlusOnePlusOne, 1)
        .mana(P1, ManaType::White, 2)
        .active_player(P1)
        .build();
    let hp = s.find_on_battlefield(P0, &HELIX_PINNACLE).unwrap();
    let sw = s.find_on_battlefield(P1, &SHINEWEND).unwrap();
    let i = ability_index(&s, sw, "Destroy target enchantment");
    assert!(
        activate(
            &s,
            P1,
            sw,
            i,
            vec![Target::Object(hp)],
            Payment {
                additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
                    sw,
                    CounterKind::PlusOnePlusOne,
                    1
                )])],
                ..Payment::from_pool()
            }
        )
        .is_err()
    );
}

/// "At the beginning of your upkeep, if there are 100 or more tower counters
/// on this enchantment, you win the game."
#[test]
fn helix_pinnacle_wins_at_a_hundred_counters() {
    for (n, wins) in [(100, true), (99, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[HELIX_PINNACLE])
            .counters(
                P0,
                &HELIX_PINNACLE,
                CounterKind::Named("tower".to_string()),
                n,
            )
            .unknown_library(P0, 6)
            .unknown_library(P1, 6)
            .build();
        let s = advance_until(&s, |s| {
            s.turn.number == 3 && (!s.stack.is_empty() || s.turn.step == Step::Draw)
        });
        let s = settle(&s);
        assert_eq!(s.status == GameStatus::Finished { winner: Some(P0) }, wins);
    }
}

fn drain(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn obj(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

/// Passes priority until a decision is pending or the stack is empty.
fn to_decision(s: &GameState) -> GameState {
    let mut s = s.clone();
    while s.pending.is_none() && !s.stack.is_empty() {
        let Some(p) = s.priority else { break };
        s = act(&s, GameAction::pass(p));
    }
    s
}

/// Marshdrinker Giant: destroy target Island or Swamp an opponent controls.
#[test]
fn marshdrinker_giant_destroys_an_island_or_swamp() {
    let s = Scenario::new()
        .battlefield(P1, &[ISLAND, SWAMP, FOREST])
        .battlefield(P0, &[SWAMP])
        .hand(P0, &[MARSHDRINKER_GIANT])
        .mana(P0, ManaType::Green, 5)
        .build();
    let forest = obj(&s, P1, &FOREST);
    let swamp = obj(&s, P1, &SWAMP);
    let own = obj(&s, P0, &SWAMP);
    let s = cast(&s, P0, &MARSHDRINKER_GIANT, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    for bad in [forest, own] {
        let r = apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bad)],
            },
            &ApplyFlags::NONE,
        );
        assert!(r.is_err(), "only an opponent's Island or Swamp");
    }
    let s = drain(&choose_targets(&s, P0, vec![Target::Object(swamp)]));
    assert!(s.find_in_graveyard(P1, &SWAMP).is_some());
    assert!(s.find_on_battlefield(P1, &ISLAND).is_some());
}

/// Nettle Sentinel: it doesn't untap during your untap step; whenever you cast
/// a green spell you may untap it.
#[test]
fn nettle_sentinel_doesnt_untap_but_untaps_for_green_spells() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield_tapped(P0, &[NETTLE_SENTINEL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let n = obj(&s, P0, &NETTLE_SENTINEL);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Draw
    });
    assert!(s.object(n).unwrap().tapped, "stays tapped");
    for (yes, tapped) in [(1usize, false), (0, true)] {
        let s = Scenario::new()
            .battlefield_tapped(P0, &[NETTLE_SENTINEL])
            .hand(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 2)
            .build();
        let n = obj(&s, P0, &NETTLE_SENTINEL);
        let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
        let s = to_decision(&s);
        let s = drain(&option(&s, P0, yes));
        assert_eq!(s.object(n).unwrap().tapped, tapped);
    }
}

/// Regal Force: draw a card for each green creature you control, itself
/// included.
#[test]
fn regal_force_draws_for_each_green_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[REGAL_FORCE])
        .unknown_library(P0, 8)
        .mana(P0, ManaType::Green, 7)
        .build();
    let s = drain(&cast(&s, P0, &REGAL_FORCE, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 3, "two Bears and itself");
}

/// Swirling Spriggan: target creature you control becomes the colors of your
/// choice (any number, not colorless) until end of turn.
#[test]
fn swirling_spriggan_recolors_your_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SWIRLING_SPRIGGAN, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 4)
        .build();
    let sp = obj(&s, P0, &SWIRLING_SPRIGGAN);
    let bear = obj(&s, P0, &GRIZZLY_BEARS);
    let giant = obj(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, sp, "becomes the color");
    assert!(
        activate(
            &s,
            P0,
            sp,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "you control"
    );
    let s = activate(
        &s,
        P0,
        sp,
        i,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    // Red and white (bits 3 and 0 of the five colors).
    let s = drain(&option(&s, P0, (1 << 3) | 1));
    let colors = s.characteristics(bear).unwrap().colors.clone();
    assert!(colors.contains(&Color::Red) && colors.contains(&Color::White));
    assert!(!colors.contains(&Color::Green));
}

/// Talara's Battalion: castable only if you've cast another green spell this
/// turn; trample.
#[test]
fn talaras_battalion_needs_another_green_spell() {
    let s = Scenario::new()
        .hand(P0, &[TALARAS_BATTALION, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 4)
        .build();
    assert!(try_cast(&s, P0, &TALARAS_BATTALION, vec![], Payment::from_pool()).is_err());
    let s = drain(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let s = drain(&cast(
        &s,
        P0,
        &TALARAS_BATTALION,
        vec![],
        Payment::from_pool(),
    ));
    let t = obj(&s, P0, &TALARAS_BATTALION);
    assert!(s.has_keyword(t, Keyword::Trample));
}

/// Talara's Battalion: a nongreen spell doesn't count.
#[test]
fn talaras_battalion_ignores_nongreen_spells() {
    let s = Scenario::new()
        .hand(P0, &[TALARAS_BATTALION, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = drain(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(try_cast(&s, P0, &TALARAS_BATTALION, vec![], Payment::from_pool()).is_err());
}

/// Tilling Treefolk: return up to two target land cards from your graveyard
/// to your hand.
#[test]
fn tilling_treefolk_returns_up_to_two_lands() {
    let s = Scenario::new()
        .hand(P0, &[TILLING_TREEFOLK])
        .graveyard(P0, &[FOREST, ISLAND, SWAMP, GRIZZLY_BEARS])
        .graveyard(P1, &[PLAINS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let island = s.find_in_graveyard(P0, &ISLAND).unwrap();
    let swamp = s.find_in_graveyard(P0, &SWAMP).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_in_graveyard(P1, &PLAINS).unwrap();
    let s = cast(&s, P0, &TILLING_TREEFOLK, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    for bad in [vec![forest, island, swamp], vec![bears], vec![theirs]] {
        let r = apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: bad.into_iter().map(Target::Object).collect(),
            },
            &ApplyFlags::NONE,
        );
        assert!(r.is_err(), "at most two, your own land cards");
    }
    let s = drain(&choose_targets(
        &s,
        P0,
        vec![Target::Object(forest), Target::Object(island)],
    ));
    assert!(s.find_in_hand(P0, &FOREST).is_some() && s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &SWAMP).is_some());
}

/// Twinblade Slasher: wither; {1}{G}: +2/+2, once each turn.
#[test]
fn twinblade_slasher_pumps_once_each_turn_and_withers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TWINBLADE_SLASHER])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Green, 4)
        .build();
    let t = obj(&s, P0, &TWINBLADE_SLASHER);
    let angel = obj(&s, P1, &SERRA_ANGEL);
    let s = attack(&s, P0, &[t], P1);
    let i = ability_index(&s, t, "gets +2/+2");
    let s = drain(&activate(&s, P0, t, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(t), s.toughness(t)), (Some(3), Some(3)));
    assert!(
        activate(&s, P0, t, i, vec![], Payment::from_pool()).is_err(),
        "once each turn"
    );
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareBlockers);
    let s = block(&s, P1, angel, t);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    let counters = s
        .object(angel)
        .unwrap()
        .counters
        .get(&CounterKind::MinusOneMinusOne)
        .copied()
        .unwrap_or(0);
    assert_eq!(counters, 3, "wither: damage as -1/-1 counters");
}

/// Wickerbough Elder: enters with a -1/-1 counter; {G}, remove it: destroy
/// target artifact or enchantment (a target is required).
#[test]
fn wickerbough_elder_removes_its_counter_to_destroy() {
    let s = Scenario::new()
        .hand(P0, &[WICKERBOUGH_ELDER])
        .battlefield(P1, &[BITTERBLOSSOM, ENDLESS_HORIZONS, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 6)
        .build();
    let blossom = obj(&s, P1, &BITTERBLOSSOM);
    let bear = obj(&s, P1, &GRIZZLY_BEARS);
    let s = drain(&cast(
        &s,
        P0,
        &WICKERBOUGH_ELDER,
        vec![],
        Payment::from_pool(),
    ));
    let e = obj(&s, P0, &WICKERBOUGH_ELDER);
    assert_eq!((s.power(e), s.toughness(e)), (Some(3), Some(3)));
    let i = ability_index(&s, e, "Destroy target artifact or enchantment");
    assert!(
        activate(
            &s,
            P0,
            e,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature isn't an artifact or enchantment"
    );
    let s = drain(
        &activate(
            &s,
            P0,
            e,
            i,
            vec![Target::Object(blossom)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &BITTERBLOSSOM).is_none());
    assert_eq!((s.power(e), s.toughness(e)), (Some(4), Some(4)));
    let horizons = obj(&s, P1, &ENDLESS_HORIZONS);
    assert!(
        activate(
            &s,
            P0,
            e,
            i,
            vec![Target::Object(horizons)],
            Payment::from_pool()
        )
        .is_err(),
        "no counter left to remove"
    );
}

/// Nettle Sentinel ruling: its trigger resolves before the spell that caused
/// it, so it untaps the creature even if that spell is countered.
#[test]
fn nettle_sentinel_untaps_even_if_the_spell_is_countered() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[NETTLE_SENTINEL])
        .hand(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[DREAM_FRACTURE])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Blue, 3)
        .build();
    let n = obj(&s, P0, &NETTLE_SENTINEL);
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &DREAM_FRACTURE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    // Fracture resolves first, then the Sentinel's trigger, then the Bears
    // (already countered).
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let s = drain(&option(&s, P0, 1));
    assert!(
        s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some(),
        "countered"
    );
    assert!(!s.object(n).unwrap().tapped, "but the Sentinel untapped");
}

/// Regal Force ruling: it counts itself when its ability resolves.
#[test]
fn regal_force_counts_itself() {
    let s = Scenario::new()
        .hand(P0, &[REGAL_FORCE])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Green, 7)
        .build();
    let s = drain(&cast(&s, P0, &REGAL_FORCE, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 1);
}
