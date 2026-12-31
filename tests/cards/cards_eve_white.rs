//! Eventide (EVE) white cards.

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

fn kithkin(s: &GameState) -> usize {
    s.battlefield
        .iter()
        .filter(|id| {
            s.object(**id)
                .is_some_and(|o| o.card.name == "Kithkin Soldier Token")
        })
        .count()
}

fn goats(s: &GameState) -> usize {
    s.battlefield
        .iter()
        .filter(|id| s.object(**id).is_some_and(|o| o.card.name == "Goat Token"))
        .count()
}

/// Cenn's Enlistment: "Create two 1/1 white Kithkin Soldier creature
/// tokens. Retrace". Rulings: cast from the graveyard by discarding a land
/// card; it goes back to the graveyard and can be retraced again.
#[test]
fn cenns_enlistment_retraces_again_and_again() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 8)
        .graveyard(P0, &[CENNS_ENLISTMENT])
        .hand(P0, &[FOREST, FOREST])
        .build();
    let s = resolve_top(&retrace(&s, &CENNS_ENLISTMENT, vec![]));
    assert_eq!(kithkin(&s), 2);
    assert!(s.find_in_graveyard(P0, &CENNS_ENLISTMENT).is_some());
    let s = resolve_top(&retrace(&s, &CENNS_ENLISTMENT, vec![]));
    assert_eq!(kithkin(&s), 4);
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Cenn's Enlistment cast from the hand needs no land card.
#[test]
fn cenns_enlistment_from_the_hand() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 4)
        .hand(P0, &[CENNS_ENLISTMENT])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CENNS_ENLISTMENT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(kithkin(&s), 2);
}

/// Springjack Shepherd: "Chroma — When this creature enters, create a 0/1
/// white Goat creature token for each white mana symbol in the mana costs
/// of permanents you control." Rulings: its own {W} counts; hybrid {G/W}
/// symbols count; symbols outside mana costs and other players' permanents
/// don't.
#[test]
fn springjack_shepherd_counts_itself_and_hybrid_symbols() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 4)
        .battlefield(P0, &[KITCHEN_FINKS])
        .battlefield(P1, &[KITCHEN_FINKS])
        .hand(P0, &[SPRINGJACK_SHEPHERD])
        .build();
    let s = cast(&s, P0, &SPRINGJACK_SHEPHERD, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    // Its own {W} and Kitchen Finks' two {G/W}.
    assert_eq!(goats(&s), 3);
}

fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn perm(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

/// Passes priority until a decision is pending or the stack is empty.
fn pass_to_decision(s: &GameState) -> GameState {
    let mut s = s.clone();
    while s.pending.is_none() && !s.stack.is_empty() {
        s = act(&s, GameAction::pass(s.priority.unwrap()));
    }
    s
}

fn tapped(s: &GameState, id: ObjectId) -> bool {
    s.object(id).unwrap().tapped
}

/// Ballynock Trapper: {T}: tap target creature; whenever you cast a white
/// spell, you may untap it (either answer); other spells don't trigger it.
#[test]
fn ballynock_trapper_taps_a_creature_and_untaps_for_white_spells() {
    for (yes, untapped) in [(1usize, true), (0, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[BALLYNOCK_TRAPPER])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[SUTURE_SPIRIT])
            .mana(P0, ManaType::White, 2)
            .build();
        let trapper = perm(&s, P0, &BALLYNOCK_TRAPPER);
        let bear = perm(&s, P1, &GRIZZLY_BEARS);
        let i = ability_index(&s, trapper, "Tap target creature");
        let s = resolve_all(
            &activate(
                &s,
                P0,
                trapper,
                i,
                vec![Target::Object(bear)],
                Payment::default(),
            )
            .unwrap(),
        );
        assert!(tapped(&s, bear) && tapped(&s, trapper));
        let s = cast(&s, P0, &SUTURE_SPIRIT, vec![], Payment::from_pool());
        let s = pass_to_decision(&s);
        let s = resolve_all(&option(&s, P0, yes));
        assert_eq!(!tapped(&s, trapper), untapped);
    }
}

/// Ballynock Trapper: a nonwhite spell doesn't trigger the untap.
#[test]
fn ballynock_trapper_ignores_nonwhite_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[BALLYNOCK_TRAPPER])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let trapper = perm(&s, P0, &BALLYNOCK_TRAPPER);
    let i = ability_index(&s, trapper, "Tap target creature");
    let s = resolve_all(
        &activate(
            &s,
            P0,
            trapper,
            i,
            vec![Target::Object(trapper)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "no trigger");
}

/// Endless Horizons: when it enters, exile any number of Plains cards from
/// your library; at your upkeep you may put one into your hand.
#[test]
fn endless_horizons_exiles_plains_and_returns_one_each_upkeep() {
    let s = Scenario::new()
        .hand(P0, &[ENDLESS_HORIZONS])
        .library(P0, &[PLAINS, FOREST, PLAINS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::White, 4)
        .build();
    let s = cast(&s, P0, &ENDLESS_HORIZONS, vec![], Payment::from_pool());
    let s = pass_to_decision(&s);
    // The search offers the Plains cards only (any number).
    let s = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => {
            assert_eq!(candidates.len(), 2);
            let all = candidates.clone();
            choose(&s, P0, all)
        }
        other => panic!("expected the search, got {other:?}"),
    };
    let s = resolve_all(&s);
    assert_eq!(exiled_owned_by(&s, P0).len(), 2);
    assert!(s.find_in_hand(P0, &PLAINS).is_none());
    // Upkeep: take one.
    let turn = s.turn.number;
    let s = advance_until(&s, |s| {
        s.turn.number > turn && s.turn.active_player == P0 && !s.stack.is_empty()
    });
    let s = pass_to_decision(&s);
    let s = option(&s, P0, 1);
    let picked = exiled_owned_by(&s, P0)[0];
    let s = choose(&s, P0, vec![picked]);
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

/// Endure: prevents all damage to you and permanents you control this turn,
/// not damage to the opponent's.
#[test]
fn endure_prevents_damage_to_you_and_your_permanents_only() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[ENDURE])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 5)
        .mana(P1, ManaType::Red, 3)
        .build();
    let bear = perm(&s, P0, &GRIZZLY_BEARS);
    let giant = perm(&s, P1, &HILL_GIANT);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_all(&cast(&s, P0, &ENDURE, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 20, "the Bolt's damage is prevented");
    let s = resolve_all(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let s = resolve_all(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P1, &HILL_GIANT).is_some(),
        "not the opponent's"
    );
}

/// Flickerwisp: exile another target permanent; it returns under its owner's
/// control at the beginning of the next end step, a new object with no counters.
#[test]
fn flickerwisp_returns_the_permanent_at_end_step_without_counters() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[FLICKERWISP])
        .mana(P0, ManaType::White, 3)
        .build();
    let bear = perm(&s, P1, &GRIZZLY_BEARS);
    let s = cast(&s, P0, &FLICKERWISP, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let r = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(perm(&s, P0, &FLICKERWISP))],
        },
        &ApplyFlags::NONE,
    );
    assert!(r.is_err(), "another permanent");
    let s = resolve_all(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_all(&s);
    let back = perm(&s, P1, &GRIZZLY_BEARS);
    assert_eq!(s.power(back), Some(2), "its counters are gone");
}

/// Flickerwisp: a token exiled this way doesn't come back; the exiled card
/// returns even if Flickerwisp has left the battlefield.
#[test]
fn flickerwisp_exiles_a_token_for_good_and_returns_without_flickerwisp() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, PATROL_SIGNALER])
        .hand(P0, &[FLICKERWISP])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = perm(&s, P1, &GRIZZLY_BEARS);
    let s = cast(&s, P0, &FLICKERWISP, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = resolve_all(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    let wisp = perm(&s, P0, &FLICKERWISP);
    let s = resolve_all(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(wisp)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &FLICKERWISP).is_none());
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_all(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Hallowed Burial: every creature, tokens included, goes to the bottom of
/// its owner's library.
#[test]
fn hallowed_burial_buries_every_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, PATROL_SIGNALER])
        .battlefield(P1, &[HILL_GIANT, FOREST])
        .hand(P0, &[HALLOWED_BURIAL])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::White, 5)
        .build();
    // Each player orders the creatures they put on the bottom.
    let mut s = resolve_all(&cast(
        &s,
        P0,
        &HALLOWED_BURIAL,
        vec![],
        Payment::from_pool(),
    ));
    while let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::OrderCards { cards, .. },
        ..
    }) = s.pending.clone()
    {
        s = resolve_all(&choose(&s, player, cards));
    }
    let names: Vec<_> = s
        .battlefield
        .iter()
        .map(|i| s.object(*i).unwrap().card.name.clone())
        .collect();
    assert_eq!(names.len(), 1, "{names:?}");
    assert_eq!(s.player(P0).library.len(), 5);
    assert_eq!(s.player(P1).library.len(), 4);
    let bottom = *s.player(P1).library.last().unwrap();
    assert_eq!(s.object(bottom).unwrap().card.name, "Hill Giant");
}

/// Kithkin Spellduster: flying; {1}{W}, sacrifice: destroy target
/// enchantment; persist brings it back once with a -1/-1 counter.
#[test]
fn kithkin_spellduster_sacrifices_to_destroy_an_enchantment_and_persists() {
    let s = Scenario::new()
        .battlefield(P0, &[KITHKIN_SPELLDUSTER])
        .battlefield(P1, &[ENDLESS_HORIZONS, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 4)
        .build();
    let d = perm(&s, P0, &KITHKIN_SPELLDUSTER);
    let horizons = perm(&s, P1, &ENDLESS_HORIZONS);
    let bear = perm(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, d, "Destroy target enchantment");
    assert!(
        activate(
            &s,
            P0,
            d,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "not an enchantment"
    );
    let s = resolve_all(
        &activate(
            &s,
            P0,
            d,
            i,
            vec![Target::Object(horizons)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &ENDLESS_HORIZONS).is_none());
    let back = perm(&s, P0, &KITHKIN_SPELLDUSTER);
    assert_eq!((s.power(back), s.toughness(back)), (Some(1), Some(2)));
    // Second time: it had a -1/-1 counter, so it stays dead.
    let i = ability_index(&s, back, "Destroy target enchantment");
    let s = Scenario::new()
        .battlefield(P1, &[ENDLESS_HORIZONS])
        .mana(P0, ManaType::White, 2)
        .add_to(&s);
    let target = perm(&s, P1, &ENDLESS_HORIZONS);
    let s = resolve_all(
        &activate(
            &s,
            P0,
            back,
            i,
            vec![Target::Object(target)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &KITHKIN_SPELLDUSTER).is_none());
    assert!(s.find_in_graveyard(P0, &KITHKIN_SPELLDUSTER).is_some());
}

/// Kithkin Zealot: gain 1 life for each black and/or red permanent target
/// opponent controls (a black-and-red one counts once; your own don't count).
#[test]
fn kithkin_zealot_counts_black_or_red_permanents_once() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, ASHLING_THE_EXTINGUISHER])
        .battlefield(
            P1,
            &[
                ASHLING_THE_EXTINGUISHER,
                HILL_GIANT,
                GRIZZLY_BEARS,
                BITTERBLOSSOM,
            ],
        )
        .hand(P0, &[KITHKIN_ZEALOT])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = cast(&s, P0, &KITHKIN_ZEALOT, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = resolve_all(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    // Ashling (black), Hill Giant (red), Bitterblossom (black).
    assert_eq!(s.player(P0).life, 23);
}

/// Light from Within: each creature gets +1/+1 for each white mana symbol in
/// its own mana cost, hybrid symbols included; tokens and opponents' don't.
#[test]
fn light_from_within_counts_white_symbols_per_creature() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                LIGHT_FROM_WITHIN,
                FLICKERWISP,
                KITCHEN_FINKS,
                GRIZZLY_BEARS,
                SUTURE_SPIRIT,
            ],
        )
        .battlefield(P1, &[FLICKERWISP])
        .build();
    let p = |id: &OracleId| s.power(perm(&s, P0, id));
    assert_eq!(p(&FLICKERWISP), Some(5), "{{1}}{{W}}{{W}}: +2");
    assert_eq!(p(&KITCHEN_FINKS), Some(5), "{{1}}{{G/W}}{{G/W}}: +2");
    assert_eq!(p(&GRIZZLY_BEARS), Some(2));
    assert_eq!(p(&SUTURE_SPIRIT), Some(2), "{{1}}{{W}}: +1");
    assert_eq!(s.power(perm(&s, P1, &FLICKERWISP)), Some(3));
}

/// Loyal Gyrfalcon: a white spell removes defender until end of turn.
#[test]
fn loyal_gyrfalcon_loses_defender_when_you_cast_a_white_spell() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .battlefield(P0, &[LOYAL_GYRFALCON])
        .hand(P0, &[SUTURE_SPIRIT, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let bird = perm(&s, P0, &LOYAL_GYRFALCON);
    assert!(s.has_keyword(bird, Keyword::Defender));
    let s = resolve_all(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.has_keyword(bird, Keyword::Defender), "green doesn't");
    let s = resolve_all(&cast(&s, P0, &SUTURE_SPIRIT, vec![], Payment::from_pool()));
    assert!(!s.has_keyword(bird, Keyword::Defender));
    assert!(s.has_keyword(bird, Keyword::Flying));
}

/// Patrol Signaler: {1}{W}, {Q}: create a Kithkin Soldier; it must be tapped
/// to untap it as a cost, and summoning sickness applies.
#[test]
fn patrol_signaler_untaps_to_make_a_soldier() {
    let s = Scenario::new()
        .battlefield(P0, &[PATROL_SIGNALER])
        .mana(P0, ManaType::White, 4)
        .build();
    let ps = perm(&s, P0, &PATROL_SIGNALER);
    let i = ability_index(&s, ps, "Create a 1/1");
    assert!(
        activate(&s, P0, ps, i, vec![], Payment::from_pool()).is_err(),
        "already untapped"
    );
    // It starts tapped: the cost can be paid.
    let s = Scenario::new()
        .battlefield_tapped(P0, &[PATROL_SIGNALER])
        .mana(P0, ManaType::White, 2)
        .build();
    let ps = perm(&s, P0, &PATROL_SIGNALER);
    let s = resolve_all(&activate(&s, P0, ps, i, vec![], Payment::from_pool()).unwrap());
    assert!(!tapped(&s, ps));
    assert_eq!(kithkin(&s), 1);
}

/// Patrol Signaler: a Signaler that just arrived can't use {Q}.
#[test]
fn patrol_signaler_is_summoning_sick() {
    let s = Scenario::new()
        .hand(P0, &[PATROL_SIGNALER])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &PATROL_SIGNALER,
        vec![],
        Payment::from_pool(),
    ));
    let ps = perm(&s, P0, &PATROL_SIGNALER);
    let i = ability_index(&s, ps, "Create a 1/1");
    assert!(activate(&s, P0, ps, i, vec![], Payment::from_pool()).is_err());
}

/// Recumbent Bliss: enchanted creature can't attack or block; its controller
/// may gain 1 life each upkeep (the Aura's controller, either answer).
#[test]
fn recumbent_bliss_pacifies_and_gains_life() {
    for (yes, life) in [(1usize, 21), (0, 20)] {
        let s = Scenario::new()
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[RECUMBENT_BLISS])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .mana(P0, ManaType::White, 3)
            .build();
        let bear = perm(&s, P1, &GRIZZLY_BEARS);
        let s = resolve_all(&cast(
            &s,
            P0,
            &RECUMBENT_BLISS,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        ));
        let bliss = perm(&s, P0, &RECUMBENT_BLISS);
        assert_eq!(s.object(bliss).unwrap().attached_to, Some(bear));
        let turn = s.turn.number;
        let s = advance_until(&s, |s| {
            s.turn.number > turn && s.turn.active_player == P0 && !s.stack.is_empty()
        });
        let s = pass_to_decision(&s);
        let s = resolve_all(&option(&s, P0, yes));
        assert_eq!(s.player(P0).life, life);
        assert_eq!(s.player(P1).life, 20);
    }
}

/// Recumbent Bliss: the enchanted creature can't attack.
#[test]
fn recumbent_bliss_stops_attacks() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[RECUMBENT_BLISS])
        .mana(P0, ManaType::White, 3)
        .build();
    let bear = perm(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_all(&cast(
        &s,
        P0,
        &RECUMBENT_BLISS,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    assert!(try_declare_attack(&s, P0, &[bear], P1).is_err());
}

/// Spirit of the Hearth: you have hexproof; opponents can't target you, but
/// you can.
#[test]
fn spirit_of_the_hearth_gives_you_hexproof() {
    let s = Scenario::new()
        .battlefield(P0, &[SPIRIT_OF_THE_HEARTH])
        .hand(P1, &[LIGHTNING_BOLT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = Scenario::new().active_player(P1).add_to(&s);
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Suture Spirit: flying; {W/B}{W/B}{W/B}: regenerate target creature (paid
/// with any mix of white and black).
#[test]
fn suture_spirit_regenerates_a_creature_paid_with_white_or_black() {
    let s = Scenario::new()
        .battlefield(P0, &[SUTURE_SPIRIT, GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 2)
        .mana(P1, ManaType::Red, 1)
        .build();
    let spirit = perm(&s, P0, &SUTURE_SPIRIT);
    let bear = perm(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(spirit, Keyword::Flying));
    let i = ability_index(&s, spirit, "Regenerate target creature");
    let s = resolve_all(
        &activate(
            &s,
            P0,
            spirit,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_all(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(tapped(&s, bear), "regeneration taps it");
}

/// Flickerwisp: one of the two cards of a melded creature has left exile by
/// the end step; the other still returns (731.3c).
#[test]
fn flickerwisp_returns_the_card_left_of_a_melded_creature() {
    let (s, melded) = with_hanweir_melded(
        Scenario::new()
            .hand(P0, &[FLICKERWISP, PULL_FROM_ETERNITY])
            .unknown_library(P0, 3),
    );
    let s = play(&s, P0, &FLICKERWISP, vec![]);
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(melded)]));
    let garrison = Target::Object(exiled(&s, &HANWEIR_GARRISON));
    let s = play(&s, P0, &PULL_FROM_ETERNITY, vec![garrison]);
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &HANWEIR_BATTLEMENTS).is_some());
    assert!(s.find_in_graveyard(P0, &HANWEIR_GARRISON).is_some());
}
