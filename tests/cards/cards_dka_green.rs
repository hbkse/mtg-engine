//! Behaviour tests for the green Dark Ascension (DKA) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn flashback() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    }
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn stats(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn count_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

fn bolt(s: &GameState, p: PlayerId, target: Target) -> GameState {
    resolve_top(&cast(
        s,
        p,
        &LIGHTNING_BOLT,
        vec![target],
        Payment::from_pool(),
    ))
}

fn werewolf_position(card: &OracleId, back: bool) -> GameState {
    let sc = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .mana(P1, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5);
    if back {
        sc.battlefield_transformed(P0, std::slice::from_ref(card))
            .build()
    } else {
        sc.battlefield(P0, std::slice::from_ref(card)).build()
    }
}

fn bolt_face(s: &GameState, p: PlayerId) -> GameState {
    let other = if p == P0 { P1 } else { P0 };
    bolt(s, p, Target::Player(other))
}

fn next_upkeep(s: &GameState) -> GameState {
    let s = advance_until(s, |s| {
        s.turn.number == 2 && (!s.stack.is_empty() || s.turn.step == Step::Draw)
    });
    if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    }
}

/// The old-style werewolf pair: no spells transforms the front; two spells
/// by one player transform the back; one spell each (or none) doesn't.
fn check_werewolf(card: &OracleId, front_p: i32, back_p: i32) {
    let s = werewolf_position(card, false);
    assert_eq!(s.power(bf(&s, P0, card)), Some(front_p));
    let s = next_upkeep(&s);
    assert_eq!(s.power(bf(&s, P0, card)), Some(back_p), "no spells");
    let s = bolt_face(&werewolf_position(card, false), P0);
    let s = next_upkeep(&s);
    assert_eq!(s.power(bf(&s, P0, card)), Some(front_p), "one spell");
    let s = bolt_face(&bolt_face(&werewolf_position(card, true), P0), P0);
    let s = next_upkeep(&s);
    assert_eq!(s.power(bf(&s, P0, card)), Some(front_p), "two spells");
    let mut s = bolt_face(&werewolf_position(card, true), P0);
    s.priority = Some(P1);
    let s = bolt_face(&s, P1);
    let s = next_upkeep(&s);
    assert_eq!(s.power(bf(&s, P0, card)), Some(back_p), "a spell each");
    let s = next_upkeep(&werewolf_position(card, true));
    assert_eq!(s.power(bf(&s, P0, card)), Some(back_p), "no spells: stays");
}

/// Crushing Vines: destroy target creature with flying, or target artifact.
#[test]
fn crushing_vines_has_two_modes() {
    let s = Scenario::new()
        .battlefield(P1, &[SILVERCLAW_GRIFFIN, GRIZZLY_BEARS, SOL_RING])
        .hand(P0, &[CRUSHING_VINES, CRUSHING_VINES])
        .mana(P0, ManaType::Green, 6)
        .build();
    let griffin = bf(&s, P1, &SILVERCLAW_GRIFFIN);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let ring = bf(&s, P1, &SOL_RING);
    // Mode 0 needs a flier; mode 1 needs an artifact.
    assert!(
        try_cast_mode(&s, bears, 0).is_err() && try_cast_mode(&s, ring, 0).is_err(),
        "mode 0: only flying creatures"
    );
    assert!(try_cast_mode(&s, griffin, 1).is_err());
    let s = settle(&cast_mode(
        &s,
        P0,
        &CRUSHING_VINES,
        vec![Target::Object(griffin)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.find_on_battlefield(P1, &SILVERCLAW_GRIFFIN).is_none());
    let s = settle(&cast_mode(
        &s,
        P0,
        &CRUSHING_VINES,
        vec![Target::Object(ring)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

fn try_cast_mode(s: &GameState, target: ObjectId, mode: usize) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &CRUSHING_VINES).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(target)])
            .payment(Payment::from_pool())
            .mode(Some(mode))
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Dawntreader Elk: {G}, sacrifice: fetch a basic land onto the battlefield
/// tapped.
#[test]
fn dawntreader_elk_fetches_a_basic_land() {
    let s = Scenario::new()
        .battlefield(P0, &[DAWNTREADER_ELK])
        .library(P0, &[MOUNTAIN, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let elk = bf(&s, P0, &DAWNTREADER_ELK);
    let mountain = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    let i = ability_index(&s, elk, "Search your library for a basic land");
    let s = activate(&s, P0, elk, i, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![mountain])
    } else {
        s
    };
    let m = bf(&s, P0, &MOUNTAIN);
    assert!(s.object(m).unwrap().tapped);
    assert!(s.find_on_battlefield(P0, &DAWNTREADER_ELK).is_none());
}

/// Deranged Outcast: sacrifice a Human for two +1/+1 counters on a target
/// creature; it can target and sacrifice itself... but only a Human can pay.
#[test]
fn deranged_outcast_sacrifices_a_human_for_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[DERANGED_OUTCAST, DOOMED_TRAVELER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let o = bf(&s, P0, &DERANGED_OUTCAST);
    let human = bf(&s, P0, &DOOMED_TRAVELER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, o, "Sacrifice a Human");
    let pay = |v: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(v)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, o, i, vec![Target::Object(o)], pay(bears)).is_err());
    let s = settle(&activate(&s, P0, o, i, vec![Target::Object(bears)], pay(human)).unwrap());
    assert_eq!(plus(&s, bears), 2);
    assert!(s.find_on_battlefield(P0, &DOOMED_TRAVELER).is_none());
    // Targeting itself and sacrificing itself as the cost: nothing to put
    // the counters on.
    let s = settle(&activate(&s, P0, o, i, vec![Target::Object(o)], pay(o)).unwrap());
    assert!(s.find_on_battlefield(P0, &DERANGED_OUTCAST).is_none());
}

/// Favor of the Woods: whenever enchanted creature blocks, you gain 3 life.
#[test]
fn favor_of_the_woods_gains_life_when_it_blocks() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .attached(P0, &FAVOR_OF_THE_WOODS, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = attack(&s, P1, &[cub], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, bears, cub);
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 23);
}

/// Feed the Pack: at your end step, you may sacrifice a nontoken creature
/// for that many 2/2 Wolves, one per point of its toughness.
#[test]
fn feed_the_pack_turns_toughness_into_wolves() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[FEED_THE_PACK, THRABEN_PUREBLOODS])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build()
    };
    let at_end = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.step == Step::End && (!s.stack.is_empty() || s.pending.is_some())
        })
    };
    let s = build();
    let pure = bf(&s, P0, &THRABEN_PUREBLOODS);
    let s = at_end(&s);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![pure]);
    let s = settle(&s);
    assert_eq!(count_named(&s, P0, "Wolf Token"), 5, "toughness 5");
    assert!(s.find_on_battlefield(P0, &THRABEN_PUREBLOODS).is_none());
    // Declining.
    let s = at_end(&build());
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    let s = settle(&s);
    assert_eq!(count_named(&s, P0, "Wolf Token"), 0);
    assert!(s.find_on_battlefield(P0, &THRABEN_PUREBLOODS).is_some());
}

/// Ghoultree: costs {1} less for each creature card in your graveyard, but
/// never less than {G}.
#[test]
fn ghoultree_costs_less_for_creature_cards_in_the_graveyard() {
    let build = |cards: usize, green: u32, colorless: u32| {
        Scenario::new()
            .hand(P0, &[GHOULTREE])
            .graveyard(P0, &vec![GRIZZLY_BEARS; cards])
            .mana(P0, ManaType::Green, green)
            .mana(P0, ManaType::Colorless, colorless)
            .build()
    };
    let cast_it = |s: &GameState| try_cast(s, P0, &GHOULTREE, vec![], Payment::from_pool());
    assert!(
        cast_it(&build(0, 1, 6)).is_err(),
        "full price is {{7}}{{G}}"
    );
    assert!(cast_it(&build(3, 1, 3)).is_err(), "{{4}}{{G}} needs 5");
    assert!(cast_it(&build(3, 1, 4)).is_ok());
    assert!(cast_it(&build(8, 1, 0)).is_ok(), "{{G}} at the least");
    assert!(cast_it(&build(12, 0, 3)).is_err(), "never less than {{G}}");
    let s = settle(&cast_it(&build(8, 1, 0)).unwrap());
    let t = bf(&s, P0, &GHOULTREE);
    assert_eq!(stats(&s, t), (Some(10), Some(10)));
}

/// Gravetiller Wurm: trample; enters with four +1/+1 counters if a creature
/// died this turn.
#[test]
fn gravetiller_wurm_has_morbid_counters() {
    let build = |morbid| {
        Scenario::new()
            .hand(P0, &[GRAVETILLER_WURM])
            .mana(P0, ManaType::Green, 6)
            .creature_died_this_turn(morbid)
            .build()
    };
    let s = settle(&cast(
        &build(true),
        P0,
        &GRAVETILLER_WURM,
        vec![],
        Payment::from_pool(),
    ));
    let w = bf(&s, P0, &GRAVETILLER_WURM);
    assert_eq!(plus(&s, w), 4);
    assert_eq!(stats(&s, w), (Some(8), Some(8)));
    assert!(s.has_keyword(w, Keyword::Trample));
    let s = settle(&cast(
        &build(false),
        P0,
        &GRAVETILLER_WURM,
        vec![],
        Payment::from_pool(),
    ));
    let w = bf(&s, P0, &GRAVETILLER_WURM);
    assert_eq!(plus(&s, w), 0);
}

/// Grim Flowering: draw a card for each creature card in your graveyard.
#[test]
fn grim_flowering_draws_for_creature_cards() {
    let s = Scenario::new()
        .hand(P0, &[GRIM_FLOWERING])
        .graveyard(P0, &[GRIZZLY_BEARS, BEAR_CUB, MURDER])
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = settle(&cast(&s, P0, &GRIM_FLOWERING, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Hollowhenge Beast and Kessig Recluse: statistics and keywords.
#[test]
fn hollowhenge_beast_and_kessig_recluse() {
    let s = Scenario::new()
        .battlefield(P0, &[HOLLOWHENGE_BEAST, KESSIG_RECLUSE, SOMBERWALD_DRYAD])
        .build();
    let b = bf(&s, P0, &HOLLOWHENGE_BEAST);
    let r = bf(&s, P0, &KESSIG_RECLUSE);
    let d = bf(&s, P0, &SOMBERWALD_DRYAD);
    assert_eq!(stats(&s, b), (Some(5), Some(5)));
    assert_eq!(stats(&s, r), (Some(2), Some(3)));
    assert!(s.has_keyword(r, Keyword::Reach) && s.has_keyword(r, Keyword::Deathtouch));
    assert_eq!(stats(&s, d), (Some(2), Some(2)));
}

/// Somberwald Dryad: forestwalk.
#[test]
fn somberwald_dryad_is_unblockable_by_forest_controllers() {
    let build = |forest: bool| {
        let sc = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[SOMBERWALD_DRYAD])
            .battlefield(P1, &[GRIZZLY_BEARS]);
        if forest {
            sc.battlefield(P1, &[FOREST]).build()
        } else {
            sc.build()
        }
    };
    for (forest, blockable) in [(true, false), (false, true)] {
        let s = build(forest);
        let d = bf(&s, P0, &SOMBERWALD_DRYAD);
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let s = attack(&s, P0, &[d], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        assert_eq!(
            try_declare_blocks(&s, P1, &[(bears, d)]).is_ok(),
            blockable,
            "defender has a Forest: {forest}"
        );
    }
}

/// Hunger of the Howlpack: one +1/+1 counter, or three with morbid.
#[test]
fn hunger_of_the_howlpack_checks_morbid() {
    for (morbid, n) in [(false, 1), (true, 3)] {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[HUNGER_OF_THE_HOWLPACK])
            .mana(P0, ManaType::Green, 1)
            .creature_died_this_turn(morbid)
            .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let s = settle(&cast(
            &s,
            P0,
            &HUNGER_OF_THE_HOWLPACK,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        ));
        assert_eq!(plus(&s, bears), n, "morbid: {morbid}");
    }
}

/// Increasing Savagery: five counters; ten from a graveyard.
#[test]
fn increasing_savagery_puts_five_or_ten_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[INCREASING_SAVAGERY])
        .mana(P0, ManaType::Green, 11)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &INCREASING_SAVAGERY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(plus(&s, bears), 5);
    let card = s.find_in_graveyard(P0, &INCREASING_SAVAGERY).unwrap();
    let s = settle(&cast_from(&s, P0, card, vec![Target::Object(bears)], flashback()).unwrap());
    assert_eq!(plus(&s, bears), 15);
    assert!(s.find_in_graveyard(P0, &INCREASING_SAVAGERY).is_none());
}

/// Lambholt Elder // Silverpelt Werewolf: the werewolf pair (1/2, 4/5).
#[test]
fn lambholt_elder_transforms_with_the_moon() {
    check_werewolf(&LAMBHOLT_ELDER_SILVERPELT_WEREWOLF, 1, 4);
}

/// Silverpelt Werewolf: draws a card when it deals combat damage to a player.
#[test]
fn silverpelt_werewolf_draws_on_combat_damage() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[LAMBHOLT_ELDER_SILVERPELT_WEREWOLF])
        .unknown_library(P0, 10)
        .build();
    let w = bf(&s, P0, &LAMBHOLT_ELDER_SILVERPELT_WEREWOLF);
    let s = hit_unblocked(&s, w);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Lost in the Woods: whenever a creature attacks you, reveal the top card;
/// a Forest removes that creature from combat; the card goes to the bottom
/// either way.
#[test]
fn lost_in_the_woods_removes_attackers_on_a_forest() {
    for (top, removed) in [(FOREST, true), (MOUNTAIN, false)] {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[LOST_IN_THE_WOODS])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .library(P0, std::slice::from_ref(&top))
            .unknown_library(P0, 5)
            .build();
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let s = attack(&s, P1, &[bears], P0);
        let s = settle(&s);
        let revealed = *s.player(P0).library.last().unwrap();
        assert_eq!(
            s.object(revealed).unwrap().card.oracle_id.as_ref(),
            Some(&top),
            "the revealed card is on the bottom"
        );
        let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
        assert_eq!(s.player(P0).life, if removed { 20 } else { 18 });
        assert!(s.object(bears).unwrap().tapped, "removal doesn't untap");
    }
}

/// Scorned Villager // Moonscarred Werewolf: the werewolf pair (1/1, 2/2).
#[test]
fn scorned_villager_transforms_with_the_moon() {
    check_werewolf(&SCORNED_VILLAGER_MOONSCARRED_WEREWOLF, 1, 2);
}

/// Scorned Villager taps for {G}; Moonscarred Werewolf for {G}{G}.
#[test]
fn scorned_villager_and_moonscarred_werewolf_make_mana() {
    for (back, castable) in [(false, false), (true, true)] {
        let sc = Scenario::new().hand(P0, &[GRIZZLY_BEARS]);
        let s = if back {
            sc.battlefield_transformed(P0, &[SCORNED_VILLAGER_MOONSCARRED_WEREWOLF])
        } else {
            sc.battlefield(P0, &[SCORNED_VILLAGER_MOONSCARRED_WEREWOLF])
        }
        .build();
        let v = bf(&s, P0, &SCORNED_VILLAGER_MOONSCARRED_WEREWOLF);
        // The mana ability follows the keyword on the back face.
        let pay = Payment {
            mana_sources: vec![ManaSource::new(v, usize::from(back), None)],
            ..Payment::default()
        };
        let r = try_cast(&s, P0, &GRIZZLY_BEARS, vec![], pay);
        assert_eq!(r.is_ok(), castable, "back face: {back}");
    }
    let s = Scenario::new()
        .battlefield_transformed(P0, &[SCORNED_VILLAGER_MOONSCARRED_WEREWOLF])
        .build();
    let v = bf(&s, P0, &SCORNED_VILLAGER_MOONSCARRED_WEREWOLF);
    assert!(s.has_keyword(v, Keyword::Vigilance));
}

/// Strangleroot Geist: haste and undying.
#[test]
fn strangleroot_geist_returns_once() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[STRANGLEROOT_GEIST])
        .hand(P1, &[MURDER, MURDER])
        .mana(P1, ManaType::Black, 6)
        .build();
    let g = bf(&s, P0, &STRANGLEROOT_GEIST);
    assert!(s.has_keyword(g, Keyword::Haste));
    let s = settle(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(g)],
        Payment::from_pool(),
    ));
    let g = bf(&s, P0, &STRANGLEROOT_GEIST);
    assert_eq!(stats(&s, g), (Some(3), Some(2)));
    let s = settle(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(g)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &STRANGLEROOT_GEIST).is_none());
}

/// Tracker's Instincts: reveal the top four, a creature card to your hand
/// and the rest into your graveyard; flashback {2}{U}.
#[test]
fn trackers_instincts_takes_a_creature_and_mills_the_rest() {
    let s = Scenario::new()
        .hand(P0, &[TRACKERS_INSTINCTS])
        .library(P0, &[MOUNTAIN, GRIZZLY_BEARS, FOREST, BEAR_CUB])
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(&s, P0, &TRACKERS_INSTINCTS, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![bears]);
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &MOUNTAIN).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).library.len(), 10);
}

/// Ulvenwald Bear: with morbid, two +1/+1 counters on target creature.
#[test]
fn ulvenwald_bear_checks_morbid() {
    for (morbid, n) in [(true, 2), (false, 0)] {
        let s = Scenario::new()
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[ULVENWALD_BEAR])
            .mana(P0, ManaType::Green, 3)
            .creature_died_this_turn(morbid)
            .build();
        let cub = bf(&s, P1, &BEAR_CUB);
        let s = cast(&s, P0, &ULVENWALD_BEAR, vec![], Payment::from_pool());
        let s = resolve_top(&s);
        let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            choose_targets(&s, P0, vec![Target::Object(cub)])
        } else {
            s
        };
        let s = settle(&s);
        assert_eq!(plus(&s, cub), n, "morbid: {morbid}");
    }
}

/// Vorapede: vigilance, trample, undying.
#[test]
fn vorapede_returns_once() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[VORAPEDE])
        .hand(P1, &[MURDER, MURDER])
        .mana(P1, ManaType::Black, 6)
        .build();
    let v = bf(&s, P0, &VORAPEDE);
    assert!(s.has_keyword(v, Keyword::Vigilance) && s.has_keyword(v, Keyword::Trample));
    let kill = |s: &GameState, v| {
        settle(&cast(
            s,
            P1,
            &MURDER,
            vec![Target::Object(v)],
            Payment::from_pool(),
        ))
    };
    let s = kill(&s, v);
    let v = bf(&s, P0, &VORAPEDE);
    assert_eq!(stats(&s, v), (Some(6), Some(5)));
    let s = kill(&s, v);
    assert!(s.find_on_battlefield(P0, &VORAPEDE).is_none());
}

/// Wild Hunger: +3/+1 and trample; flashback {3}{R}.
#[test]
fn wild_hunger_pumps_and_flashes_back() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[WILD_HUNGER])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &WILD_HUNGER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(stats(&s, bears), (Some(5), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Trample));
    let card = s.find_in_graveyard(P0, &WILD_HUNGER).unwrap();
    let s = settle(&cast_from(&s, P0, card, vec![Target::Object(bears)], flashback()).unwrap());
    assert_eq!(stats(&s, bears), (Some(8), Some(4)));
    assert!(s.find_in_graveyard(P0, &WILD_HUNGER).is_none());
}

/// Wolfbitten Captive // Krallenhorde Killer: the werewolf pair (1/1, 2/2).
#[test]
fn wolfbitten_captive_transforms_with_the_moon() {
    check_werewolf(&WOLFBITTEN_CAPTIVE_KRALLENHORDE_KILLER, 1, 2);
}

/// Wolfbitten Captive and Krallenhorde Killer: the pump may be activated
/// only once each turn per face.
#[test]
fn wolfbitten_captive_pumps_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[WOLFBITTEN_CAPTIVE_KRALLENHORDE_KILLER])
        .mana(P0, ManaType::Green, 8)
        .build();
    let w = bf(&s, P0, &WOLFBITTEN_CAPTIVE_KRALLENHORDE_KILLER);
    let i = ability_index(&s, w, "gets +2/+2");
    let s = settle(&activate(&s, P0, w, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(stats(&s, w), (Some(3), Some(3)));
    assert!(activate(&s, P0, w, i, vec![], Payment::from_pool()).is_err());
    let s = Scenario::new()
        .battlefield_transformed(P0, &[WOLFBITTEN_CAPTIVE_KRALLENHORDE_KILLER])
        .mana(P0, ManaType::Green, 8)
        .build();
    let w = bf(&s, P0, &WOLFBITTEN_CAPTIVE_KRALLENHORDE_KILLER);
    let i = ability_index(&s, w, "gets +4/+4");
    let s = settle(&activate(&s, P0, w, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(stats(&s, w), (Some(6), Some(6)));
    assert!(activate(&s, P0, w, i, vec![], Payment::from_pool()).is_err());
}

/// Village Survivors: vigilance; at 5 or less life other creatures you
/// control have vigilance.
#[test]
fn village_survivors_fateful_hour() {
    for (life, granted) in [(6, false), (5, true)] {
        let s = Scenario::new()
            .life(P0, life)
            .battlefield(P0, &[VILLAGE_SURVIVORS, GRIZZLY_BEARS])
            .build();
        let me = s.find_on_battlefield(P0, &VILLAGE_SURVIVORS).unwrap();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        assert!(s.has_keyword(me, Keyword::Vigilance));
        assert_eq!(
            s.has_keyword(bears, Keyword::Vigilance),
            granted,
            "{life} life"
        );
    }
}

/// Clinging Mists: combat damage is prevented; at 5 or less life the
/// attackers are also tapped and don't untap during their controller's
/// next untap step.
#[test]
fn clinging_mists_fateful_hour() {
    for (life, fateful) in [(6, false), (5, true)] {
        let s = Scenario::new()
            .life(P0, life)
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[CLINGING_MISTS])
            .active_player(P1)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
        let mut s = attack(&s, P1, &[bears], P0);
        // Untapped, so any tap is the spell's.
        s.object_mut(bears).unwrap().tapped = false;
        s.player_mut(P0).mana_pool.add(ManaType::Green, 3);
        let s = act(&s, GameAction::pass(P1));
        let mists = s.find_in_hand(P0, &CLINGING_MISTS).unwrap();
        let s = resolve_top(&cast_from(&s, P0, mists, vec![], Payment::from_pool()).unwrap());
        assert_eq!(s.object(bears).unwrap().tapped, fateful, "{life} life");
        let s = advance_until(&s, |s| s.turn.step == Step::End);
        assert_eq!(s.player(P0).life, life, "combat damage prevented");
        // P0's turn, then P1's next untap step.
        let s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::End
        });
        let s = advance_until(&s, |s| {
            s.turn.active_player == P1 && s.turn.step == Step::Upkeep
        });
        assert_eq!(s.object(bears).unwrap().tapped, fateful);
    }
}
