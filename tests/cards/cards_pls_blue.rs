//! Behaviour tests for the blue Planeshift (PLS) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn c11u_pay(additional: Vec<AdditionalCost>) -> Payment {
    Payment {
        additional,
        ..Payment::from_pool()
    }
}

/// Allied Strategies: cards for the target player's own domain.
#[test]
fn allied_strategies_draws_by_the_targets_domain() {
    let s = Scenario::new()
        .hand(P0, &[ALLIED_STRATEGIES])
        .battlefield(P0, &[ISLAND])
        .battlefield(P1, &[PLAINS, PLAINS, FOREST, SWAMP])
        .unknown_library(P1, 6)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ALLIED_STRATEGIES,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).hand.len(), 3);
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Arctic Merfolk: kicked by returning a creature, it enters with a counter.
#[test]
fn arctic_merfolk_kicked_gets_a_counter() {
    let s = Scenario::new()
        .hand(P0, &[ARCTIC_MERFOLK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let kick = |id| {
        c11u_pay(vec![
            AdditionalCost::Kicker { times: 1 },
            AdditionalCost::Return(id),
        ])
    };
    assert!(try_cast(&s, P0, &ARCTIC_MERFOLK, vec![], kick(giant)).is_err());
    let kicked = resolve_top(&cast(&s, P0, &ARCTIC_MERFOLK, vec![], kick(bears)));
    let merfolk = kicked.find_on_battlefield(P0, &ARCTIC_MERFOLK).unwrap();
    assert_eq!(kicked.characteristics(merfolk).unwrap().power, Some(2));
    assert!(kicked.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let plain = resolve_top(&cast(&s, P0, &ARCTIC_MERFOLK, vec![], Payment::from_pool()));
    let merfolk = plain.find_on_battlefield(P0, &ARCTIC_MERFOLK).unwrap();
    assert_eq!(plain.characteristics(merfolk).unwrap().power, Some(1));
}

/// Confound: counters a spell targeting a creature and draws; a spell aimed
/// at a player can't be chosen, and it fizzles (no draw) if the creature has
/// gone.
#[test]
fn confound_counters_only_spells_targeting_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[CONFOUND, UNSUMMON])
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Blue, 3)
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let at = |target| {
        let s = cast(&s, P1, &LIGHTNING_BOLT, vec![target], Payment::from_pool());
        act(&s, GameAction::pass(P1))
    };
    let face = at(Target::Player(P0));
    let bolt = spell_at(&face, 0);
    assert!(
        try_cast(
            &face,
            P0,
            &CONFOUND,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err()
    );

    let s2 = at(Target::Object(bears));
    let bolt = spell_at(&s2, 0);
    let confounding = cast(
        &s2,
        P0,
        &CONFOUND,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    );
    let done = resolve_top(&confounding);
    assert!(done.stack.is_empty());
    assert!(done.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(done.player(P0).hand.len(), 2);

    // The creature leaves in response: Confound doesn't resolve.
    let gone = resolve_top(&cast(
        &confounding,
        P0,
        &UNSUMMON,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let gone = resolve_top(&gone);
    assert_eq!(gone.player(P0).hand.len(), 1);
}

/// Escape Routes: returns only your white or black creatures.
#[test]
fn escape_routes_returns_your_white_or_black_creature() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[ESCAPE_ROUTES, SAVANNAH_LIONS, BLACK_KNIGHT, HILL_GIANT],
        )
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let routes = s.find_on_battlefield(P0, &ESCAPE_ROUTES).unwrap();
    let go = |target| {
        activate(
            &s,
            P0,
            routes,
            0,
            vec![Target::Object(target)],
            Payment::from_pool(),
        )
    };
    assert!(go(s.find_on_battlefield(P0, &HILL_GIANT).unwrap()).is_err());
    assert!(go(s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap()).is_err());
    for card in [SAVANNAH_LIONS, BLACK_KNIGHT] {
        let done = resolve_top(&go(s.find_on_battlefield(P0, &card).unwrap()).unwrap());
        assert!(done.find_in_hand(P0, &card).is_some());
    }
}

/// Hunting Drake: a red or green creature goes on top of its owner's
/// library.
#[test]
fn hunting_drake_tops_a_red_or_green_creature() {
    let s = Scenario::new()
        .hand(P0, &[HUNTING_DRAKE])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &HUNTING_DRAKE, vec![], Payment::from_pool()));
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(lions)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(s.player(P1).library.len(), 1);
}

fn c11u_mischief(hand: OracleId) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[PLANESWALKERS_MISCHIEF])
        .hand(P1, &[hand])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let mischief = s.find_on_battlefield(P0, &PLANESWALKERS_MISCHIEF).unwrap();
    (s, mischief)
}

/// Planeswalker's Mischief: an instant is exiled, may be cast for free, and
/// otherwise returns at the next end step. A creature card stays.
#[test]
fn planeswalkers_mischief_borrows_an_instant() {
    let go = |s: &GameState, m| {
        resolve_top(&activate(s, P0, m, 0, vec![Target::Player(P1)], Payment::from_pool()).unwrap())
    };
    let (s, m) = c11u_mischief(LIGHTNING_BOLT);
    let got = go(&s, m);
    assert!(got.player(P1).hand.is_empty());
    let bolt = exiled(&got, &LIGHTNING_BOLT);
    let cast_it =
        resolve_top(&cast_from(&got, P0, bolt, vec![Target::Player(P1)], free()).unwrap());
    assert_eq!(cast_it.player(P1).life, 17);
    assert!(cast_it.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    let back = through_end_step(&got);
    assert!(back.find_in_hand(P1, &LIGHTNING_BOLT).is_some());

    let (s, m) = c11u_mischief(HILL_GIANT);
    let kept = go(&s, m);
    assert!(kept.find_in_hand(P1, &HILL_GIANT).is_some());
}

/// Planeswalker's Mischief: "Activate only as a sorcery."
#[test]
fn planeswalkers_mischief_only_as_a_sorcery() {
    let (s, m) = c11u_mischief(LIGHTNING_BOLT);
    let s = to_declare_attackers(&s);
    assert!(activate(&s, P0, m, 0, vec![Target::Player(P1)], Payment::from_pool()).is_err());
}

/// Rushing River: one target, or two different ones if kicked.
#[test]
fn rushing_river_bounces_one_or_two() {
    let s = Scenario::new()
        .hand(P0, &[RUSHING_RIVER])
        .battlefield(P0, &[ISLAND])
        .battlefield(P1, &[HILL_GIANT, SOL_RING, FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let kick = || {
        c11u_pay(vec![
            AdditionalCost::Kicker { times: 1 },
            AdditionalCost::Sacrifice(island),
        ])
    };
    let one = |t| vec![Target::Object(t)];
    let two = |a, b| vec![Target::Object(a), Target::Object(b)];
    assert!(try_cast(&s, P0, &RUSHING_RIVER, one(forest), Payment::from_pool()).is_err());
    assert!(
        try_cast(
            &s,
            P0,
            &RUSHING_RIVER,
            two(giant, ring),
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(try_cast(&s, P0, &RUSHING_RIVER, two(giant, giant), kick()).is_err());
    let plain = resolve_top(&cast(
        &s,
        P0,
        &RUSHING_RIVER,
        one(giant),
        Payment::from_pool(),
    ));
    assert!(plain.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(plain.find_on_battlefield(P1, &SOL_RING).is_some());
    let kicked = resolve_top(&cast(&s, P0, &RUSHING_RIVER, two(giant, ring), kick()));
    assert!(kicked.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(kicked.find_in_hand(P1, &SOL_RING).is_some());
    assert!(kicked.find_in_graveyard(P0, &ISLAND).is_some());
}

/// Sea Snidd: a land becomes the chosen basic land type until end of turn.
#[test]
fn sea_snidd_changes_a_lands_type() {
    let s = Scenario::new()
        .battlefield(P0, &[SEA_SNIDD])
        .battlefield(P1, &[FOREST])
        .build();
    let snidd = s.find_on_battlefield(P0, &SEA_SNIDD).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = activate(
        &s,
        P0,
        snidd,
        0,
        vec![Target::Object(forest)],
        Payment::default(),
    )
    .unwrap();
    let s = name(&resolve_top(&s), P0, "Island");
    let land = s.characteristics(forest).unwrap();
    assert!(land.has_subtype("Island") && !land.has_subtype("Forest"));
}

/// Sisay's Ingenuity: draws on entering, and the creature gets an ability
/// that recolours a creature.
#[test]
fn sisays_ingenuity_grants_recolouring() {
    let s = Scenario::new()
        .hand(P0, &[SISAYS_INGENUITY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &SISAYS_INGENUITY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 1);
    let index = ability_index(&s, bears, "{2}{U}");
    let s = activate(
        &s,
        P0,
        bears,
        index,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    )
    .unwrap();
    // White, the first of the colors.
    let s = option(&resolve_top(&s), P0, 0);
    let colors = &s.characteristics(giant).unwrap().colors;
    assert!(colors.contains(&Color::White) && !colors.contains(&Color::Red));
}

/// Sleeping Potion: taps the creature and keeps it tapped; it's sacrificed
/// when the creature is targeted.
#[test]
fn sleeping_potion_taps_until_the_creature_is_targeted() {
    let s = Scenario::new()
        .hand(P0, &[SLEEPING_POTION, GIANT_GROWTH])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 2)
        .unknown_library(P1, 2)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &SLEEPING_POTION,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.object(giant).unwrap().tapped);
    let later = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    assert!(later.object(giant).unwrap().tapped);

    let s = Scenario::new()
        .hand(P0, &[GIANT_GROWTH])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SLEEPING_POTION, P0, &GRIZZLY_BEARS)
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &SLEEPING_POTION).is_none());
    assert!(s.find_in_graveyard(P0, &SLEEPING_POTION).is_some());
}

/// P0 casts `card` from the pool and it resolves up to its first
/// decision.
fn choices_cast(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_top(&cast(s, P0, card, targets, Payment::from_pool()))
}

/// The permanent of `player` with this oracle id.
fn choices_on(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card).unwrap()
}

// ----- Planar Overlay -----

/// Each player returns one land of each basic land type; ruling: one land
/// of two types may be chosen as both.
#[test]
fn planar_overlay_returns_a_land_of_each_basic_type() {
    let s = pool_for(Scenario::new(), P0, "{2}{U}")
        .hand(P0, &[PLANAR_OVERLAY])
        .battlefield(P0, &[TUNDRA, PLAINS, ISLAND, GEMSTONE_MINE])
        .battlefield(P1, &[FOREST, SWAMP])
        .build();
    let tundra = choices_on(&s, P0, &TUNDRA);
    let plains = choices_on(&s, P0, &PLAINS);
    let s = choices_cast(&s, &PLANAR_OVERLAY, vec![]);
    let both = choose(&choose(&s, P0, vec![tundra]), P0, vec![tundra]);
    assert!(both.pending.is_none(), "P1 has no choice to make");
    assert_eq!(both.player(P0).hand.len(), 1);
    assert_eq!(both.player(P1).hand.len(), 2);
    assert!(both.find_on_battlefield(P0, &GEMSTONE_MINE).is_some());
    let each = choose(&choose(&s, P0, vec![plains]), P0, vec![tundra]);
    assert_eq!(each.player(P0).hand.len(), 2);
    assert!(each.find_on_battlefield(P0, &ISLAND).is_some());
}

/// Pays from the pool, kicked with the kickers at these positions.
fn costs_kick(kickers: &[usize]) -> Payment {
    Payment {
        additional: kickers
            .iter()
            .map(|i| AdditionalCost::KickerAt(*i))
            .collect(),
        ..Payment::from_pool()
    }
}

fn costs_pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    let c = s.characteristics(id).unwrap();
    (c.power.unwrap(), c.toughness.unwrap())
}

/// Dralnu's Pet: kicked, it enters with flying and the discarded creature
/// card's mana value in +1/+1 counters.
#[test]
fn costs_dralnus_pet_counts_the_discarded_card() {
    let s = Scenario::new()
        .hand(P0, &[DRALNUS_PET, COLOSSAL_DREADMAW, LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 5)
        .mana(P0, ManaType::Black, 1)
        .build();
    let go = |discard: Option<&OracleId>, kickers: &[usize]| {
        let mut payment = costs_kick(kickers);
        if let Some(c) = discard {
            let card = s.find_in_hand(P0, c).unwrap();
            payment.additional.push(AdditionalCost::Discard(card));
        }
        try_cast(&s, P0, &DRALNUS_PET, vec![], payment).map(|s| {
            let s = resolve_top(&s);
            let pet = s.find_on_battlefield(P0, &DRALNUS_PET).unwrap();
            (costs_pt(&s, pet), s.has_keyword(pet, Keyword::Flying))
        })
    };
    assert_eq!(go(None, &[]), Ok(((2, 2), false)));
    // Colossal Dreadmaw's mana value is 6.
    assert_eq!(go(Some(&COLOSSAL_DREADMAW), &[0]), Ok(((8, 8), true)));
    assert!(go(Some(&LIGHTNING_BOLT), &[0]).is_err());
    assert!(go(None, &[0]).is_err());
}

/// Ertai's Trickery targets any spell, and counters it only if it was
/// kicked.
#[test]
fn costs_ertais_trickery_counters_a_kicked_spell() {
    let run = |kickers: &[usize]| {
        let s = Scenario::new()
            .hand(P0, &[PRISON_BARRICADE, ERTAIS_TRICKERY])
            .mana(P0, ManaType::White, 4)
            .mana(P0, ManaType::Blue, 1)
            .build();
        let s = cast(&s, P0, &PRISON_BARRICADE, vec![], costs_kick(kickers));
        let s = Scenario::new().mana(P0, ManaType::Blue, 1).add_to(&s);
        let spell = Target::Object(spell_at(&s, 0));
        let s = cast(&s, P0, &ERTAIS_TRICKERY, vec![spell], Payment::from_pool());
        let s = resolve_stack(&s);
        s.find_on_battlefield(P0, &PRISON_BARRICADE).is_some()
    };
    assert!(run(&[]));
    assert!(!run(&[0]));
}

fn on_battlefield(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

#[test]
fn waterspout_elemental_kicked_returns_the_others_and_skips_a_turn() {
    let cast_it = |kicked: bool| {
        let s = Scenario::new()
            .hand(P0, &[WATERSPOUT_ELEMENTAL])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .mana(P0, ManaType::Blue, 6)
            .build();
        let mut payment = Payment::from_pool();
        if kicked {
            payment.additional.push(AdditionalCost::Kicker { times: 1 });
        }
        let s = resolve_stack(&cast(&s, P0, &WATERSPOUT_ELEMENTAL, vec![], payment));
        assert!(s.find_on_battlefield(P0, &WATERSPOUT_ELEMENTAL).is_some());
        s
    };
    let plain = cast_it(false);
    on_battlefield(&plain, P0, &GRIZZLY_BEARS);
    let s = cast_it(true);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    // P1 takes two turns in a row.
    let n = s.turn.number;
    let s = advance_until(&s, |s| s.turn.number == n + 1);
    assert_eq!(s.turn.active_player, P1);
    let s = advance_until(&s, |s| s.turn.number == n + 2);
    assert_eq!(s.turn.active_player, P1);
}

/// Rulings: once Planeswalker's Mischief has left, the card can still be
/// cast, and comes back if it wasn't; a card that was cast doesn't.
#[test]
fn planeswalkers_mischief_goes_on_after_it_leaves() {
    let (s, m) = c11u_mischief(LIGHTNING_BOLT);
    let them = vec![Target::Player(P1)];
    let s = resolve_top(&activate(&s, P0, m, 0, them.clone(), Payment::from_pool()).unwrap());
    let s = Scenario::new()
        .hand(P0, &[DISENCHANT])
        .mana(P0, ManaType::White, 2)
        .add_to(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(m)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &PLANESWALKERS_MISCHIEF).is_some());
    let back = through_end_step(&s);
    assert!(back.find_in_hand(P1, &LIGHTNING_BOLT).is_some());
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let done = resolve_top(&cast_from(&s, P0, bolt, them, free()).unwrap());
    assert_eq!(done.player(P1).life, 17);
    let done = through_end_step(&done);
    assert!(done.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
}

/// Rule 608.2c: the instructions are followed in the order written, so what
/// was returned first doesn't see the second permanent leave.
#[test]
fn rushing_river_returns_one_then_the_other() {
    let s = Scenario::new()
        .hand(P0, &[RUSHING_RIVER])
        .battlefield(P0, &[ISLAND])
        .battlefield(P1, &[WARPED_DEVOTION, HILL_GIANT])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let devotion = Target::Object(s.find_on_battlefield(P1, &WARPED_DEVOTION).unwrap());
    let giant = Target::Object(s.find_on_battlefield(P1, &HILL_GIANT).unwrap());
    let run = |targets| {
        let kick = c11u_pay(vec![
            AdditionalCost::Kicker { times: 1 },
            AdditionalCost::Sacrifice(island),
        ]);
        let s = resolve_top(&cast(&s, P0, &RUSHING_RIVER, targets, kick));
        assert_eq!(s.player(P1).hand.len(), 2);
        s.stack.len()
    };
    assert_eq!(run(vec![devotion, giant]), 1);
    assert_eq!(run(vec![giant, devotion]), 2);
}

/// Rulings: a copy of a kicked spell is kicked, with the same discarded
/// card (rule 707.10); a discarded card that has left the graveyard since
/// counts as it last was there (608.2h).
#[test]
fn dralnus_pet_copied_or_with_its_discard_gone() {
    let s = Scenario::new()
        .hand(P0, &[DRALNUS_PET, COLOSSAL_DREADMAW, DOUBLE_MAJOR])
        .battlefield(P0, &[TORMODS_CRYPT])
        .mana(P0, ManaType::Blue, 5)
        .mana(P0, ManaType::Black, 1)
        .build();
    let mut payment = costs_kick(&[0]);
    let maw = s.find_in_hand(P0, &COLOSSAL_DREADMAW).unwrap();
    payment.additional.push(AdditionalCost::Discard(maw));
    let s = cast(&s, P0, &DRALNUS_PET, vec![], payment);
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 1)
        .add_to(&s);
    let pet = vec![Target::Object(spell_at(&s, 0))];
    let s = resolve_top(&cast(&s, P0, &DOUBLE_MAJOR, pet, Payment::from_pool()));
    let crypt = s.find_on_battlefield(P0, &TORMODS_CRYPT).unwrap();
    let me = vec![Target::Player(P0)];
    let s = resolve_top(&activate(&s, P0, crypt, 0, me, Payment::default()).unwrap());
    assert!(s.player(P0).graveyard.iter().all(|id| *id != maw));
    let s = resolve_stack(&s);
    let pets: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Dralnu's Pet")
        .map(|o| o.id)
        .collect();
    assert_eq!(pets.len(), 2);
    for pet in pets {
        assert_eq!(costs_pt(&s, pet), (8, 8));
        assert!(s.has_keyword(pet, Keyword::Flying));
    }
}
