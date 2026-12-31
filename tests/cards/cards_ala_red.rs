//! Behaviour tests for the red Shards of Alara (ALA) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text and rulings.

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

fn named(s: &GameState, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Answers P0's pending trigger targets / payments / yes-no and resolves the
/// stack.
fn run(s: &GameState, targets: Vec<Target>, yes: bool) -> GameState {
    let mut s = s.clone();
    for _ in 0..16 {
        s = match &s.pending {
            Some(Decision::TriggerTargets { .. }) => choose_targets(&s, P0, targets.clone()),
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { candidates, .. },
                ..
            }) => choose(&s, P0, candidates.clone()),
            Some(_) => option(&s, P0, usize::from(yes)),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    s
}

/// Bloodpyre Elemental: sacrifice it for 4 damage to a creature, only as a
/// sorcery.
#[test]
fn bloodpyre_elemental_sacrifices_for_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODPYRE_ELEMENTAL])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let b = bf(&s, P0, &BLOODPYRE_ELEMENTAL);
    let giant = bf(&s, P1, &HILL_GIANT);
    let t = settle(
        &activate(
            &s,
            P0,
            b,
            0,
            vec![Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(t.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(t.find_in_graveyard(P0, &BLOODPYRE_ELEMENTAL).is_some());
    // Not at instant speed (the opponent's turn).
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::PrecombatMain)
        .battlefield(P0, &[BLOODPYRE_ELEMENTAL])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let b = bf(&s, P0, &BLOODPYRE_ELEMENTAL);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = act(&s, GameAction::pass(P1));
    assert!(
        activate(
            &s,
            P0,
            b,
            0,
            vec![Target::Object(giant)],
            Payment::default()
        )
        .is_err()
    );
}

/// Bloodthorn Taunter: haste; {T}: a creature with power 5 or greater gains
/// haste.
#[test]
fn bloodthorn_taunter_hastes_big_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODTHORN_TAUNTER, YOKED_PLOWBEAST, GRIZZLY_BEARS])
        .build();
    let taunter = bf(&s, P0, &BLOODTHORN_TAUNTER);
    let big = bf(&s, P0, &YOKED_PLOWBEAST);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(taunter, Keyword::Haste));
    let i = ability_index(&s, taunter, "gains haste");
    assert!(
        activate(
            &s,
            P0,
            taunter,
            i,
            vec![Target::Object(bears)],
            Payment::default()
        )
        .is_err()
    );
    let t = settle(
        &activate(
            &s,
            P0,
            taunter,
            i,
            vec![Target::Object(big)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(t.has_keyword(big, Keyword::Haste));
}

/// Caldera Hellion: devour 1, then 3 damage to each creature (itself
/// included): devouring nothing leaves a 3/3 that dies; devouring two makes
/// it a 5/5 that survives.
#[test]
fn caldera_hellion_devours_then_burns() {
    for (devour, survives) in [(0usize, false), (2, true)] {
        let s = Scenario::new()
            .hand(P0, &[CALDERA_HELLION])
            .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
            .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
            .mana(P0, ManaType::Red, 5)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &CALDERA_HELLION,
            vec![],
            Payment::from_pool(),
        ));
        let Some(Decision::EnterSacrificing { candidates, .. }) = s.pending.clone() else {
            panic!("expected devour's choice, got {:?}", s.pending);
        };
        let s = choose(&s, P0, candidates[..devour].to_vec());
        let s = settle(&s);
        assert_eq!(
            s.find_on_battlefield(P0, &CALDERA_HELLION).is_some(),
            survives
        );
        // 3 damage to the opponent's creatures: the 3/3 dies, the 4/4 lives.
        assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
        assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    }
}

/// Dragon's Herald: sacrifice a black, a red and a green creature (it may
/// be one of them) to fetch Hellkite Overlord.
#[test]
fn dragons_herald_fetches_the_overlord() {
    let overlord = CardDefinition::creature(
        OracleId::new("test-hellkite-overlord"),
        "Hellkite Overlord",
        "{4}{B}{R}{G}",
        &["Dragon"],
        8,
        8,
    );
    let s = Scenario::new()
        .battlefield(P0, &[DRAGONS_HERALD, BLISTER_BEETLE, LLANOWAR_ELVES])
        .card_in_library(P0, overlord)
        .mana(P0, ManaType::Red, 3)
        .build();
    let herald = bf(&s, P0, &DRAGONS_HERALD);
    let black = bf(&s, P0, &BLISTER_BEETLE);
    let green = bf(&s, P0, &LLANOWAR_ELVES);
    let pay = |a: ObjectId, b: ObjectId, c: ObjectId| Payment {
        additional: [a, b, c]
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::from_pool()
    };
    let t = run(
        &activate(&s, P0, herald, 0, vec![], pay(black, herald, green)).unwrap(),
        vec![],
        true,
    );
    assert_eq!(named(&t, "Hellkite Overlord").len(), 1);
    assert!(activate(&s, P0, herald, 0, vec![], pay(black, black, green)).is_err());
}

/// Exuberant Firestoker: {T}: {C}; at your end step with a creature of power
/// 5 or greater, you may deal 2 damage to a player or planeswalker (nothing
/// without one).
#[test]
fn exuberant_firestoker_pings_with_a_big_creature() {
    for (big, accept, life) in [(true, true, 18), (true, false, 20), (false, true, 20)] {
        let s = Scenario::new()
            .step(Step::PrecombatMain)
            .battlefield(
                P0,
                &[
                    EXUBERANT_FIRESTOKER,
                    if big { YOKED_PLOWBEAST } else { GRIZZLY_BEARS },
                ],
            )
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let s = advance_until(&s, |s| s.turn.step == Step::End);
        let s = run(&s, vec![Target::Player(P1)], accept);
        assert_eq!(s.player(P1).life, life, "big {big}, accept {accept}");
    }
    let s = Scenario::new()
        .battlefield(P0, &[EXUBERANT_FIRESTOKER])
        .build();
    let f = bf(&s, P0, &EXUBERANT_FIRESTOKER);
    let t = activate_for_mana(&s, P0, f, 1, Payment::default(), ManaType::Colorless).unwrap();
    assert_eq!(t.player(P0).mana_pool.get(ManaType::Colorless), 1);
}

/// Goblin Assault: a hasty Goblin each upkeep; all Goblin creatures (anyone's)
/// attack each combat if able.
#[test]
fn goblin_assault_makes_goblins_that_must_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_ASSAULT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let turn = s.turn.number;
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > turn && s.turn.step == Step::Upkeep
    });
    let s = settle(&s);
    let goblins = named(&s, "Goblin Token");
    assert_eq!(goblins.len(), 1);
    assert!(s.has_keyword(goblins[0], Keyword::Haste));
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[], P1).is_err(), "must attack");
    assert!(try_declare_attack(&s, P0, &goblins, P1).is_ok());
}

/// Hell's Thunder: 4/4 flying haste, sacrificed at the beginning of the end
/// step (anyone's); unearth {4}{R} exiles it instead.
#[test]
fn hells_thunder_burns_out_at_end_of_turn() {
    let s = Scenario::new()
        .hand(P0, &[HELLS_THUNDER])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &HELLS_THUNDER,
        vec![],
        Payment::from_pool(),
    )));
    let h = bf(&s, P0, &HELLS_THUNDER);
    assert!(s.has_keyword(h, Keyword::Flying) && s.has_keyword(h, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &HELLS_THUNDER).is_some());
    // Unearthed: it goes to exile, not the graveyard.
    let s = Scenario::new()
        .graveyard(P0, &[HELLS_THUNDER])
        .mana(P0, ManaType::Red, 5)
        .build();
    let card = s.find_in_graveyard(P0, &HELLS_THUNDER).unwrap();
    let i = ability_index(&s, card, "Unearth");
    let s = settle(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &HELLS_THUNDER).is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &HELLS_THUNDER).is_none());
    assert!(s.find_in_graveyard(P0, &HELLS_THUNDER).is_none());
}

/// Hissing Iguanar: whenever another creature dies you may deal 1 damage to
/// a player or planeswalker.
#[test]
fn hissing_iguanar_pings_when_creatures_die() {
    for (accept, life) in [(true, 19), (false, 20)] {
        let s = Scenario::new()
            .battlefield(P0, &[HISSING_IGUANAR])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .build();
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let s = cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        );
        let s = run(&s, vec![Target::Player(P1)], accept);
        assert_eq!(s.player(P1).life, life);
    }
}

/// Incurable Ogre is a vanilla 5/1.
#[test]
fn incurable_ogre_is_a_five_one() {
    let s = Scenario::new().battlefield(P0, &[INCURABLE_OGRE]).build();
    let o = bf(&s, P0, &INCURABLE_OGRE);
    assert_eq!((s.power(o), s.toughness(o)), (Some(5), Some(1)));
}

fn devour_choice(s: &GameState, n: usize) -> GameState {
    let Some(Decision::EnterSacrificing { candidates, .. }) = s.pending.clone() else {
        panic!("expected devour's choice, got {:?}", s.pending);
    };
    choose(s, P0, candidates[..n].to_vec())
}

/// Jund Battlemage: {B},{T}: target player loses 1 life; {G},{T}: a Saproling.
#[test]
fn jund_battlemage_drains_and_makes_saprolings() {
    let s = Scenario::new()
        .battlefield(P0, &[JUND_BATTLEMAGE])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let m = bf(&s, P0, &JUND_BATTLEMAGE);
    let drain = ability_index(&s, m, "loses 1 life");
    let t = settle(
        &activate(
            &s,
            P0,
            m,
            drain,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(t.player(P1).life, 19);
    let make = ability_index(&s, m, "Saproling");
    let t = settle(&activate(&s, P0, m, make, vec![], Payment::from_pool()).unwrap());
    assert_eq!(named(&t, "Saproling Token").len(), 1);
}

/// Predator Dragon: flying, haste; devour 2 gives twice as many counters;
/// devouring nothing is allowed.
#[test]
fn predator_dragon_devours_for_double_counters() {
    for (devour, size) in [(0usize, 4), (2, 8)] {
        let s = Scenario::new()
            .hand(P0, &[PREDATOR_DRAGON])
            .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
            .mana(P0, ManaType::Red, 6)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &PREDATOR_DRAGON,
            vec![],
            Payment::from_pool(),
        ));
        let s = settle(&devour_choice(&s, devour));
        let d = bf(&s, P0, &PREDATOR_DRAGON);
        assert_eq!((s.power(d), s.toughness(d)), (Some(size), Some(size)));
        assert!(s.has_keyword(d, Keyword::Flying) && s.has_keyword(d, Keyword::Haste));
    }
}

/// Thorn-Thrash Viashino (devour 2, {G}: trample) and Thunder-Thrash Elder
/// (devour 3).
#[test]
fn thrash_lizards_devour() {
    let s = Scenario::new()
        .hand(P0, &[THORN_THRASH_VIASHINO])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THORN_THRASH_VIASHINO,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&devour_choice(&s, 1));
    let v = bf(&s, P0, &THORN_THRASH_VIASHINO);
    assert_eq!((s.power(v), s.toughness(v)), (Some(4), Some(4)));
    let i = ability_index(&s, v, "trample");
    let s = settle(&activate(&s, P0, v, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(v, Keyword::Trample));
    let s = Scenario::new()
        .hand(P0, &[THUNDER_THRASH_ELDER])
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THUNDER_THRASH_ELDER,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&devour_choice(&s, 2));
    let e = bf(&s, P0, &THUNDER_THRASH_ELDER);
    assert_eq!((s.power(e), s.toughness(e)), (Some(7), Some(7)));
}

/// Resounding Thunder: 3 damage to any target; cycling deals 6 to any
/// target (and still draws, even with no targets).
#[test]
fn resounding_thunder_hits_and_cycles() {
    let s = Scenario::new()
        .hand(P0, &[RESOUNDING_THUNDER])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RESOUNDING_THUNDER,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    let s = Scenario::new()
        .hand(P0, &[RESOUNDING_THUNDER])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let card = s.find_in_hand(P0, &RESOUNDING_THUNDER).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let t = activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap();
    let t = run(&t, vec![Target::Player(P1)], true);
    assert_eq!(t.player(P1).life, 14);
    assert!(t.find_in_hand(P0, &FOREST).is_some());
}

/// Ridge Rannet cycles; Rockslide Elemental has first strike and grows when
/// another creature dies.
#[test]
fn rannet_cycles_and_rockslide_grows() {
    let s = Scenario::new()
        .hand(P0, &[RIDGE_RANNET])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &RIDGE_RANNET).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let s = Scenario::new()
        .battlefield(P0, &[ROCKSLIDE_ELEMENTAL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let r = bf(&s, P0, &ROCKSLIDE_ELEMENTAL);
    assert!(s.has_keyword(r, Keyword::FirstStrike));
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = run(
        &cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        ),
        vec![],
        true,
    );
    assert_eq!((s.power(r), s.toughness(r)), (Some(2), Some(2)));
}

/// Scourge Devil: when it enters your creatures get +1/+0 (not the
/// opponent's); unearth {2}{R}.
#[test]
fn scourge_devil_pumps_your_creatures() {
    let s = Scenario::new()
        .hand(P0, &[SCOURGE_DEVIL])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &SCOURGE_DEVIL,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.power(bf(&s, P0, &GRIZZLY_BEARS)), Some(3));
    assert_eq!(s.power(bf(&s, P0, &SCOURGE_DEVIL)), Some(4));
    assert_eq!(s.power(bf(&s, P1, &HILL_GIANT)), Some(3));
    let s = Scenario::new()
        .graveyard(P0, &[SCOURGE_DEVIL])
        .mana(P0, ManaType::Red, 3)
        .build();
    let card = s.find_in_graveyard(P0, &SCOURGE_DEVIL).unwrap();
    let i = ability_index(&s, card, "Unearth");
    let s = settle(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(bf(&s, P0, &SCOURGE_DEVIL), Keyword::Haste));
}

/// Skeletonize: 3 damage to a creature; if a creature dealt damage this way
/// dies this turn you get a Skeleton (whoever controlled it), with
/// "{B}: Regenerate"; no token if it survives.
#[test]
fn skeletonize_leaves_a_skeleton() {
    for (card, token) in [(GRIZZLY_BEARS, 1usize), (SERRA_ANGEL, 0)] {
        let s = Scenario::new()
            .battlefield(P1, std::slice::from_ref(&card))
            .hand(P0, &[SKELETONIZE])
            .mana(P0, ManaType::Red, 5)
            .build();
        let target = s.permanents().find(|o| o.controller == P1).unwrap().id;
        let s = settle(&resolve_top(&cast(
            &s,
            P0,
            &SKELETONIZE,
            vec![Target::Object(target)],
            Payment::from_pool(),
        )));
        let skeletons: Vec<_> = named(&s, "Skeleton Token");
        assert_eq!(skeletons.len(), token);
        if let Some(sk) = skeletons.first() {
            assert_eq!(s.object(*sk).unwrap().controller, P0);
            assert!(!s.object(*sk).unwrap().card.abilities.is_empty());
        }
    }
}

/// Soul's Fire: your creature deals damage equal to its power to any target.
#[test]
fn souls_fire_uses_your_creatures_power() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SOULS_FIRE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &SOULS_FIRE,
            vec![Target::Object(bears), Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "the first target must be your creature"
    );
    let t = resolve_top(&cast(
        &s,
        P0,
        &SOULS_FIRE,
        vec![Target::Object(giant), Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(t.player(P1).life, 17);
}

/// Viashino Skeleton: {1}{B}, discard a card: regenerate.
#[test]
fn viashino_skeleton_regenerates_by_discarding() {
    let s = Scenario::new()
        .battlefield(P0, &[VIASHINO_SKELETON])
        .hand(P0, &[FOREST, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let v = bf(&s, P0, &VIASHINO_SKELETON);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let pay = Payment {
        additional: vec![AdditionalCost::Discard(forest)],
        ..Payment::from_pool()
    };
    let i = ability_index(&s, v, "Regenerate");
    let t = settle(&activate(&s, P0, v, i, vec![], pay).unwrap());
    let t = settle(&cast(
        &t,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(v)],
        Payment::from_pool(),
    ));
    assert!(t.object(v).unwrap().tapped, "regenerated");
    assert!(t.find_in_graveyard(P0, &FOREST).is_some());
}

/// Vicious Shadows: when a creature dies, may deal damage to a target player
/// equal to the cards in that player's hand (checked on resolution).
#[test]
fn vicious_shadows_counts_the_targets_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[VICIOUS_SHADOWS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[FOREST, ISLAND, MOUNTAIN])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = run(&s, vec![Target::Player(P1)], true);
    assert_eq!(s.player(P1).life, 17);
}

/// Vithian Stinger: {T}: 1 damage to any target; unearth {1}{R}.
#[test]
fn vithian_stinger_pings() {
    let s = Scenario::new().battlefield(P0, &[VITHIAN_STINGER]).build();
    let v = bf(&s, P0, &VITHIAN_STINGER);
    let t = settle(&activate(&s, P0, v, 0, vec![Target::Player(P1)], Payment::default()).unwrap());
    assert_eq!(t.player(P1).life, 19);
    let s = Scenario::new()
        .graveyard(P0, &[VITHIAN_STINGER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let card = s.find_in_graveyard(P0, &VITHIAN_STINGER).unwrap();
    let i = ability_index(&s, card, "Unearth");
    let s = settle(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(bf(&s, P0, &VITHIAN_STINGER), Keyword::Haste));
}

/// Volcanic Submersion: destroy target artifact or land (not a creature);
/// cycling {2}.
#[test]
fn volcanic_submersion_destroys_artifacts_and_lands() {
    let s = Scenario::new()
        .battlefield(P1, &[SOL_RING, FOREST, GRIZZLY_BEARS])
        .hand(P0, &[VOLCANIC_SUBMERSION])
        .mana(P0, ManaType::Red, 5)
        .build();
    let ring = bf(&s, P1, &SOL_RING);
    let forest = bf(&s, P1, &FOREST);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let card = s.find_in_hand(P0, &VOLCANIC_SUBMERSION).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    for target in [ring, forest] {
        let t = resolve_top(&cast(
            &s,
            P0,
            &VOLCANIC_SUBMERSION,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ));
        assert!(t.object(target).is_none_or(|o| o.zone != Zone::Battlefield));
    }
    let s = Scenario::new()
        .hand(P0, &[VOLCANIC_SUBMERSION])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &VOLCANIC_SUBMERSION).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Where Ancients Tread: a creature you control with power 5 or greater
/// entering (counters it enters with count) lets you deal 5 damage; a smaller
/// one doesn't.
#[test]
fn where_ancients_tread_burns_for_big_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[WHERE_ANCIENTS_TREAD])
        .hand(P0, &[YOKED_PLOWBEAST])
        .mana(P0, ManaType::White, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &YOKED_PLOWBEAST,
        vec![],
        Payment::from_pool(),
    ));
    let s = run(&s, vec![Target::Player(P1)], true);
    assert_eq!(s.player(P1).life, 15);
    let s = Scenario::new()
        .battlefield(P0, &[WHERE_ANCIENTS_TREAD])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &GRIZZLY_BEARS,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).life, 20);
    // Devour counters make Thunder-Thrash Elder (1/1) big enough as it enters.
    let s = Scenario::new()
        .battlefield(P0, &[WHERE_ANCIENTS_TREAD, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .hand(P0, &[THUNDER_THRASH_ELDER])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THUNDER_THRASH_ELDER,
        vec![],
        Payment::from_pool(),
    ));
    let s = devour_choice(&s, 2);
    let s = run(&s, vec![Target::Player(P1)], true);
    assert_eq!(s.player(P1).life, 15);
}

/// Rules 120.3 / 614.9: the creature dealt the damage dies, which isn't the
/// target.
#[test]
fn skeletonize_watches_what_the_damage_was_dealt_to() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .hand(P0, &[SKELETONIZE])
        .battlefield(P1, &[SHAMAN_EN_KOR, HILL_GIANT])
        .build();
    let shaman = bf(&s, P1, &SHAMAN_EN_KOR);
    let at = Target::Object(bf(&s, P1, &HILL_GIANT));
    let s = cast(&s, P0, &SKELETONIZE, vec![at], Payment::from_pool());
    let s = act(&s, GameAction::pass(P0));
    let spell = s.stack[0].source_object();
    let i = ability_index(&s, shaman, "source of your choice");
    let s = activate(&s, P1, shaman, i, vec![at], Payment::from_pool()).unwrap();
    let s = choose(&resolve_top(&s), P1, vec![spell]);
    let s = resolve_stack(&s);
    assert!(s.object(shaman).is_none());
    assert!(s.find_on_battlefield_named(P0, "Skeleton Token").is_some());
}
