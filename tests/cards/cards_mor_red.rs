//! Behaviour tests for the red Morningtide (MOR) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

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

/// Passes priority until a decision is pending or the stack is empty.
fn to_decision(s: &GameState) -> GameState {
    let mut s = s.clone();
    while s.pending.is_none() && !s.stack.is_empty() {
        let Some(p) = s.priority else { break };
        s = act(&s, GameAction::pass(p));
    }
    s
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

/// Runs P0's upkeep (the turn before is P1's end step) with `top` on P0's
/// library, answering the kinship trigger's two "may"s. Returns the state
/// and whether the reveal was offered.
fn kin_upkeep(
    kin: &OracleId,
    top: &OracleId,
    extra: &[OracleId],
    reveal: bool,
) -> (GameState, bool) {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, std::slice::from_ref(kin))
        .battlefield(P0, extra)
        .library(P0, &[top.clone(), FOREST, ISLAND])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .hand(P1, &[GRIZZLY_BEARS])
        .build();
    let mut s = advance_until(&s, |s| {
        s.turn.active_player == P0 && (!s.stack.is_empty() || s.pending.is_some())
    });
    let mut answered = 0;
    let mut asked_reveal = false;
    for _ in 0..8 {
        if matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Optional { .. },
                ..
            })
        ) {
            let yes = if answered == 0 {
                true
            } else {
                asked_reveal = true;
                reveal
            };
            answered += 1;
            s = option(&s, P0, usize::from(yes));
        } else if !s.stack.is_empty() {
            s = act(&s, GameAction::pass(s.priority.unwrap()));
        } else {
            break;
        }
    }
    (s, asked_reveal)
}

/// Boldwyr Heavyweights: trample; each opponent may search for a creature and
/// put it onto the battlefield.
#[test]
fn boldwyr_heavyweights_lets_the_opponent_fetch_a_creature() {
    for (take, onto) in [(true, true), (false, false)] {
        let s = Scenario::new()
            .hand(P0, &[BOLDWYR_HEAVYWEIGHTS])
            .library(P1, &[GRIZZLY_BEARS, FOREST])
            .mana(P0, ManaType::Red, 4)
            .build();
        let s = cast(&s, P0, &BOLDWYR_HEAVYWEIGHTS, vec![], Payment::from_pool());
        let h = bf(&settle(&s), P0, &BOLDWYR_HEAVYWEIGHTS);
        let s = to_decision(&s);
        let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
            // "May search": yes or no.
            let s = option(&s, P1, usize::from(take));
            if s.pending.is_some() {
                let bears = *s
                    .player(P1)
                    .library
                    .iter()
                    .find(|id| s.object(**id).unwrap().card.name == "Grizzly Bears")
                    .unwrap();
                choose(&s, P1, vec![bears])
            } else {
                s
            }
        } else {
            s
        };
        let s = settle(&s);
        assert_eq!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some(), onto);
        assert!(s.has_keyword(h, Keyword::Trample));
        assert_eq!((s.power(h), s.toughness(h)), (Some(8), Some(8)));
    }
}

/// Boldwyr Intimidator: Cowards can't block Warriors; {R} makes a creature a
/// Coward until end of turn.
#[test]
fn boldwyr_intimidator_makes_cowards_that_cant_block_warriors() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .battlefield(P0, &[BOLDWYR_INTIMIDATOR, MUDBUTTON_CLANGER])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let i = bf(&s, P0, &BOLDWYR_INTIMIDATOR);
    let clanger = bf(&s, P0, &MUDBUTTON_CLANGER);
    let giant = bf(&s, P1, &HILL_GIANT);
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    let ab = ability_index(&s, i, "becomes a Coward");
    let s = settle(
        &activate(
            &s,
            P0,
            i,
            ab,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.characteristics(giant).unwrap().has_subtype("Coward"));
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    let s = attack(&s, P0, &[clanger], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareBlockers);
    assert!(
        try_declare_blocks(&s, P1, &[(giant, clanger)]).is_err(),
        "a Coward can't block a Warrior"
    );
    assert!(try_declare_blocks(&s, P1, &[(bear, clanger)]).is_ok());
}

/// Boldwyr Intimidator: {2}{R} makes a creature a Warrior (its other creature
/// types are replaced).
#[test]
fn boldwyr_intimidator_makes_warriors() {
    let s = Scenario::new()
        .battlefield(P0, &[BOLDWYR_INTIMIDATOR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let i = bf(&s, P0, &BOLDWYR_INTIMIDATOR);
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    let ab = ability_index(&s, i, "becomes a Warrior");
    let s = settle(
        &activate(
            &s,
            P0,
            i,
            ab,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let c = s.characteristics(bear).unwrap();
    assert!(c.has_subtype("Warrior") && !c.has_subtype("Bear"));
}

/// Borderland Behemoth: trample; +4/+4 for each other Giant you control.
#[test]
fn borderland_behemoth_grows_with_other_giants() {
    let s = Scenario::new()
        .battlefield(P0, &[BORDERLAND_BEHEMOTH, HILL_GIANT])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let b = bf(&s, P0, &BORDERLAND_BEHEMOTH);
    assert!(s.has_keyword(b, Keyword::Trample));
    assert_eq!(
        (s.power(b), s.toughness(b)),
        (Some(8), Some(8)),
        "only your Giants"
    );
}

/// Countryside Crusher: reveal the top card each upkeep; lands go to the
/// graveyard and repeat; each land card put into your graveyard gives a counter.
#[test]
fn countryside_crusher_digs_through_lands() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[COUNTRYSIDE_CRUSHER])
        .library(P0, &[FOREST, ISLAND, GRIZZLY_BEARS, FOREST])
        .unknown_library(P0, 4)
        .unknown_library(P1, 5)
        .build();
    let c = bf(&s, P0, &COUNTRYSIDE_CRUSHER);
    let mut s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    for _ in 0..12 {
        if s.pending.is_some() {
            break;
        }
        if s.stack.is_empty() {
            break;
        }
        s = resolve_top(&s);
    }
    assert!(
        s.find_in_graveyard(P0, &FOREST).is_some() && s.find_in_graveyard(P0, &ISLAND).is_some()
    );
    assert_eq!(
        counters(&s, c),
        2,
        "a counter for each land put into the graveyard"
    );
    let top = s.player(P0).library[0];
    // The draw step takes the Bears, which stopped the process.
    assert_eq!(s.object(top).unwrap().card.name, "Grizzly Bears");
}

/// Hostile Realm: enchanted land has "{T}: Target creature can't block this turn."
#[test]
fn hostile_realm_stops_a_creature_blocking() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .battlefield(P0, &[MOUNTAIN, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[HOSTILE_REALM])
        .mana(P0, ManaType::Red, 3)
        .build();
    let land = bf(&s, P0, &MOUNTAIN);
    let giant = bf(&s, P1, &HILL_GIANT);
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &HOSTILE_REALM,
        vec![Target::Object(land)],
        Payment::from_pool(),
    ));
    let i = ability_index(&s, land, "can't block");
    let s = settle(
        &activate(
            &s,
            P0,
            land,
            i,
            vec![Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    let s = attack(&s, P0, &[bear], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareBlockers);
    assert!(try_declare_blocks(&s, P1, &[(giant, bear)]).is_err());
}

/// Lunk Errant: attacking alone it gets +1/+1 and trample; attacking with
/// another creature it doesn't.
#[test]
fn lunk_errant_needs_to_attack_alone() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LUNK_ERRANT, GRIZZLY_BEARS])
        .build();
    let l = bf(&s, P0, &LUNK_ERRANT);
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let alone = attack(&s, P0, &[l], P1);
    let alone = settle(&alone);
    assert_eq!((alone.power(l), alone.toughness(l)), (Some(5), Some(5)));
    assert!(alone.has_keyword(l, Keyword::Trample));
    let together = attack(&s, P0, &[l, bear], P1);
    let together = settle(&together);
    assert_eq!(together.power(l), Some(4));
    assert!(!together.has_keyword(l, Keyword::Trample));
}

/// Mudbutton Clanger: kinship: +1/+1 until end of turn when the top card
/// shares a creature type and you reveal it.
#[test]
fn mudbutton_clanger_kinship_pumps() {
    let (s, asked) = kin_upkeep(&MUDBUTTON_CLANGER, &WEIRDING_SHAMAN, &[], true);
    assert!(asked);
    let c = bf(&s, P0, &MUDBUTTON_CLANGER);
    assert_eq!((s.power(c), s.toughness(c)), (Some(2), Some(2)));
    let (s, asked) = kin_upkeep(&MUDBUTTON_CLANGER, &WEIRDING_SHAMAN, &[], false);
    assert!(asked);
    assert_eq!(s.power(bf(&s, P0, &MUDBUTTON_CLANGER)), Some(1));
    let (s, asked) = kin_upkeep(&MUDBUTTON_CLANGER, &GRIZZLY_BEARS, &[], true);
    assert!(!asked && s.power(bf(&s, P0, &MUDBUTTON_CLANGER)) == Some(1));
}

/// Pyroclast Consul: kinship: 2 damage to each creature (itself included).
#[test]
fn pyroclast_consul_kinship_sweeps() {
    let (s, asked) = kin_upkeep(
        &PYROCLAST_CONSUL,
        &RAGE_FORGER,
        &[GRIZZLY_BEARS, CURSECATCHER],
        true,
    );
    assert!(asked);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &CURSECATCHER).is_some());
    let c = bf(&s, P0, &PYROCLAST_CONSUL);
    assert_eq!(s.object(c).unwrap().damage, 2, "it hurts itself too");
}

/// Sensation Gorger: kinship: each player discards their hand, then draws four.
#[test]
fn sensation_gorger_kinship_wheels_both_hands() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[SENSATION_GORGER])
        .library(P0, &[WEIRDING_SHAMAN, FOREST])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .unknown_hand(P0, 2)
        .unknown_hand(P1, 3)
        .build();
    let mut s = advance_until(&s, |s| {
        s.turn.active_player == P0 && (!s.stack.is_empty() || s.pending.is_some())
    });
    let mut answered = 0;
    for _ in 0..8 {
        if matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Optional { .. },
                ..
            })
        ) {
            answered += 1;
            s = option(&s, P0, 1);
        } else if !s.stack.is_empty() {
            s = act(&s, GameAction::pass(s.priority.unwrap()));
        } else {
            break;
        }
    }
    assert_eq!(answered, 2);
    // P0 holds four (their draw step comes after upkeep); P1 four.
    assert_eq!(s.player(P1).hand.len(), 4);
    assert!(s.player(P0).hand.len() >= 4);
}

/// Rage Forger: enters with a +1/+1 counter on each other Shaman you
/// control; a creature of yours with a +1/+1 counter attacking may deal 1
/// damage to target player or planeswalker.
#[test]
fn rage_forger_counters_shamans_and_pings_for_attackers() {
    let s = Scenario::new()
        .battlefield(P0, &[SUNFLARE_SHAMAN, GRIZZLY_BEARS])
        .hand(P0, &[RAGE_FORGER])
        .mana(P0, ManaType::Red, 3)
        .build();
    let shaman = bf(&s, P0, &SUNFLARE_SHAMAN);
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(&s, P0, &RAGE_FORGER, vec![], Payment::from_pool()));
    assert_eq!(counters(&s, shaman), 1);
    assert_eq!(counters(&s, bear), 0);
    assert_eq!(
        counters(&s, bf(&s, P0, &RAGE_FORGER)),
        0,
        "other Shamans only"
    );
}

#[test]
fn rage_forger_attack_trigger_needs_a_counter() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RAGE_FORGER, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .build();
    let forger = bf(&s, P0, &RAGE_FORGER);
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let plain = attack(&s, P0, &[forger], P1);
    assert!(plain.stack.is_empty(), "no counter: no trigger");
    let s = attack(&s, P0, &[bear], P1);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = to_decision(&s);
    let s = settle(&option(&s, P0, 1));
    assert_eq!(s.player(P1).life, 19);
}

/// Roar of the Crowd: damage equal to the permanents you control of the
/// chosen type (kindred permanents count).
#[test]
fn roar_of_the_crowd_counts_permanents_of_the_chosen_type() {
    let s = Scenario::new()
        .battlefield(P0, &[MUDBUTTON_CLANGER, WEIRDING_SHAMAN, GRIZZLY_BEARS])
        .battlefield(P1, &[WEIRDING_SHAMAN])
        .hand(P0, &[ROAR_OF_THE_CROWD])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = to_decision(&cast(
        &s,
        P0,
        &ROAR_OF_THE_CROWD,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Goblin");
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 18, "two of your Goblins");
}

/// Seething Pathblazer: sacrifice an Elemental: +2/+0 and first strike.
#[test]
fn seething_pathblazer_sacrifices_an_elemental() {
    let s = Scenario::new()
        .battlefield(P0, &[SEETHING_PATHBLAZER, STINGMOGGIE, GRIZZLY_BEARS])
        .build();
    let p = bf(&s, P0, &SEETHING_PATHBLAZER);
    let sting = bf(&s, P0, &STINGMOGGIE);
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, p, "Sacrifice an Elemental");
    let pay = |o| Payment {
        additional: vec![AdditionalCost::Sacrifice(o)],
        ..Payment::default()
    };
    assert!(
        activate(&s, P0, p, i, vec![], pay(bear)).is_err(),
        "a Bear isn't an Elemental"
    );
    let s = settle(&activate(&s, P0, p, i, vec![], pay(sting)).unwrap());
    assert_eq!(s.power(p), Some(4));
    assert!(s.has_keyword(p, Keyword::FirstStrike));
    assert!(s.find_in_graveyard(P0, &STINGMOGGIE).is_some());
}

/// Shard Volley: sacrifice a land as an additional cost: 3 damage to any target.
#[test]
fn shard_volley_sacrifices_a_land_for_three_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .hand(P0, &[SHARD_VOLLEY])
        .mana(P0, ManaType::Red, 1)
        .build();
    let forest = bf(&s, P0, &FOREST);
    let no_land = Scenario::new()
        .hand(P0, &[SHARD_VOLLEY])
        .mana(P0, ManaType::Red, 1)
        .build();
    assert!(
        try_cast(
            &no_land,
            P0,
            &SHARD_VOLLEY,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "no land to sacrifice"
    );
    let s = settle(
        &apply(
            &s,
            GameAction::cast(P0, s.find_in_hand(P0, &SHARD_VOLLEY).unwrap())
                .targets(vec![Target::Player(P1)])
                .payment(Payment {
                    additional: vec![AdditionalCost::Sacrifice(forest)],
                    ..Payment::from_pool()
                })
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// Shared Animosity: an attacking creature gets +1/+0 for each other
/// attacking creature sharing a creature type with it.
#[test]
fn shared_animosity_counts_attackers_sharing_a_type() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                SHARED_ANIMOSITY,
                MUDBUTTON_CLANGER,
                WEIRDING_SHAMAN,
                GRIZZLY_BEARS,
            ],
        )
        .build();
    let clanger = bf(&s, P0, &MUDBUTTON_CLANGER);
    let shaman = bf(&s, P0, &WEIRDING_SHAMAN);
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&attack(&s, P0, &[clanger, shaman, bear], P1));
    assert_eq!(s.power(clanger), Some(2), "shares Goblin with the Shaman");
    assert_eq!(s.power(shaman), Some(3), "shares Goblin with the Clanger");
    assert_eq!(s.power(bear), Some(2), "shares nothing");
}

/// Spitebellows: when it leaves the battlefield, 6 damage to target creature;
/// evoke {1}{R}{R}.
#[test]
fn spitebellows_evoked_deals_six() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SPITEBELLOWS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = cast(
        &s,
        P0,
        &SPITEBELLOWS,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Evoke),
            ..Payment::from_pool()
        },
    );
    let s = to_decision(&resolve_top(&s));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(giant)])
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P0, &SPITEBELLOWS).is_some());
}

/// Stingmoggie: enters with two +1/+1 counters; {3}{R}, remove one: destroy
/// target artifact or land.
#[test]
fn stingmoggie_trades_counters_for_artifacts_and_lands() {
    let s = Scenario::new()
        .hand(P0, &[STINGMOGGIE])
        .battlefield(P1, &[FOREST, SOL_RING, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 8)
        .build();
    let forest = bf(&s, P1, &FOREST);
    let ring = bf(&s, P1, &SOL_RING);
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&cast(&s, P0, &STINGMOGGIE, vec![], Payment::from_pool()));
    let st = bf(&s, P0, &STINGMOGGIE);
    assert_eq!((s.power(st), s.toughness(st)), (Some(2), Some(2)));
    let i = ability_index(&s, st, "Destroy target artifact or land");
    assert!(
        activate(
            &s,
            P0,
            st,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            st,
            i,
            vec![Target::Object(forest)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    let s = Scenario::new().mana(P0, ManaType::Red, 4).add_to(&s);
    let s = settle(
        &activate(
            &s,
            P0,
            st,
            i,
            vec![Target::Object(ring)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
    assert!(
        s.find_in_graveyard(P0, &STINGMOGGIE).is_some(),
        "no counters: a 0/0"
    );
}

/// Stomping Slabs: reveal the top seven and bottom them; 7 damage if a card
/// named Stomping Slabs was among them, otherwise none.
#[test]
fn stomping_slabs_hits_only_if_it_reveals_a_copy() {
    for (with_copy, life) in [(true, 13), (false, 20)] {
        let mut top = vec![FOREST, FOREST, FOREST, FOREST, FOREST, FOREST];
        top.insert(3, if with_copy { STOMPING_SLABS } else { ISLAND });
        let s = Scenario::new()
            .hand(P0, &[STOMPING_SLABS])
            .library(P0, &top)
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Red, 3)
            .build();
        let mut s = cast(
            &s,
            P0,
            &STOMPING_SLABS,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        for _ in 0..6 {
            if let Some(Decision::EffectChoice {
                choice: EffectChoice::OrderCards { cards, .. },
                player,
                ..
            }) = s.pending.clone()
            {
                s = choose(&s, player, cards);
            } else if !s.stack.is_empty() {
                s = resolve_top(&s);
            } else {
                break;
            }
        }
        assert_eq!(s.player(P1).life, life, "copy: {with_copy}");
        assert_eq!(s.player(P0).library.len(), 12, "nothing was lost");
    }
}

/// Sunflare Shaman: {1}{R}, {T}: X damage to any target and X damage to
/// itself, X the Elemental cards in your graveyard.
#[test]
fn sunflare_shaman_hurts_itself_too() {
    let s = Scenario::new()
        .battlefield(P0, &[SUNFLARE_SHAMAN])
        .graveyard(P0, &[STINGMOGGIE, SPITEBELLOWS, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let sh = bf(&s, P0, &SUNFLARE_SHAMAN);
    let i = ability_index(&s, sh, "deals X damage");
    let s = settle(
        &activate(
            &s,
            P0,
            sh,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18, "two Elementals in the graveyard");
    assert!(
        s.find_in_graveyard(P0, &SUNFLARE_SHAMAN).is_some(),
        "2 damage kills a 2/1"
    );
}

/// Vengeful Firebrand: haste as long as a Warrior card is in your graveyard;
/// {R}: +1/+0.
#[test]
fn vengeful_firebrand_has_haste_with_a_warrior_in_the_graveyard() {
    for (warrior, haste) in [(true, true), (false, false)] {
        let yard: Vec<OracleId> = if warrior {
            vec![MUDBUTTON_CLANGER]
        } else {
            vec![GRIZZLY_BEARS]
        };
        let s = Scenario::new()
            .battlefield(P0, &[VENGEFUL_FIREBRAND])
            .graveyard(P0, &yard)
            .mana(P0, ManaType::Red, 1)
            .build();
        let f = bf(&s, P0, &VENGEFUL_FIREBRAND);
        assert_eq!(s.has_keyword(f, Keyword::Haste), haste);
        let i = ability_index(&s, f, "+1/+0");
        let s = settle(&activate(&s, P0, f, i, vec![], Payment::from_pool()).unwrap());
        assert_eq!(s.power(f), Some(6));
    }
}

/// War-Spike Changeling: changeling; {R}: first strike until end of turn.
#[test]
fn war_spike_changeling_gains_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[WAR_SPIKE_CHANGELING])
        .mana(P0, ManaType::Red, 1)
        .build();
    let w = bf(&s, P0, &WAR_SPIKE_CHANGELING);
    assert!(s.characteristics(w).unwrap().has_subtype("Goblin"));
    let i = ability_index(&s, w, "first strike");
    let s = settle(&activate(&s, P0, w, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(w, Keyword::FirstStrike));
}

/// Countryside Crusher: the land is put into the graveyard, not milled, so a
/// mill replacement (Bruvac the Grandiloquent) doesn't double it.
#[test]
fn countryside_crusher_puts_lands_into_the_graveyard_without_milling() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[COUNTRYSIDE_CRUSHER])
        .battlefield(P1, &[BRUVAC_THE_GRANDILOQUENT])
        .library(P0, &[FOREST, GRIZZLY_BEARS, HILL_GIANT])
        .unknown_library(P0, 4)
        .unknown_library(P1, 5)
        .build();
    let mut s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    for _ in 0..12 {
        if s.pending.is_some() || s.stack.is_empty() {
            break;
        }
        s = resolve_top(&s);
    }
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(
        s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none(),
        "not doubled by Bruvac"
    );
}

/// Rivals' Duel: two creatures sharing no creature type fight (they may
/// have the same controller); two sharing one can't be chosen.
#[test]
fn rivals_duel_needs_creatures_sharing_no_type() {
    let s = Scenario::new()
        .hand(P0, &[RIVALS_DUEL])
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL, FIRE_JUGGLER])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let juggler = s.find_on_battlefield(P0, &FIRE_JUGGLER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RIVALS_DUEL,
        vec![Target::Object(bears), Target::Object(juggler)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P0, &FIRE_JUGGLER).is_none());
    let s = Scenario::new()
        .hand(P0, &[RIVALS_DUEL])
        .battlefield(P0, &[FIRE_JUGGLER, LIGHTNING_CRAFTER])
        .mana(P0, ManaType::Red, 4)
        .build();
    let juggler = s.find_on_battlefield(P0, &FIRE_JUGGLER).unwrap();
    let crafter = s.find_on_battlefield(P0, &LIGHTNING_CRAFTER).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &RIVALS_DUEL,
            vec![Target::Object(juggler), Target::Object(crafter)],
            Payment::from_pool(),
        )
        .is_err()
    );
}

/// Answers a clash: both players keep their revealed card on top (APNAP).
fn keep_tops(s: &GameState) -> GameState {
    option(&option(s, P0, 0), P1, 0)
}

/// Brighthearth Banneret: Elemental and Warrior spells cost {1} less (a
/// spell that's both, {1} less only); reinforce 1.
#[test]
fn brighthearth_banneret_discounts_and_reinforces() {
    let s = Scenario::new()
        .battlefield(P0, &[BRIGHTHEARTH_BANNERET])
        .hand(P0, &[NOVA_CHASER])
        .mana(P0, ManaType::Red, 3)
        .build();
    // Nova Chaser, an Elemental Warrior ({3}{R}), costs {2}{R}.
    let s = cast(&s, P0, &NOVA_CHASER, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = Scenario::new()
        .hand(P0, &[BRIGHTHEARTH_BANNERET])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let card = s.find_in_hand(P0, &BRIGHTHEARTH_BANNERET).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, card, "Reinforce");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            card,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bears), Some(3));
}

/// Fire Juggler: becoming blocked, a won clash deals 4 damage to each
/// creature blocking it.
#[test]
fn fire_juggler_burns_its_blockers_on_a_won_clash() {
    let s = Scenario::new()
        .battlefield(P0, &[FIRE_JUGGLER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[SERRA_ANGEL])
        .library(P1, &[FOREST])
        .build();
    let juggler = s.find_on_battlefield(P0, &FIRE_JUGGLER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[juggler], P1);
    let s = to_declare_blockers(&s);
    let s = block(&s, P1, bears, juggler);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = keep_tops(&resolve_top(&s));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Lightning Crafter: champions a Goblin or Shaman; {T}: 3 damage.
#[test]
fn lightning_crafter_champions_and_pings() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_CRAFTER])
        .battlefield(P0, &[FIRE_JUGGLER])
        .library(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .library(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .mana(P0, ManaType::Red, 4)
        .build();
    let juggler = s.find_on_battlefield(P0, &FIRE_JUGGLER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_CRAFTER,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&resolve_top(&s), P0, vec![juggler]);
    assert!(s.find_on_battlefield(P0, &FIRE_JUGGLER).is_none());
    let crafter = s.find_on_battlefield(P0, &LIGHTNING_CRAFTER).unwrap();
    let i = ability_index(&s, crafter, "3 damage");
    let s = advance_until(&s, |s| s.turn.number == 3 && s.priority.is_some());
    let s = resolve_top(
        &activate(
            &s,
            P0,
            crafter,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
}

/// Release the Ants: 1 damage; a won clash returns it to its owner's hand.
#[test]
fn release_the_ants_returns_on_a_won_clash() {
    let s = Scenario::new()
        .hand(P0, &[RELEASE_THE_ANTS])
        .library(P0, &[SERRA_ANGEL])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = keep_tops(&resolve_top(&cast(
        &s,
        P0,
        &RELEASE_THE_ANTS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P1).life, 19);
    assert!(s.find_in_hand(P0, &RELEASE_THE_ANTS).is_some());
}

/// Titan's Revenge: X damage; a won clash returns it to its owner's hand.
#[test]
fn titans_revenge_returns_on_a_won_clash() {
    let s = Scenario::new()
        .hand(P0, &[TITANS_REVENGE])
        .library(P0, &[SERRA_ANGEL])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = keep_tops(&resolve_top(&cast_x(
        &s,
        P0,
        &TITANS_REVENGE,
        vec![Target::Player(P1)],
        3,
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_hand(P0, &TITANS_REVENGE).is_some());
}

/// Countryside Crusher: a land token isn't a card (rule 108.2b).
#[test]
fn countryside_crusher_ignores_tokens() {
    let token = CardDefinition::creature_token("Test Spirit", &[], &["Spirit"], 1, 1)
        .also_type(CardType::Land);
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[COUNTRYSIDE_CRUSHER])
        .permanent(P0, token)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let token = s.permanents().find(|o| o.card.is_token).unwrap().id;
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(token)],
        Payment::from_pool(),
    ));
    assert!(s.object(token).is_none(), "it died");
    assert!(s.stack.is_empty() && s.pending.is_none());
}
