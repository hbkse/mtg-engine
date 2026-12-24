//! Behaviour tests for the blue Guildpact (GPT) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..30 {
        if s.stack.is_empty() && s.pending.is_none() {
            break;
        }
        s = resolve_top(&s);
    }
    s
}

/// Train of Thought: replicate {1}{U} twice draws three cards; its copies
/// have no targets (its reminder has no "new targets").
#[test]
fn train_of_thought_draws_once_per_copy() {
    let s = Scenario::new()
        .hand(P0, &[TRAIN_OF_THOUGHT])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let mut p = Payment::from_pool();
    p.additional = vec![AdditionalCost::Replicate {
        instance: 0,
        times: 2,
    }];
    let s = settle(&cast(&s, P0, &TRAIN_OF_THOUGHT, vec![], p));
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Djinn Illuminatus: Train of Thought has two replicate abilities, its
/// own and one costing its mana cost (ruling); both may be paid.
#[test]
fn djinn_illuminatus_grants_replicate() {
    let s = Scenario::new()
        .battlefield(P0, &[DJINN_ILLUMINATUS])
        .hand(P0, &[TRAIN_OF_THOUGHT])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let train = s.find_in_hand(P0, &TRAIN_OF_THOUGHT).unwrap();
    let info = mtg_engine::queries::cast_info(&s, train, false).unwrap();
    assert_eq!(
        info.replicate,
        vec!["{1}{U}".to_string(), "{1}{U}".to_string()]
    );
    let mut p = Payment::from_pool();
    p.additional = vec![
        AdditionalCost::Replicate {
            instance: 0,
            times: 1,
        },
        AdditionalCost::Replicate {
            instance: 1,
            times: 1,
        },
    ];
    let s = settle(&cast(&s, P0, &TRAIN_OF_THOUGHT, vec![], p));
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Djinn Illuminatus: a spell without printed replicate gets one
/// (Gigadrowse's copies tap the other permanents).
#[test]
fn gigadrowse_taps_a_permanent_per_copy() {
    let s = Scenario::new()
        .hand(P0, &[GIGADROWSE])
        .battlefield(P1, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let islands = s.find_all_on_battlefield(P1, &ISLAND);
    let mut p = Payment::from_pool();
    p.additional = vec![AdditionalCost::Replicate {
        instance: 0,
        times: 1,
    }];
    let mut s = cast(&s, P0, &GIGADROWSE, vec![Target::Object(islands[0])], p);
    for _ in 0..10 {
        if s.stack.is_empty() && s.pending.is_none() {
            break;
        }
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            }) => choose_targets(&s, P0, vec![Target::Object(islands[1])]),
            _ => resolve_top(&s),
        };
    }
    assert!(islands.iter().all(|i| s.object(*i).unwrap().tapped));
}

fn settle_stack(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..30 {
        if s.stack.is_empty() || s.pending.is_some() {
            break;
        }
        s = resolve_top(&s);
    }
    s
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

/// Aetherplasm: "Whenever this creature blocks a creature, you may return
/// this creature to its owner's hand. If you do, you may put a creature card
/// from your hand onto the battlefield blocking that creature."
#[test]
fn aetherplasm_swaps_itself_for_a_bigger_blocker() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AETHERPLASM])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SERRA_ANGEL])
        .build();
    let aether = bf(&s, P0, &AETHERPLASM);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P1, &[giant], P0);
    let s = to_declare_blockers(&s);
    let s = block(&s, P0, aether, giant);
    let s = settle_stack(&s);
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 1);
    let serra = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    let s = settle_stack(&choose(&s, P0, vec![serra]));
    assert!(s.find_in_hand(P0, &AETHERPLASM).is_some());
    let serra = bf(&s, P0, &SERRA_ANGEL);
    assert_eq!(s.object(serra).unwrap().blocking, vec![giant]);
}

/// Aetherplasm ruling: returning it and putting nothing onto the battlefield
/// is allowed; the attacker stays blocked.
#[test]
fn aetherplasm_may_return_itself_and_put_nothing_in() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AETHERPLASM])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let aether = bf(&s, P0, &AETHERPLASM);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P1, &[giant], P0);
    let s = to_declare_blockers(&s);
    let s = block(&s, P0, aether, giant);
    let s = settle_stack(&s);
    let s = option(&s, P0, 1);
    let s = settle_stack(&s);
    assert!(s.find_in_hand(P0, &AETHERPLASM).is_some());
    assert!(s.object(giant).unwrap().blocked);
}

/// Crystal Seer: "When this creature enters, look at the top four cards of
/// your library, then put them back in any order. {4}{U}: Return this
/// creature to its owner's hand."
#[test]
fn crystal_seer_reorders_the_top_four_and_bounces() {
    let s = Scenario::new()
        .hand(P0, &[CRYSTAL_SEER])
        .library(P0, &[PLAINS, SHOCK, GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .mana(P0, ManaType::Blue, 10)
        .build();
    let s = settle_stack(&resolve_top(&cast(
        &s,
        P0,
        &CRYSTAL_SEER,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.pending.is_some(), "the order is asked");
    let top: Vec<ObjectId> = s.player(P0).library[..4].to_vec();
    let reversed: Vec<ObjectId> = top.iter().rev().copied().collect();
    let s = choose(&s, P0, reversed.clone());
    assert_eq!(s.player(P0).library.len(), 5);
    let seer = bf(&s, P0, &CRYSTAL_SEER);
    let i = ability_index(&s, seer, "Return this creature");
    let s = resolve_top(&activate(&s, P0, seer, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &CRYSTAL_SEER).is_some());
}

/// Drowned Rusalka: "{U}, Sacrifice a creature: Discard a card, then draw a
/// card." With an empty hand you just draw (ruling).
#[test]
fn drowned_rusalka_discards_then_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[DROWNED_RUSALKA, GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .library(P0, &[PLAINS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let rusalka = bf(&s, P0, &DROWNED_RUSALKA);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, rusalka, "Discard a card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            rusalka,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bears)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
    assert!(s.find_in_hand(P0, &PLAINS).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[DROWNED_RUSALKA])
        .library(P0, &[PLAINS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let rusalka = bf(&s, P0, &DROWNED_RUSALKA);
    let i = ability_index(&s, rusalka, "Discard a card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            rusalka,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(rusalka)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(
        s.find_in_hand(P0, &PLAINS).is_some(),
        "empty hand: just draw"
    );
}

/// Frazzle: "Counter target nonblue spell." A blue spell isn't a legal target.
#[test]
fn frazzle_counters_a_nonblue_spell_only() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, GRAYSCALED_GHARIAL])
        .hand(P1, &[FRAZZLE])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P1, ManaType::Blue, 4)
        .build();
    let s = cast(&s, P0, &GRAYSCALED_GHARIAL, vec![], Payment::from_pool());
    let gharial = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    assert!(
        try_cast(
            &s,
            P1,
            &FRAZZLE,
            vec![Target::Object(gharial)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[FRAZZLE])
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Blue, 4)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &FRAZZLE,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 20);
}

/// Hatching Plans: "When this enchantment is put into a graveyard from the
/// battlefield, draw three cards."
#[test]
fn hatching_plans_draws_three_when_destroyed() {
    let s = Scenario::new()
        .battlefield(P0, &[HATCHING_PLANS])
        .hand(P1, &[DISENCHANT])
        .library(P0, &[PLAINS, PLAINS, PLAINS, PLAINS])
        .mana(P1, ManaType::White, 2)
        .build();
    let plans = bf(&s, P0, &HATCHING_PLANS);
    let s = act(&s, GameAction::pass(P0));
    let s = settle_stack(&resolve_top(&cast(
        &s,
        P1,
        &DISENCHANT,
        vec![Target::Object(plans)],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Infiltrator's Magemark: "Creatures you control that are enchanted get
/// +1/+1 and can't be blocked except by creatures with defender."
#[test]
fn infiltrators_magemark_makes_enchanted_creatures_hard_to_block() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, DRIFT_OF_PHANTASMS])
        .hand(P0, &[INFILTRATORS_MAGEMARK])
        .mana(P0, ManaType::Blue, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &INFILTRATORS_MAGEMARK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(3));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = to_declare_blockers(&s);
    let blocker = s
        .battlefield
        .iter()
        .copied()
        .find(|id| {
            let o = s.object(*id).unwrap();
            o.controller == P1 && o.card.oracle_id == Some(GRIZZLY_BEARS.clone())
        })
        .unwrap();
    assert!(try_declare_blocks(&s, P1, &[(blocker, bears)]).is_err());
    let wall = bf(&s, P1, &DRIFT_OF_PHANTASMS);
    assert!(try_declare_blocks(&s, P1, &[(wall, bears)]).is_ok());
}

/// Leyline of Singularity: "All nonland permanents are legendary." Two
/// Grizzly Bears fall to the legend rule.
#[test]
fn leyline_of_singularity_makes_nonland_permanents_legendary() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                LEYLINE_OF_SINGULARITY,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                PLAINS,
                PLAINS,
            ],
        )
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(
        s.characteristics(bears)
            .unwrap()
            .supertypes
            .contains(&Supertype::Legendary)
    );
    let plains = bf(&s, P0, &PLAINS);
    assert!(
        !s.characteristics(plains)
            .unwrap()
            .supertypes
            .contains(&Supertype::Legendary)
    );
    let s = act(&s, GameAction::pass(P0));
    let Some(Decision::LegendRule { candidates, .. }) = s.pending.clone() else {
        panic!("expected the legend rule, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 2);
    let s = choose(&s, P0, vec![candidates[0]]);
    assert_eq!(s.find_all_on_battlefield(P0, &GRIZZLY_BEARS).len(), 1);
}

/// Mimeofacture: "Choose target permanent an opponent controls. Search that
/// player's library for a card with the same name and put it onto the
/// battlefield under your control. Then that player shuffles."
#[test]
fn mimeofacture_steals_a_copy_from_the_opponents_library() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MIMEOFACTURE])
        .library(P1, &[PLAINS, GRIZZLY_BEARS, SHOCK])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MIMEOFACTURE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the search, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 1, "only the other Grizzly Bears");
    let s = settle_stack(&choose(&s, P0, candidates));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P1).library.len(), 2);
}

/// Repeal: "Return target nonland permanent with mana value X to its
/// owner's hand. Draw a card." A mismatched mana value or a land is no target.
#[test]
fn repeal_matches_mana_value_x() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL, PLAINS])
        .hand(P0, &[REPEAL])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let serra = bf(&s, P1, &SERRA_ANGEL);
    let plains = bf(&s, P1, &PLAINS);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let cast_with = |s: &GameState, t: ObjectId| {
        let card = s.find_in_hand(P0, &REPEAL).unwrap();
        apply(
            s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(t)])
                .payment(Payment::from_pool())
                .x(2)
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast_with(&s, serra).is_err(), "mana value 5, not 2");
    assert!(cast_with(&s, plains).is_err(), "a land");
    let s = resolve_top(&cast_with(&s, bears).unwrap());
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// P0 casts Lightning Bolt at P1 (they keep priority).
fn bolt_on_stack() -> GameState {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[RUNEBOGGLE])
        .library(P1, &[PLAINS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P1, ManaType::Blue, 3)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let bolt = s.stack[0].source_object();
    cast(
        &s,
        P1,
        &RUNEBOGGLE,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    )
}

/// Runeboggle: "Counter target spell unless its controller pays {1}. Draw a
/// card." Declining the payment counters the Bolt.
#[test]
fn runeboggle_counters_unless_its_controller_pays() {
    let s = bolt_on_stack();
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    let s = settle_stack(&s);
    assert_eq!(s.player(P1).life, 20, "the Bolt was countered");
    assert!(s.find_in_hand(P1, &PLAINS).is_some(), "drew a card");
}

/// Runeboggle ruling: you draw a card even if the player pays {1}.
#[test]
fn runeboggle_still_draws_when_the_controller_pays() {
    let s = bolt_on_stack();
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = settle_stack(&s);
    assert_eq!(s.player(P1).life, 17, "the Bolt resolved");
    assert!(s.find_in_hand(P1, &PLAINS).is_some());
}

/// Sky Swallower: "Flying. When this creature enters, target opponent gains
/// control of all other permanents you control." It stays with you, and they
/// don't come back (ruling).
#[test]
fn sky_swallower_gives_away_all_your_other_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, PLAINS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SKY_SWALLOWER])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &SKY_SWALLOWER, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle_stack(&s);
    assert!(s.find_on_battlefield(P0, &SKY_SWALLOWER).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &PLAINS).is_some());
    assert!(
        s.find_on_battlefield(P1, &HILL_GIANT).is_some(),
        "theirs already"
    );
    assert!(s.has_keyword(bf(&s, P0, &SKY_SWALLOWER), Keyword::Flying));
}

/// Steamcore Weird: "When this creature enters, if {R} was spent to cast it,
/// it deals 2 damage to any target."
#[test]
fn steamcore_weird_shocks_only_with_red_mana() {
    let s = Scenario::new()
        .hand(P0, &[STEAMCORE_WEIRD])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STEAMCORE_WEIRD,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle_stack(&s);
    assert_eq!(s.player(P1).life, 18);

    let s = Scenario::new()
        .hand(P0, &[STEAMCORE_WEIRD])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = settle_stack(&resolve_top(&cast(
        &s,
        P0,
        &STEAMCORE_WEIRD,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).life, 20);
}

/// Stratozeppelid: "Flying. This creature can block only creatures with
/// flying."
#[test]
fn stratozeppelid_blocks_only_fliers() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[STRATOZEPPELID])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .build();
    let zep = bf(&s, P0, &STRATOZEPPELID);
    let giant = bf(&s, P1, &HILL_GIANT);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = attack(&s, P1, &[giant, angel], P0);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P0, &[(zep, giant)]).is_err());
    assert!(try_declare_blocks(&s, P0, &[(zep, angel)]).is_ok());
}

/// Thunderheads: "Replicate {2}{U}. Create a 3/3 blue Weird creature token
/// with defender and flying. Exile it at the beginning of the next end
/// step." One replicate makes two Weirds, both exiled at end of turn.
#[test]
fn thunderheads_makes_weirds_that_are_exiled_at_end_of_turn() {
    let s = Scenario::new()
        .hand(P0, &[THUNDERHEADS])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let mut p = Payment::from_pool();
    p.additional = vec![AdditionalCost::Replicate {
        instance: 0,
        times: 1,
    }];
    let s = settle_stack(&cast(&s, P0, &THUNDERHEADS, vec![], p));
    let weirds: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.is_token)
        .collect();
    assert_eq!(weirds.len(), 2);
    let w = weirds[0];
    assert_eq!((s.power(w), s.toughness(w)), (Some(3), Some(3)));
    assert!(s.has_keyword(w, Keyword::Flying) && s.has_keyword(w, Keyword::Defender));
    let s = advance_until(&s, |s| s.battlefield.is_empty() && s.turn.step == Step::End);
    assert!(s.battlefield.is_empty());
}

/// Torch Drake: "Flying. {1}{R}: This creature gets +1/+0 until end of turn."
#[test]
fn torch_drake_pumps_its_power() {
    let s = Scenario::new()
        .battlefield(P0, &[TORCH_DRAKE])
        .mana(P0, ManaType::Red, 4)
        .build();
    let drake = bf(&s, P0, &TORCH_DRAKE);
    let i = ability_index(&s, drake, "+1/+0");
    let s = resolve_top(&activate(&s, P0, drake, i, vec![], Payment::from_pool()).unwrap());
    let i = ability_index(&s, drake, "+1/+0");
    let s = resolve_top(&activate(&s, P0, drake, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(drake), Some(4));
    assert!(s.has_keyword(drake, Keyword::Flying));
}

/// Vacuumelt: "Replicate {2}{U}. Return target creature to its owner's
/// hand." One replicate returns two creatures (new target for the copy).
#[test]
fn vacuumelt_replicated_bounces_two_creatures() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[VACUUMELT])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let mut p = Payment::from_pool();
    p.additional = vec![AdditionalCost::Replicate {
        instance: 0,
        times: 1,
    }];
    let mut s = cast(&s, P0, &VACUUMELT, vec![Target::Object(bears)], p);
    for _ in 0..10 {
        if s.stack.is_empty() && s.pending.is_none() {
            break;
        }
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            }) => choose_targets(&s, P0, vec![Target::Object(giant)]),
            _ => resolve_top(&s),
        };
    }
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
}

/// Vedalken Plotter: "When this creature enters, exchange control of target
/// land you control and target land an opponent controls."
#[test]
fn vedalken_plotter_swaps_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P0, &[VEDALKEN_PLOTTER])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let mine = bf(&s, P0, &PLAINS);
    let theirs = bf(&s, P1, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &VEDALKEN_PLOTTER,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(mine), Target::Object(theirs)]);
    let s = settle_stack(&s);
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
    assert!(s.find_on_battlefield(P1, &PLAINS).is_some());
}

/// Vertigo Spawn: "Defender. Whenever this creature blocks a creature, tap
/// that creature. That creature doesn't untap during its controller's next
/// untap step."
#[test]
fn vertigo_spawn_freezes_the_creature_it_blocks() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VERTIGO_SPAWN])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let spawn = bf(&s, P0, &VERTIGO_SPAWN);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P1, &[giant], P0);
    let s = to_declare_blockers(&s);
    let s = settle_stack(&block(&s, P0, spawn, giant));
    assert!(s.object(giant).unwrap().tapped);
    // P1's next untap step is the start of turn 3.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.object(giant).unwrap().tapped, "didn't untap");
    let s = advance_until(&s, |s| {
        s.turn.number == 5 && s.turn.step == Step::PrecombatMain
    });
    assert!(!s.object(giant).unwrap().tapped, "untaps the time after");
}
