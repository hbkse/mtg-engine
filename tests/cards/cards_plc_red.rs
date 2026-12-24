//! Behaviour tests for the red Planar Chaos (PLC) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Simian Spirit Guide: exiled from the hand as a mana ability, it adds
/// {R}, which can pay for a spell, named in the payment; the mana-source
/// query lists it.
#[test]
fn simian_spirit_guide_pays_from_hand() {
    let s = Scenario::new()
        .hand(P0, &[SIMIAN_SPIRIT_GUIDE, LIGHTNING_BOLT])
        .build();
    let guide = s.find_in_hand(P0, &SIMIAN_SPIRIT_GUIDE).unwrap();
    // Activated directly: {R} in the pool, the card exiled.
    let s2 = activate(&s, P0, guide, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s2.player(P0).mana_pool.total(), 1);
    assert_eq!(exiled_owned_by(&s2, P0).len(), 1);
    // As a payment source for Lightning Bolt.
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s3 = cast_from(
        &s,
        P0,
        bolt,
        vec![Target::Player(P1)],
        Payment::tap(&[guide]),
    )
    .unwrap();
    let s3 = resolve_top(&s3);
    assert_eq!(s3.player(P1).life, 17);
    assert_eq!(exiled_owned_by(&s3, P0).len(), 1);
    // The client is offered it.
    let auto = mtg_engine::queries::auto_payment(
        &s,
        &GameAction::cast(P0, bolt)
            .targets(vec![Target::Player(P1)])
            .build(),
    );
    assert!(auto.is_ok(), "{auto:?}");
}

/// Keldon Marauders: "Vanishing 2"; "When this creature enters or leaves
/// the battlefield, it deals 1 damage to target player or planeswalker."
#[test]
fn keldon_marauders_pings_entering_and_leaving() {
    let s = Scenario::new()
        .hand(P0, &[KELDON_MARAUDERS])
        .mana(P0, ManaType::Red, 2)
        .step(Step::PrecombatMain)
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KELDON_MARAUDERS,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    let id = s.find_on_battlefield(P0, &KELDON_MARAUDERS).unwrap();
    // Turn 3: one counter off; turn 5: the last, sacrificed.
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.object(id).unwrap().counter(&CounterKind::time()), 1);
    let s = advance_until(&s, |s| s.turn.number == 5 && !s.stack.is_empty());
    let s = resolve_top(&resolve_top(&s));
    assert!(s.object(id).is_none());
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
}

/// Volcano Hellion: "When this creature enters, it deals an amount of
/// damage of your choice to you and target creature." Choosing 3 kills
/// Hill Giant and costs 3 life; there is no maximum.
#[test]
fn volcano_hellion_deals_damage_of_your_choice() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[VOLCANO_HELLION])
        .mana(P0, ManaType::Red, 4)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VOLCANO_HELLION,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Number {
                min: 0,
                max: None,
                ..
            },
            ..
        })
    ));
    assert_prompt_readable("Volcano Hellion", &s);
    let s = option(&s, P0, 3);
    assert_eq!(s.player(P0).life, 17);
    assert!(s.object(giant).is_none());
}

/// Magus of the Arena: the activator names their creature; the opponent chooses
/// theirs; both are tapped and fight.
#[test]
fn magus_of_the_arena_fights_a_creature_the_opponent_chooses() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGUS_OF_THE_ARENA])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[LLANOWAR_ELVES, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let source = s.find_on_battlefield(P0, &MAGUS_OF_THE_ARENA).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let asked = activate(
        &s,
        P0,
        source,
        0,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    let Some(Decision::ChooseTargetOfOpponentsChoice { candidates, .. }) = &asked.pending else {
        panic!("{:?}", asked.pending);
    };
    let pick = candidates
        .iter()
        .position(|t| *t == Target::Object(elves))
        .unwrap();
    let s = resolve_top(&option(&asked, P1, pick));
    assert!(s.find_on_battlefield(P1, &LLANOWAR_ELVES).is_none());
    assert!(s.object(bears).unwrap().tapped);
    assert_eq!(s.object(bears).unwrap().damage, 1);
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

/// Aether Membrane: defender, reach; whenever it blocks a creature, return
/// that creature to its owner's hand at end of combat.
#[test]
fn aether_membrane_bounces_what_it_blocks() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[AETHER_MEMBRANE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let wall = bf(&s, P0, &AETHER_MEMBRANE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &[bears], P0);
    let s = to_declare_blockers(&s);
    let s = block(&s, P0, wall, bears);
    let s = settle(&s);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &AETHER_MEMBRANE).is_some());
}

/// Akroma, Angel of Fury: can't be countered; "{R}: +1/+0 until end of turn".
#[test]
fn akroma_angel_of_fury_resists_counterspells_and_pumps() {
    let s = Scenario::new()
        .active_player(P0)
        .hand(P0, &[AKROMA_ANGEL_OF_FURY])
        .hand(P1, &[DISMAL_FAILURE])
        .mana(P0, ManaType::Red, 8)
        .mana(P1, ManaType::Blue, 4)
        .build();
    let s = cast(&s, P0, &AKROMA_ANGEL_OF_FURY, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P0));
    let spell = spell_at(&s, 0);
    let s = settle(&cast(
        &s,
        P1,
        &DISMAL_FAILURE,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    let akroma = bf(&s, P0, &AKROMA_ANGEL_OF_FURY);
    assert!(s.has_keyword(akroma, Keyword::Flying));
    assert!(s.has_keyword(akroma, Keyword::Trample));
}

/// Akroma: protection from white and from blue, and the {R} pump.
#[test]
fn akroma_has_protection_and_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[AKROMA_ANGEL_OF_FURY])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 1)
        .build();
    let akroma = bf(&s, P0, &AKROMA_ANGEL_OF_FURY);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let i = ability_index(&s, akroma, "+1/+0");
    let a = resolve_top(&activate(&s, P0, akroma, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(a.power(akroma), Some(7));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[akroma], P1);
    let s = to_declare_blockers(&s);
    assert!(
        try_declare_blocks(&s, P1, &[(angel, akroma)]).is_err(),
        "a white creature can't block a creature with protection from white"
    );
}

/// Battering Sliver: all Sliver creatures have trample.
#[test]
fn battering_sliver_gives_every_sliver_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[BATTERING_SLIVER])
        .battlefield(P1, &[TWO_HEADED_SLIVER, GRIZZLY_BEARS])
        .build();
    assert!(s.has_keyword(bf(&s, P0, &BATTERING_SLIVER), Keyword::Trample));
    assert!(s.has_keyword(bf(&s, P1, &TWO_HEADED_SLIVER), Keyword::Trample));
    assert!(!s.has_keyword(bf(&s, P1, &GRIZZLY_BEARS), Keyword::Trample));
}

/// Detritivore: power and toughness equal the nonbasic land cards in your
/// opponents' graveyards; suspend X; whenever a time counter is removed from
/// it while it's exiled, destroy target nonbasic land.
#[test]
fn detritivore_counts_nonbasic_lands_in_opposing_graveyards() {
    let s = Scenario::new()
        .battlefield(P0, &[DETRITIVORE])
        .graveyard(P1, &[RELIQUARY_TOWER, RELIQUARY_TOWER, FOREST])
        .graveyard(P0, &[RELIQUARY_TOWER])
        .build();
    let d = bf(&s, P0, &DETRITIVORE);
    assert_eq!((s.power(d), s.toughness(d)), (Some(2), Some(2)));
}

#[test]
fn detritivore_destroys_a_nonbasic_land_as_counters_come_off() {
    let s = Scenario::new()
        .exile(P0, &[DETRITIVORE])
        .counters(P0, &DETRITIVORE, CounterKind::time(), 2)
        .battlefield(P1, &[RELIQUARY_TOWER, FOREST])
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let tower = bf(&s, P1, &RELIQUARY_TOWER);
    let turn = s.turn.number;
    let mut s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > turn && !s.stack.is_empty()
    });
    for _ in 0..8 {
        s = match &s.pending {
            Some(Decision::TriggerTargets { .. }) => {
                choose_targets(&s, P0, vec![Target::Object(tower)])
            }
            Some(_) => keep_all(&s),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    assert!(s.find_in_graveyard(P1, &RELIQUARY_TOWER).is_some());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
}

/// Dust Corona: enchanted creature gets +2/+0 and can't be blocked by
/// creatures with flying (reach is fine).
#[test]
fn dust_corona_stops_flying_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &DUST_CORONA, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[SERRA_ANGEL, AETHER_MEMBRANE])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let wall = bf(&s, P1, &AETHER_MEMBRANE);
    assert_eq!(s.power(bears), Some(4));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(angel, bears)]).is_err());
    assert!(
        try_declare_blocks(&s, P1, &[(wall, bears)]).is_ok(),
        "reach isn't flying"
    );
}

/// Runs P0's next upkeep, resolving every trigger (declining free casts and
/// echo payments).
fn upkeep(s: &GameState, pay_echo: bool) -> GameState {
    let turn = s.turn.number;
    let mut s = advance_until(s, |s| {
        s.turn.active_player == P0 && s.turn.number > turn && !s.stack.is_empty()
    });
    for _ in 0..8 {
        if s.stack.is_empty() && s.pending.is_none() {
            break;
        }
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::CastIfAble { .. },
                ..
            }) => option(&s, P0, 0),
            Some(Decision::EffectChoice {
                choice: EffectChoice::PayCost { .. },
                ..
            }) => {
                if pay_echo {
                    let lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
                    pay(&s, P0, Some(Payment::tap(&lands)))
                } else {
                    pay(&s, P0, None)
                }
            }
            Some(Decision::TriggerTargets { .. }) => {
                choose_targets(&s, P0, vec![Target::Player(P1)])
            }
            _ => resolve_top(&s),
        };
    }
    s
}

/// Fatal Frenzy: until end of turn, target creature you control gains trample
/// and gets +X/+0, where X is its power; sacrifice it at the beginning of the
/// next end step.
#[test]
fn fatal_frenzy_doubles_power_then_sacrifices() {
    let s = Scenario::new()
        .hand(P0, &[FATAL_FRENZY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &FATAL_FRENZY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(4));
    assert!(s.has_keyword(bears, Keyword::Trample));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Firefright Mage: "{1}{R}, {T}, Discard a card: Target creature can't be
/// blocked this turn except by artifact creatures and/or red creatures."
#[test]
fn firefright_mage_limits_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[FIREFRIGHT_MAGE, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL, SQUIRE])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let mage = bf(&s, P0, &FIREFRIGHT_MAGE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let squire = bf(&s, P1, &SQUIRE);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, mage, "except by artifact creatures");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mage,
            i,
            vec![Target::Object(bears)],
            Payment {
                additional: vec![AdditionalCost::Discard(forest)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(squire, bears)]).is_err());
    assert!(
        try_declare_blocks(&s, P1, &[(giant, bears)]).is_ok(),
        "a red creature may block"
    );
}

/// Fury Charm: destroy target artifact; +1/+1 and trample; remove two time
/// counters from a permanent or suspended card.
#[test]
fn fury_charm_has_three_modes() {
    let build = || {
        Scenario::new()
            .hand(P0, &[FURY_CHARM])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[SOL_RING])
            .exile(P1, &[VEILING_ODDITY])
            .counters(P1, &VEILING_ODDITY, CounterKind::time(), 3)
            .mana(P0, ManaType::Red, 2)
            .build()
    };
    let go = |mode: usize, target: Target| {
        settle(&cast_mode(
            &build(),
            P0,
            &FURY_CHARM,
            vec![target],
            Payment::from_pool(),
            Some(mode),
        ))
    };
    let s = build();
    let ring = bf(&s, P1, &SOL_RING);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let odd = exiled(&s, &VEILING_ODDITY);
    let a = go(0, Target::Object(ring));
    assert!(a.find_in_graveyard(P1, &SOL_RING).is_some());
    let b = go(1, Target::Object(bears));
    assert_eq!((b.power(bears), b.toughness(bears)), (Some(3), Some(3)));
    assert!(b.has_keyword(bears, Keyword::Trample));
    let c = go(2, Target::Object(odd));
    assert_eq!(c.object(odd).unwrap().counter(&CounterKind::time()), 1);
}

/// Hammerheim Deadeye: echo {5}{R}; when it enters, destroy target creature
/// with flying.
#[test]
fn hammerheim_deadeye_destroys_a_flier_and_has_echo() {
    let s = Scenario::new()
        .hand(P0, &[HAMMERHEIM_DEADEYE])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 4)
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &HAMMERHEIM_DEADEYE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "no flying"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    // Unpaid echo: sacrificed at the next upkeep.
    let s = upkeep(&s, false);
    assert!(s.find_in_graveyard(P0, &HAMMERHEIM_DEADEYE).is_some());
}

/// Lavacore Elemental: vanishing 1; whenever a creature you control deals
/// combat damage to a player, put a time counter on it.
#[test]
fn lavacore_elemental_gains_time_for_each_creature_that_connects() {
    let s = Scenario::new()
        .battlefield(P0, &[LAVACORE_ELEMENTAL, GRIZZLY_BEARS, GRIZZLY_BEARS])
        .counters(P0, &LAVACORE_ELEMENTAL, CounterKind::time(), 1)
        .build();
    let lava = bf(&s, P0, &LAVACORE_ELEMENTAL);
    let bears = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[lava, bears[0], bears[1]], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    let s = settle(&s);
    assert_eq!(
        s.object(lava).unwrap().counter(&CounterKind::time()),
        4,
        "three creatures dealt combat damage, itself included"
    );
}

/// Shivan Meteor: 13 damage to target creature; suspend 2—{1}{R}{R}.
#[test]
fn shivan_meteor_deals_thirteen_or_suspends() {
    let s = Scenario::new()
        .hand(P0, &[SHIVAN_METEOR])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 5)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = settle(&cast(
        &s,
        P0,
        &SHIVAN_METEOR,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    let s = Scenario::new()
        .hand(P0, &[SHIVAN_METEOR])
        .mana(P0, ManaType::Red, 3)
        .build();
    let card = s.find_in_hand(P0, &SHIVAN_METEOR).unwrap();
    let s = act(
        &s,
        GameAction::suspend(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    let id = exiled(&s, &SHIVAN_METEOR);
    assert_eq!(s.object(id).unwrap().counter(&CounterKind::time()), 2);
}

/// Stingscourger: echo {3}{R}; when it enters, return target creature an
/// opponent controls to its owner's hand.
#[test]
fn stingscourger_bounces_an_opposing_creature() {
    let s = Scenario::new()
        .hand(P0, &[STINGSCOURGER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 2)
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(&s, P0, &STINGSCOURGER, vec![], Payment::from_pool()));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(mine)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only opposing creatures"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = settle(&s);
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
}

/// Sulfur Elemental: flash, split second; white creatures get +1/-1 (every
/// player's).
#[test]
fn sulfur_elemental_shrinks_white_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SULFUR_ELEMENTAL, SQUIRE])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .build();
    let squire = bf(&s, P0, &SQUIRE);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert_eq!((s.power(squire), s.toughness(squire)), (Some(2), Some(1)));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(5), Some(3)));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(2)));
}

/// Sulfur Elemental: split second stops the opponent responding.
#[test]
fn sulfur_elemental_has_split_second() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[SULFUR_ELEMENTAL])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Red, 3)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &SULFUR_ELEMENTAL, vec![], Payment::from_pool());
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
}

/// Timecrafting: remove X time counters from a permanent or suspended card,
/// or put X time counters on a permanent with a time counter or a suspended
/// card.
#[test]
fn timecrafting_removes_or_adds_x_counters() {
    let build = || {
        Scenario::new()
            .hand(P0, &[TIMECRAFTING])
            .exile(P1, &[VEILING_ODDITY])
            .counters(P1, &VEILING_ODDITY, CounterKind::time(), 4)
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Red, 4)
            .build()
    };
    let s = build();
    let odd = exiled(&s, &VEILING_ODDITY);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let go = |mode: usize, x: u32| {
        let s = build();
        let card = s.find_in_hand(P0, &TIMECRAFTING).unwrap();
        let s = act(
            &s,
            GameAction::cast(P0, card)
                .mode(Some(mode))
                .targets(vec![Target::Object(odd)])
                .x(x)
                .payment(Payment::from_pool())
                .build(),
        );
        settle(&s)
    };
    assert_eq!(
        go(0, 3).object(odd).unwrap().counter(&CounterKind::time()),
        1
    );
    assert_eq!(
        go(1, 3).object(odd).unwrap().counter(&CounterKind::time()),
        7
    );
    // A permanent with no time counter isn't a legal target for the add mode.
    let card = s.find_in_hand(P0, &TIMECRAFTING).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, card)
                .mode(Some(1))
                .targets(vec![Target::Object(bears)])
                .x(1)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Torchling: "{R}: Untap"; "{R}: Target creature blocks this creature this
/// turn if able"; "{R}: Change the target of target spell that targets only
/// this creature"; "{1}: +1/-1"; "{1}: -1/+1".
#[test]
fn torchling_pumps_and_untaps() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[TORCHLING])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let t = bf(&s, P0, &TORCHLING);
    let up = ability_index(&s, t, "Untap this creature");
    let s = resolve_top(&activate(&s, P0, t, up, vec![], Payment::from_pool()).unwrap());
    assert!(!s.object(t).unwrap().tapped);
    let plus = ability_index(&s, t, "+1/-1");
    let minus = ability_index(&s, t, "-1/+1");
    let s = resolve_top(&activate(&s, P0, t, plus, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(t), s.toughness(t)), (Some(4), Some(2)));
    let s = resolve_top(&activate(&s, P0, t, minus, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(t), s.toughness(t)), (Some(3), Some(3)));
}

/// Torchling: change the target of a spell that targets only it.
#[test]
fn torchling_redirects_a_spell_aimed_at_it() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[TORCHLING])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let t = bf(&s, P0, &TORCHLING);
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(t)],
        Payment::from_pool(),
    );
    let shock = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, t, "Change the target of target spell");
    let mut s = resolve_top(
        &activate(
            &s,
            P0,
            t,
            i,
            vec![Target::Object(shock)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    for _ in 0..4 {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            }) => choose_targets(&s, P0, vec![Target::Player(P1)]),
            Some(_) => keep_all(&s),
            None => break,
        };
    }
    let s = settle(&s);
    assert_eq!(s.object(t).unwrap().damage, 0);
    assert_eq!(s.player(P1).life, 18);
}

/// Boom // Bust: Boom destroys target land you control and target land you
/// don't control; Bust destroys all lands.
#[test]
fn boom_destroys_two_lands_and_bust_all() {
    let build = || {
        Scenario::new()
            .hand(P0, &[BOOM_BUST])
            .battlefield(P0, &[FOREST, FOREST])
            .battlefield(P1, &[SWAMP, SWAMP])
            .mana(P0, ManaType::Red, 6)
            .build()
    };
    let s = build();
    let mine = s.find_all_on_battlefield(P0, &FOREST)[0];
    let theirs = s.find_all_on_battlefield(P1, &SWAMP)[0];
    let s = settle(&cast_room_half(
        &s,
        P0,
        &BOOM_BUST,
        SplitHalf::Left,
        vec![Target::Object(mine), Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert_eq!(s.find_all_on_battlefield(P0, &FOREST).len(), 1);
    assert_eq!(s.find_all_on_battlefield(P1, &SWAMP).len(), 1);
    let s = settle(&cast_room_half(
        &build(),
        P0,
        &BOOM_BUST,
        SplitHalf::Right,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        s.permanents()
            .all(|o| !o.card.types.contains(&CardType::Land))
    );
}

/// Dead // Gone: Dead deals 2 damage to target creature; Gone returns target
/// creature you don't control to its owner's hand.
#[test]
fn dead_and_gone() {
    let build = || {
        Scenario::new()
            .hand(P0, &[DEAD_GONE])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .mana(P0, ManaType::Red, 3)
            .build()
    };
    let s = build();
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let dead = settle(&cast_room_half(
        &s,
        P0,
        &DEAD_GONE,
        SplitHalf::Left,
        vec![Target::Object(mine)],
        Payment::from_pool(),
    ));
    assert!(dead.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let card = s.find_in_hand(P0, &DEAD_GONE).unwrap();
    assert!(
        try_cast_half(
            &s,
            P0,
            card,
            SplitHalf::Right,
            vec![Target::Object(mine)],
            0
        )
        .is_err(),
        "Gone needs a creature you don't control"
    );
    let gone = settle(&cast_room_half(
        &s,
        P0,
        &DEAD_GONE,
        SplitHalf::Right,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(gone.find_in_hand(P1, &HILL_GIANT).is_some());
}

/// Rough // Tumble: 2 damage to each creature without flying; 6 damage to
/// each creature with flying.
#[test]
fn rough_and_tumble() {
    let build = || {
        Scenario::new()
            .hand(P0, &[ROUGH_TUMBLE])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
            .mana(P0, ManaType::Red, 6)
            .build()
    };
    let rough = settle(&cast_room_half(
        &build(),
        P0,
        &ROUGH_TUMBLE,
        SplitHalf::Left,
        vec![],
        Payment::from_pool(),
    ));
    assert!(rough.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(rough.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(rough.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    let tumble = settle(&cast_room_half(
        &build(),
        P0,
        &ROUGH_TUMBLE,
        SplitHalf::Right,
        vec![],
        Payment::from_pool(),
    ));
    assert!(tumble.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(tumble.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Blood Knight (first strike, protection from white), Brute Force (+3/+3),
/// Needlepeak Spider (reach) and Skirk Shaman (can't be blocked except by
/// artifact and/or red creatures).
#[test]
fn blood_knight_and_skirk_shaman_evade_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOOD_KNIGHT, SKIRK_SHAMAN])
        .battlefield(P1, &[SQUIRE, HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let knight = bf(&s, P0, &BLOOD_KNIGHT);
    let shaman = bf(&s, P0, &SKIRK_SHAMAN);
    let squire = bf(&s, P1, &SQUIRE);
    let giant = bf(&s, P1, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(s.has_keyword(knight, Keyword::FirstStrike));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[knight, shaman], P1);
    let s = to_declare_blockers(&s);
    assert!(
        try_declare_blocks(&s, P1, &[(squire, knight)]).is_err(),
        "protection from white"
    );
    assert!(
        try_declare_blocks(&s, P1, &[(bears, shaman)]).is_err(),
        "a green creature can't block Skirk Shaman"
    );
    assert!(try_declare_blocks(&s, P1, &[(giant, shaman)]).is_ok());
}

#[test]
fn brute_force_and_needlepeak_spider() {
    let s = Scenario::new()
        .hand(P0, &[BRUTE_FORCE])
        .battlefield(P0, &[NEEDLEPEAK_SPIDER])
        .mana(P0, ManaType::Red, 1)
        .build();
    let spider = bf(&s, P0, &NEEDLEPEAK_SPIDER);
    assert!(s.has_keyword(spider, Keyword::Reach));
    let s = settle(&cast(
        &s,
        P0,
        &BRUTE_FORCE,
        vec![Target::Object(spider)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(spider), s.toughness(spider)), (Some(7), Some(5)));
}

/// Molten Firebird: when it dies, return it to the battlefield at the
/// beginning of the next end step and you skip your next draw step; "{4}{R}:
/// Exile this creature."
#[test]
fn molten_firebird_comes_back_and_skips_a_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[MOLTEN_FIREBIRD])
        .hand(P1, &[SHOCK, SHOCK])
        .mana(P1, ManaType::Red, 2)
        .active_player(P1)
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let bird = bf(&s, P0, &MOLTEN_FIREBIRD);
    let s = settle(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(bird)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &MOLTEN_FIREBIRD).is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert!(
        s.find_on_battlefield(P0, &MOLTEN_FIREBIRD).is_some(),
        "returned"
    );
    // P0's next draw step is skipped.
    let hand = s.player(P0).hand.len();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(s.player(P0).hand.len(), hand, "no draw");
}

#[test]
fn molten_firebird_can_exile_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[MOLTEN_FIREBIRD])
        .mana(P0, ManaType::Red, 5)
        .build();
    let bird = bf(&s, P0, &MOLTEN_FIREBIRD);
    let i = ability_index(&s, bird, "Exile this creature");
    let s = settle(&activate(&s, P0, bird, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &MOLTEN_FIREBIRD).is_none());
    assert!(
        s.find_in_graveyard(P0, &MOLTEN_FIREBIRD).is_none(),
        "exiled, not dead"
    );
}

/// Pyrohemia: "{R}: This enchantment deals 1 damage to each creature and each
/// player"; sacrifice it at the beginning of the end step if no creatures are
/// on the battlefield.
#[test]
fn pyrohemia_pings_everything_and_needs_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[PYROHEMIA, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let p = bf(&s, P0, &PYROHEMIA);
    let i = ability_index(&s, p, "1 damage to each creature");
    let s = settle(&activate(&s, P0, p, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.object(bears).unwrap().damage, 1);
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 19));
    let s = Scenario::new().battlefield(P0, &[PYROHEMIA]).build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert!(
        s.find_in_graveyard(P0, &PYROHEMIA).is_some(),
        "no creatures: sacrificed"
    );
}

/// Reckless Wurm: trample; madness {2}{R}.
#[test]
fn reckless_wurm_can_be_cast_for_its_madness_cost() {
    let s = Scenario::new()
        .hand(P0, &[RECKLESS_WURM])
        .mana(P0, ManaType::Red, 3)
        .permanent(P0, discarder())
        .build();
    let wurm = s.find_in_hand(P0, &RECKLESS_WURM).unwrap();
    let d = s.find_on_battlefield_named(P0, "Discarder").unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            d,
            0,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(wurm)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    let card = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { card, .. },
            ..
        }) => *card,
        other => panic!("no madness offer: {other:?}"),
    };
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment {
                alternative: Some(AlternativeCost::Madness),
                ..Payment::from_pool()
            })
            .build(),
    );
    let s = settle(&s);
    let wurm = bf(&s, P0, &RECKLESS_WURM);
    assert!(s.has_keyword(wurm, Keyword::Trample));
}

/// Shivan Wumpus: when it enters, any player may sacrifice a land; if one
/// does, put it on top of its owner's library.
#[test]
fn shivan_wumpus_goes_back_when_a_land_is_sacrificed() {
    let run = |sacrifice: bool| {
        let s = Scenario::new()
            .hand(P0, &[SHIVAN_WUMPUS])
            .battlefield(P1, &[FOREST])
            .mana(P0, ManaType::Red, 4)
            .unknown_library(P0, 20)
            .build();
        let s = cast(&s, P0, &SHIVAN_WUMPUS, vec![], Payment::from_pool());
        let mut s = resolve_top(&s);
        for _ in 0..6 {
            s = match &s.pending {
                Some(Decision::EffectChoice {
                    player,
                    choice: EffectChoice::Sacrifice { candidates, .. },
                    ..
                }) => {
                    let picks = if sacrifice && *player == P1 {
                        candidates.clone()
                    } else {
                        vec![]
                    };
                    choose(&s, *player, picks)
                }
                Some(_) => keep_all(&s),
                None if !s.stack.is_empty() => resolve_top(&s),
                None => break,
            };
        }
        settle(&s)
    };
    let s = run(true);
    assert!(s.find_on_battlefield(P0, &SHIVAN_WUMPUS).is_none());
    assert_eq!(
        s.object(s.player(P0).library[0]).unwrap().card.name,
        "Shivan Wumpus"
    );
    let s = run(false);
    assert!(s.find_on_battlefield(P0, &SHIVAN_WUMPUS).is_some());
}
