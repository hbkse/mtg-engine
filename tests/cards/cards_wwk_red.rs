//! Behaviour tests for the red Worldwake (WWK) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Rumbling Aftershocks: casting Gnarlid Pack kicked three times deals 3;
/// the trigger resolves before the spell (ruling) and triggers once.
#[test]
fn rumbling_aftershocks_deals_the_times_kicked() {
    let s = Scenario::new()
        .battlefield(P0, &[RUMBLING_AFTERSHOCKS])
        .hand(P0, &[GNARLID_PACK])
        .mana(P0, ManaType::Green, 8)
        .build();
    let mut p = Payment::from_pool();
    p.additional = vec![AdditionalCost::Kicker { times: 3 }];
    let s = cast(&s, P0, &GNARLID_PACK, vec![], p);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P1).life, 17);
    let s = resolve_top(&s);
    let pack = s.find_on_battlefield(P0, &GNARLID_PACK).unwrap();
    assert_eq!(s.power(pack), Some(5));
}

/// Rumbling Aftershocks: an unkicked spell doesn't trigger it.
#[test]
fn rumbling_aftershocks_ignores_unkicked_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[RUMBLING_AFTERSHOCKS])
        .hand(P0, &[GNARLID_PACK])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &GNARLID_PACK, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

/// Comet Storm: X = 1, kicked twice: 1 damage to the opponent and to two
/// creatures; unkicked, one target only.
#[test]
fn comet_storm_one_more_target_per_kick() {
    let s = Scenario::new()
        .hand(P0, &[COMET_STORM])
        .battlefield(P1, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .mana(P0, ManaType::Red, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let card = s.find_in_hand(P0, &COMET_STORM).unwrap();
    let cast = |targets: Vec<Target>, times: u32| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(targets)
                .x(1)
                .payment(Payment {
                    additional: vec![AdditionalCost::Kicker { times }],
                    ..Payment::from_pool()
                })
                .build(),
            &ApplyFlags::NONE,
        )
    };
    let all = vec![
        Target::Player(P1),
        Target::Object(bears),
        Target::Object(elves),
    ];
    assert!(cast(all.clone(), 1).is_err());
    let s2 = resolve_top(&cast(all, 2).unwrap());
    assert_eq!(s2.player(P1).life, 19);
    assert!(s2.find_on_battlefield(P1, &LLANOWAR_ELVES).is_none());
    assert_eq!(s2.object(bears).unwrap().damage, 1);
}

// ----- Searing Blaze to Tuktuk Scrapper -----

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

/// Searing Blaze: 1 and 1, or 3 and 3 after a land entered under your control;
/// the creature must be controlled by the targeted player.
#[test]
fn searing_blaze_scales_with_landfall() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[LLANOWAR_ELVES])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[SEARING_BLAZE, FOREST])
            .mana(P0, ManaType::Red, 2)
            .build()
    };
    let s = setup();
    let giant = bf(&s, P1, &HILL_GIANT);
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    assert!(
        try_cast(
            &s,
            P0,
            &SEARING_BLAZE,
            vec![Target::Player(P1), Target::Object(elves)],
            Payment::from_pool()
        )
        .is_err(),
        "the creature must be that player's"
    );
    let small = resolve_top(&cast(
        &s,
        P0,
        &SEARING_BLAZE,
        vec![Target::Player(P1), Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(small.player(P1).life, 19);
    assert_eq!(small.object(giant).unwrap().damage, 1);
    let s = play_land(&s, P0, &FOREST);
    let big = resolve_top(&cast(
        &s,
        P0,
        &SEARING_BLAZE,
        vec![Target::Player(P1), Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(big.player(P1).life, 17);
    assert!(big.find_in_graveyard(P1, &HILL_GIANT).is_some(), "3 damage");
}

/// Skitter of Lizards: haste and a +1/+1 counter for each kick.
#[test]
fn skitter_of_lizards_grows_per_kick() {
    let s = Scenario::new()
        .hand(P0, &[SKITTER_OF_LIZARDS])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SKITTER_OF_LIZARDS,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Kicker { times: 2 }],
            ..Payment::from_pool()
        },
    ));
    let id = bf(&s, P0, &SKITTER_OF_LIZARDS);
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(3)));
    assert!(s.has_keyword(id, Keyword::Haste));
}

/// Slavering Nulls: combat damage to a player with a Swamp lets you make them
/// discard (optional).
#[test]
fn slavering_nulls_needs_a_swamp() {
    let setup = |swamp: bool| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[SLAVERING_NULLS])
            .hand(P1, &[SHOCK, GRIZZLY_BEARS])
            .library(P0, &[FOREST; 4])
            .library(P1, &[FOREST; 4]);
        if swamp {
            sc = sc.battlefield(P0, &[SWAMP]);
        }
        sc.build()
    };
    let go = |s: GameState| {
        let nulls = bf(&s, P0, &SLAVERING_NULLS);
        let s = to_declare_attackers(&s);
        let s = attack(&s, P0, &[nulls], P1);
        advance_until(&s, |s| s.player(P1).life < 20)
    };
    let s = go(setup(true));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let hand = s.player(P1).hand.clone();
    let s = choose(&s, P1, hand[..1].to_vec());
    assert_eq!(s.player(P1).hand.len(), 1);
    let s = go(setup(false));
    assert!(s.stack.is_empty(), "no Swamp: no trigger");
}

/// Stone Idol Trap: costs {1} less for each attacking creature; a 6/12 trampling
/// Construct exiled at the beginning of your next end step.
#[test]
fn stone_idol_trap_makes_a_temporary_construct() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .hand(P0, &[STONE_IDOL_TRAP])
        .library(P0, &[FOREST; 6])
        .library(P1, &[FOREST; 6])
        .battlefield(P0, &[MOUNTAIN, FOREST, FOREST, FOREST])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &[giant, bears], P0);
    let s = act(&s, GameAction::pass(P1));
    let lands: Vec<(ObjectId, ManaType)> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.is_land())
        .map(|o| {
            let m = if o.card.name == "Mountain" {
                ManaType::Red
            } else {
                ManaType::Green
            };
            (o.id, m)
        })
        .collect();
    let mut s = s;
    for (l, m) in lands {
        s = activate_for_mana(&s, P0, l, 0, Payment::default(), m).unwrap();
    }
    let s = resolve_top(&cast(
        &s,
        P0,
        &STONE_IDOL_TRAP,
        vec![],
        Payment::from_pool(),
    ));
    let token = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Construct Token")
        .map(|o| o.id)
        .unwrap();
    assert_eq!((s.power(token), s.toughness(token)), (Some(6), Some(12)));
    assert!(s.has_keyword(token, Keyword::Trample));
    // It stays through the opponent's end step and goes at mine.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::End);
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert!(
        s.permanents()
            .all(|o| !(o.controller == P0 && o.card.name == "Construct Token"))
    );
}

/// Tuktuk Scrapper: when it or another Ally enters, you may destroy target
/// artifact and, if it died, deal damage to its controller equal to your Allies.
#[test]
fn tuktuk_scrapper_destroys_artifacts() {
    for (answer, gone) in [(1, true), (0, false)] {
        let s = Scenario::new()
            .battlefield(P1, &[SOL_RING])
            .hand(P0, &[TUKTUK_SCRAPPER])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build();
        let ring = bf(&s, P1, &SOL_RING);
        let s = resolve_top(&cast(
            &s,
            P0,
            &TUKTUK_SCRAPPER,
            vec![],
            Payment::from_pool(),
        ));
        let s = choose_targets(&s, P0, vec![Target::Object(ring)]);
        let s = resolve_top(&s);
        let s = option(&s, P0, answer);
        assert_eq!(s.find_in_graveyard(P1, &SOL_RING).is_some(), gone);
        assert_eq!(s.player(P1).life, if gone { 19 } else { 20 }, "one Ally");
    }
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Answers every pending "you may" with `yes`, resolving what's on the stack.
fn all(s: &GameState, yes: bool) -> GameState {
    let mut t = settle(s);
    for _ in 0..8 {
        t = match t.pending.clone() {
            Some(Decision::EffectChoice {
                choice: EffectChoice::Optional { .. },
                player,
                ..
            }) => settle(&option(&t, player, usize::from(yes))),
            _ => break,
        };
    }
    t
}

fn kicked_payment(times: u32) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Kicker { times }],
        ..Payment::from_pool()
    }
}

/// Akoum Battlesinger: haste; whenever it or another Ally you control enters
/// you may give Ally creatures you control +1/+0.
#[test]
fn akoum_battlesinger_pumps_allies() {
    // Itself entering, with Hada Freeblade (an Ally) and Bears (not) around.
    for yes in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[HADA_FREEBLADE, GRIZZLY_BEARS])
            .hand(P0, &[AKOUM_BATTLESINGER])
            .mana(P0, ManaType::Red, 2)
            .build();
        let hada = s.find_on_battlefield(P0, &HADA_FREEBLADE).unwrap();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let t = all(
            &cast(&s, P0, &AKOUM_BATTLESINGER, vec![], Payment::from_pool()),
            yes,
        );
        let b = t.find_on_battlefield(P0, &AKOUM_BATTLESINGER).unwrap();
        assert!(t.has_keyword(b, Keyword::Haste));
        // Hada's own trigger also asked (accepted or declined alike): its
        // counter makes it 1/2; the pump adds +1/+0.
        let (bp, hp) = if yes { (2, 2) } else { (1, 0) };
        assert_eq!(t.power(b), Some(bp));
        assert_eq!(t.power(bears), Some(2));
        assert_eq!(t.power(hada), Some(if yes { hp } else { 0 }));
    }
    // Another Ally entering: two Soldier Ally tokens, so two triggers.
    let s = Scenario::new()
        .battlefield(P0, &[AKOUM_BATTLESINGER, GRIZZLY_BEARS])
        .hand(P0, &[JOIN_THE_RANKS])
        .mana(P0, ManaType::White, 4)
        .build();
    let b = s.find_on_battlefield(P0, &AKOUM_BATTLESINGER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let t = all(
        &cast(&s, P0, &JOIN_THE_RANKS, vec![], Payment::from_pool()),
        true,
    );
    assert_eq!(t.power(b), Some(3));
    assert_eq!(t.power(bears), Some(2));
}

/// Bazaar Trader: target player gains control of target artifact, creature,
/// or land you control, with no duration.
#[test]
fn bazaar_trader_gives_away_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[BAZAAR_TRADER, GRIZZLY_BEARS, MOUNTAIN, PLAINS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let trader = s.find_on_battlefield(P0, &BAZAAR_TRADER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, trader, "gains control");
    // Only my own permanents can be given.
    assert!(
        activate(
            &s,
            P0,
            trader,
            i,
            vec![Target::Player(P1), Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let t = settle(
        &activate(
            &s,
            P0,
            trader,
            i,
            vec![Target::Player(P1), Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(t.object(trader).unwrap().tapped);
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(t.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Bazaar Trader: a land can be given too, and the control stays when the
/// Trader leaves.
#[test]
fn bazaar_trader_control_has_no_duration() {
    let s = Scenario::new()
        .battlefield(P0, &[BAZAAR_TRADER, MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let trader = s.find_on_battlefield(P0, &BAZAAR_TRADER).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let i = ability_index(&s, trader, "gains control");
    let t = settle(
        &activate(
            &s,
            P0,
            trader,
            i,
            vec![Target::Player(P1), Target::Object(mountain)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(t.find_on_battlefield(P1, &MOUNTAIN).is_some());
    let t = settle(&resolve_top(&cast(
        &t,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(trader)],
        Payment::from_pool(),
    )));
    assert!(t.find_on_battlefield(P0, &BAZAAR_TRADER).is_none());
    assert!(t.find_on_battlefield(P1, &MOUNTAIN).is_some());
}

/// Bull Rush: +2/+0.
#[test]
fn bull_rush_pumps_power() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[BULL_RUSH])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let t = resolve_top(&cast(
        &s,
        P0,
        &BULL_RUSH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((t.power(bears), t.toughness(bears)), (Some(4), Some(2)));
}

/// Chain Reaction: X damage to each creature, X the number of creatures on
/// the battlefield as it resolves (including both players').
#[test]
fn chain_reaction_deals_creature_count() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .hand(P0, &[CHAIN_REACTION])
        .mana(P0, ManaType::Red, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let t = resolve_top(&cast(&s, P0, &CHAIN_REACTION, vec![], Payment::from_pool()));
    // Three creatures: 3 damage each.
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(t.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(t.object(angel).unwrap().damage, 3);
    // With only one creature, X = 1.
    let lone = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[CHAIN_REACTION])
        .mana(P0, ManaType::Red, 4)
        .build();
    let angel = lone.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let t = resolve_top(&cast(
        &lone,
        P0,
        &CHAIN_REACTION,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(t.object(angel).unwrap().damage, 1);
}

/// Claws of Valakut: +1/+0 per Mountain you control (not theirs) and first
/// strike.
#[test]
fn claws_of_valakut_counts_your_mountains() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, MOUNTAIN, MOUNTAIN, FOREST])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P0, &[CLAWS_OF_VALAKUT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!s.has_keyword(bears, Keyword::FirstStrike));
    let t = resolve_top(&cast(
        &s,
        P0,
        &CLAWS_OF_VALAKUT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((t.power(bears), t.toughness(bears)), (Some(4), Some(2)));
    assert!(t.has_keyword(bears, Keyword::FirstStrike));
}

/// Cosi's Ravager: landfall; you may deal 1 damage to target player or
/// planeswalker (not a creature).
#[test]
fn cosis_ravager_pings_on_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[COSIS_RAVAGER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MOUNTAIN])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let t = play_land(&s, P0, &MOUNTAIN);
    assert!(
        apply(
            &t,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let t = choose_targets(&t, P0, vec![Target::Player(P1)]);
    let accepted = all(&t, true);
    assert_eq!(accepted.player(P1).life, 19);
    let declined = all(&t, false);
    assert_eq!(declined.player(P1).life, 20);
}

/// Crusher Zendikon: the land is a red 4/2 Beast with trample, still a
/// land; when it dies the card returns to its owner's hand.
#[test]
fn crusher_zendikon_makes_a_beast_land() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[CRUSHER_ZENDIKON, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let t = resolve_top(&cast(
        &s,
        P0,
        &CRUSHER_ZENDIKON,
        vec![Target::Object(mountain)],
        Payment::from_pool(),
    ));
    let c = t.characteristics(mountain).unwrap();
    assert!(c.types.contains(&CardType::Creature) && c.types.contains(&CardType::Land));
    assert!(c.has_subtype("Beast"));
    assert_eq!(c.colors, vec![Color::Red]);
    assert_eq!(
        (t.power(mountain), t.toughness(mountain)),
        (Some(4), Some(2))
    );
    assert!(t.has_keyword(mountain, Keyword::Trample));
    let u = settle(&resolve_top(&cast(
        &t,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(mountain)],
        Payment::from_pool(),
    )));
    assert!(u.find_on_battlefield(P0, &MOUNTAIN).is_none());
    assert!(u.find_in_hand(P0, &MOUNTAIN).is_some());
}

/// Cunning Sparkmage: haste; {T}: 1 damage to any target.
#[test]
fn cunning_sparkmage_pings_at_once() {
    let s = Scenario::new()
        .hand(P0, &[CUNNING_SPARKMAGE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let t = settle(&cast(
        &s,
        P0,
        &CUNNING_SPARKMAGE,
        vec![],
        Payment::from_pool(),
    ));
    let m = t.find_on_battlefield(P0, &CUNNING_SPARKMAGE).unwrap();
    assert!(t.has_keyword(m, Keyword::Haste));
    let i = ability_index(&t, m, "1 damage");
    let u =
        settle(&activate(&t, P0, m, i, vec![Target::Player(P1)], Payment::from_pool()).unwrap());
    assert_eq!(u.player(P1).life, 19);
    // Tapped now: it can't do it again.
    assert!(activate(&u, P0, m, i, vec![Target::Player(P1)], Payment::from_pool()).is_err());
}

/// Deathforge Shaman: damage to a player or planeswalker equal to twice the
/// times it was kicked.
#[test]
fn deathforge_shaman_damages_per_kick() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[DEATHFORGE_SHAMAN])
        .mana(P0, ManaType::Red, 8)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    for (times, dealt) in [(0u32, 0), (1, 2), (3, 6)] {
        let t = cast(&s, P0, &DEATHFORGE_SHAMAN, vec![], kicked_payment(times));
        let t = resolve_top(&t);
        assert!(
            apply(
                &t,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bears)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
        let t = settle(&choose_targets(&t, P0, vec![Target::Player(P1)]));
        assert_eq!(t.player(P1).life, 20 - dealt, "kicked {times}");
    }
}

/// Grotag Thrasher: the targeted creature can't block this turn (only that
/// one).
#[test]
fn grotag_thrasher_stops_one_blocker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GROTAG_THRASHER])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let thrasher = s.find_on_battlefield(P0, &GROTAG_THRASHER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let t = attack(&s, P0, &[thrasher], P1);
    let t = choose_targets(&t, P0, vec![Target::Object(bears)]);
    let t = settle(&t);
    let t = to_declare_blockers(&t);
    assert!(try_declare_blocks(&t, P1, &[(bears, thrasher)]).is_err());
    assert!(try_declare_blocks(&t, P1, &[(giant, thrasher)]).is_ok());
}

/// Kazuul: each creature an opponent attacks you with makes its controller
/// pay {3} or give you a 3/3 red Ogre; not for your own attackers.
#[test]
fn kazuul_taxes_each_attacker() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KAZUUL_TYRANT_OF_THE_CLIFFS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P1, ManaType::Colorless, 3)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let t = attack(&s, P1, &[bears, giant], P0);
    let mut t = settle(&t);
    // One trigger per attacker: pay for the first, decline the second.
    let mut asked = 0;
    for pay_it in [true, false] {
        if matches!(
            t.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::PayCost { .. },
                ..
            })
        ) {
            asked += 1;
            let payment = pay_it.then(Payment::from_pool);
            t = settle(&pay(&t, P1, payment));
        }
    }
    assert_eq!(asked, 2);
    let ogres: Vec<ObjectId> = t.objects_matching(
        &ObjectFilter::creature()
            .subtype("Ogre")
            .you_control()
            .token(true),
        P0,
        None,
    );
    assert_eq!(ogres.len(), 1);
    assert_eq!(
        (t.power(ogres[0]), t.toughness(ogres[0])),
        (Some(3), Some(3))
    );
    assert_eq!(
        t.characteristics(ogres[0]).unwrap().colors,
        vec![Color::Red]
    );
}

/// Kazuul: its controller's own attackers don't trigger it.
#[test]
fn kazuul_ignores_your_own_attackers() {
    let s = Scenario::new()
        .battlefield(P0, &[KAZUUL_TYRANT_OF_THE_CLIFFS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let k = s
        .find_on_battlefield(P0, &KAZUUL_TYRANT_OF_THE_CLIFFS)
        .unwrap();
    let t = hit_unblocked(&s, k);
    assert!(t.pending.is_none());
    assert_eq!(t.player(P1).life, 15);
}

/// Mordant Dragon: flying; {1}{R}: +1/+0; on combat damage to a player, you
/// may deal that much damage to target creature that player controls.
#[test]
fn mordant_dragon_redirects_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[MORDANT_DRAGON, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let dragon = s.find_on_battlefield(P0, &MORDANT_DRAGON).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let t = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    // Serra Angel (flying) would block, so only Hill Giant is left: declare
    // the attack and have nobody block.
    let t = attack(&t, P0, &[dragon], P1);
    let t = advance_until(&t, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let t = try_declare_blocks(&t, P1, &[]).unwrap();
    let t = advance_until(&t, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(t.player(P1).life, 15);
    // Only creatures the damaged player controls are legal.
    assert!(
        apply(
            &t,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(mine)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let t = choose_targets(&t, P0, vec![Target::Object(giant)]);
    let declined = all(&t, false);
    assert!(declined.find_on_battlefield(P1, &HILL_GIANT).is_some());
    let accepted = all(&t, true);
    assert!(accepted.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(accepted.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// Mordant Dragon: {1}{R} gives +1/+0 until end of turn.
#[test]
fn mordant_dragon_firebreathing() {
    let s = Scenario::new()
        .battlefield(P0, &[MORDANT_DRAGON])
        .mana(P0, ManaType::Red, 4)
        .build();
    let d = s.find_on_battlefield(P0, &MORDANT_DRAGON).unwrap();
    let i = ability_index(&s, d, "+1/+0");
    let t = settle(&activate(&s, P0, d, i, vec![], Payment::from_pool()).unwrap());
    let t = settle(&activate(&t, P0, d, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(t.power(d), Some(7));
}

/// Quest for the Goblin Lord: a quest counter per Goblin entering (may);
/// at five, creatures you control get +2/+0.
#[test]
fn quest_for_the_goblin_lord_pumps_at_five() {
    let run = |counters: u32, accept: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[QUEST_FOR_THE_GOBLIN_LORD, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .counters(
                P0,
                &QUEST_FOR_THE_GOBLIN_LORD,
                CounterKind::Named("quest".into()),
                counters,
            )
            .hand(P0, &[BAZAAR_TRADER])
            .mana(P0, ManaType::Red, 2)
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let before = s.power(bears);
        assert_eq!(before, Some(2));
        let t = all(
            &cast(&s, P0, &BAZAAR_TRADER, vec![], Payment::from_pool()),
            accept,
        );
        (t.power(bears), t.power(giant))
    };
    assert_eq!(run(4, true), (Some(4), Some(3)));
    assert_eq!(run(4, false), (Some(2), Some(3)));
    assert_eq!(run(3, true), (Some(2), Some(3)));
}

/// Ricochet Trap: {R} instead if an opponent cast a blue spell this turn;
/// change the target of a spell with a single target.
#[test]
fn ricochet_trap_redirects_a_bolt() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, &[UNSUMMON, LIGHTNING_BOLT])
        .hand(P0, &[RICOCHET_TRAP])
        .mana(P1, ManaType::Blue, 1)
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let alt = Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    };
    // No blue spell yet: the cheap cost isn't available.
    let bolt = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let bolt = act(&bolt, GameAction::pass(P1));
    let bolt_id = spell_at(&bolt, 0);
    assert!(
        try_cast(
            &bolt,
            P0,
            &RICOCHET_TRAP,
            vec![Target::Object(bolt_id)],
            alt.clone()
        )
        .is_err()
    );
    // After an opponent's blue spell it is.
    let blue = resolve_top(&cast(
        &s,
        P1,
        &UNSUMMON,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let t = cast(
        &blue,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let t = act(&t, GameAction::pass(P1));
    let bolt_id = spell_at(&t, 0);
    let t = try_cast(&t, P0, &RICOCHET_TRAP, vec![Target::Object(bolt_id)], alt)
        .expect("an opponent cast a blue spell");
    let t = resolve_top(&t);
    // The new target is chosen on resolution.
    let t = if matches!(
        t.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::NewTargets { .. },
            ..
        })
    ) {
        choose_targets(&t, P0, vec![Target::Player(P1)])
    } else {
        t
    };
    let t = resolve_stack(&t);
    assert_eq!(t.player(P1).life, 17);
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Roiling Terrain: destroy target land, then damage its controller equal to
/// the land cards in their graveyard (the destroyed one counts); an
/// indestructible land still deals the damage.
#[test]
fn roiling_terrain_counts_the_destroyed_land() {
    let s = Scenario::new()
        .battlefield(P1, &[MOUNTAIN])
        .graveyard(P1, &[FOREST, FOREST])
        .hand(P0, &[ROILING_TERRAIN])
        .mana(P0, ManaType::Red, 4)
        .build();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let t = resolve_top(&cast(
        &s,
        P0,
        &ROILING_TERRAIN,
        vec![Target::Object(mountain)],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P1, &MOUNTAIN).is_none());
    assert_eq!(t.player(P1).life, 17);
    assert_eq!(t.player(P0).life, 20);
    // Indestructible: it stays, and only the two already in the graveyard
    // count.
    let safe = Scenario::new()
        .battlefield(P0, &[TERRA_ETERNAL])
        .battlefield(P1, &[MOUNTAIN])
        .graveyard(P1, &[FOREST, FOREST])
        .hand(P0, &[ROILING_TERRAIN])
        .mana(P0, ManaType::Red, 4)
        .build();
    let mountain = safe.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let t = resolve_top(&cast(
        &safe,
        P0,
        &ROILING_TERRAIN,
        vec![Target::Object(mountain)],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P1, &MOUNTAIN).is_some());
    assert_eq!(t.player(P1).life, 18);
}

// ----- Rulings -----------------------------------------------------------------

/// Akoum Battlesinger: "this creature or another Ally": it triggers for
/// itself even when it isn't an Ally as it enters (its creature types lost).
#[test]
fn akoum_battlesinger_triggers_for_itself_without_its_types() {
    use mtg_engine::effect::CharacteristicChanges;
    let typeless = CardDefinition::enchantment(OracleId::new("test-typeless"), "Typeless", "{0}")
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::creature(),
            changes: CharacteristicChanges {
                lose_all_creature_types: true,
                ..Default::default()
            },
        }));
    let s = Scenario::new()
        .permanent(P0, typeless)
        .hand(P0, &[AKOUM_BATTLESINGER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let t = cast(&s, P0, &AKOUM_BATTLESINGER, vec![], Payment::from_pool());
    let t = resolve_top(&t);
    assert!(
        t.pending.is_some() || !t.stack.is_empty(),
        "it triggers for itself"
    );
}

/// Kazuul, Tyrant of the Cliffs (rule 508.5): a creature attacking a
/// planeswalker Kazuul's controller controls makes them the defending
/// player: it triggers, and unless {3} is paid an Ogre is created.
#[test]
fn kazuul_triggers_for_an_attack_on_your_planeswalker() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KAZUUL_TYRANT_OF_THE_CLIFFS, CHANDRA_ABLAZE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let chandra = bf(&s, P0, &CHANDRA_ABLAZE);
    let t = act(
        &s,
        GameAction::declare_attackers(
            P1,
            vec![AttackDeclaration {
                attacker: bears,
                target: AttackTarget::Planeswalker(chandra),
            }],
        )
        .build(),
    );
    let t = resolve_top(&t);
    let t = pay(&t, P1, None);
    let ogres = t
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Ogre Token")
        .count();
    assert_eq!(ogres, 1);
}
