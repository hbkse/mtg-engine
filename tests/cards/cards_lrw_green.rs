//! Behaviour tests for the green Lorwyn (LRW) cards: each test casts,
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

fn answer_targets(s: &GameState, p: PlayerId, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, p, targets)
    } else {
        s.clone()
    }
}

/// Passes priority until a decision is pending or the stack is empty.
fn pass_until_decision(s: &GameState) -> GameState {
    let mut s = s.clone();
    while s.pending.is_none() && !s.stack.is_empty() {
        s = act(&s, GameAction::pass(s.priority.unwrap()));
    }
    s
}

fn stats(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

/// Battlewand Oak: whenever a Forest you control enters, or you cast a
/// Treefolk spell, +2/+2 until end of turn.
#[test]
fn battlewand_oak_grows_for_forests_and_treefolk_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[BATTLEWAND_OAK])
        .hand(P0, &[FOREST, CLOUDCROWN_OAK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 6)
        .build();
    let oak = bf(&s, P0, &BATTLEWAND_OAK);
    let s = settle(&play_land(&s, P0, &FOREST));
    assert_eq!(stats(&s, oak), (Some(3), Some(5)));
    let s = cast(&s, P0, &CLOUDCROWN_OAK, vec![], Payment::from_pool());
    let s = settle(&s);
    assert_eq!(stats(&s, oak), (Some(5), Some(7)));
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(stats(&s, oak), (Some(5), Some(7)), "not a Treefolk");
}

/// Battlewand Oak: an opponent's Forest doesn't count.
#[test]
fn battlewand_oak_ignores_opposing_forests() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BATTLEWAND_OAK])
        .hand(P1, &[FOREST])
        .build();
    let oak = bf(&s, P0, &BATTLEWAND_OAK);
    let s = settle(&play_land(&s, P1, &FOREST));
    assert_eq!(stats(&s, oak), (Some(1), Some(3)));
}

/// Bog-Strider Ash: swampwalk; whenever a player casts a Goblin spell, you
/// may pay {G}; if you do, you gain 2 life.
#[test]
fn bog_strider_ash_gains_life_for_goblin_spells() {
    for (caster, pay_it) in [(P0, true), (P1, true), (P0, false)] {
        let s = Scenario::new()
            .active_player(caster)
            .battlefield(P0, &[BOG_STRIDER_ASH, FOREST])
            .hand(caster, &[SPIDERWIG_BOGGART])
            .mana(caster, ManaType::Black, 3)
            .build();
        let forest = bf(&s, P0, &FOREST);
        assert!(s.has_keyword(bf(&s, P0, &BOG_STRIDER_ASH), Keyword::Swampwalk));
        let s = cast(&s, caster, &SPIDERWIG_BOGGART, vec![], Payment::from_pool());
        let s = pass_until_decision(&s);
        let s = if s.pending.is_some() {
            pay(&s, P0, pay_it.then(|| Payment::tap(&[forest])))
        } else {
            s
        };
        assert_eq!(
            s.player(P0).life,
            if pay_it { 22 } else { 20 },
            "{caster:?} {pay_it}"
        );
    }
}

/// Briarhorn: flash; when it enters, target creature gets +3/+3 until end of
/// turn; evoke {1}{G}.
#[test]
fn briarhorn_pumps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[BRIARHORN])
        .mana(P0, ManaType::Green, 4)
        .build();
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(&s, P0, &BRIARHORN, vec![], Payment::from_pool()));
    let s = answer_targets(&s, P0, vec![Target::Object(bear)]);
    let s = settle(&s);
    assert_eq!(stats(&s, bear), (Some(5), Some(5)));
    assert!(s.find_on_battlefield(P0, &BRIARHORN).is_some());
}

/// Briarhorn: evoked, it pumps and is sacrificed.
#[test]
fn briarhorn_evoked_is_sacrificed() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[BRIARHORN])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &BRIARHORN,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Evoke),
            ..Payment::from_pool()
        },
    );
    let s = resolve_top(&s);
    let s = answer_targets(&s, P0, vec![Target::Object(bear)]);
    let s = pass_until_decision(&s);
    assert_eq!(s.power(bear), Some(5));
    assert!(s.find_in_graveyard(P0, &BRIARHORN).is_some());
}

/// Cloudcrown Oak: reach.
#[test]
fn cloudcrown_oak_blocks_fliers() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CLOUDCROWN_OAK])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let oak = bf(&s, P0, &CLOUDCROWN_OAK);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = attack(&s, P1, &[angel], P0);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P0, &[(oak, angel)]).is_ok());
}

/// Cloudthresher: flash, reach; when it enters, 2 damage to each creature
/// with flying and each player.
#[test]
fn cloudthresher_hits_fliers_and_players() {
    let s = Scenario::new()
        .battlefield(P0, &[SENTINELS_OF_GLEN_ELENDRA, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[CLOUDTHRESHER])
        .mana(P0, ManaType::Green, 6)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = settle(&cast(&s, P0, &CLOUDTHRESHER, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.object(angel).unwrap().damage, 2);
    assert_eq!(s.object(bf(&s, P0, &GRIZZLY_BEARS)).unwrap().damage, 0);
    assert_eq!(
        s.object(bf(&s, P0, &SENTINELS_OF_GLEN_ELENDRA))
            .unwrap()
            .damage,
        2
    );
    let t = bf(&s, P0, &CLOUDTHRESHER);
    assert!(s.has_keyword(t, Keyword::Reach) && s.has_keyword(t, Keyword::Flash));
    assert_eq!(s.object(t).unwrap().damage, 0, "it doesn't fly");
}

/// Dauntless Dourbark: power and toughness equal Forests plus Treefolk you
/// control (itself included); trample with another Treefolk.
#[test]
fn dauntless_dourbark_counts_forests_and_treefolk() {
    let stats_with = |mine: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[DAUNTLESS_DOURBARK])
            .battlefield(P0, mine)
            .build();
        let d = bf(&s, P0, &DAUNTLESS_DOURBARK);
        (
            s.power(d),
            s.toughness(d),
            s.has_keyword(d, Keyword::Trample),
        )
    };
    assert_eq!(stats_with(&[]), (Some(1), Some(1), false));
    assert_eq!(stats_with(&[FOREST, FOREST]), (Some(3), Some(3), false));
    assert_eq!(
        stats_with(&[CLOUDCROWN_OAK, FOREST]),
        (Some(3), Some(3), true)
    );
}

/// Dauntless Dourbark, ruling: a Forest that is also a Treefolk counts twice.
#[test]
fn dauntless_dourbark_counts_a_treefolk_forest_twice() {
    let s = Scenario::new()
        .battlefield(P0, &[DAUNTLESS_DOURBARK, ELVISH_BRANCHBENDER, FOREST])
        .build();
    let d = bf(&s, P0, &DAUNTLESS_DOURBARK);
    let b = bf(&s, P0, &ELVISH_BRANCHBENDER);
    let forest = bf(&s, P0, &FOREST);
    assert_eq!(s.power(d), Some(2), "a Forest and itself");
    let i = ability_index(&s, b, "target Forest becomes");
    let s = settle(
        &activate(
            &s,
            P0,
            b,
            i,
            vec![Target::Object(forest)],
            Payment::default(),
        )
        .unwrap(),
    );
    // Forest, Treefolk Forest (twice), Dourbark itself: 1 Forest + 2 Treefolk.
    assert_eq!(s.power(d), Some(3));
}

/// Elvish Branchbender: {T}: target Forest becomes an X/X Treefolk creature
/// in addition to its other types, X the number of Elves you control.
#[test]
fn elvish_branchbender_animates_a_forest() {
    let s = Scenario::new()
        .battlefield(P0, &[ELVISH_BRANCHBENDER, ELVISH_EULOGIST, FOREST])
        .build();
    let b = bf(&s, P0, &ELVISH_BRANCHBENDER);
    let forest = bf(&s, P0, &FOREST);
    let i = ability_index(&s, b, "target Forest becomes");
    let s = settle(
        &activate(
            &s,
            P0,
            b,
            i,
            vec![Target::Object(forest)],
            Payment::default(),
        )
        .unwrap(),
    );
    let c = s.characteristics(forest).unwrap();
    assert!(c.is_creature() && c.has_subtype("Treefolk") && c.has_subtype("Forest"));
    assert_eq!(stats(&s, forest), (Some(2), Some(2)), "two Elves");
}

/// Elvish Branchbender: only a Forest.
#[test]
fn elvish_branchbender_targets_only_forests() {
    let s = Scenario::new()
        .battlefield(P0, &[ELVISH_BRANCHBENDER, ISLAND])
        .build();
    let b = bf(&s, P0, &ELVISH_BRANCHBENDER);
    let island = bf(&s, P0, &ISLAND);
    let i = ability_index(&s, b, "target Forest becomes");
    assert!(
        activate(
            &s,
            P0,
            b,
            i,
            vec![Target::Object(island)],
            Payment::default()
        )
        .is_err()
    );
}

/// Elvish Eulogist: sacrifice it: gain 1 life for each Elf card in your
/// graveyard (itself included by the time it resolves).
#[test]
fn elvish_eulogist_gains_life_for_elf_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[ELVISH_EULOGIST])
        .graveyard(P0, &[HEARTMENDER, GILT_LEAF_SEER, GRIZZLY_BEARS])
        .build();
    let e = bf(&s, P0, &ELVISH_EULOGIST);
    let i = ability_index(&s, e, "gain 1 life for each Elf");
    let s = settle(&activate(&s, P0, e, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 22, "the Seer and the Eulogist");
}

/// Elvish Handservant: whenever a player casts a Giant spell, you may put a
/// +1/+1 counter on it.
#[test]
fn elvish_handservant_grows_for_giant_spells() {
    for caster in [P0, P1] {
        let s = Scenario::new()
            .active_player(caster)
            .battlefield(P0, &[ELVISH_HANDSERVANT])
            .hand(caster, &[HILL_GIANT])
            .mana(caster, ManaType::Red, 4)
            .build();
        let h = bf(&s, P0, &ELVISH_HANDSERVANT);
        let s = cast(&s, caster, &HILL_GIANT, vec![], Payment::from_pool());
        let s = pass_until_decision(&s);
        let s = option(&s, P0, 1);
        assert_eq!(s.power(h), Some(2));
    }
}

/// Elvish Harbinger: put an Elf card on top; {T}: add one mana of any color.
#[test]
fn elvish_harbinger_tutors_an_elf_and_makes_mana() {
    let s = Scenario::new()
        .hand(P0, &[ELVISH_HARBINGER])
        .library(P0, &[FOREST, GILT_LEAF_SEER, ISLAND])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ELVISH_HARBINGER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a search, got {other:?}"),
    };
    let s = choose(&s, P0, candidates);
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Gilt-Leaf Seer");
}

/// Elvish Harbinger: {T}: add one mana of any color.
#[test]
fn elvish_harbinger_taps_for_any_color() {
    let s = Scenario::new().battlefield(P0, &[ELVISH_HARBINGER]).build();
    let h = bf(&s, P0, &ELVISH_HARBINGER);
    let s = activate_for_mana(&s, P0, h, 1, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

/// Elvish Promenade: a 1/1 Elf Warrior for each Elf you control.
#[test]
fn elvish_promenade_makes_a_token_for_each_elf() {
    let s = Scenario::new()
        .battlefield(P0, &[GILT_LEAF_SEER, ELVISH_EULOGIST, GRIZZLY_BEARS])
        .hand(P0, &[ELVISH_PROMENADE])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &ELVISH_PROMENADE,
        vec![],
        Payment::from_pool(),
    ));
    let tokens = s
        .permanents()
        .filter(|o| o.card.name == "Elf Warrior Token")
        .count();
    assert_eq!(tokens, 2);
}

/// Epic Proportions: flash; enchanted creature gets +5/+5 and has trample.
#[test]
fn epic_proportions_gives_plus_five_and_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &EPIC_PROPORTIONS, P0, &GRIZZLY_BEARS)
        .build();
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(stats(&s, bear), (Some(7), Some(7)));
    assert!(s.has_keyword(bear, Keyword::Trample));
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[EPIC_PROPORTIONS])
        .mana(P0, ManaType::Green, 6)
        .build();
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast(
        &s,
        P0,
        &EPIC_PROPORTIONS,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bear), Some(7));
}

/// Eyes of the Wisent: whenever an opponent casts a blue spell during your
/// turn, you may create a 4/4 green Elemental.
#[test]
fn eyes_of_the_wisent_makes_an_elemental_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[EYES_OF_THE_WISENT])
        .hand(P1, &[OPT])
        .mana(P1, ManaType::Blue, 1)
        .unknown_library(P1, 5)
        .build();
    assert!(
        s.characteristics(bf(&s, P0, &EYES_OF_THE_WISENT))
            .unwrap()
            .has_subtype("Elemental")
    );
    let s = act(&s, GameAction::pass(P0));
    let s = cast(&s, P1, &OPT, vec![], Payment::from_pool());
    let s = pass_until_decision(&s);
    let s = option(&s, P0, 1);
    let s = settle(&s);
    let token = s
        .permanents()
        .find(|o| o.card.name == "Elemental Token" && o.controller == P0)
        .expect("a token");
    assert_eq!(
        (s.power(token.id), s.toughness(token.id)),
        (Some(4), Some(4))
    );
}

/// Eyes of the Wisent: not on the opponent's turn, and not for your own spells.
#[test]
fn eyes_of_the_wisent_ignores_other_turns_and_your_spells() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[EYES_OF_THE_WISENT])
        .hand(P1, &[OPT])
        .mana(P1, ManaType::Blue, 1)
        .unknown_library(P1, 5)
        .build();
    let s = cast(&s, P1, &OPT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "their own turn");
    let s = Scenario::new()
        .battlefield(P0, &[EYES_OF_THE_WISENT])
        .hand(P0, &[OPT])
        .mana(P0, ManaType::Blue, 1)
        .unknown_library(P0, 5)
        .build();
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "your own spell");
}

/// Gilt-Leaf Seer: {G}, {T}: look at the top two cards, put them back in any
/// order.
#[test]
fn gilt_leaf_seer_reorders_the_top_two() {
    let s = Scenario::new()
        .battlefield(P0, &[GILT_LEAF_SEER])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Green, 1)
        .build();
    let seer = bf(&s, P0, &GILT_LEAF_SEER);
    let i = ability_index(&s, seer, "Look at the top two");
    let s = resolve_top(&activate(&s, P0, seer, i, vec![], Payment::from_pool()).unwrap());
    let cards = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => cards.clone(),
        other => panic!("expected an order decision, got {other:?}"),
    };
    assert_eq!(cards.len(), 2);
    let mut swapped = cards.clone();
    swapped.reverse();
    let s = choose(&s, P0, swapped.clone());
    assert_eq!(s.player(P0).library[..2], swapped[..]);
}

/// Guardian of Cloverdell: three Kithkin tokens; {G}, sacrifice a Kithkin:
/// gain 1 life.
#[test]
fn guardian_of_cloverdell_makes_kithkin_and_sacrifices_them() {
    let s = Scenario::new()
        .hand(P0, &[GUARDIAN_OF_CLOVERDELL])
        .mana(P0, ManaType::Green, 7)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &GUARDIAN_OF_CLOVERDELL,
        vec![],
        Payment::from_pool(),
    ));
    let g = bf(&s, P0, &GUARDIAN_OF_CLOVERDELL);
    let kithkin: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Kithkin Soldier Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(kithkin.len(), 3);
    let s = Scenario::new().mana(P0, ManaType::Green, 2).add_to(&s);
    let i = ability_index(&s, g, "Sacrifice a Kithkin");
    assert!(
        activate(
            &s,
            P0,
            g,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(g)],
                ..Payment::from_pool()
            }
        )
        .is_err(),
        "the Guardian isn't a Kithkin"
    );
    let s = settle(
        &activate(
            &s,
            P0,
            g,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(kithkin[0])],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).life, 21);
}

/// Heal the Scars: regenerate target creature; gain life equal to its
/// toughness.
#[test]
fn heal_the_scars_regenerates_and_gains_life() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[HILL_GIANT])
        .hand(P0, &[HEAL_THE_SCARS])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 4)
        .mana(P1, ManaType::Red, 2)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &HEAL_THE_SCARS,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let s = pass_until_decision(&s);
    let giant = bf(&s, P0, &HILL_GIANT);
    assert!(s.object(giant).unwrap().tapped, "regenerated");
    assert_eq!(s.player(P0).life, 23);
}

/// Hunt Down: target creature blocks target creature this turn if able.
#[test]
fn hunt_down_forces_a_block() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB, HILL_GIANT])
        .hand(P0, &[HUNT_DOWN])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast(
        &s,
        P0,
        &HUNT_DOWN,
        vec![Target::Object(cub), Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bear], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[]).is_err(), "must block");
    assert!(try_declare_blocks(&s, P1, &[(cub, bear)]).is_ok());
}

/// Hunt Down, ruling: if the creature can't block that attacker, nothing
/// happens.
#[test]
fn hunt_down_does_nothing_when_the_block_is_impossible() {
    let s = Scenario::new()
        .battlefield(P0, &[SENTINELS_OF_GLEN_ELENDRA])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[HUNT_DOWN])
        .mana(P0, ManaType::Green, 1)
        .build();
    let flier = bf(&s, P0, &SENTINELS_OF_GLEN_ELENDRA);
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast(
        &s,
        P0,
        &HUNT_DOWN,
        vec![Target::Object(cub), Target::Object(flier)],
        Payment::from_pool(),
    ));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[flier], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[]).is_ok());
}

/// Immaculate Magistrate: {T}: put a +1/+1 counter on target creature for
/// each Elf you control.
#[test]
fn immaculate_magistrate_puts_counters_for_each_elf() {
    let s = Scenario::new()
        .battlefield(P0, &[IMMACULATE_MAGISTRATE, GILT_LEAF_SEER, GRIZZLY_BEARS])
        .build();
    let m = bf(&s, P0, &IMMACULATE_MAGISTRATE);
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, m, "Put a +1/+1 counter");
    let s =
        settle(&activate(&s, P0, m, i, vec![Target::Object(bear)], Payment::default()).unwrap());
    assert_eq!(s.power(bear), Some(4), "two Elves, two counters");
}

/// Jagged-Scar Archers: power and toughness equal the number of Elves you
/// control; {T}: damage equal to its power to target creature with flying.
#[test]
fn jagged_scar_archers_shoots_fliers() {
    let s = Scenario::new()
        .battlefield(P0, &[JAGGED_SCAR_ARCHERS, GILT_LEAF_SEER, ELVISH_EULOGIST])
        .battlefield(P1, &[SENTINELS_OF_GLEN_ELENDRA, GRIZZLY_BEARS])
        .build();
    let a = bf(&s, P0, &JAGGED_SCAR_ARCHERS);
    let flier = bf(&s, P1, &SENTINELS_OF_GLEN_ELENDRA);
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    assert_eq!(stats(&s, a), (Some(3), Some(3)));
    let i = ability_index(&s, a, "target creature with flying");
    assert!(activate(&s, P0, a, i, vec![Target::Object(bear)], Payment::default()).is_err());
    let s = settle(
        &activate(
            &s,
            P0,
            a,
            i,
            vec![Target::Object(flier)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(
        s.find_in_graveyard(P1, &SENTINELS_OF_GLEN_ELENDRA)
            .is_some(),
        "3 damage"
    );
}

/// Kithkin Daggerdare: {G}, {T}: target attacking creature gets +2/+2.
#[test]
fn kithkin_daggerdare_pumps_an_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KITHKIN_DAGGERDARE, GRIZZLY_BEARS, FOREST])
        .build();
    let d = bf(&s, P0, &KITHKIN_DAGGERDARE);
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let forest = bf(&s, P0, &FOREST);
    let i = ability_index(&s, d, "Target attacking creature");
    assert!(
        activate(
            &s,
            P0,
            d,
            i,
            vec![Target::Object(bear)],
            Payment::tap(&[forest])
        )
        .is_err(),
        "not attacking yet"
    );
    let s = attack(&s, P0, &[bear], P1);
    let s = settle(
        &activate(
            &s,
            P0,
            d,
            i,
            vec![Target::Object(bear)],
            Payment::tap(&[forest]),
        )
        .unwrap(),
    );
    assert_eq!(stats(&s, bear), (Some(4), Some(4)));
}

/// Kithkin Mourncaller: "Whenever an attacking Kithkin or Elf is put into your
/// graveyard from the battlefield, you may draw a card."
#[test]
fn kithkin_mourncaller_draws_when_an_attacking_elf_dies() {
    for yes in [true, false] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[KITHKIN_MOURNCALLER, WARREN_SCOURGE_ELF])
            .battlefield(P1, &[HILL_GIANT])
            .unknown_library(P0, 3)
            .build();
        let elf = s.find_on_battlefield(P0, &WARREN_SCOURGE_ELF).unwrap();
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let hand_before = s.player(P0).hand.len();
        let s = attack(&s, P0, &[elf], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        let s = block(&s, P1, giant, elf);
        let s = advance_until(&s, |s| !s.stack.is_empty());
        let s = resolve_top(&s);
        let s = option(&s, P0, usize::from(yes));
        assert!(s.find_in_graveyard(P0, &WARREN_SCOURGE_ELF).is_some());
        assert_eq!(s.player(P0).hand.len(), hand_before + usize::from(yes));
    }
}

#[test]
fn kithkin_mourncaller_ignores_a_creature_that_wasnt_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[KITHKIN_MOURNCALLER, WARREN_SCOURGE_ELF, MOUNTAIN])
        .hand(P0, &[SHOCK])
        .build();
    let elf = s.find_on_battlefield(P0, &WARREN_SCOURGE_ELF).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(elf)],
        Payment::tap(&[mountain]),
    ));
    assert!(s.find_in_graveyard(P0, &WARREN_SCOURGE_ELF).is_some());
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Lace with Moonglove: "Target creature gains deathtouch until end of turn.
/// Draw a card."
#[test]
fn lace_with_moonglove_gives_deathtouch_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[LACE_WITH_MOONGLOVE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let hand_before = s.player(P0).hand.len();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LACE_WITH_MOONGLOVE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
    assert_eq!(s.player(P0).hand.len(), hand_before);
}

/// Lammastide Weave: choose a card name, then target player mills a card; if
/// it had the chosen name, you gain life equal to its mana value. Draw a card.
#[test]
fn lammastide_weave_gains_life_for_a_named_milled_card() {
    for (guess, gains) in [("Shivan Dragon", true), ("Island", false)] {
        let s = Scenario::new()
            .hand(P0, &[LAMMASTIDE_WEAVE])
            .library(P1, &[SHIVAN_DRAGON, FOREST])
            .unknown_library(P0, 3)
            .mana(P0, ManaType::Green, 2)
            .build();
        let hand_before = s.player(P0).hand.len();
        let s = resolve_top(&cast(
            &s,
            P0,
            &LAMMASTIDE_WEAVE,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ));
        let s = name(&s, P0, guess);
        assert!(s.find_in_graveyard(P1, &SHIVAN_DRAGON).is_some(), "milled");
        assert_eq!(s.player(P0).life, if gains { 26 } else { 20 });
        assert_eq!(s.player(P0).hand.len(), hand_before, "cast one, drew one");
    }
}

/// Lignify: "Enchanted creature is a Treefolk with base power and toughness
/// 0/4 and loses all abilities."
#[test]
fn lignify_turns_a_creature_into_a_0_4_treefolk() {
    let s = Scenario::new()
        .battlefield(P1, &[AIR_ELEMENTAL])
        .attached(P0, &LIGNIFY, P1, &AIR_ELEMENTAL)
        .build();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    assert_eq!((s.power(air), s.toughness(air)), (Some(0), Some(4)));
    assert!(!s.has_keyword(air, Keyword::Flying));
    let c = s.characteristics(air).unwrap();
    assert!(c.has_subtype("Treefolk") && !c.has_subtype("Elemental"));
    let aura = s.find_on_battlefield(P0, &LIGNIFY).unwrap();
    let ac = s.characteristics(aura).unwrap();
    assert!(ac.types.contains(&CardType::Kindred) && ac.has_subtype("Treefolk"));
}

/// Lys Alana Huntmaster: "Whenever you cast an Elf spell, you may create a
/// 1/1 green Elf Warrior creature token."
#[test]
fn lys_alana_huntmaster_makes_a_token_for_an_elf_spell() {
    for yes in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[LYS_ALANA_HUNTMASTER])
            .hand(P0, &[WARREN_SCOURGE_ELF])
            .mana(P0, ManaType::Green, 2)
            .build();
        let s = cast(&s, P0, &WARREN_SCOURGE_ELF, vec![], Payment::from_pool());
        let s = resolve_top(&s);
        let s = option(&s, P0, usize::from(yes));
        let tokens = s
            .permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Elf Warrior Token")
            .count();
        assert_eq!(tokens, usize::from(yes));
    }
}

#[test]
fn lys_alana_huntmaster_ignores_non_elf_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[LYS_ALANA_HUNTMASTER])
        .hand(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

/// Masked Admirers: draws when it enters, and returns from the graveyard when
/// you cast a creature spell and pay {G}{G}.
#[test]
fn masked_admirers_draws_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[MASKED_ADMIRERS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Green, 4)
        .build();
    let hand_before = s.player(P0).hand.len();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MASKED_ADMIRERS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand_before, "cast one, drew one");
}

#[test]
fn masked_admirers_comes_back_from_the_graveyard_for_gg() {
    for pay_it in [true, false] {
        let s = Scenario::new()
            .graveyard(P0, &[MASKED_ADMIRERS])
            .hand(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 4)
            .build();
        let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
        let s = cast_from(
            &s,
            P0,
            bears,
            vec![],
            Payment::with_pool(Payment::from_pool(), vec![0, 1]),
        )
        .unwrap();
        let s = resolve_top(&s);
        let s = pay(&s, P0, pay_it.then(Payment::from_pool));
        assert_eq!(s.find_in_hand(P0, &MASKED_ADMIRERS).is_some(), pay_it);
    }
}

/// Oakgnarl Warrior: vigilance, trample.
#[test]
fn oakgnarl_warrior_has_vigilance_and_trample() {
    let s = Scenario::new().battlefield(P0, &[OAKGNARL_WARRIOR]).build();
    let o = s.find_on_battlefield(P0, &OAKGNARL_WARRIOR).unwrap();
    assert!(s.has_keyword(o, Keyword::Vigilance) && s.has_keyword(o, Keyword::Trample));
}

/// Primal Command: choose two.
fn cast_command(
    s: &GameState,
    targets: Vec<Target>,
    modes: Vec<usize>,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &PRIMAL_COMMAND).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(targets)
            .payment(Payment::from_pool())
            .modes(modes)
            .build(),
        &ApplyFlags::NONE,
    )
    .map(|s| settle(&s))
}

#[test]
fn primal_command_gains_life_and_tucks_a_noncreature_permanent() {
    let s = Scenario::new()
        .hand(P0, &[PRIMAL_COMMAND])
        .battlefield(P1, &[FOREST, GRIZZLY_BEARS])
        .library(P1, &[ISLAND, SWAMP])
        .mana(P0, ManaType::Green, 5)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        cast_command(
            &s,
            vec![Target::Player(P0), Target::Object(bears)],
            vec![0, 1]
        )
        .is_err(),
        "a creature isn't a legal target"
    );
    let s = cast_command(
        &s,
        vec![Target::Player(P0), Target::Object(forest)],
        vec![0, 1],
    )
    .unwrap();
    assert_eq!(s.player(P0).life, 27);
    let top = *s.player(P1).library.first().unwrap();
    assert_eq!(s.object(top).unwrap().card.oracle_id, Some(FOREST));
}

#[test]
fn primal_command_shuffles_a_graveyard_and_searches_for_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[PRIMAL_COMMAND])
        .graveyard(P0, &[SHOCK, FOREST])
        .library(P0, &[ISLAND, HILL_GIANT, SWAMP])
        .mana(P0, ManaType::Green, 5)
        .build();
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    let card = s.find_in_hand(P0, &PRIMAL_COMMAND).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Player(P0)])
            .payment(Payment::from_pool())
            .modes(vec![2, 3])
            .build(),
    );
    let s = settle(&s);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![giant])
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert!(
        s.player(P0).graveyard.is_empty() || s.find_in_graveyard(P0, &PRIMAL_COMMAND).is_some()
    );
    assert!(s.find_in_graveyard(P0, &SHOCK).is_none(), "shuffled away");
    assert!(
        s.find_in_graveyard(P0, &PRIMAL_COMMAND).is_some(),
        "not shuffled into its own library"
    );
}

/// Rootgrapple: "Destroy target noncreature permanent. If you control a
/// Treefolk, draw a card."
#[test]
fn rootgrapple_destroys_and_draws_with_a_treefolk() {
    for (battlefield, draws) in [(vec![OAKGNARL_WARRIOR], true), (vec![GRIZZLY_BEARS], false)] {
        let s = Scenario::new()
            .hand(P0, &[ROOTGRAPPLE])
            .battlefield(P0, &battlefield)
            .battlefield(P1, &[FOREST])
            .unknown_library(P0, 3)
            .mana(P0, ManaType::Green, 5)
            .build();
        let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
        let hand_before = s.player(P0).hand.len();
        let s = resolve_top(&cast(
            &s,
            P0,
            &ROOTGRAPPLE,
            vec![Target::Object(forest)],
            Payment::from_pool(),
        ));
        assert!(s.find_in_graveyard(P1, &FOREST).is_some());
        assert_eq!(
            s.player(P0).hand.len(),
            hand_before - 1 + usize::from(draws)
        );
    }
}

#[test]
fn rootgrapple_cant_target_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[ROOTGRAPPLE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ROOTGRAPPLE,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Seedguide Ash: "When this creature dies, you may search your library for up
/// to three Forest cards, put them onto the battlefield tapped, then shuffle."
#[test]
fn seedguide_ash_search_puts_forests_onto_the_battlefield_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[SEEDGUIDE_ASH])
        .hand(P1, &[HEROS_DOWNFALL])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .library(P0, &[FOREST, FOREST, ISLAND, FOREST, FOREST])
        .active_player(P1)
        .build();
    let ash = s.find_on_battlefield(P0, &SEEDGUIDE_ASH).unwrap();
    let swamps = s.find_all_on_battlefield(P1, &SWAMP);
    let s = resolve_top(&cast(
        &s,
        P1,
        &HEROS_DOWNFALL,
        vec![Target::Object(ash)],
        Payment::tap(&swamps),
    ));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let forests: Vec<ObjectId> = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.oracle_id == Some(FOREST))
        .take(3)
        .collect();
    let s = choose(&s, P0, forests);
    let on_bf = s.find_all_on_battlefield(P0, &FOREST);
    assert_eq!(on_bf.len(), 3);
    assert!(on_bf.iter().all(|f| s.object(*f).unwrap().tapped));
}

/// Timber Protector: "Other Treefolk creatures you control get +1/+1. Other
/// Treefolk and Forests you control have indestructible."
#[test]
fn timber_protector_buffs_treefolk_and_protects_forests() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[TIMBER_PROTECTOR, OAKGNARL_WARRIOR, FOREST, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[FOREST, SEEDGUIDE_ASH])
        .build();
    let tp = s.find_on_battlefield(P0, &TIMBER_PROTECTOR).unwrap();
    let oak = s.find_on_battlefield(P0, &OAKGNARL_WARRIOR).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &FOREST).unwrap();
    let ash = s.find_on_battlefield(P1, &SEEDGUIDE_ASH).unwrap();
    assert_eq!(s.power(oak), Some(6));
    assert_eq!(s.power(tp), Some(4), "not itself");
    assert_eq!(s.power(ash), Some(4), "not an opponent's");
    assert_eq!(s.power(bears), Some(2));
    assert!(
        s.has_keyword(oak, Keyword::Indestructible)
            && s.has_keyword(forest, Keyword::Indestructible)
    );
    assert!(!s.has_keyword(tp, Keyword::Indestructible));
    assert!(!s.has_keyword(theirs, Keyword::Indestructible));
    assert!(!s.has_keyword(bears, Keyword::Indestructible));
}

/// Treefolk Harbinger: search for a Treefolk or Forest card to the top.
#[test]
fn treefolk_harbinger_finds_a_treefolk_or_forest() {
    for wanted in [OAKGNARL_WARRIOR, FOREST] {
        let s = Scenario::new()
            .hand(P0, &[TREEFOLK_HARBINGER])
            .library(P0, &[ISLAND, wanted.clone(), SWAMP])
            .mana(P0, ManaType::Green, 1)
            .build();
        let target = find_in_library(&s, P0, &wanted).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &TREEFOLK_HARBINGER,
            vec![],
            Payment::from_pool(),
        ));
        let s = resolve_top(&s);
        let s = option(&s, P0, 1);
        let s = choose(&s, P0, vec![target]);
        let top = *s.player(P0).library.first().unwrap();
        assert_eq!(s.object(top).unwrap().card.oracle_id, Some(wanted));
    }
}

/// Warren-Scourge Elf: protection from Goblins.
#[test]
fn warren_scourge_elf_has_protection_from_goblins() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WARREN_SCOURGE_ELF])
        .battlefield(P1, &[EXILED_BOGGART, GRIZZLY_BEARS])
        .build();
    let elf = s.find_on_battlefield(P0, &WARREN_SCOURGE_ELF).unwrap();
    let goblin = s.find_on_battlefield(P1, &EXILED_BOGGART).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[elf], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P1, &[(goblin, elf)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(bears, elf)]).is_ok());
}

/// Woodland Changeling: every creature type.
#[test]
fn woodland_changeling_is_every_creature_type() {
    let s = Scenario::new()
        .battlefield(P0, &[WOODLAND_CHANGELING])
        .build();
    let w = s.find_on_battlefield(P0, &WOODLAND_CHANGELING).unwrap();
    let c = s.characteristics(w).unwrap();
    assert!(c.has_subtype("Elf") && c.has_subtype("Treefolk") && c.has_subtype("Goblin"));
}

/// Wren's Run Vanquisher: "As an additional cost to cast this spell, reveal an
/// Elf card from your hand or pay {3}. Deathtouch."
#[test]
fn wrens_run_vanquisher_reveals_an_elf_or_pays_three() {
    let s = Scenario::new()
        .hand(
            P0,
            &[WRENS_RUN_VANQUISHER, WARREN_SCOURGE_ELF, GRIZZLY_BEARS],
        )
        .mana(P0, ManaType::Green, 2)
        .build();
    let elf = s.find_in_hand(P0, &WARREN_SCOURGE_ELF).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let vanq = s.find_in_hand(P0, &WRENS_RUN_VANQUISHER).unwrap();
    assert!(cast_from(&s, P0, vanq, vec![], Payment::from_pool()).is_err());
    let reveal = |card: ObjectId| Payment {
        additional: vec![AdditionalCost::OneOf(0), AdditionalCost::Reveal(card)],
        ..Payment::from_pool()
    };
    assert!(
        cast_from(&s, P0, vanq, vec![], reveal(bears)).is_err(),
        "not an Elf"
    );
    let s1 = resolve_top(&cast_from(&s, P0, vanq, vec![], reveal(elf)).unwrap());
    let v = s1.find_on_battlefield(P0, &WRENS_RUN_VANQUISHER).unwrap();
    assert!(s1.has_keyword(v, Keyword::Deathtouch));

    let s = Scenario::new()
        .hand(P0, &[WRENS_RUN_VANQUISHER])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WRENS_RUN_VANQUISHER,
        vec![],
        Payment {
            additional: vec![AdditionalCost::OneOf(1)],
            ..Payment::from_pool()
        },
    ));
    assert!(s.find_on_battlefield(P0, &WRENS_RUN_VANQUISHER).is_some());
}

fn elves(s: &GameState) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Elf Warrior Token")
        .collect()
}

/// Gilt-Leaf Ambush: "Create two 1/1 green Elf Warrior creature tokens.
/// Clash with an opponent. If you win, those creatures gain deathtouch
/// until end of turn." The clash keeps "those creatures" (rule 701.30).
#[test]
fn gilt_leaf_ambush_won_clash_gives_the_tokens_deathtouch() {
    let s = Scenario::new()
        .hand(P0, &[GILT_LEAF_AMBUSH])
        .library(P0, &[SERRA_ANGEL])
        .library(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GILT_LEAF_AMBUSH,
        vec![],
        Payment::from_pool(),
    ));
    // Each player keeps the revealed card on top (APNAP: P0 first).
    let s = option(&option(&s, P0, 0), P1, 0);
    let made = elves(&s);
    assert_eq!(made.len(), 2);
    for elf in made {
        assert!(s.has_keyword(elf, Keyword::Deathtouch));
    }
}

/// Gilt-Leaf Ambush: a lost clash leaves the tokens without deathtouch.
#[test]
fn gilt_leaf_ambush_lost_clash_makes_plain_tokens() {
    let s = Scenario::new()
        .hand(P0, &[GILT_LEAF_AMBUSH])
        .library(P0, &[FOREST])
        .library(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GILT_LEAF_AMBUSH,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&option(&s, P0, 1), P1, 0);
    let made = elves(&s);
    assert_eq!(made.len(), 2);
    assert!(made.iter().all(|e| !s.has_keyword(*e, Keyword::Deathtouch)));
    // P0 put the Forest on the bottom (its only card: still its library).
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Sylvan Echoes: "Whenever you clash and win, you may draw a card."
#[test]
fn sylvan_echoes_draws_after_a_won_clash() {
    let s = Scenario::new()
        .battlefield(P0, &[SYLVAN_ECHOES])
        .hand(P0, &[GILT_LEAF_AMBUSH])
        .library(P0, &[SERRA_ANGEL, FOREST])
        .library(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GILT_LEAF_AMBUSH,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&option(&s, P0, 0), P1, 0);
    // The trigger, after the clash ended.
    assert_eq!(s.stack.len(), 1);
    let s = option(&resolve_top(&s), P0, 1);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
}

/// Sylvan Echoes: a lost clash doesn't trigger it.
#[test]
fn sylvan_echoes_ignores_a_lost_clash() {
    let s = Scenario::new()
        .battlefield(P0, &[SYLVAN_ECHOES])
        .hand(P0, &[GILT_LEAF_AMBUSH])
        .library(P0, &[FOREST])
        .library(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GILT_LEAF_AMBUSH,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&option(&s, P0, 0), P1, 0);
    assert!(s.stack.is_empty());
}

/// Vigor: "If damage would be dealt to another creature you control,
/// prevent that damage. Put a +1/+1 counter on that creature for each 1
/// damage prevented this way."
#[test]
fn vigor_turns_damage_to_another_creature_into_counters() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[VIGOR, GRIZZLY_BEARS])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[SHOCK])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let vigor = bf(&s, P0, &VIGOR);
    assert!(s.has_keyword(vigor, Keyword::Trample));
    let mountain = bf(&s, P1, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::tap(&[mountain]),
    ));
    let o = s.object(bears).unwrap();
    assert_eq!(o.damage, 0);
    assert_eq!(o.counter(&CounterKind::PlusOnePlusOne), 2);
}

/// Vigor: "another" creature: damage to Vigor itself is dealt.
#[test]
fn vigor_doesnt_protect_itself() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[VIGOR])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[SHOCK])
        .build();
    let vigor = bf(&s, P0, &VIGOR);
    let mountain = bf(&s, P1, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(vigor)],
        Payment::tap(&[mountain]),
    ));
    let o = s.object(vigor).unwrap();
    assert_eq!(o.damage, 2);
    assert_eq!(o.counter(&CounterKind::PlusOnePlusOne), 0);
}

/// Answers a clash: both players keep their revealed card on top (APNAP).
fn keep_tops(s: &GameState) -> GameState {
    option(&option(s, P0, 0), P1, 0)
}

/// Changeling Titan: a 7/7 that champions a creature.
#[test]
fn changeling_titan_champions_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[CHANGELING_TITAN])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHANGELING_TITAN,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&resolve_top(&s), P0, vec![bears]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.power(bf(&s, P0, &CHANGELING_TITAN)), Some(7));
}

/// Fistful of Force: +2/+2; a won clash adds another +2/+2 and trample.
#[test]
fn fistful_of_force_pumps_more_on_a_won_clash() {
    for (mine, power, trample) in [(SERRA_ANGEL, 6, true), (FOREST, 4, false)] {
        let s = Scenario::new()
            .hand(P0, &[FISTFUL_OF_FORCE])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .library(P0, &[mine])
            .library(P1, &[ISLAND])
            .mana(P0, ManaType::Green, 2)
            .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let s = keep_tops(&resolve_top(&cast(
            &s,
            P0,
            &FISTFUL_OF_FORCE,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )));
        assert_eq!(s.power(bears), Some(power));
        assert_eq!(s.has_keyword(bears, Keyword::Trample), trample);
    }
}

/// Nath's Elite: all creatures able to block it do so; a won clash gives it
/// a +1/+1 counter.
#[test]
fn naths_elite_grows_on_a_won_clash_and_lures() {
    let s = Scenario::new()
        .hand(P0, &[NATHS_ELITE])
        .library(P0, &[SERRA_ANGEL])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &NATHS_ELITE, vec![], Payment::from_pool()));
    let s = keep_tops(&resolve_top(&s));
    let elite = bf(&s, P0, &NATHS_ELITE);
    assert_eq!(s.power(elite), Some(5));
    let abilities = s.characteristics(elite).unwrap().abilities;
    assert!(abilities.iter().any(|a| matches!(
        a,
        Ability::Static(StaticAbility::Restriction {
            restriction: Restriction::AllAbleToBlockDoSo,
            ..
        })
    )));
}

/// Spring Cleaning: destroys the target enchantment; a won clash destroys
/// all enchantments your opponents control, not yours.
#[test]
fn spring_cleaning_sweeps_opposing_enchantments_on_a_won_clash() {
    let s = Scenario::new()
        .hand(P0, &[SPRING_CLEANING])
        .battlefield(P0, &[GLORIOUS_ANTHEM])
        .battlefield(P1, &[DOLMEN_GATE, GLORIOUS_ANTHEM, GLORIOUS_ANTHEM])
        .library(P0, &[SERRA_ANGEL])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let theirs = bf(&s, P1, &GLORIOUS_ANTHEM);
    let s = keep_tops(&resolve_top(&cast(
        &s,
        P0,
        &SPRING_CLEANING,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    )));
    assert!(s.find_on_battlefield(P1, &GLORIOUS_ANTHEM).is_none());
    // Dolmen Gate is an artifact: it stays.
    assert!(s.find_on_battlefield(P1, &DOLMEN_GATE).is_some());
    assert!(s.find_on_battlefield(P0, &GLORIOUS_ANTHEM).is_some());
}

/// Woodland Guidance: returns a card from your graveyard; a won clash
/// untaps your Forests; the spell exiles itself.
#[test]
fn woodland_guidance_returns_a_card_and_exiles_itself() {
    let s = Scenario::new()
        .hand(P0, &[WOODLAND_GUIDANCE])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .battlefield_tapped(P0, &[FOREST, FOREST])
        .library(P0, &[SERRA_ANGEL])
        .library(P1, &[ISLAND])
        .mana(P0, ManaType::Green, 4)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = keep_tops(&resolve_top(&cast(
        &s,
        P0,
        &WOODLAND_GUIDANCE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(
        s.permanents()
            .filter(|o| o.card.oracle_id == Some(FOREST))
            .all(|o| !o.tapped)
    );
    assert!(s.find_in_graveyard(P0, &WOODLAND_GUIDANCE).is_none());
    assert_eq!(s.exile.len(), 1);
}

/// Wren's Run Packmaster: champions an Elf, makes Wolves, and Wolves you
/// control (not only its tokens) have deathtouch.
#[test]
fn wrens_run_packmaster_makes_deathtouch_wolves() {
    let s = Scenario::new()
        .hand(P0, &[WRENS_RUN_PACKMASTER])
        .battlefield(P0, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Green, 7)
        .build();
    let elf = bf(&s, P0, &LLANOWAR_ELVES);
    let s = resolve_top(&cast(
        &s,
        P0,
        &WRENS_RUN_PACKMASTER,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&resolve_top(&s), P0, vec![elf]);
    let pack = bf(&s, P0, &WRENS_RUN_PACKMASTER);
    let i = ability_index(&s, pack, "Wolf");
    let s = resolve_top(&activate(&s, P0, pack, i, vec![], Payment::from_pool()).unwrap());
    let wolf = s
        .permanents()
        .find(|o| o.card.name == "Wolf Token")
        .map(|o| o.id)
        .unwrap();
    assert!(s.has_keyword(wolf, Keyword::Deathtouch));
}

/// Rules 701.17c-d: the named card counts second or in exile, and only its
/// own mana value does.
#[test]
fn lammastide_weave_finds_the_named_card_wherever_it_went() {
    for (mine, library, life) in [
        (
            BRUVAC_THE_GRANDILOQUENT,
            vec![GRIZZLY_BEARS, SHIVAN_DRAGON],
            26,
        ),
        (
            BRUVAC_THE_GRANDILOQUENT,
            vec![SHIVAN_DRAGON, SHIVAN_DRAGON],
            32,
        ),
        (REST_IN_PEACE, vec![SHIVAN_DRAGON], 26),
    ] {
        let s = Scenario::new()
            .hand(P0, &[LAMMASTIDE_WEAVE])
            .battlefield(P0, &[mine])
            .library(P1, &library)
            .unknown_library(P0, 3)
            .mana(P0, ManaType::Green, 2)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &LAMMASTIDE_WEAVE,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ));
        assert_eq!(name(&s, P0, "Shivan Dragon").player(P0).life, life);
    }
}
