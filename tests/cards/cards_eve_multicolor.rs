//! Eventide (EVE) multicolored cards.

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

/// Call the Skybreaker: "Create a 5/5 blue and red Elemental creature
/// token with flying. Retrace".
#[test]
fn call_the_skybreaker_retraced() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 7)
        .graveyard(P0, &[CALL_THE_SKYBREAKER])
        .hand(P0, &[FOREST])
        .build();
    let s = resolve_top(&retrace(&s, &CALL_THE_SKYBREAKER, vec![]));
    let token = *s.battlefield.last().unwrap();
    assert_eq!(s.power(token), Some(5));
    assert!(s.has_keyword(token, Keyword::Flying));
    assert!(s.find_in_graveyard(P0, &CALL_THE_SKYBREAKER).is_some());
}

/// Worm Harvest: "Create a 1/1 black and green Worm creature token for
/// each land card in your graveyard. Retrace". Ruling: the land discarded
/// to retrace it is counted.
#[test]
fn worm_harvest_counts_the_land_discarded_for_retrace() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 5)
        .graveyard(P0, &[WORM_HARVEST, SWAMP, BEAR_CUB])
        .graveyard(P1, &[SWAMP])
        .hand(P0, &[FOREST])
        .build();
    let s = resolve_top(&retrace(&s, &WORM_HARVEST, vec![]));
    let worms = s
        .battlefield
        .iter()
        .filter(|id| s.object(**id).is_some_and(|o| o.card.name == "Worm Token"))
        .count();
    assert_eq!(worms, 2);
}

/// Waves of Aggression: "Untap all creatures that attacked this turn.
/// After this main phase, there is an additional combat phase followed by
/// an additional main phase. Retrace". Ruling: every creature that
/// attacked this turn untaps.
#[test]
fn waves_of_aggression_untaps_attackers_and_adds_a_combat() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .battlefield(P0, &[MOUNTAIN; 5])
        .graveyard(P0, &[WAVES_OF_AGGRESSION])
        .hand(P0, &[FOREST])
        .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let s = attack(&s, P0, &bears[..1], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.object(bears[0]).unwrap().tapped);
    let s = act(
        &s,
        GameAction::cast(P0, s.find_in_graveyard(P0, &WAVES_OF_AGGRESSION).unwrap())
            .payment(Payment {
                additional: vec![AdditionalCost::Discard(
                    s.find_in_hand(P0, &FOREST).unwrap(),
                )],
                ..Payment::tap(&s.find_all_on_battlefield(P0, &MOUNTAIN))
            })
            .build(),
    );
    let s = resolve_top(&s);
    assert!(!s.object(bears[0]).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    assert_eq!(s.turn.active_player, P0);
}

/// Spitting Image: "Create a token that's a copy of target creature.
/// Retrace". Ruling: the copy doesn't copy counters or other effects.
#[test]
fn spitting_image_copies_printed_values_only() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 6)
        .battlefield(P1, &[BEAR_CUB])
        .counters(P1, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .graveyard(P0, &[SPITTING_IMAGE])
        .hand(P0, &[FOREST])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!(s.power(bear), Some(4));
    let s = resolve_top(&retrace(&s, &SPITTING_IMAGE, vec![Target::Object(bear)]));
    let copies = s.find_all_on_battlefield(P0, &BEAR_CUB);
    assert_eq!(copies.len(), 1);
    assert_eq!(s.power(copies[0]), Some(2));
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
        s = act(&s, GameAction::pass(s.priority.unwrap()));
    }
    s
}

fn counters_on(s: &GameState, id: ObjectId, kind: CounterKind) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&kind)
        .copied()
        .unwrap_or(0)
}

/// Batwing Brume: {W} spent prevents all combat damage; {B} spent makes each
/// player lose 1 life per attacking creature they control; {W}{B} does both.
#[test]
fn batwing_brume_checks_the_mana_spent() {
    // (white, black): P0 life, P1 life after combat with two P0 attackers.
    for (w, b, p0, p1) in [(2u32, 0u32, 20, 20), (0, 2, 18, 15), (1, 1, 18, 20)] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
            .hand(P0, &[BATWING_BRUME])
            .mana(P0, ManaType::White, w)
            .mana(P0, ManaType::Black, b)
            .build();
        let a = obj(&s, P0, &GRIZZLY_BEARS);
        let g = obj(&s, P0, &HILL_GIANT);
        let s = attack(&s, P0, &[a, g], P1);
        let s = drain(&cast(&s, P0, &BATWING_BRUME, vec![], Payment::from_pool()));
        let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
        assert_eq!(s.player(P0).life, p0, "white {w} black {b}");
        assert_eq!(s.player(P1).life, p1, "white {w} black {b}");
    }
}

/// Bloodied Ghost: flying, enters with a -1/-1 counter (a 2/2).
#[test]
fn bloodied_ghost_enters_with_a_counter() {
    let s = Scenario::new()
        .hand(P0, &[BLOODIED_GHOST])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = drain(&cast(&s, P0, &BLOODIED_GHOST, vec![], Payment::from_pool()));
    let g = obj(&s, P0, &BLOODIED_GHOST);
    assert_eq!((s.power(g), s.toughness(g)), (Some(2), Some(2)));
    assert!(s.has_keyword(g, Keyword::Flying));
}

/// Cauldron Haze: any number of target creatures gain persist until end of
/// turn.
#[test]
fn cauldron_haze_gives_persist_to_each_target() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[CAULDRON_HAZE, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 2)
        .build();
    let a = obj(&s, P0, &GRIZZLY_BEARS);
    let g = obj(&s, P0, &HILL_GIANT);
    let s = drain(&cast(
        &s,
        P0,
        &CAULDRON_HAZE,
        vec![Target::Object(a)],
        Payment::from_pool(),
    ));
    let s = drain(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(a)],
        Payment::from_pool(),
    ));
    let s = drain(&s);
    let back = obj(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(
        counters_on(&s, back, CounterKind::MinusOneMinusOne),
        1,
        "persisted"
    );
    // The one not targeted doesn't persist.
    let s = drain(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(g)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
}

/// Cauldron Haze: zero targets is fine.
#[test]
fn cauldron_haze_may_have_no_targets() {
    let s = Scenario::new()
        .hand(P0, &[CAULDRON_HAZE])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = drain(&cast(&s, P0, &CAULDRON_HAZE, vec![], Payment::from_pool()));
    assert!(s.find_in_graveyard(P0, &CAULDRON_HAZE).is_some());
}

/// Deathbringer Liege: other white and black creatures get +1/+1 (+2/+2 for
/// both); a white spell may tap target creature; a black spell may destroy
/// target creature if it's tapped.
#[test]
fn deathbringer_liege_anthems_and_triggers() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                DEATHBRINGER_LIEGE,
                SUTURE_SPIRIT,
                PRICKLY_BOGGART,
                NIP_GWYLLION,
                GRIZZLY_BEARS,
            ],
        )
        .battlefield(P1, &[SUTURE_SPIRIT])
        .build();
    let p = |id: &OracleId| s.power(obj(&s, P0, id));
    assert_eq!(p(&DEATHBRINGER_LIEGE), Some(3), "not itself");
    assert_eq!(p(&SUTURE_SPIRIT), Some(2));
    assert_eq!(p(&PRICKLY_BOGGART), Some(2));
    assert_eq!(p(&NIP_GWYLLION), Some(3), "white and black: +2/+2");
    assert_eq!(p(&GRIZZLY_BEARS), Some(2));
    assert_eq!(s.power(obj(&s, P1, &SUTURE_SPIRIT)), Some(1));
}

/// Deathbringer Liege: white spell taps, then a black spell destroys it; a
/// black spell does nothing to an untapped creature.
#[test]
fn deathbringer_liege_taps_then_destroys() {
    let s = Scenario::new()
        .battlefield(P0, &[DEATHBRINGER_LIEGE])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[SUTURE_SPIRIT, PRICKLY_BOGGART, PRICKLY_BOGGART])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 2)
        .build();
    let bear = obj(&s, P1, &GRIZZLY_BEARS);
    let giant = obj(&s, P1, &HILL_GIANT);
    // Black spell at an untapped Giant: nothing happens.
    let s = cast(&s, P0, &PRICKLY_BOGGART, vec![], Payment::from_pool());
    let s = to_decision(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    let s = drain(&option(&s, P0, 1));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some(), "untapped");
    // White spell taps the Bears.
    let s = cast(&s, P0, &SUTURE_SPIRIT, vec![], Payment::from_pool());
    let s = to_decision(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    let s = drain(&option(&s, P0, 1));
    assert!(s.object(bear).unwrap().tapped);
    // Black spell now destroys the tapped Bears.
    let s = cast(&s, P0, &PRICKLY_BOGGART, vec![], Payment::from_pool());
    let s = to_decision(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    let s = drain(&option(&s, P0, 1));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Divinity of Pride: flying, lifelink; +4/+4 with 25 or more life.
#[test]
fn divinity_of_pride_grows_at_25_life() {
    for (life, power) in [(24, 4), (25, 8)] {
        let s = Scenario::new()
            .life(P0, life)
            .battlefield(P0, &[DIVINITY_OF_PRIDE])
            .build();
        let d = obj(&s, P0, &DIVINITY_OF_PRIDE);
        assert_eq!(s.power(d), Some(power), "life {life}");
        assert!(s.has_keyword(d, Keyword::Flying) && s.has_keyword(d, Keyword::Lifelink));
    }
}

/// Edge of the Divinity: +1/+2 if enchanted creature is white, +2/+1 if black,
/// both if both, neither if neither.
#[test]
fn edge_of_the_divinity_checks_colors() {
    // (creature, expected power, expected toughness)
    for (card, p, t) in [
        (SUTURE_SPIRIT, 2, 3),
        (PRICKLY_BOGGART, 3, 2),
        (NIP_GWYLLION, 4, 4),
        (GRIZZLY_BEARS, 2, 2),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .hand(P0, &[EDGE_OF_THE_DIVINITY])
            .mana(P0, ManaType::White, 1)
            .build();
        let c = obj(&s, P0, &card);
        let s = drain(&cast(
            &s,
            P0,
            &EDGE_OF_THE_DIVINITY,
            vec![Target::Object(c)],
            Payment::from_pool(),
        ));
        assert_eq!((s.power(c), s.toughness(c)), (Some(p), Some(t)), "{card}");
    }
}

/// Evershrike: +2/+2 for each Aura attached; {X}{W/B}{W/B} from the
/// graveyard returns it and an Aura of mana value X or less from your hand
/// comes in attached; without one it's exiled.
#[test]
fn evershrike_returns_with_an_aura_or_is_exiled() {
    let s = Scenario::new()
        .graveyard(P0, &[EVERSHRIKE])
        .hand(P0, &[RECUMBENT_BLISS])
        .mana(P0, ManaType::White, 5)
        .build();
    let card = s.find_in_graveyard(P0, &EVERSHRIKE).unwrap();
    let i = ability_index(&s, card, "Return this card");
    let s = drain(&activate_x(&s, P0, card, i, vec![], Payment::from_pool(), 3).unwrap());
    let s = if s.pending.is_some() {
        let bliss = s.find_in_hand(P0, &RECUMBENT_BLISS).unwrap();
        drain(&choose(&s, P0, vec![bliss]))
    } else {
        s
    };
    let names: Vec<_> = s
        .permanents()
        .map(|o| (o.card.name.clone(), o.attached_to))
        .collect();
    let e = obj(&s, P0, &EVERSHRIKE);
    assert_eq!(
        (s.power(e), s.toughness(e)),
        (Some(4), Some(4)),
        "one Aura {names:?} {e:?} {:?}",
        s.pending
    );
    assert!(s.find_on_battlefield(P0, &RECUMBENT_BLISS).is_some());
}

/// Evershrike: with X = 0 (no Aura can come) it returns and is exiled.
#[test]
fn evershrike_with_no_aura_is_exiled() {
    let s = Scenario::new()
        .graveyard(P0, &[EVERSHRIKE])
        .mana(P0, ManaType::White, 2)
        .build();
    let card = s.find_in_graveyard(P0, &EVERSHRIKE).unwrap();
    let i = ability_index(&s, card, "Return this card");
    let s = drain(&activate_x(&s, P0, card, i, vec![], Payment::from_pool(), 0).unwrap());
    assert!(
        s.find_on_battlefield(P0, &EVERSHRIKE).is_none(),
        "{:?}",
        s.pending
    );
    assert!(s.find_in_graveyard(P0, &EVERSHRIKE).is_none());
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

/// Gwyllion Hedge-Mage: with two Plains you may make a Kithkin Soldier; with
/// two Swamps you may put a -1/-1 counter on target creature; with fewer, nothing.
#[test]
fn gwyllion_hedge_mage_checks_its_lands() {
    for (yes, soldiers) in [(1usize, 1usize), (0, 0)] {
        let s = Scenario::new()
            .battlefield(P0, &[PLAINS, PLAINS])
            .hand(P0, &[GWYLLION_HEDGE_MAGE])
            .mana(P0, ManaType::White, 3)
            .build();
        let s = cast(&s, P0, &GWYLLION_HEDGE_MAGE, vec![], Payment::from_pool());
        let s = to_decision(&s);
        let s = drain(&option(&s, P0, yes));
        let n = s
            .permanents()
            .filter(|o| o.card.name == "Kithkin Soldier Token")
            .count();
        assert_eq!(n, soldiers);
    }
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, SWAMP])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[GWYLLION_HEDGE_MAGE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let giant = obj(&s, P1, &HILL_GIANT);
    let s = cast(&s, P0, &GWYLLION_HEDGE_MAGE, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = to_decision(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    let s = drain(&option(&s, P0, 1));
    assert_eq!(counters_on(&s, giant, CounterKind::MinusOneMinusOne), 1);
    // One Plains and one Swamp: neither ability triggers.
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, SWAMP])
        .hand(P0, &[GWYLLION_HEDGE_MAGE])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = cast(&s, P0, &GWYLLION_HEDGE_MAGE, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(s.stack.is_empty() && s.pending.is_none(), "no triggers");
}

/// Harvest Gwyllion: wither.
#[test]
fn harvest_gwyllion_deals_damage_as_counters() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HARVEST_GWYLLION])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let h = obj(&s, P0, &HARVEST_GWYLLION);
    let giant = obj(&s, P1, &HILL_GIANT);
    let s = attack(&s, P0, &[h], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareBlockers);
    let s = block(&s, P1, giant, h);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(counters_on(&s, giant, CounterKind::MinusOneMinusOne), 2);
}

/// Nightsky Mimic: a spell that's both white and black makes it a 4/4 flier
/// until end of turn; a spell of only one of them doesn't.
#[test]
fn nightsky_mimic_needs_a_white_and_black_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[NIGHTSKY_MIMIC])
        .hand(P0, &[SUTURE_SPIRIT, NIP_GWYLLION])
        .mana(P0, ManaType::White, 3)
        .build();
    let m = obj(&s, P0, &NIGHTSKY_MIMIC);
    let s = cast(&s, P0, &SUTURE_SPIRIT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "white only: no trigger");
    let s = drain(&s);
    let s = drain(&cast(&s, P0, &NIP_GWYLLION, vec![], Payment::from_pool()));
    assert_eq!((s.power(m), s.toughness(m)), (Some(4), Some(4)));
    assert!(s.has_keyword(m, Keyword::Flying));
}

/// Nip Gwyllion: lifelink.
#[test]
fn nip_gwyllion_has_lifelink() {
    let s = Scenario::new().battlefield(P0, &[NIP_GWYLLION]).build();
    assert!(s.has_keyword(obj(&s, P0, &NIP_GWYLLION), Keyword::Lifelink));
}

/// Pyrrhic Revival: each player returns each creature card from their
/// graveyard with an additional -1/-1 counter; a 1/1 dies at once.
#[test]
fn pyrrhic_revival_returns_everyones_creatures_with_a_counter() {
    let s = Scenario::new()
        .hand(P0, &[PYRRHIC_REVIVAL])
        .graveyard(P0, &[GRIZZLY_BEARS, CURSECATCHER])
        .graveyard(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = drain(&cast(
        &s,
        P0,
        &PYRRHIC_REVIVAL,
        vec![],
        Payment::from_pool(),
    ));
    let bear = obj(&s, P0, &GRIZZLY_BEARS);
    let giant = obj(&s, P1, &HILL_GIANT);
    assert_eq!(s.power(bear), Some(1));
    assert_eq!(s.power(giant), Some(2));
    assert!(
        s.find_on_battlefield(P0, &CURSECATCHER).is_none(),
        "1/1 with a counter dies"
    );
    assert!(s.find_in_graveyard(P0, &CURSECATCHER).is_some());
}

/// Restless Apparition: {W/B}{W/B}{W/B}: +3/+3; persist.
#[test]
fn restless_apparition_pumps_and_persists() {
    let s = Scenario::new()
        .battlefield(P0, &[RESTLESS_APPARITION])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 3)
        .mana(P1, ManaType::Red, 1)
        .build();
    let r = obj(&s, P0, &RESTLESS_APPARITION);
    let i = ability_index(&s, r, "+3/+3");
    let s = drain(&activate(&s, P0, r, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(r), Some(5));
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[RESTLESS_APPARITION])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let r = obj(&s, P0, &RESTLESS_APPARITION);
    let s = drain(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(r)],
        Payment::from_pool(),
    ));
    let s = drain(&s);
    let back = obj(&s, P0, &RESTLESS_APPARITION);
    assert_eq!(counters_on(&s, back, CounterKind::MinusOneMinusOne), 1);
}

/// Stillmoon Cavalier: protection from white and from black (a red spell can
/// still target it).
#[test]
fn stillmoon_cavalier_has_protection_from_white_and_black() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[STILLMOON_CAVALIER])
        .hand(P1, &[UNMAKE, LIGHTNING_BOLT])
        .mana(P1, ManaType::White, 3)
        .mana(P1, ManaType::Red, 1)
        .build();
    let c = obj(&s, P0, &STILLMOON_CAVALIER);
    assert!(
        try_cast(
            &s,
            P1,
            &UNMAKE,
            vec![Target::Object(c)],
            Payment::from_pool()
        )
        .is_err(),
        "protection from white and black"
    );
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(c)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Stillmoon Cavalier: its three hybrid abilities.
#[test]
fn stillmoon_cavalier_gains_flying_first_strike_and_power() {
    let s = Scenario::new()
        .battlefield(P0, &[STILLMOON_CAVALIER])
        .mana(P0, ManaType::White, 4)
        .build();
    let c = obj(&s, P0, &STILLMOON_CAVALIER);
    let i = ability_index(&s, c, "gains flying");
    let s = drain(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(c, Keyword::Flying));
    let i = ability_index(&s, c, "gains first strike");
    let s = drain(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(c, Keyword::FirstStrike));
    let i = ability_index(&s, c, "+1/+0");
    let s = drain(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(c), Some(3));
}

/// Unmake: exile target creature.
#[test]
fn unmake_exiles_a_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[UNMAKE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bear = obj(&s, P1, &GRIZZLY_BEARS);
    let s = drain(&cast(
        &s,
        P0,
        &UNMAKE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
}

/// Voracious Hatchling: enters with four -1/-1 counters; each white or black
/// spell you cast removes one (two for a white-and-black spell).
#[test]
fn voracious_hatchling_removes_a_counter_per_color() {
    let s = Scenario::new()
        .hand(
            P0,
            &[
                VORACIOUS_HATCHLING,
                SUTURE_SPIRIT,
                NIP_GWYLLION,
                GRIZZLY_BEARS,
            ],
        )
        .mana(P0, ManaType::White, 8)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = drain(&cast(
        &s,
        P0,
        &VORACIOUS_HATCHLING,
        vec![],
        Payment::from_pool(),
    ));
    let h = obj(&s, P0, &VORACIOUS_HATCHLING);
    assert_eq!(counters_on(&s, h, CounterKind::MinusOneMinusOne), 4);
    assert!(s.has_keyword(h, Keyword::Lifelink));
    let s = drain(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(
        counters_on(&s, h, CounterKind::MinusOneMinusOne),
        4,
        "green doesn't"
    );
    let s = drain(&cast(&s, P0, &SUTURE_SPIRIT, vec![], Payment::from_pool()));
    assert_eq!(counters_on(&s, h, CounterKind::MinusOneMinusOne), 3);
    let s = drain(&cast(&s, P0, &NIP_GWYLLION, vec![], Payment::from_pool()));
    assert_eq!(
        counters_on(&s, h, CounterKind::MinusOneMinusOne),
        1,
        "both abilities"
    );
}

/// Clout of the Dominus: a blue creature gets +1/+1 and shroud, a red one
/// +1/+1 and haste, any other nothing.
#[test]
fn clout_of_the_dominus_checks_the_color() {
    for (card, p, shroud, haste) in [
        (CURSECATCHER, 2, true, false),
        (HILL_GIANT, 4, false, true),
        (GRIZZLY_BEARS, 2, false, false),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .hand(P0, &[CLOUT_OF_THE_DOMINUS])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Red, 1)
            .build();
        let c = obj(&s, P0, &card);
        let s = drain(&cast(
            &s,
            P0,
            &CLOUT_OF_THE_DOMINUS,
            vec![Target::Object(c)],
            Payment::from_pool(),
        ));
        assert_eq!(s.power(c), Some(p), "{card}");
        assert_eq!(s.has_keyword(c, Keyword::Shroud), shroud);
        assert_eq!(s.has_keyword(c, Keyword::Haste), haste);
    }
}

/// Crackleburr: {U/R}{U/R}, {T}, tap two untapped red creatures: 3 damage to
/// any target; {U/R}{U/R}, {Q}, untap two tapped blue creatures: bounce target creature.
#[test]
fn crackleburr_burns_with_two_red_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[CRACKLEBURR, HILL_GIANT, HILL_GIANT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let c = obj(&s, P0, &CRACKLEBURR);
    let giants = s.find_all_on_battlefield(P0, &HILL_GIANT);
    let i = ability_index(&s, c, "deals 3 damage");
    let s = drain(
        &activate(
            &s,
            P0,
            c,
            i,
            vec![Target::Player(P1)],
            Payment {
                additional: vec![AdditionalCost::Tap(giants)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn crackleburr_bounces_with_two_tapped_blue_creatures() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[CRACKLEBURR, CURSECATCHER, CURSECATCHER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let c = obj(&s, P0, &CRACKLEBURR);
    let bear = obj(&s, P1, &GRIZZLY_BEARS);
    let catchers = s.find_all_on_battlefield(P0, &CURSECATCHER);
    let i = ability_index(&s, c, "Return target creature");
    let s = drain(
        &activate(
            &s,
            P0,
            c,
            i,
            vec![Target::Object(bear)],
            Payment {
                additional: vec![AdditionalCost::Untap(catchers.clone())],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(catchers.iter().all(|id| !s.object(*id).unwrap().tapped));
}

/// Crag Puca: {U/R}: switch power and toughness until end of turn; twice
/// switches them back.
#[test]
fn crag_puca_switches_power_and_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[CRAG_PUCA])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let c = obj(&s, P0, &CRAG_PUCA);
    assert_eq!((s.power(c), s.toughness(c)), (Some(2), Some(4)));
    let s = drain(&activate(&s, P0, c, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(c), s.toughness(c)), (Some(4), Some(2)));
    let s = drain(&activate(&s, P0, c, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(c), s.toughness(c)), (Some(2), Some(4)));
}

/// Stalker Hag: swampwalk and forestwalk: unblockable against a Swamp or Forest.
#[test]
fn stalker_hag_is_unblockable_against_swamps_and_forests() {
    for (land, blockable) in [
        (Some(SWAMP), false),
        (Some(FOREST), false),
        (Some(ISLAND), true),
        (None, true),
    ] {
        let lands: Vec<OracleId> = land.iter().cloned().collect();
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[STALKER_HAG])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .battlefield(P1, &lands)
            .build();
        let hag = obj(&s, P0, &STALKER_HAG);
        let bear = obj(&s, P1, &GRIZZLY_BEARS);
        let s = attack(&s, P0, &[hag], P1);
        let s = advance_until(&s, |s| s.turn.step == Step::DeclareBlockers);
        let r = try_declare_blocks(&s, P1, &[(bear, hag)]);
        assert_eq!(r.is_ok(), blockable, "{land:?}");
    }
}

/// Woodlurker Mimic: a black-and-green spell makes it a 4/5 with wither
/// until end of turn; a spell of only one of those colors doesn't.
#[test]
fn woodlurker_mimic_needs_a_black_and_green_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[WOODLURKER_MIMIC])
        .hand(P0, &[PRICKLY_BOGGART, STALKER_HAG])
        .mana(P0, ManaType::Black, 4)
        .build();
    let m = obj(&s, P0, &WOODLURKER_MIMIC);
    let s = cast(&s, P0, &PRICKLY_BOGGART, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "black only: no trigger");
    let s = drain(&s);
    let s = drain(&cast(&s, P0, &STALKER_HAG, vec![], Payment::from_pool()));
    assert_eq!((s.power(m), s.toughness(m)), (Some(4), Some(5)));
    assert!(s.has_keyword(m, Keyword::Wither));
}

/// Battlegate Mimic: a red-and-white spell makes it a 4/2 first striker.
#[test]
fn battlegate_mimic_needs_a_red_and_white_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[BATTLEGATE_MIMIC])
        .hand(P0, &[LIGHTNING_BOLT, HEARTHFIRE_HOBGOBLIN])
        .mana(P0, ManaType::Red, 4)
        .build();
    let m = obj(&s, P0, &BATTLEGATE_MIMIC);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "red only: no trigger");
    let s = drain(&s);
    let s = drain(&cast(
        &s,
        P0,
        &HEARTHFIRE_HOBGOBLIN,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(m), s.toughness(m)), (Some(4), Some(2)));
    assert!(s.has_keyword(m, Keyword::FirstStrike));
}

/// Balefire Liege: other red and white creatures get +1/+1 (+2/+2 for both);
/// a red spell deals 3 to target player; a white spell gains 3 life.
#[test]
fn balefire_liege_anthems_and_triggers() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                BALEFIRE_LIEGE,
                HILL_GIANT,
                SUTURE_SPIRIT,
                HEARTHFIRE_HOBGOBLIN,
                GRIZZLY_BEARS,
            ],
        )
        .build();
    let p = |id: &OracleId| s.power(obj(&s, P0, id));
    assert_eq!(p(&BALEFIRE_LIEGE), Some(2), "not itself");
    assert_eq!(p(&HILL_GIANT), Some(4));
    assert_eq!(p(&SUTURE_SPIRIT), Some(2));
    assert_eq!(p(&HEARTHFIRE_HOBGOBLIN), Some(4), "red and white: +2/+2");
    assert_eq!(p(&GRIZZLY_BEARS), Some(2));
}

#[test]
fn balefire_liege_burns_for_red_spells_and_gains_for_white_ones() {
    let s = Scenario::new()
        .battlefield(P0, &[BALEFIRE_LIEGE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT, SUTURE_SPIRIT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = obj(&s, P1, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let r = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(bear)],
        },
        &ApplyFlags::NONE,
    );
    assert!(r.is_err(), "player or planeswalker only");
    let s = drain(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 17);
    let s = drain(&cast(&s, P0, &SUTURE_SPIRIT, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 23);
}

/// Belligerent Hatchling: first strike; four -1/-1 counters; each red or
/// white spell removes one (two for a red-and-white spell).
#[test]
fn belligerent_hatchling_removes_a_counter_per_color() {
    let s = Scenario::new()
        .hand(
            P0,
            &[BELLIGERENT_HATCHLING, LIGHTNING_BOLT, HEARTHFIRE_HOBGOBLIN],
        )
        .mana(P0, ManaType::Red, 8)
        .build();
    let s = drain(&cast(
        &s,
        P0,
        &BELLIGERENT_HATCHLING,
        vec![],
        Payment::from_pool(),
    ));
    let h = obj(&s, P0, &BELLIGERENT_HATCHLING);
    assert_eq!(counters_on(&s, h, CounterKind::MinusOneMinusOne), 4);
    assert!(s.has_keyword(h, Keyword::FirstStrike));
    let s = drain(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(counters_on(&s, h, CounterKind::MinusOneMinusOne), 3);
    let s = drain(&cast(
        &s,
        P0,
        &HEARTHFIRE_HOBGOBLIN,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(
        counters_on(&s, h, CounterKind::MinusOneMinusOne),
        1,
        "both abilities"
    );
}

/// Double Cleave: target creature gains double strike until end of turn.
#[test]
fn double_cleave_grants_double_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[DOUBLE_CLEAVE])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = obj(&s, P0, &GRIZZLY_BEARS);
    let s = drain(&cast(
        &s,
        P0,
        &DOUBLE_CLEAVE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bear, Keyword::DoubleStrike));
}

/// Duergar Assailant: sacrifice it: 1 damage to target attacking or blocking
/// creature (only one in combat).
#[test]
fn duergar_assailant_pings_a_creature_in_combat() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DUERGAR_ASSAILANT, CURSECATCHER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let a = obj(&s, P0, &DUERGAR_ASSAILANT);
    let c = obj(&s, P0, &CURSECATCHER);
    let bear = obj(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, a, "1 damage");
    let s = attack(&s, P0, &[c], P1);
    assert!(
        activate(&s, P0, a, i, vec![Target::Object(bear)], Payment::default()).is_err(),
        "not attacking or blocking"
    );
    let s = drain(&activate(&s, P0, a, i, vec![Target::Object(c)], Payment::default()).unwrap());
    assert!(s.find_in_graveyard(P0, &DUERGAR_ASSAILANT).is_some());
    assert!(
        s.find_in_graveyard(P0, &CURSECATCHER).is_some(),
        "1 damage kills a 1/1"
    );
}

/// Duergar Hedge-Mage: with two Mountains you may destroy target artifact;
/// with two Plains target enchantment; with neither nothing happens.
#[test]
fn duergar_hedge_mage_checks_its_lands() {
    for (lands, target_card, gone) in [
        ([MOUNTAIN, MOUNTAIN], SOL_RING, true),
        ([PLAINS, PLAINS], BITTERBLOSSOM, true),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &lands)
            .battlefield(P1, &[target_card.clone(), GRIZZLY_BEARS])
            .hand(P0, &[DUERGAR_HEDGE_MAGE])
            .mana(P0, ManaType::Red, 3)
            .build();
        let target = obj(&s, P1, &target_card);
        let s = cast(&s, P0, &DUERGAR_HEDGE_MAGE, vec![], Payment::from_pool());
        let s = resolve_top(&s);
        let s = to_decision(&choose_targets(&s, P0, vec![Target::Object(target)]));
        let s = drain(&option(&s, P0, 1));
        assert_eq!(s.find_on_battlefield(P1, &target_card).is_none(), gone);
    }
    // One Mountain and one Plains: neither triggers.
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, PLAINS])
        .hand(P0, &[DUERGAR_HEDGE_MAGE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DUERGAR_HEDGE_MAGE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Duergar Mine-Captain: {1}{R/W}, {Q}: attacking creatures get +1/+0 until
/// end of turn (those attacking now only).
#[test]
fn duergar_mine_captain_pumps_current_attackers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield_tapped(P0, &[DUERGAR_MINE_CAPTAIN])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = obj(&s, P0, &GRIZZLY_BEARS);
    let giant = obj(&s, P0, &HILL_GIANT);
    let m = obj(&s, P0, &DUERGAR_MINE_CAPTAIN);
    let s = attack(&s, P0, &[bear], P1);
    let i = ability_index(&s, m, "Attacking creatures get +1/+0");
    let s = drain(&activate(&s, P0, m, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.power(giant), Some(3), "not attacking");
    assert!(!s.object(m).unwrap().tapped);
}

/// Figure of Destiny: three levels; the later ones check the creature types
/// as they resolve.
#[test]
fn figure_of_destiny_levels_up() {
    let s = Scenario::new()
        .battlefield(P0, &[FIGURE_OF_DESTINY])
        .mana(P0, ManaType::Red, 16)
        .build();
    let f = obj(&s, P0, &FIGURE_OF_DESTINY);
    let lvl = |s: &GameState, frag: &str| ability_index(s, f, frag);
    // The 4/4 level does nothing before it's a Spirit.
    let i = lvl(&s, "If this creature is a Spirit");
    let s = drain(&activate(&s, P0, f, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(f), s.toughness(f)), (Some(1), Some(1)));
    let i = lvl(&s, "becomes a Kithkin Spirit with");
    let s = drain(&activate(&s, P0, f, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(f), s.toughness(f)), (Some(2), Some(2)));
    let i = lvl(&s, "If this creature is a Spirit");
    let s = drain(&activate(&s, P0, f, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(f), s.toughness(f)), (Some(4), Some(4)));
    let i = lvl(&s, "If this creature is a Warrior");
    let s = drain(&activate(&s, P0, f, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(f), s.toughness(f)), (Some(8), Some(8)));
    assert!(s.has_keyword(f, Keyword::Flying) && s.has_keyword(f, Keyword::FirstStrike));
    let c = s.characteristics(f).unwrap();
    assert!(c.has_subtype("Avatar") && c.has_subtype("Kithkin"));
}

/// Fire at Will: 3 damage divided among one to three target attacking or
/// blocking creatures.
#[test]
fn fire_at_will_divides_damage_among_combatants() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, CURSECATCHER, HILL_GIANT])
        .hand(P0, &[FIRE_AT_WILL])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bear = obj(&s, P0, &GRIZZLY_BEARS);
    let c = obj(&s, P0, &CURSECATCHER);
    let giant = obj(&s, P0, &HILL_GIANT);
    let s = attack(&s, P0, &[bear, c], P1);
    assert!(
        try_cast(
            &s,
            P0,
            &FIRE_AT_WILL,
            vec![
                Target::Object(giant),
                Target::Object(giant),
                Target::Object(giant)
            ],
            Payment::from_pool()
        )
        .is_err(),
        "not attacking"
    );
    let s = drain(&cast(
        &s,
        P0,
        &FIRE_AT_WILL,
        vec![
            Target::Object(bear),
            Target::Object(bear),
            Target::Object(c),
        ],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some(),
        "2 damage"
    );
    assert!(s.find_in_graveyard(P0, &CURSECATCHER).is_some(), "1 damage");
}

/// Hearthfire Hobgoblin and Hobgoblin Dragoon: their keywords.
#[test]
fn hobgoblins_have_their_keywords() {
    let s = Scenario::new()
        .battlefield(P0, &[HEARTHFIRE_HOBGOBLIN, HOBGOBLIN_DRAGOON])
        .build();
    let h = obj(&s, P0, &HEARTHFIRE_HOBGOBLIN);
    let d = obj(&s, P0, &HOBGOBLIN_DRAGOON);
    assert!(s.has_keyword(h, Keyword::DoubleStrike));
    assert!(s.has_keyword(d, Keyword::Flying) && s.has_keyword(d, Keyword::FirstStrike));
}

/// Nobilis of War: flying; attacking creatures you control get +2/+0.
#[test]
fn nobilis_of_war_pumps_attackers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[NOBILIS_OF_WAR, GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let bear = obj(&s, P0, &GRIZZLY_BEARS);
    let giant = obj(&s, P0, &HILL_GIANT);
    assert!(s.has_keyword(obj(&s, P0, &NOBILIS_OF_WAR), Keyword::Flying));
    assert_eq!(s.power(bear), Some(2));
    let s = attack(&s, P0, &[bear], P1);
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.power(giant), Some(3), "not attacking");
}

/// Rise of the Hobgoblins: pay X on entering for X Goblin Soldier tokens; the
/// {R/W} ability gives red and white creatures first strike.
#[test]
fn rise_of_the_hobgoblins_makes_x_tokens() {
    let s = Scenario::new()
        .hand(P0, &[RISE_OF_THE_HOBGOBLINS])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = cast(
        &s,
        P0,
        &RISE_OF_THE_HOBGOBLINS,
        vec![],
        Payment::from_pool(),
    );
    let s = to_decision(&s);
    // Pay the mana left in the pool as X.
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = drain(&s);
    let n = s
        .permanents()
        .filter(|o| o.card.name == "Goblin Soldier Token")
        .count();
    let left = s.player(P0).mana_pool.units.len();
    assert!(
        n > 0 && n + left == 3,
        "X mana paid, X tokens: {n} + {left}"
    );
}

/// Rise of the Hobgoblins: declining the payment makes no tokens.
#[test]
fn rise_of_the_hobgoblins_may_decline_to_pay() {
    let s = Scenario::new()
        .hand(P0, &[RISE_OF_THE_HOBGOBLINS])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = cast(
        &s,
        P0,
        &RISE_OF_THE_HOBGOBLINS,
        vec![],
        Payment::from_pool(),
    );
    let s = to_decision(&s);
    let s = drain(&pay(&s, P0, None));
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Goblin Soldier Token")
            .count(),
        0
    );
}

#[test]
fn rise_of_the_hobgoblins_gives_first_strike_to_red_and_white() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                RISE_OF_THE_HOBGOBLINS,
                HILL_GIANT,
                SUTURE_SPIRIT,
                GRIZZLY_BEARS,
            ],
        )
        .mana(P0, ManaType::Red, 1)
        .build();
    let r = obj(&s, P0, &RISE_OF_THE_HOBGOBLINS);
    let i = ability_index(&s, r, "gain first strike");
    let s = drain(&activate(&s, P0, r, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(obj(&s, P0, &HILL_GIANT), Keyword::FirstStrike));
    assert!(s.has_keyword(obj(&s, P0, &SUTURE_SPIRIT), Keyword::FirstStrike));
    assert!(!s.has_keyword(obj(&s, P0, &GRIZZLY_BEARS), Keyword::FirstStrike));
}

/// Scourge of the Nobilis: red: +1/+1 and "{R/W}: +1/+0"; white: +1/+1 and
/// lifelink; both gives both; neither nothing.
#[test]
fn scourge_of_the_nobilis_checks_the_color() {
    // (creature, power, has the pump ability, lifelink)
    for (card, p, pump, lifelink) in [
        (HILL_GIANT, 4, true, false),
        (SUTURE_SPIRIT, 2, false, true),
        (HEARTHFIRE_HOBGOBLIN, 4, true, true),
        (GRIZZLY_BEARS, 2, false, false),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .hand(P0, &[SCOURGE_OF_THE_NOBILIS])
            .mana(P0, ManaType::Red, 3)
            .build();
        let c = obj(&s, P0, &card);
        let s = drain(&cast(
            &s,
            P0,
            &SCOURGE_OF_THE_NOBILIS,
            vec![Target::Object(c)],
            Payment::from_pool(),
        ));
        assert_eq!(s.power(c), Some(p), "{card}");
        assert_eq!(s.has_keyword(c, Keyword::Lifelink), lifelink);
        let has_pump = s
            .abilities_of(c)
            .iter()
            .any(|a| matches!(a, Ability::Activated(x) if x.text.as_deref() == Some("{R/W}: This creature gets +1/+0 until end of turn.")));
        assert_eq!(has_pump, pump, "{card}");
    }
}

/// Spitemare: whenever it's dealt damage, it deals that much damage to any
/// target, even if the damage destroys it.
#[test]
fn spitemare_deals_that_much_back_even_when_destroyed() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SPITEMARE])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .build();
    let sp = obj(&s, P0, &SPITEMARE);
    let s = drain(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(sp)],
        Payment::from_pool(),
    ));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = drain(&s);
    assert!(
        s.find_in_graveyard(P0, &SPITEMARE).is_some(),
        "3 damage destroys it"
    );
    assert_eq!(s.player(P1).life, 17, "but it still deals 3");
}

/// Cold-Eyed Selkie: islandwalk; combat damage to a player: you may draw that
/// many cards.
#[test]
fn cold_eyed_selkie_draws_for_combat_damage() {
    for (yes, drawn) in [(1usize, 1usize), (0, 0)] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[COLD_EYED_SELKIE])
            .unknown_library(P0, 5)
            .build();
        let k = obj(&s, P0, &COLD_EYED_SELKIE);
        assert!(s.has_keyword(k, Keyword::Islandwalk));
        let s = attack(&s, P0, &[k], P1);
        let s = advance_until(&s, |s| {
            matches!(
                s.pending,
                Some(Decision::EffectChoice {
                    choice: EffectChoice::Optional { .. },
                    ..
                })
            )
        });
        let s = drain(&option(&s, P0, yes));
        assert_eq!(s.player(P0).hand.len(), drawn);
    }
}

/// Fable of Wolf and Owl: a green spell may make a Wolf; a blue spell a
/// flying Bird.
#[test]
fn fable_of_wolf_and_owl_makes_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[FABLE_OF_WOLF_AND_OWL])
        .hand(P0, &[GRIZZLY_BEARS, OPT])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = to_decision(&s);
    let s = drain(&option(&s, P0, 1));
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Wolf Token")
            .count(),
        1
    );
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    let mut s = to_decision(&s);
    s = option(&s, P0, 1);
    for _ in 0..6 {
        if s.pending.is_some() {
            s = choose(&s, P0, vec![]);
        } else if !s.stack.is_empty() {
            s = resolve_top(&s);
        } else {
            break;
        }
    }
    let bird = s
        .permanents()
        .find(|o| o.card.name == "Bird Token")
        .expect("a Bird")
        .id;
    assert!(s.has_keyword(bird, Keyword::Flying));
}

/// Favor of the Overbeing: green: +1/+1 and vigilance; blue: +1/+1 and
/// flying; both gives both; neither nothing.
#[test]
fn favor_of_the_overbeing_checks_the_color() {
    // (creature, power after, vigilance, flying)
    for (card, p, vig, fly) in [
        (GRIZZLY_BEARS, 3, true, false),
        (CURSECATCHER, 2, false, true),
        (COLD_EYED_SELKIE, 3, true, true),
        (HILL_GIANT, 3, false, false),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .hand(P0, &[FAVOR_OF_THE_OVERBEING])
            .mana(P0, ManaType::Green, 2)
            .build();
        let c = obj(&s, P0, &card);
        let s = drain(&cast(
            &s,
            P0,
            &FAVOR_OF_THE_OVERBEING,
            vec![Target::Object(c)],
            Payment::from_pool(),
        ));
        assert_eq!(s.power(c), Some(p), "{card}");
        assert_eq!(s.has_keyword(c, Keyword::Vigilance), vig, "{card}");
        assert_eq!(s.has_keyword(c, Keyword::Flying), fly, "{card}");
    }
}

/// Gilder Bairn: {2}{G/U}, {Q}: double each kind of counter on target permanent.
#[test]
fn gilder_bairn_doubles_every_kind_of_counter() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[GILDER_BAIRN])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P1, &HILL_GIANT, CounterKind::PlusOnePlusOne, 2)
        .counters(P1, &HILL_GIANT, CounterKind::Named("flying".into()), 1)
        .mana(P0, ManaType::Green, 3)
        .build();
    let g = obj(&s, P0, &GILDER_BAIRN);
    let giant = obj(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, g, "Double the number");
    let s = drain(
        &activate(
            &s,
            P0,
            g,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(counters_on(&s, giant, CounterKind::PlusOnePlusOne), 4);
    assert_eq!(
        counters_on(&s, giant, CounterKind::Named("flying".into())),
        2
    );
    assert!(!s.object(g).unwrap().tapped);
}

/// Grazing Kelpie: {G/U}, sacrifice: put target card from a graveyard on the
/// bottom of its owner's library; persist brings it back once.
#[test]
fn grazing_kelpie_tucks_a_graveyard_card_and_persists() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAZING_KELPIE])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Green, 1)
        .build();
    let k = obj(&s, P0, &GRAZING_KELPIE);
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, k, "bottom of its owner's library");
    let s = drain(
        &activate(
            &s,
            P0,
            k,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    let bottom = *s.player(P1).library.last().unwrap();
    assert_eq!(s.object(bottom).unwrap().card.name, "Grizzly Bears");
    let back = obj(&s, P0, &GRAZING_KELPIE);
    assert_eq!(counters_on(&s, back, CounterKind::MinusOneMinusOne), 1);
}

/// Groundling Pouncer: {G/U}: +1/+3 and flying, once each turn and only if an
/// opponent controls a creature with flying (checked on activation only).
#[test]
fn groundling_pouncer_needs_an_opposing_flier() {
    let s = Scenario::new()
        .battlefield(P0, &[GROUNDLING_POUNCER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let p = obj(&s, P0, &GROUNDLING_POUNCER);
    assert!(
        activate(&s, P0, p, 0, vec![], Payment::from_pool()).is_err(),
        "no flier"
    );
    let s = Scenario::new()
        .battlefield(P0, &[GROUNDLING_POUNCER])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Green, 2)
        .build();
    let p = obj(&s, P0, &GROUNDLING_POUNCER);
    let s = drain(&activate(&s, P0, p, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(p), s.toughness(p)), (Some(3), Some(4)));
    assert!(s.has_keyword(p, Keyword::Flying));
    assert!(
        activate(&s, P0, p, 0, vec![], Payment::from_pool()).is_err(),
        "once each turn"
    );
}

/// Invert the Skies: {G} spent: opponents' creatures lose flying; {U} spent:
/// your creatures gain flying; both if both.
#[test]
fn invert_the_skies_checks_the_mana_spent() {
    // (green, blue, theirs lose flying, ours gain flying)
    for (g, u, lose, gain) in [
        (4u32, 0u32, true, false),
        (0, 4, false, true),
        (1, 3, true, true),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[INVERT_THE_SKIES])
            .mana(P0, ManaType::Green, g)
            .mana(P0, ManaType::Blue, u)
            .build();
        let s = drain(&cast(
            &s,
            P0,
            &INVERT_THE_SKIES,
            vec![],
            Payment::from_pool(),
        ));
        assert_eq!(
            !s.has_keyword(obj(&s, P1, &SERRA_ANGEL), Keyword::Flying),
            lose,
            "green {g} blue {u}"
        );
        assert_eq!(
            s.has_keyword(obj(&s, P0, &GRIZZLY_BEARS), Keyword::Flying),
            gain
        );
    }
}

/// Murkfiend Liege: other green and blue creatures get +1/+1; your green
/// and/or blue creatures untap during each other player's untap step.
#[test]
fn murkfiend_liege_anthems_and_untaps_on_their_turn() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[MURKFIEND_LIEGE, GRIZZLY_BEARS, CURSECATCHER, HILL_GIANT],
        )
        .build();
    assert_eq!(s.power(obj(&s, P0, &GRIZZLY_BEARS)), Some(3));
    assert_eq!(s.power(obj(&s, P0, &CURSECATCHER)), Some(2));
    assert_eq!(s.power(obj(&s, P0, &HILL_GIANT)), Some(3));
    let s = Scenario::new()
        .active_player(P0)
        .step(Step::End)
        .battlefield_tapped(P0, &[MURKFIEND_LIEGE, GRIZZLY_BEARS, HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(!s.object(obj(&s, P0, &GRIZZLY_BEARS)).unwrap().tapped);
    assert!(!s.object(obj(&s, P0, &MURKFIEND_LIEGE)).unwrap().tapped);
    assert!(
        s.object(obj(&s, P0, &HILL_GIANT)).unwrap().tapped,
        "red stays tapped"
    );
}

/// Overbeing of Myth: P/T equal to the cards in your hand; draws an extra
/// card in your draw step.
#[test]
fn overbeing_of_myth_tracks_your_hand_and_draws_extra() {
    let s = Scenario::new()
        .battlefield(P0, &[OVERBEING_OF_MYTH])
        .unknown_hand(P0, 3)
        .build();
    let o = obj(&s, P0, &OVERBEING_OF_MYTH);
    assert_eq!((s.power(o), s.toughness(o)), (Some(3), Some(3)));
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[OVERBEING_OF_MYTH])
        .unknown_hand(P0, 2)
        .unknown_library(P0, 8)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Draw && !s.stack.is_empty()
    });
    let s = drain(&s);
    assert_eq!(
        s.player(P0).hand.len(),
        4,
        "two held, the draw and the extra card"
    );
}

// ----- Hybrid creatures, spells and enchantments (groups of the set's hybrid cycles) -----

/// Answers whatever is pending or on the stack: a trigger's targets with
/// `targets`, a yes/no with `yes` (1 is yes), a choice of cards with `picks`.
fn drive(s: &GameState, targets: Vec<Target>, yes: usize, picks: Vec<ObjectId>) -> GameState {
    let mut s = s.clone();
    for _ in 0..40 {
        if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            s = choose_targets(&s, P0, targets.clone());
        } else if s.pending.is_some() {
            s = match apply(
                &s,
                GameAction::ChooseOption {
                    player: P0,
                    option: yes,
                },
                &ApplyFlags::NONE,
            ) {
                Ok(next) => next,
                Err(_) => choose(&s, P0, picks.clone()),
            };
        } else if !s.stack.is_empty() {
            s = resolve_top(&s);
        } else {
            break;
        }
    }
    s
}

fn counters_of(s: &GameState, id: ObjectId, kind: CounterKind) -> u32 {
    s.object(id).map(|o| o.counter(&kind)).unwrap_or(0)
}

/// Advances to P0's second upkeep (turn 3) and stops at its first trigger,
/// whether it waits for targets or sits on the stack.
fn to_upkeep(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.number == 3
            && (!s.stack.is_empty() || matches!(s.pending, Some(Decision::TriggerTargets { .. })))
    })
}

fn pt_of(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

/// Dominus of Fealty: flying; at your upkeep you may gain control of target
/// permanent until end of turn; if you do, untap it and it gains haste.
#[test]
fn dominus_of_fealty_steals_a_permanent_at_upkeep() {
    for yes in [1, 0] {
        let s = Scenario::new()
            .battlefield(P0, &[DOMINUS_OF_FEALTY])
            .battlefield_tapped(P1, &[HILL_GIANT])
            .unknown_library(P0, 6)
            .unknown_library(P1, 6)
            .build();
        let d = s.find_on_battlefield(P0, &DOMINUS_OF_FEALTY).unwrap();
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        assert!(s.has_keyword(d, Keyword::Flying));
        let s = to_upkeep(&s);
        let s = drive(&s, vec![Target::Object(giant)], yes, vec![]);
        let g = s.object(giant).unwrap();
        // (The untap step before the upkeep already untapped it.)
        if yes == 1 {
            assert_eq!(g.controller, P0);
            assert!(s.has_keyword(giant, Keyword::Haste));
        } else {
            assert_eq!(g.controller, P1);
            assert!(!s.has_keyword(giant, Keyword::Haste));
        }
    }
}

#[test]
fn dominus_of_fealty_may_target_a_permanent_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[DOMINUS_OF_FEALTY])
        .battlefield_tapped(P0, &[HILL_GIANT])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = to_upkeep(&s);
    let s = drive(&s, vec![Target::Object(giant)], 1, vec![]);
    assert!(
        !s.object(giant).unwrap().tapped,
        "still untaps and gets haste"
    );
    assert!(s.has_keyword(giant, Keyword::Haste));
}

/// Inside Out: "Switch target creature's power and toughness until end of
/// turn. Draw a card."
#[test]
fn inside_out_switches_power_and_toughness_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[INSIDE_OUT, INSIDE_OUT])
        .battlefield(P0, &[ELITE_VANGUARD])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let ev = s.find_on_battlefield(P0, &ELITE_VANGUARD).unwrap();
    assert_eq!(pt_of(&s, ev), (Some(2), Some(1)));
    let s = resolve_top(&cast(
        &s,
        P0,
        &INSIDE_OUT,
        vec![Target::Object(ev)],
        Payment::from_pool(),
    ));
    assert_eq!(pt_of(&s, ev), (Some(1), Some(2)));
    assert_eq!(
        s.player(P0).hand.len(),
        2,
        "one Inside Out left, one card drawn"
    );
    // An even number of switches returns to the original.
    let s = resolve_top(&cast(
        &s,
        P0,
        &INSIDE_OUT,
        vec![Target::Object(ev)],
        Payment::from_pool(),
    ));
    assert_eq!(pt_of(&s, ev), (Some(2), Some(1)));
}

/// Mindwrack Liege: other blue creatures and other red creatures you control
/// get +1/+1, cumulatively; {U/R}x4 puts a blue or red creature card from your
/// hand onto the battlefield.
#[test]
fn mindwrack_liege_pumps_other_blue_and_red_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[MINDWRACK_LIEGE, AIR_ELEMENTAL, HILL_GIANT, GRIZZLY_BEARS],
        )
        .permanent(
            P0,
            CardDefinition::creature_token("Both", &[Color::Blue, Color::Red], &["Spirit"], 1, 1),
        )
        .battlefield(P1, &[AIR_ELEMENTAL])
        .build();
    let id = |c: &OracleId| s.find_on_battlefield(P0, c).unwrap();
    assert_eq!(pt_of(&s, id(&MINDWRACK_LIEGE)), (Some(4), Some(4)));
    assert_eq!(pt_of(&s, id(&AIR_ELEMENTAL)), (Some(5), Some(5)));
    assert_eq!(pt_of(&s, id(&HILL_GIANT)), (Some(4), Some(4)));
    assert_eq!(pt_of(&s, id(&GRIZZLY_BEARS)), (Some(2), Some(2)));
    let theirs = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    assert_eq!(pt_of(&s, theirs), (Some(4), Some(4)));
    let both = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Both")
        .unwrap()
        .id;
    assert_eq!(pt_of(&s, both), (Some(3), Some(3)), "both bonuses");
}

#[test]
fn mindwrack_liege_puts_a_blue_or_red_creature_from_hand_onto_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[MINDWRACK_LIEGE])
        .hand(P0, &[AIR_ELEMENTAL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 2)
        .build();
    let m = s.find_on_battlefield(P0, &MINDWRACK_LIEGE).unwrap();
    let air = s.find_in_hand(P0, &AIR_ELEMENTAL).unwrap();
    let i = ability_index(&s, m, "put a blue or red creature card");
    let s = resolve_top(&activate(&s, P0, m, i, vec![], Payment::from_pool()).unwrap());
    let s = drive(&s, vec![], 1, vec![air]);
    assert!(s.find_on_battlefield(P0, &AIR_ELEMENTAL).is_some());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some(), "green stays");
}

/// Mirror Sheen: copy target instant or sorcery spell that targets you; you
/// may choose new targets for the copy.
#[test]
fn mirror_sheen_copies_a_spell_that_targets_you() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MIRROR_SHEEN])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let sheen = s.find_on_battlefield(P0, &MIRROR_SHEEN).unwrap();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let shock = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, sheen, "Copy target instant or sorcery spell");
    let mut s = activate(
        &s,
        P0,
        sheen,
        i,
        vec![Target::Object(shock)],
        Payment::from_pool(),
    )
    .unwrap();
    while !s.stack.is_empty() || s.pending.is_some() {
        s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
            choose_targets(&s, P0, vec![Target::Player(P1)])
        } else {
            resolve_top(&s)
        };
    }
    assert_eq!(s.player(P0).life, 18, "the original");
    assert_eq!(s.player(P1).life, 18, "the copy, redirected");
}

#[test]
fn mirror_sheen_needs_a_spell_that_targets_you() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MIRROR_SHEEN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let sheen = s.find_on_battlefield(P0, &MIRROR_SHEEN).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let shock = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, sheen, "Copy target instant or sorcery spell");
    assert!(
        activate(
            &s,
            P0,
            sheen,
            i,
            vec![Target::Object(shock)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Noggle Bandit: can't be blocked except by creatures with defender.
#[test]
fn noggle_bandit_is_blocked_only_by_defenders() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[NOGGLE_BANDIT])
        .battlefield(P1, &[GRIZZLY_BEARS, WALL_OF_STONE])
        .build();
    let b = s.find_on_battlefield(P0, &NOGGLE_BANDIT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let wall = s.find_on_battlefield(P1, &WALL_OF_STONE).unwrap();
    let s = attack(&s, P0, &[b], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P1, &[(bears, b)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(wall, b)]).is_ok());
}

/// Noggle Bridgebreaker: when it enters, return a land you control.
#[test]
fn noggle_bridgebreaker_returns_a_land_you_control() {
    let s = Scenario::new()
        .hand(P0, &[NOGGLE_BRIDGEBREAKER])
        .battlefield(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NOGGLE_BRIDGEBREAKER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_on_battlefield(P0, &ISLAND).is_some());
}

/// Noggle Hedge-Mage: with two or more Islands, you may tap two target
/// permanents; with two or more Mountains, it may deal 2 damage to a player.
#[test]
fn noggle_hedge_mage_taps_two_permanents_with_two_islands() {
    for (lands, triggers) in [
        (vec![ISLAND, ISLAND], true),
        (vec![ISLAND, MOUNTAIN], false),
    ] {
        let s = Scenario::new()
            .hand(P0, &[NOGGLE_HEDGE_MAGE])
            .battlefield(P0, &lands)
            .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
            .mana(P0, ManaType::Blue, 3)
            .build();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let s = cast(&s, P0, &NOGGLE_HEDGE_MAGE, vec![], Payment::from_pool());
        let s = resolve_top(&s);
        assert_eq!(
            s.stack.len() + usize::from(s.pending.is_some()),
            usize::from(triggers)
        );
        if triggers {
            let s = drive(
                &s,
                vec![Target::Object(bears), Target::Object(giant)],
                1,
                vec![],
            );
            assert!(s.object(bears).unwrap().tapped && s.object(giant).unwrap().tapped);
        }
    }
}

#[test]
fn noggle_hedge_mage_burns_a_player_with_two_mountains() {
    for yes in [1, 0] {
        let s = Scenario::new()
            .hand(P0, &[NOGGLE_HEDGE_MAGE])
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
            .mana(P0, ManaType::Red, 3)
            .build();
        let s = cast(&s, P0, &NOGGLE_HEDGE_MAGE, vec![], Payment::from_pool());
        let s = resolve_top(&s);
        let s = drive(&s, vec![Target::Player(P1)], yes, vec![]);
        assert_eq!(s.player(P1).life, 20 - 2 * yes as i32);
    }
}

/// Noggle Ransacker: each player draws two cards, then discards a card at
/// random.
#[test]
fn noggle_ransacker_makes_everyone_draw_two_and_discard_one() {
    let s = Scenario::new()
        .hand(P0, &[NOGGLE_RANSACKER])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NOGGLE_RANSACKER,
        vec![],
        Payment::from_pool(),
    ));
    let s = drive(&s, vec![], 1, vec![]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 1);
}

/// Nucklavee: may return a red sorcery card and/or a blue instant card from
/// your graveyard to your hand.
#[test]
fn nucklavee_returns_a_red_sorcery_and_a_blue_instant() {
    let s = Scenario::new()
        .hand(P0, &[NUCKLAVEE])
        .graveyard(P0, &[REKINDLED_FLAME, SHOCK, COUNTERSPELL])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let flame = s.find_in_graveyard(P0, &REKINDLED_FLAME).unwrap();
    let counter = s.find_in_graveyard(P0, &COUNTERSPELL).unwrap();
    let s = resolve_top(&cast(&s, P0, &NUCKLAVEE, vec![], Payment::from_pool()));
    // Each trigger asks for its own target; answer by what's legal.
    let mut s = s;
    for _ in 0..12 {
        if let Some(Decision::TriggerTargets { specs, .. }) = s.pending.clone() {
            let is_sorcery = format!("{:?}", specs[0].filter).contains("Sorcery");
            let target = if is_sorcery { flame } else { counter };
            s = choose_targets(&s, P0, vec![Target::Object(target)]);
        } else if s.pending.is_some() {
            s = option(&s, P0, 1);
        } else if !s.stack.is_empty() {
            s = resolve_top(&s);
        } else {
            break;
        }
    }
    assert!(s.find_in_hand(P0, &REKINDLED_FLAME).is_some());
    assert!(s.find_in_hand(P0, &COUNTERSPELL).is_some());
    assert!(
        s.find_in_graveyard(P0, &SHOCK).is_some(),
        "red instant stays"
    );
}

/// Riverfall Mimic: a spell that's both blue and red makes it a 3/3 that
/// can't be blocked this turn; a spell of only one colour does nothing.
#[test]
fn riverfall_mimic_triggers_on_blue_and_red_spells_only() {
    let s = Scenario::new()
        .hand(P0, &[INSIDE_OUT, SHOCK])
        .battlefield(P0, &[RIVERFALL_MIMIC, GRIZZLY_BEARS])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Red, 3)
        .build();
    let m = s.find_on_battlefield(P0, &RIVERFALL_MIMIC).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "red only: no trigger");
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &INSIDE_OUT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "blue and red: the trigger");
    let s = drive(&s, vec![], 1, vec![]);
    assert_eq!(pt_of(&s, m), (Some(3), Some(3)));
}

#[test]
fn riverfall_mimic_cant_be_blocked_after_the_trigger() {
    let s = Scenario::new()
        .hand(P0, &[INSIDE_OUT])
        .battlefield(P0, &[RIVERFALL_MIMIC, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Red, 2)
        .build();
    let m = s.find_on_battlefield(P0, &RIVERFALL_MIMIC).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast(
        &s,
        P0,
        &INSIDE_OUT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = drive(&s, vec![], 1, vec![]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[m], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P1, &[(giant, m)]).is_err());
}

/// Shrewd Hatchling: enters with four -1/-1 counters; a blue and a red spell
/// each remove one; {U/R}: target creature can't block it this turn.
#[test]
fn shrewd_hatchling_loses_counters_as_you_cast_blue_and_red_spells() {
    let s = Scenario::new()
        .hand(P0, &[SHREWD_HATCHLING, INSIDE_OUT, SHOCK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Red, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHREWD_HATCHLING,
        vec![],
        Payment::from_pool(),
    ));
    let h = s.find_on_battlefield(P0, &SHREWD_HATCHLING).unwrap();
    assert_eq!(counters_of(&s, h, CounterKind::MinusOneMinusOne), 4);
    assert_eq!(pt_of(&s, h), (Some(2), Some(2)));
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = drive(&s, vec![], 1, vec![]);
    assert_eq!(
        counters_of(&s, h, CounterKind::MinusOneMinusOne),
        3,
        "red spell"
    );
    let s = cast(
        &s,
        P0,
        &INSIDE_OUT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = drive(&s, vec![], 1, vec![]);
    assert_eq!(
        counters_of(&s, h, CounterKind::MinusOneMinusOne),
        1,
        "a blue and red spell triggers both abilities"
    );
}

#[test]
fn shrewd_hatchling_stops_a_creature_blocking_it() {
    let s = Scenario::new()
        .battlefield(P0, &[SHREWD_HATCHLING])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let h = s.find_on_battlefield(P0, &SHREWD_HATCHLING).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, h, "can't block this creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            h,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[h], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P1, &[(bears, h)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(giant, h)]).is_ok());
}

/// Stream Hopper: {U/R}: gains flying until end of turn.
#[test]
fn stream_hopper_gains_flying_with_either_colour() {
    for mana in [ManaType::Blue, ManaType::Red] {
        let s = Scenario::new()
            .battlefield(P0, &[STREAM_HOPPER])
            .mana(P0, mana, 1)
            .build();
        let h = s.find_on_battlefield(P0, &STREAM_HOPPER).unwrap();
        assert!(!s.has_keyword(h, Keyword::Flying));
        let i = ability_index(&s, h, "gains flying");
        let s = resolve_top(&activate(&s, P0, h, i, vec![], Payment::from_pool()).unwrap());
        assert!(s.has_keyword(h, Keyword::Flying));
    }
}

/// Unnerving Assault: -1/-0 for opposing creatures if {U} was spent, +1/+0 for
/// yours if {R} was spent (both if both); it counts all the mana spent.
#[test]
fn unnerving_assault_depends_on_the_mana_spent() {
    for (pool, theirs, mine) in [
        (vec![(ManaType::Blue, 1), (ManaType::Green, 2)], 1, 2),
        (vec![(ManaType::Red, 1), (ManaType::Green, 2)], 2, 3),
        (
            vec![
                (ManaType::Blue, 1),
                (ManaType::Red, 1),
                (ManaType::Green, 1),
            ],
            1,
            3,
        ),
    ] {
        let mut sc = Scenario::new()
            .hand(P0, &[UNNERVING_ASSAULT])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[GRIZZLY_BEARS]);
        for (m, n) in pool {
            sc = sc.mana(P0, m, n);
        }
        let s = sc.build();
        let a = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let b = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &UNNERVING_ASSAULT,
            vec![],
            Payment::from_pool(),
        ));
        assert_eq!(s.power(b), Some(theirs));
        assert_eq!(s.power(a), Some(mine));
    }
}

/// Canker Abomination: enters with a -1/-1 counter for each creature the
/// chosen opponent controls.
#[test]
fn canker_abomination_counts_the_opponents_creatures() {
    let s = Scenario::new()
        .hand(P0, &[CANKER_ABOMINATION])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CANKER_ABOMINATION,
        vec![],
        Payment::from_pool(),
    ));
    let c = s.find_on_battlefield(P0, &CANKER_ABOMINATION).unwrap();
    assert_eq!(counters_of(&s, c, CounterKind::MinusOneMinusOne), 2);
    assert_eq!(pt_of(&s, c), (Some(4), Some(4)));
}

/// Cankerous Thirst: if {B} was spent, you may give target creature -3/-3; if
/// {G} was spent, you may give target creature +3/+3; both targets are chosen
/// as you cast it.
#[test]
fn cankerous_thirst_applies_each_effect_for_the_mana_spent() {
    for (pool, shrinks, grows) in [
        (vec![(ManaType::Black, 4)], true, false),
        (vec![(ManaType::Green, 4)], false, true),
        (vec![(ManaType::Black, 2), (ManaType::Green, 2)], true, true),
    ] {
        let mut sc = Scenario::new()
            .hand(P0, &[CANKEROUS_THIRST])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT]);
        for (m, n) in pool {
            sc = sc.mana(P0, m, n);
        }
        let s = sc.build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let s = cast(
            &s,
            P0,
            &CANKEROUS_THIRST,
            vec![Target::Object(giant), Target::Object(bears)],
            Payment::from_pool(),
        );
        let s = drive(&s, vec![], 1, vec![]);
        assert_eq!(s.find_on_battlefield(P1, &HILL_GIANT).is_none(), shrinks);
        assert_eq!(s.power(bears), Some(if grows { 5 } else { 2 }));
    }
}

#[test]
fn cankerous_thirst_effects_are_optional() {
    let s = Scenario::new()
        .hand(P0, &[CANKEROUS_THIRST])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast(
        &s,
        P0,
        &CANKEROUS_THIRST,
        vec![Target::Object(giant), Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = drive(&s, vec![], 0, vec![]);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Creakwood Liege: other black and other green creatures you control get
/// +1/+1; at your upkeep you may create a 1/1 black and green Worm.
#[test]
fn creakwood_liege_pumps_black_and_green_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[CREAKWOOD_LIEGE, WALKING_CORPSE, GRIZZLY_BEARS, HILL_GIANT],
        )
        .build();
    let id = |c: &OracleId| s.find_on_battlefield(P0, c).unwrap();
    assert_eq!(pt_of(&s, id(&CREAKWOOD_LIEGE)), (Some(2), Some(2)));
    assert_eq!(pt_of(&s, id(&WALKING_CORPSE)), (Some(3), Some(3)));
    assert_eq!(pt_of(&s, id(&GRIZZLY_BEARS)), (Some(3), Some(3)));
    assert_eq!(
        pt_of(&s, id(&HILL_GIANT)),
        (Some(3), Some(3)),
        "red: unchanged"
    );
}

#[test]
fn creakwood_liege_may_make_a_worm_that_it_pumps_twice() {
    for yes in [1, 0] {
        let s = Scenario::new()
            .battlefield(P0, &[CREAKWOOD_LIEGE])
            .unknown_library(P0, 6)
            .unknown_library(P1, 6)
            .build();
        let s = to_upkeep(&s);
        let s = drive(&s, vec![], yes, vec![]);
        let worm = s
            .permanents()
            .find(|o| o.controller == P0 && o.card.name == "Worm Token");
        assert_eq!(worm.is_some(), yes == 1);
        if let Some(w) = worm {
            assert_eq!(
                pt_of(&s, w.id),
                (Some(3), Some(3)),
                "black and green: +2/+2"
            );
        }
    }
}

/// Deity of Scars: trample, enters with two -1/-1 counters; "{B/G}, Remove a
/// -1/-1 counter: Regenerate".
#[test]
fn deity_of_scars_removes_a_counter_to_regenerate() {
    let s = Scenario::new()
        .hand(P0, &[DEITY_OF_SCARS])
        .hand(P1, &[HEROS_DOWNFALL])
        .mana(P0, ManaType::Black, 6)
        .mana(P1, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &DEITY_OF_SCARS, vec![], Payment::from_pool()));
    let d = s.find_on_battlefield(P0, &DEITY_OF_SCARS).unwrap();
    assert!(s.has_keyword(d, Keyword::Trample));
    assert_eq!(pt_of(&s, d), (Some(5), Some(5)));
    let i = ability_index(&s, d, "Regenerate this creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            d,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
                    d,
                    CounterKind::MinusOneMinusOne,
                    1,
                )])],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(counters_of(&s, d, CounterKind::MinusOneMinusOne), 1);
    assert_eq!(pt_of(&s, d), (Some(6), Some(6)));
    // The regeneration shield saves it from destruction.
    let s = act(&s, GameAction::pass(P0));
    let s = drive(
        &cast(
            &s,
            P1,
            &HEROS_DOWNFALL,
            vec![Target::Object(d)],
            Payment::from_pool(),
        ),
        vec![],
        1,
        vec![],
    );
    assert!(s.find_on_battlefield(P0, &DEITY_OF_SCARS).is_some());
    assert!(s.object(d).unwrap().tapped);
}

/// Desecrator Hag: returns the creature card with the greatest power from your
/// graveyard; on a tie you choose.
#[test]
fn desecrator_hag_returns_the_greatest_power_creature_card() {
    let s = Scenario::new()
        .hand(P0, &[DESECRATOR_HAG])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, SHOCK])
        .graveyard(P1, &[AIR_ELEMENTAL])
        .mana(P0, ManaType::Black, 4)
        .build();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(&s, P0, &DESECRATOR_HAG, vec![], Payment::from_pool()));
    let s = drive(&s, vec![], 1, vec![giant]);
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn desecrator_hag_lets_you_choose_among_tied_cards() {
    let s = Scenario::new()
        .hand(P0, &[DESECRATOR_HAG])
        .graveyard(P0, &[GRIZZLY_BEARS, WALKING_CORPSE])
        .mana(P0, ManaType::Black, 4)
        .build();
    let corpse = s.find_in_graveyard(P0, &WALKING_CORPSE).unwrap();
    let s = resolve_top(&cast(&s, P0, &DESECRATOR_HAG, vec![], Payment::from_pool()));
    let s = drive(&s, vec![], 1, vec![corpse]);
    assert!(s.find_in_hand(P0, &WALKING_CORPSE).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Doomgape: trample; at your upkeep sacrifice a creature and gain life equal to
/// its toughness.
#[test]
fn doomgape_sacrifices_a_creature_for_life() {
    let s = Scenario::new()
        .battlefield(P0, &[DOOMGAPE, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let d = s.find_on_battlefield(P0, &DOOMGAPE).unwrap();
    assert!(s.has_keyword(d, Keyword::Trample));
    let s = to_upkeep(&s);
    let s = drive(&s, vec![], 1, vec![bears]);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).life, 23, "toughness 3 with the counter");
}

#[test]
fn doomgape_sacrifices_itself_when_alone() {
    let s = Scenario::new()
        .battlefield(P0, &[DOOMGAPE])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let s = to_upkeep(&s);
    let s = drive(&s, vec![], 1, vec![]);
    assert!(s.find_in_graveyard(P0, &DOOMGAPE).is_some());
    assert_eq!(s.player(P0).life, 30);
}

/// Drain the Well: destroy target land, gain 2 life.
#[test]
fn drain_the_well_destroys_a_land_and_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[DRAIN_THE_WELL])
        .battlefield(P1, &[FOREST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DRAIN_THE_WELL,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &DRAIN_THE_WELL,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    assert_eq!(s.player(P0).life, 22);
}

/// Gift of the Deity: black gets +1/+1 and deathtouch; green gets +1/+1 and
/// all creatures able to block it do so; both gets both; neither, nothing.
#[test]
fn gift_of_the_deity_depends_on_the_creatures_colour() {
    for (creature, pt, deathtouch) in [
        (WALKING_CORPSE, (3, 3), true),
        (GRIZZLY_BEARS, (3, 3), false),
        (ODIOUS_TROW, (3, 3), true),
        (HILL_GIANT, (3, 3), false),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&creature))
            .attached(P0, &GIFT_OF_THE_DEITY, P0, &creature)
            .build();
        let c = s.find_on_battlefield(P0, &creature).unwrap();
        let expected = if creature == HILL_GIANT {
            (Some(3), Some(3))
        } else {
            (Some(pt.0), Some(pt.1))
        };
        assert_eq!(pt_of(&s, c), expected);
        assert_eq!(s.has_keyword(c, Keyword::Deathtouch), deathtouch);
    }
}

#[test]
fn gift_of_the_deity_forces_every_creature_to_block_a_green_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &GIFT_OF_THE_DEITY, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[HILL_GIANT, AIR_ELEMENTAL])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P1, &[(giant, bears)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(giant, bears), (air, bears)]).is_ok());
}

/// Hag Hedge-Mage: with two or more Swamps, you may have target player discard a
/// card; with two or more Forests, you may put a card from your graveyard on
/// top of your library.
#[test]
fn hag_hedge_mage_makes_a_player_discard_with_two_swamps() {
    for (lands, yes, discards) in [
        (vec![SWAMP, SWAMP], 1, true),
        (vec![SWAMP, SWAMP], 0, false),
        (vec![SWAMP, FOREST], 1, false),
    ] {
        let s = Scenario::new()
            .hand(P0, &[HAG_HEDGE_MAGE])
            .hand(P1, &[GRIZZLY_BEARS])
            .battlefield(P0, &lands)
            .mana(P0, ManaType::Black, 3)
            .build();
        let s = cast(&s, P0, &HAG_HEDGE_MAGE, vec![], Payment::from_pool());
        let s = resolve_top(&s);
        let s = drive(&s, vec![Target::Player(P1)], yes, vec![]);
        assert_eq!(s.player(P1).hand.is_empty(), discards);
    }
}

#[test]
fn hag_hedge_mage_puts_a_graveyard_card_on_top_with_two_forests() {
    let s = Scenario::new()
        .hand(P0, &[HAG_HEDGE_MAGE])
        .graveyard(P0, &[HILL_GIANT])
        .battlefield(P0, &[FOREST, FOREST])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Green, 3)
        .build();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let s = cast(&s, P0, &HAG_HEDGE_MAGE, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = drive(&s, vec![Target::Object(giant)], 1, vec![]);
    let top = *s.player(P0).library.first().unwrap();
    assert_eq!(s.object(top).unwrap().card.oracle_id, Some(HILL_GIANT));
}

/// Noxious Hatchling: four -1/-1 counters, wither; a black or a green spell
/// removes one (a black-green spell removes two).
#[test]
fn noxious_hatchling_loses_counters_for_black_and_green_spells() {
    let s = Scenario::new()
        .hand(P0, &[NOXIOUS_HATCHLING, WALKING_CORPSE, ODIOUS_TROW])
        .mana(P0, ManaType::Black, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NOXIOUS_HATCHLING,
        vec![],
        Payment::from_pool(),
    ));
    let h = s.find_on_battlefield(P0, &NOXIOUS_HATCHLING).unwrap();
    assert!(s.has_keyword(h, Keyword::Wither));
    assert_eq!(pt_of(&s, h), (Some(2), Some(2)));
    let s = cast(&s, P0, &WALKING_CORPSE, vec![], Payment::from_pool());
    let s = drive(&s, vec![], 1, vec![]);
    assert_eq!(counters_of(&s, h, CounterKind::MinusOneMinusOne), 3);
    let s = cast(&s, P0, &ODIOUS_TROW, vec![], Payment::from_pool());
    let s = drive(&s, vec![], 1, vec![]);
    assert_eq!(counters_of(&s, h, CounterKind::MinusOneMinusOne), 1);
}

/// Odious Trow: {1}{B/G}: Regenerate this creature.
#[test]
fn odious_trow_regenerates() {
    let s = Scenario::new()
        .hand(P1, &[HEROS_DOWNFALL])
        .battlefield(P0, &[ODIOUS_TROW])
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Black, 3)
        .active_player(P1)
        .build();
    let t = s.find_on_battlefield(P0, &ODIOUS_TROW).unwrap();
    let i = ability_index(&s, t, "Regenerate this creature");
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&activate(&s, P0, t, i, vec![], Payment::from_pool()).unwrap());
    let s = drive(
        &cast(
            &s,
            P1,
            &HEROS_DOWNFALL,
            vec![Target::Object(t)],
            Payment::from_pool(),
        ),
        vec![],
        1,
        vec![],
    );
    assert!(
        s.find_on_battlefield(P0, &ODIOUS_TROW).is_some(),
        "regenerated"
    );
    assert!(s.object(t).unwrap().tapped);
}

/// Quillspike: "{B/G}, Remove a -1/-1 counter from a creature you control: +3/+3
/// until end of turn."
#[test]
fn quillspike_removes_a_counter_from_any_creature_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[QUILLSPIKE, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::MinusOneMinusOne, 1)
        .mana(P0, ManaType::Black, 2)
        .build();
    let q = s.find_on_battlefield(P0, &QUILLSPIKE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, q, "Remove a -1/-1 counter");
    let pay = |from: ObjectId| Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
            from,
            CounterKind::MinusOneMinusOne,
            1,
        )])],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, q, i, vec![], pay(q)).is_err(),
        "Quillspike has no counter"
    );
    let s = resolve_top(&activate(&s, P0, q, i, vec![], pay(bears)).unwrap());
    assert_eq!(counters_of(&s, bears, CounterKind::MinusOneMinusOne), 0);
    assert_eq!(pt_of(&s, q), (Some(4), Some(4)));
}

/// Rendclaw Trow: wither and persist.
#[test]
fn rendclaw_trow_has_wither_and_persists() {
    let s = Scenario::new()
        .hand(P1, &[HEROS_DOWNFALL])
        .battlefield(P0, &[RENDCLAW_TROW])
        .mana(P1, ManaType::Black, 3)
        .active_player(P1)
        .build();
    let t = s.find_on_battlefield(P0, &RENDCLAW_TROW).unwrap();
    assert!(s.has_keyword(t, Keyword::Wither));
    let s = drive(
        &cast(
            &s,
            P1,
            &HEROS_DOWNFALL,
            vec![Target::Object(t)],
            Payment::from_pool(),
        ),
        vec![],
        1,
        vec![],
    );
    let back = s.find_on_battlefield(P0, &RENDCLAW_TROW).unwrap();
    assert_eq!(counters_of(&s, back, CounterKind::MinusOneMinusOne), 1);
}

/// Sapling of Colfenor: indestructible; when it attacks, reveal the top card;
/// a creature card gains you life equal to its toughness, loses you life equal
/// to its power, and goes to your hand.
#[test]
fn sapling_of_colfenor_takes_a_creature_card_from_the_top() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SAPLING_OF_COLFENOR])
        .library(P0, &[ELITE_VANGUARD, FOREST, FOREST])
        .build();
    let sap = s.find_on_battlefield(P0, &SAPLING_OF_COLFENOR).unwrap();
    assert!(s.has_keyword(sap, Keyword::Indestructible));
    let s = attack(&s, P0, &[sap], P1);
    let s = drive(&s, vec![], 1, vec![]);
    assert!(s.find_in_hand(P0, &ELITE_VANGUARD).is_some());
    assert_eq!(s.player(P0).life, 19, "gain 1 (toughness), lose 2 (power)");
}

#[test]
fn sapling_of_colfenor_leaves_a_noncreature_card_on_top() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SAPLING_OF_COLFENOR])
        .library(P0, &[FOREST, FOREST])
        .build();
    let sap = s.find_on_battlefield(P0, &SAPLING_OF_COLFENOR).unwrap();
    let s = attack(&s, P0, &[sap], P1);
    let s = drive(&s, vec![], 1, vec![]);
    assert_eq!(s.player(P0).life, 20);
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Dominus of Fealty: the stolen permanent untaps. P1's permanent stays tapped
/// through P0's untap step, so it is still tapped when the upkeep trigger runs.
#[test]
fn dominus_of_fealty_untaps_the_stolen_permanent() {
    let s = Scenario::new()
        .step(Step::Untap)
        .battlefield(P0, &[DOMINUS_OF_FEALTY])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert!(
        s.object(giant).unwrap().tapped,
        "still tapped at the upkeep"
    );
    let s = drive(&s, vec![Target::Object(giant)], 1, vec![]);
    assert_eq!(s.object(giant).unwrap().controller, P0);
    assert!(!s.object(giant).unwrap().tapped, "untapped by the ability");
}

// ----- Green-blue hybrid cards -----

/// Selkie Hedge-Mage: two Forests, you may gain 3 life; two Islands, you may
/// return target tapped creature to its owner's hand.
#[test]
fn selkie_hedge_mage_gains_life_with_two_forests() {
    for (lands, yes, gains) in [
        (vec![FOREST, FOREST], 1, true),
        (vec![FOREST, FOREST], 0, false),
        (vec![FOREST, ISLAND], 1, false),
    ] {
        let s = Scenario::new()
            .hand(P0, &[SELKIE_HEDGE_MAGE])
            .battlefield(P0, &lands)
            .mana(P0, ManaType::Green, 3)
            .build();
        let s = cast(&s, P0, &SELKIE_HEDGE_MAGE, vec![], Payment::from_pool());
        let s = resolve_top(&s);
        let s = drive(&s, vec![], yes, vec![]);
        assert_eq!(s.player(P0).life, if gains { 23 } else { 20 });
    }
}

#[test]
fn selkie_hedge_mage_bounces_a_tapped_creature_with_two_islands() {
    let build = || {
        Scenario::new()
            .hand(P0, &[SELKIE_HEDGE_MAGE])
            .battlefield(P0, &[ISLAND, ISLAND])
            .battlefield_tapped(P1, &[HILL_GIANT])
            .battlefield(P1, &[AIR_ELEMENTAL])
            .mana(P0, ManaType::Blue, 3)
            .build()
    };
    let s = build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SELKIE_HEDGE_MAGE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(air)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "untapped"
    );
    let s = drive(&s, vec![Target::Object(giant)], 1, vec![]);
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P1, &AIR_ELEMENTAL).is_some());
}

/// Shorecrasher Mimic: a spell that's both green and blue makes it a 5/3 with
/// trample until end of turn.
#[test]
fn shorecrasher_mimic_triggers_on_green_and_blue_spells_only() {
    let s = Scenario::new()
        .hand(P0, &[SNAKEFORM, SHOCK])
        .battlefield(P0, &[SHORECRASHER_MIMIC, GRIZZLY_BEARS])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let m = s.find_on_battlefield(P0, &SHORECRASHER_MIMIC).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "red only");
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &SNAKEFORM,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "green and blue: the trigger");
    let s = resolve_top(&s);
    assert_eq!(pt_of(&s, m), (Some(5), Some(3)));
    assert!(s.has_keyword(m, Keyword::Trample));
}

/// Slippery Bogle: hexproof.
#[test]
fn slippery_bogle_cant_be_targeted_by_opponents() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SLIPPERY_BOGLE])
        .battlefield(P1, &[SLIPPERY_BOGLE])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let mine = s.find_on_battlefield(P0, &SLIPPERY_BOGLE).unwrap();
    let theirs = s.find_on_battlefield(P1, &SLIPPERY_BOGLE).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Object(mine)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_ok(),
        "its controller may target it"
    );
}

/// Snakeform: until end of turn the creature loses all abilities and becomes a
/// green Snake with base power and toughness 1/1. Draw a card.
#[test]
fn snakeform_turns_a_creature_into_a_snake_until_end_of_turn() {
    let s = Scenario::new()
        .hand(P0, &[SNAKEFORM])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .mana(P0, ManaType::Green, 3)
        .build();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SNAKEFORM,
        vec![Target::Object(air)],
        Payment::from_pool(),
    ));
    assert!(!s.has_keyword(air, Keyword::Flying));
    assert_eq!(pt_of(&s, air), (Some(1), Some(1)));
    let c = s.characteristics(air).unwrap();
    assert!(c.has_subtype("Snake") && !c.has_subtype("Elemental"));
    assert_eq!(c.colors, vec![Color::Green]);
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(s.has_keyword(air, Keyword::Flying), "back at end of turn");
    assert_eq!(pt_of(&s, air), (Some(4), Some(4)));
}

/// Sturdy Hatchling: four -1/-1 counters; {G/U}: shroud until end of turn;
/// a green or a blue spell removes a counter (a green-blue spell, two).
#[test]
fn sturdy_hatchling_gets_shroud_and_loses_counters() {
    let s = Scenario::new()
        .hand(P0, &[STURDY_HATCHLING, SNAKEFORM])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Green, 7)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STURDY_HATCHLING,
        vec![],
        Payment::from_pool(),
    ));
    let h = s.find_on_battlefield(P0, &STURDY_HATCHLING).unwrap();
    assert_eq!(pt_of(&s, h), (Some(2), Some(2)));
    let s = cast(
        &s,
        P0,
        &SNAKEFORM,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = drive(&s, vec![], 1, vec![]);
    assert_eq!(
        s.object(h).unwrap().counter(&CounterKind::MinusOneMinusOne),
        2,
        "green and blue: two counters removed"
    );
}

#[test]
fn sturdy_hatchling_gains_shroud_with_either_colour() {
    for mana in [ManaType::Green, ManaType::Blue] {
        let s = Scenario::new()
            .battlefield(P0, &[STURDY_HATCHLING])
            .mana(P0, mana, 1)
            .build();
        let h = s.find_on_battlefield(P0, &STURDY_HATCHLING).unwrap();
        let i = ability_index(&s, h, "gains shroud");
        let s = resolve_top(&activate(&s, P0, h, i, vec![], Payment::from_pool()).unwrap());
        assert!(s.has_keyword(h, Keyword::Shroud));
    }
}

/// Trapjaw Kelpie: flash and persist.
#[test]
fn trapjaw_kelpie_has_flash_and_persist() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[TRAPJAW_KELPIE])
        .hand(P1, &[HEROS_DOWNFALL])
        .mana(P0, ManaType::Green, 6)
        .mana(P1, ManaType::Black, 3)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast(&s, P0, &TRAPJAW_KELPIE, vec![], Payment::from_pool()));
    let k = s.find_on_battlefield(P0, &TRAPJAW_KELPIE).unwrap();
    let s = settle(&cast(
        &s,
        P1,
        &HEROS_DOWNFALL,
        vec![Target::Object(k)],
        Payment::from_pool(),
    ));
    let back = s.find_on_battlefield(P0, &TRAPJAW_KELPIE).unwrap();
    assert_eq!(
        s.object(back)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        1
    );
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Wistful Selkie: draw a card when it enters; each hybrid symbol takes either
/// colour.
#[test]
fn wistful_selkie_draws_a_card() {
    for pool in [
        vec![(ManaType::Green, 3)],
        vec![(ManaType::Blue, 3)],
        vec![(ManaType::Green, 1), (ManaType::Blue, 2)],
    ] {
        let mut sc = Scenario::new()
            .hand(P0, &[WISTFUL_SELKIE])
            .unknown_library(P0, 3);
        for (m, n) in pool {
            sc = sc.mana(P0, m, n);
        }
        let s = sc.build();
        let s = settle(&cast(&s, P0, &WISTFUL_SELKIE, vec![], Payment::from_pool()));
        assert_eq!(s.player(P0).hand.len(), 1);
    }
}

/// P0 casts Moonhold targeting itself with `mana` ({R}, {W} or both) plus
/// two generic; it holds a Forest and Grizzly Bears, and two Forests to
/// pay for the Bears.
fn moonhold_with(mana: &[ManaType]) -> GameState {
    let mut sc = Scenario::new()
        .hand(P0, &[MOONHOLD, FOREST, GRIZZLY_BEARS])
        .battlefield(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 3 - mana.len() as u32)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3);
    for m in mana {
        sc = sc.mana(P0, *m, 1);
    }
    resolve_top(&cast(
        &sc.build(),
        P0,
        &MOONHOLD,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ))
}

fn can_play_forest(s: &GameState) -> bool {
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    apply(
        s,
        GameAction::play_land(P0, forest).build(),
        &ApplyFlags::NONE,
    )
    .is_ok()
}

fn can_cast_bears(s: &GameState) -> bool {
    let lands: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).is_some_and(|o| o.controller == P0))
        .collect();
    try_cast(s, P0, &GRIZZLY_BEARS, vec![], Payment::tap(&lands)).is_ok()
}

/// Moonhold: "Target player can't play lands this turn if {R} was spent to
/// cast this spell": with only {R} spent, that player can still cast
/// creature spells.
#[test]
fn moonhold_with_red_stops_land_plays_this_turn() {
    let s = moonhold_with(&[ManaType::Red]);
    assert!(!can_play_forest(&s));
    assert!(can_cast_bears(&s));
}

/// Moonhold: "and can't cast creature spells this turn if {W} was spent to
/// cast this spell".
#[test]
fn moonhold_with_white_stops_creature_spells_only() {
    let s = moonhold_with(&[ManaType::White]);
    assert!(can_play_forest(&s));
    assert!(!can_cast_bears(&s));
}

/// Moonhold: "(Do both if {R}{W} was spent.)", and only this turn.
#[test]
fn moonhold_with_both_does_both_until_the_turn_ends() {
    let s = moonhold_with(&[ManaType::Red, ManaType::White]);
    assert!(!can_play_forest(&s));
    assert!(!can_cast_bears(&s));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    assert!(can_play_forest(&s));
}
