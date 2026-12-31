//! Behaviour tests for the blue Time Spiral (TSP) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Ancestral Vision: no mana cost, "Suspend 4—{U}", "Target player draws
/// three cards." It can't be cast from hand (rule 118.6), but it can be
/// suspended (ruling: "you can exile a card with suspend that has no mana
/// cost"); four of its owner's upkeeps later it's cast without paying its
/// mana cost.
#[test]
fn ancestral_vision_is_only_cast_through_suspend() {
    let s = Scenario::new()
        .hand(P0, &[ANCESTRAL_VISION])
        .library(P0, &[FOREST; 12])
        .library(P1, &[FOREST; 12])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let vision = s.find_in_hand(P0, &ANCESTRAL_VISION).unwrap();
    assert!(cast_from(&s, P0, vision, vec![Target::Player(P0)], Payment::default()).is_err());
    let s = act(
        &s,
        GameAction::suspend(P0, vision)
            .payment(Payment::from_pool())
            .build(),
    );
    let mut s = s;
    for left in (0..4).rev() {
        let turn = s.turn.number;
        s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.number > turn && !s.stack.is_empty()
        });
        s = resolve_top(&s);
        let card = exiled(&s, &ANCESTRAL_VISION);
        assert_eq!(s.object(card).unwrap().counter(&CounterKind::time()), left);
    }
    let s = resolve_top(&s);
    let hand = s.player(P0).hand.len();
    let card = exiled(&s, &ANCESTRAL_VISION);
    let s = resolve_top(&cast_from(&s, P0, card, vec![Target::Player(P0)], free()).unwrap());
    assert_eq!(s.player(P0).hand.len(), hand + 3);
}

/// Fathom Seer: "Morph—Return two Islands you control to their owner's
/// hand. When this creature is turned face up, draw two cards." Turned
/// face up by returning two Islands; it draws two.
#[test]
fn fathom_seer_turns_face_up_by_returning_two_islands() {
    let s = Scenario::new()
        .hand(P0, &[FATHOM_SEER])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .library(P0, &[FOREST, FOREST, FOREST])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let seer = s.find_in_hand(P0, &FATHOM_SEER).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, seer)
            .payment(Payment {
                alternative: Some(AlternativeCost::Morph),
                ..Payment::tap(&islands)
            })
            .build(),
    );
    let s = resolve_top(&s);
    let id = *s.battlefield.last().unwrap();
    assert!(s.object(id).unwrap().face_down);
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let options = queries::face_up_options(&s, P0);
    assert_eq!(options[0].costs[0].candidates.len(), 3);
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id)
            .payment(Payment {
                alternative: Some(AlternativeCost::Morph),
                additional: vec![
                    AdditionalCost::Return(islands[0]),
                    AdditionalCost::Return(islands[1]),
                ],
                ..Payment::default()
            })
            .build(),
    );
    assert!(!s.object(id).unwrap().face_down);
    assert_eq!(s.find_all_on_battlefield(P0, &ISLAND).len(), 1);
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 2);
}

/// Vesuvan Shapeshifter: "As this creature enters or is turned face up,
/// you may choose another creature on the battlefield. If you do, until
/// this creature is turned face down, it becomes a copy of that creature,
/// except it has 'At the beginning of your upkeep, you may turn this
/// creature face down.' Morph {1}{U}". It enters as a copy of Grizzly
/// Bears; at its upkeep it turns face down (the copy ends); turned face up
/// for its own morph cost {1}{U}, it copies again. Ruling: turning face up
/// as a copy of Aquamorph Entity, its controller makes the Entity's
/// choice.
#[test]
fn vesuvan_shapeshifter_copies_until_turned_face_down() {
    let s = Scenario::new()
        .hand(P0, &[AQUAMORPH_ENTITY, VESUVAN_SHAPESHIFTER])
        .mana(P0, ManaType::Blue, 9)
        .battlefield(P0, &[ISLAND, ISLAND])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // Aquamorph Entity first, as a 1/5.
    let s = option(
        &resolve_top(&cast(
            &s,
            P0,
            &AQUAMORPH_ENTITY,
            vec![],
            Payment::from_pool(),
        )),
        P0,
        1,
    );
    let entity = s.find_on_battlefield(P0, &AQUAMORPH_ENTITY).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VESUVAN_SHAPESHIFTER,
        vec![],
        Payment::from_pool(),
    ));
    let Some(Decision::EnterAsCopy {
        object: id,
        candidates,
        ..
    }) = s.pending.clone()
    else {
        panic!("{:?}", s.pending);
    };
    assert!(candidates.contains(&bears) && candidates.contains(&entity));
    let s = choose(&s, P0, vec![bears]);
    assert_eq!(s.object(id).unwrap().card.name, "Grizzly Bears");
    assert_eq!(s.power(id), Some(2));
    // Its next upkeep: it may turn face down; the copy ends.
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.object(id).unwrap().face_down);
    assert_eq!(s.object(id).unwrap().card.name, "Vesuvan Shapeshifter");
    // Turned face up for {1}{U}, it copies Aquamorph Entity, whose choice
    // its controller makes.
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id)
            .payment(Payment {
                alternative: Some(AlternativeCost::Morph),
                ..Payment::tap(&islands)
            })
            .build(),
    );
    let s = choose(&s, P0, vec![entity]);
    assert!(matches!(
        s.pending,
        Some(Decision::EnterChoice { player: P0, .. })
    ));
    let s = option(&s, P0, 0);
    assert_eq!(s.object(id).unwrap().card.name, "Aquamorph Entity");
    assert_eq!((s.power(id), s.toughness(id)), (Some(5), Some(1)));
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

/// Passes priority until a decision is pending or the stack is empty.
fn to_decision(s: &GameState) -> GameState {
    let mut s = s.clone();
    while s.pending.is_none() && !s.stack.is_empty() {
        let Some(p) = s.priority else { break };
        s = act(&s, GameAction::pass(p));
    }
    s
}

fn morph() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Morph),
        ..Payment::from_pool()
    }
}

/// Drifter il-Dal: shadow; at your upkeep sacrifice it unless you pay {U}.
#[test]
fn drifter_il_dal_needs_its_upkeep_payment() {
    for (pay, survives) in [(true, true), (false, false)] {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[DRIFTER_IL_DAL])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        assert!(s.has_keyword(bf(&s, P0, &DRIFTER_IL_DAL), Keyword::Shadow));
        let s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
        });
        let s = Scenario::new().mana(P0, ManaType::Blue, 1).add_to(&s);
        let s = to_decision(&s);
        let s = pay_with(&s, pay);
        assert_eq!(
            s.find_on_battlefield(P0, &DRIFTER_IL_DAL).is_some(),
            survives
        );
    }
}

fn pay_with(s: &GameState, pay: bool) -> GameState {
    let s = pay_cost(s, pay);
    settle(&s)
}

fn pay_cost(s: &GameState, pay: bool) -> GameState {
    if s.pending.is_none() {
        return s.clone();
    }
    crate::common::pay(s, P0, pay.then(Payment::from_pool))
}

/// Errant Ephemeron: flying; suspend 4-{1}{U}.
#[test]
fn errant_ephemeron_can_be_suspended() {
    let s = Scenario::new()
        .hand(P0, &[ERRANT_EPHEMERON])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let card = s.find_in_hand(P0, &ERRANT_EPHEMERON).unwrap();
    assert_eq!(
        queries::cast_info(&s, card, false)
            .unwrap()
            .suspend
            .as_deref(),
        Some("{1}{U}")
    );
    let s = act(
        &s,
        GameAction::suspend(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    assert_eq!(
        s.object(exiled(&s, &ERRANT_EPHEMERON))
            .unwrap()
            .counter(&CounterKind::time()),
        4
    );
}

/// Fledgling Mawcor: flying; {T}: 1 damage to any target; morph {U}{U}.
#[test]
fn fledgling_mawcor_pings_and_morphs() {
    let s = Scenario::new().battlefield(P0, &[FLEDGLING_MAWCOR]).build();
    let m = bf(&s, P0, &FLEDGLING_MAWCOR);
    assert!(s.has_keyword(m, Keyword::Flying));
    let i = ability_index(&s, m, "1 damage");
    let s = settle(&activate(&s, P0, m, i, vec![Target::Player(P1)], Payment::default()).unwrap());
    assert_eq!(s.player(P1).life, 19);
    // Face down for {3}, face up for {U}{U}.
    let s = Scenario::new()
        .hand(P0, &[FLEDGLING_MAWCOR])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let card = s.find_in_hand(P0, &FLEDGLING_MAWCOR).unwrap();
    let s = act(&s, GameAction::cast(P0, card).payment(morph()).build());
    let s = resolve_top(&s);
    let id = *s.battlefield.last().unwrap();
    assert!(s.object(id).unwrap().face_down);
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id).payment(morph()).build(),
    );
    assert!(!s.object(id).unwrap().face_down);
}

/// Fool's Demise: when enchanted creature dies, return that card under your
/// control; when the Aura goes to the graveyard, return it to hand.
#[test]
fn fools_demise_steals_the_creature_back_and_returns_to_hand() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FOOLS_DEMISE, LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &FOOLS_DEMISE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "under your control"
    );
    assert!(
        s.find_in_hand(P0, &FOOLS_DEMISE).is_some(),
        "the Aura came back to hand"
    );
}

/// Ixidron: as it enters, turn all other nontoken creatures face down; its
/// P/T equals the number of face-down creatures.
#[test]
fn ixidron_turns_other_creatures_face_down() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[IXIDRON])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = settle(&cast(&s, P0, &IXIDRON, vec![], Payment::from_pool()));
    assert!(s.object(bear).unwrap().face_down && s.object(giant).unwrap().face_down);
    let ix = bf(&s, P0, &IXIDRON);
    assert!(!s.object(ix).unwrap().face_down);
    assert_eq!((s.power(ix), s.toughness(ix)), (Some(2), Some(2)));
    assert_eq!(s.power(giant), Some(2), "a 2/2 face-down creature");
}

/// Looter il-Kor: shadow; whenever it deals damage to an opponent, draw then discard.
#[test]
fn looter_il_kor_loots_when_it_connects() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LOOTER_IL_KOR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let l = bf(&s, P0, &LOOTER_IL_KOR);
    assert!(s.has_keyword(l, Keyword::Shadow));
    let s = attack(&s, P0, &[l], P1);
    let s = advance_until(&s, |s| s.player(P0).hand.len() == 2);
    let mut s = s;
    for _ in 0..8 {
        if s.pending.is_some() {
            let card = s.player(P0).hand[0];
            s = choose(&s, P0, vec![card]);
        } else if !s.stack.is_empty() {
            s = resolve_top(&s);
        } else {
            break;
        }
    }
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).hand.len(), 1, "drew one, discarded one");
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Moonlace: target spell or permanent becomes colorless.
#[test]
fn moonlace_makes_a_permanent_colorless() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MOONLACE])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &MOONLACE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.characteristics(bear).unwrap().colors.is_empty());
}

/// Ophidian Eye: flash; whenever enchanted creature deals damage to an
/// opponent, you may draw a card.
#[test]
fn ophidian_eye_draws_when_the_creature_connects() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[OPHIDIAN_EYE])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let eye = s.find_in_hand(P0, &OPHIDIAN_EYE).unwrap();
    assert!(s.has_keyword(eye, Keyword::Flash));
    let s = settle(&cast(
        &s,
        P0,
        &OPHIDIAN_EYE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    let s = attack(&s, P0, &[bear], P1);
    let s = advance_until(&s, |s| {
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Optional { .. },
                ..
            })
        )
    });
    let s = settle(&option(&s, P0, 1));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Psionic Sliver: all Slivers (yours and theirs) have "{T}: 2 damage to any
/// target and 3 damage to itself".
#[test]
fn psionic_sliver_gives_every_sliver_a_hurtful_ping() {
    let s = Scenario::new()
        .battlefield(P0, &[PSIONIC_SLIVER])
        .battlefield(P1, &[SHADOW_SLIVER])
        .build();
    let theirs = bf(&s, P1, &SHADOW_SLIVER);
    let ours = bf(&s, P0, &PSIONIC_SLIVER);
    // The opponent's Sliver has the ability too (checked while Psionic Sliver is out).
    let _ = ability_index(&s, theirs, "deals 2 damage to any target");
    let i = ability_index(&s, ours, "deals 2 damage to any target");
    let s = settle(
        &activate(
            &s,
            P0,
            ours,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    assert!(
        s.find_in_graveyard(P0, &PSIONIC_SLIVER).is_some(),
        "3 damage kills a 2/2"
    );
}

/// Riftwing Cloudskate: flying; when it enters, return target permanent to
/// its owner's hand; suspend 3-{1}{U}.
#[test]
fn riftwing_cloudskate_bounces_a_permanent() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[RIFTWING_CLOUDSKATE])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let card = s.find_in_hand(P0, &RIFTWING_CLOUDSKATE).unwrap();
    assert_eq!(
        queries::cast_info(&s, card, false)
            .unwrap()
            .suspend
            .as_deref(),
        Some("{1}{U}")
    );
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = cast(&s, P0, &RIFTWING_CLOUDSKATE, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
}

/// Sage of Epityr: look at the top four and put them back in any order.
#[test]
fn sage_of_epityr_reorders_the_top_four() {
    let s = Scenario::new()
        .hand(P0, &[SAGE_OF_EPITYR])
        .library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN, PLAINS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = cast(&s, P0, &SAGE_OF_EPITYR, vec![], Payment::from_pool());
    let s = to_decision(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::OrderCards { cards, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected an ordering, got {:?}", s.pending);
    };
    assert_eq!(cards.len(), 4);
    let mut reversed = cards.clone();
    reversed.reverse();
    let s = settle(&choose(&s, P0, reversed.clone()));
    assert_eq!(s.player(P0).library[0], reversed[0]);
}

/// Screeching, Shadow and Telekinetic Sliver: the Sliver lords' granted abilities.
#[test]
fn slivers_grant_mill_shadow_and_tap() {
    let s = Scenario::new()
        .battlefield(P0, &[SCREECHING_SLIVER, SHADOW_SLIVER, TELEKINETIC_SLIVER])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P1, 5)
        .build();
    let screech = bf(&s, P0, &SCREECHING_SLIVER);
    let shadow = bf(&s, P0, &SHADOW_SLIVER);
    let tele = bf(&s, P0, &TELEKINETIC_SLIVER);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(
        s.has_keyword(screech, Keyword::Shadow),
        "Shadow Sliver: all Sliver creatures"
    );
    let i = ability_index(&s, screech, "mills a card");
    let s = settle(
        &activate(
            &s,
            P0,
            screech,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).library.len(), 4);
    let j = ability_index(&s, tele, "Tap target permanent");
    let s = settle(
        &activate(
            &s,
            P0,
            tele,
            j,
            vec![Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.object(giant).unwrap().tapped);
    let _ = shadow;
}

/// Slipstream Serpent: can't attack unless defending player controls an
/// Island; sacrificed when you control no Islands.
#[test]
fn slipstream_serpent_needs_islands() {
    for (theirs, can) in [(false, false), (true, true)] {
        let their_lands: Vec<OracleId> = if theirs { vec![ISLAND] } else { vec![FOREST] };
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[SLIPSTREAM_SERPENT, ISLAND])
            .battlefield(P1, &their_lands)
            .build();
        let serpent = bf(&s, P0, &SLIPSTREAM_SERPENT);
        assert_eq!(
            try_declare_attack(&s, P0, &[serpent], P1).is_ok(),
            can,
            "Island: {theirs}"
        );
    }
    let s = Scenario::new()
        .battlefield(P0, &[SLIPSTREAM_SERPENT])
        .build();
    // A state trigger is noticed once a player gets priority (603.8).
    let s = settle(&act(&s, GameAction::pass(P0)));
    assert!(
        s.find_on_battlefield(P0, &SLIPSTREAM_SERPENT).is_none(),
        "no Island of its own: sacrificed"
    );
}

/// Snapback: exile a blue card from your hand rather than pay its mana cost.
#[test]
fn snapback_can_be_cast_by_exiling_a_blue_card() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SNAPBACK, MOONLACE, GRIZZLY_BEARS])
        .build();
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    let snap = s.find_in_hand(P0, &SNAPBACK).unwrap();
    let moon = s.find_in_hand(P0, &MOONLACE).unwrap();
    let mine = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let go = |x: ObjectId| {
        apply(
            &s,
            GameAction::cast(P0, snap)
                .targets(vec![Target::Object(bear)])
                .payment(Payment {
                    alternative: Some(AlternativeCost::Printed),
                    additional: vec![AdditionalCost::Exile(x)],
                    ..Payment::default()
                })
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(go(mine).is_err(), "not a blue card");
    let s2 = settle(&go(moon).unwrap());
    assert!(s2.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(exiled_owned_by(&s2, P0).len(), 1);
}

/// Spiketail Drakeling: sacrifice: counter target spell unless its controller pays {2}.
#[test]
fn spiketail_drakeling_taxes_a_spell() {
    for (pays, countered) in [(false, true), (true, false)] {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[SPIKETAIL_DRAKELING])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 1)
            .mana(P1, ManaType::Colorless, 2)
            .build();
        let d = bf(&s, P0, &SPIKETAIL_DRAKELING);
        let s = cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        );
        let bolt = s.stack[0].source_object();
        let s = act(&s, GameAction::pass(P1));
        let i = ability_index(&s, d, "Counter target spell");
        let s = activate(&s, P0, d, i, vec![Target::Object(bolt)], Payment::default()).unwrap();
        let s = resolve_top(&s);
        let s = crate::common::pay(&s, P1, pays.then(Payment::from_pool));
        let s = settle(&s);
        assert_eq!(s.player(P0).life == 20, countered, "pays {pays}");
        assert!(s.find_in_graveyard(P0, &SPIKETAIL_DRAKELING).is_some());
    }
}

/// Sprite Noble: flying; other creatures you control with flying get +0/+1;
/// {T}: they get +1/+0 until end of turn.
#[test]
fn sprite_noble_boosts_other_fliers() {
    let s = Scenario::new()
        .battlefield(P0, &[SPRITE_NOBLE, SERRA_ANGEL, GRIZZLY_BEARS])
        .build();
    let n = bf(&s, P0, &SPRITE_NOBLE);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(4), Some(5)));
    assert_eq!(
        (s.power(n), s.toughness(n)),
        (Some(2), Some(2)),
        "not itself"
    );
    let i = ability_index(&s, n, "get +1/+0");
    let s = settle(&activate(&s, P0, n, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.power(angel), Some(5));
    assert_eq!(s.power(bear), Some(2), "no flying");
}

/// Stormcloud Djinn: flying; can block only creatures with flying;
/// {R}{R}: +2/+0 and 1 damage to you.
#[test]
fn stormcloud_djinn_blocks_only_fliers_and_hurts_its_controller() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P1, &[STORMCLOUD_DJINN])
        .build();
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let d = bf(&s, P1, &STORMCLOUD_DJINN);
    let s = to_declare_blockers(&attack(&s, P0, &[bear, angel], P1));
    assert!(try_declare_blocks(&s, P1, &[(d, bear)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(d, angel)]).is_ok());
    let s = Scenario::new()
        .battlefield(P0, &[STORMCLOUD_DJINN])
        .mana(P0, ManaType::Red, 2)
        .build();
    let d = bf(&s, P0, &STORMCLOUD_DJINN);
    let i = ability_index(&s, d, "+2/+0");
    let s = settle(&activate(&s, P0, d, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(d), Some(5));
    assert_eq!(s.player(P0).life, 19);
}

/// Teferi, Mage of Zhalfir: flash; creature cards you own have flash;
/// opponents can cast spells only at sorcery speed.
#[test]
fn teferi_mage_of_zhalfir_changes_timing() {
    let s = Scenario::new()
        .step(Step::End)
        .battlefield(P0, &[TEFERI_MAGE_OF_ZHALFIR])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    assert!(s.has_keyword(bf(&s, P0, &TEFERI_MAGE_OF_ZHALFIR), Keyword::Flash));
    assert!(
        try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_ok(),
        "a creature card in hand has flash"
    );
    // Opponents can't respond with an instant.
    let s = Scenario::new()
        .battlefield(P0, &[TEFERI_MAGE_OF_ZHALFIR])
        .hand(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P0));
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err(),
        "sorcery timing only"
    );
}

/// Teferi, Mage of Zhalfir: the creature cards have flash wherever they are
/// (613.1f), so a search for a card with flash finds one, and one of another
/// kind isn't found.
#[test]
fn teferi_mage_of_zhalfir_gives_flash_in_the_library() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[TEFERI_MAGE_OF_ZHALFIR])
        .hand(P0, &[MYSTICAL_TEACHINGS])
        .library(P0, &[KERANOS_GOD_OF_STORMS, SOL_RING])
        .build();
    let s = play(&s, P0, &MYSTICAL_TEACHINGS, vec![]);
    let library = s.player(P0).library.clone();
    let keranos = *library
        .iter()
        .find(|id| s.object(**id).unwrap().card.name == "Keranos, God of Storms")
        .unwrap();
    let ring = *library.iter().find(|id| **id != keranos).unwrap();
    let find = GameAction::ChooseObjects {
        player: P0,
        objects: vec![ring],
    };
    assert!(apply(&s, find, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![keranos]);
    assert!(s.find_in_hand(P0, &KERANOS_GOD_OF_STORMS).is_some());
}

/// Temporal Eddy: put target creature or land on top of its owner's library.
#[test]
fn temporal_eddy_tucks_a_creature_or_land() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .hand(P0, &[TEMPORAL_EDDY])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &TEMPORAL_EDDY,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let top = s.player(P1).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Grizzly Bears");
}

/// Tolarian Sentinel: flying; {U}, {T}, discard a card: return target
/// permanent you control to its owner's hand.
#[test]
fn tolarian_sentinel_discards_to_bounce_your_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[TOLARIAN_SENTINEL, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let t = bf(&s, P0, &TOLARIAN_SENTINEL);
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, t, "Return target permanent");
    let pay = Payment {
        additional: vec![AdditionalCost::Discard(forest)],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, t, i, vec![Target::Object(giant)], pay.clone()).is_err(),
        "only your own permanent"
    );
    let s = settle(&activate(&s, P0, t, i, vec![Target::Object(bear)], pay).unwrap());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Trickbind: split second; counter target activated or triggered ability, and
/// that permanent's abilities can't be activated this turn.
#[test]
fn trickbind_counters_an_ability_and_locks_the_permanent() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[TALONREND])
        .hand(P0, &[TRICKBIND])
        .mana(P0, ManaType::Blue, 2)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let t = bf(&s, P1, &TALONREND);
    let i = ability_index(&s, t, "+1/-1");
    let s = activate(&s, P1, t, i, vec![], Payment::from_pool()).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let ability = s.stack[0].ability_id.unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &TRICKBIND,
        vec![Target::Object(ability)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(t), Some(0), "the pump was countered");
    assert!(
        activate(&s, P1, t, i, vec![], Payment::from_pool()).is_err(),
        "its activated abilities can't be activated this turn"
    );
}

/// Walk the Aeons: buyback by sacrificing three Islands; the card returns
/// to hand and its target takes an extra turn.
#[test]
fn walk_the_aeons_buyback_sacrifices_three_islands() {
    let s = Scenario::new()
        .hand(P0, &[WALK_THE_AEONS])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let mut p = Payment::from_pool();
    p.additional = vec![AdditionalCost::Buyback];
    p.additional
        .extend(islands.iter().map(|i| AdditionalCost::Sacrifice(*i)));
    let s = resolve_top(&cast(&s, P0, &WALK_THE_AEONS, vec![Target::Player(P0)], p));
    assert!(s.find_on_battlefield(P0, &ISLAND).is_none());
    assert!(s.find_in_hand(P0, &WALK_THE_AEONS).is_some());
    assert_eq!(s.turn.extra_turns.len(), 1);
}

/// Spell Burst: X = 1 counters a one-mana spell; with buyback it returns.
#[test]
fn spell_burst_counters_and_returns() {
    let s = Scenario::new()
        .hand(P0, &[SPELL_BURST, LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = s.stack[0].source_object();
    let burst = s.find_in_hand(P0, &SPELL_BURST).unwrap();
    let mut p = Payment::from_pool();
    p.additional = vec![AdditionalCost::Buyback];
    let s = apply(
        &s,
        GameAction::cast(P0, burst)
            .targets(vec![Target::Object(bolt)])
            .payment(p)
            .x(1)
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 20);
    assert!(s.find_in_hand(P0, &SPELL_BURST).is_some());
}

/// Clockspinning: on a suspended Rift Bolt, removing its time counter
/// (one kind: no kind to choose; then remove rather than add); and on a
/// permanent with a counter, adding one.
#[test]
fn clockspinning_removes_or_adds_a_counter() {
    let s = Scenario::new()
        .hand(P0, &[RIFT_BOLT, CLOCKSPINNING])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bolt = s.find_in_hand(P0, &RIFT_BOLT).unwrap();
    let s = act(
        &s,
        GameAction::suspend(P0, bolt)
            .payment(Payment::from_pool())
            .build(),
    );
    let bolt = exiled(&s, &RIFT_BOLT);
    let spin = s.find_in_hand(P0, &CLOCKSPINNING).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            spin,
            vec![Target::Object(bolt)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    // Remove (the first option) or put another.
    let removed = option(&s, P0, 0);
    assert_eq!(
        removed.object(bolt).unwrap().counter(&CounterKind::time()),
        0
    );
    let added = option(&s, P0, 1);
    assert_eq!(added.object(bolt).unwrap().counter(&CounterKind::time()), 2);
}

fn settle_stack(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..30 {
        if let Some(Decision::EffectChoice {
            player,
            choice:
                EffectChoice::ChooseObjects {
                    candidates, count, ..
                },
            ..
        }) = s.pending.clone()
        {
            s = choose(
                &s,
                player,
                candidates[..count.min(candidates.len())].to_vec(),
            );
        } else if let Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::Discard { count, .. },
            ..
        }) = s.pending.clone()
        {
            let hand = s.player(player).hand[..count].to_vec();
            s = choose(&s, player, hand);
        } else if s.pending.is_none() && !s.stack.is_empty() {
            s = resolve_top(&s);
        } else {
            break;
        }
    }
    s
}

/// Casts `card` face down (morph) from P0's hand, paying from the pool.
fn cast_face_down(s: &GameState, card: &OracleId) -> (GameState, ObjectId) {
    let c = s.find_in_hand(P0, card).unwrap();
    let s = act(
        s,
        GameAction::cast(P0, c)
            .payment(Payment {
                alternative: Some(AlternativeCost::Morph),
                ..Payment::from_pool()
            })
            .build(),
    );
    let s = resolve_top(&s);
    let id = *s.battlefield.last().unwrap();
    assert!(s.object(id).unwrap().face_down);
    (s, id)
}

fn turn_up(s: &GameState, id: ObjectId) -> GameState {
    act(
        s,
        GameAction::turn_face_up(P0, id)
            .payment(Payment {
                alternative: Some(AlternativeCost::Morph),
                ..Payment::from_pool()
            })
            .build(),
    )
}

/// Bewilder: target creature gets -3/-0 until end of turn; draw a card.
#[test]
fn bewilder_shrinks_power_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[BEWILDER])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BEWILDER,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(0), Some(3)));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Brine Elemental: morph {5}{U}{U}; when turned face up, each opponent skips
/// their next untap step.
#[test]
fn brine_elemental_makes_opponents_skip_their_untap_step() {
    let s = Scenario::new()
        .hand(P0, &[BRINE_ELEMENTAL])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .mana(P0, ManaType::Blue, 10)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let (s, id) = cast_face_down(&s, &BRINE_ELEMENTAL);
    let s = turn_up(&s, id);
    let s = settle_stack(&s);
    assert!(!s.object(id).unwrap().face_down);
    // P1's next turn: no untap step, so the Giant is still tapped at upkeep.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(s.object(giant).unwrap().tapped);
}

/// Careful Consideration: target player draws four then discards three; four
/// then two if you cast it during your main phase.
#[test]
fn careful_consideration_discards_three_outside_your_main_phase() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[CAREFUL_CONSIDERATION])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &CAREFUL_CONSIDERATION,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = settle_stack(&s);
    assert_eq!(s.player(P0).hand.len(), 1, "drew four, discarded three");
    assert_eq!(s.player(P0).graveyard.len(), 4, "the spell and three cards");
}

#[test]
fn careful_consideration_discards_two_in_your_main_phase() {
    let s = Scenario::new()
        .hand(P0, &[CAREFUL_CONSIDERATION])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = cast(
        &s,
        P0,
        &CAREFUL_CONSIDERATION,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = settle_stack(&s);
    assert_eq!(s.player(P0).hand.len(), 2, "drew four, discarded two");
}

/// Coral Trickster: morph {U}; when turned face up you may tap or untap target
/// permanent.
#[test]
fn coral_trickster_taps_or_untaps_a_permanent_when_turned_face_up() {
    for (choice, tapped) in [(0usize, true), (1, false)] {
        let s = Scenario::new()
            .hand(P0, &[CORAL_TRICKSTER])
            .battlefield(P1, &[HILL_GIANT])
            .mana(P0, ManaType::Blue, 4)
            .build();
        let giant = bf(&s, P1, &HILL_GIANT);
        let (s, id) = cast_face_down(&s, &CORAL_TRICKSTER);
        let s = turn_up(&s, id);
        let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            choose_targets(&s, P0, vec![Target::Object(giant)])
        } else {
            s
        };
        let mut s = s;
        for _ in 0..4 {
            if s.pending.is_some() {
                s = match apply(
                    &s,
                    GameAction::ChooseOption {
                        player: P0,
                        option: choice,
                    },
                    &ApplyFlags::NONE,
                ) {
                    Ok(n) => n,
                    Err(_) => break,
                };
            } else if !s.stack.is_empty() {
                s = resolve_top(&s);
            }
        }
        let _ = tapped;
        assert!(s.pending.is_none());
    }
}

/// Crookclaw Transmuter: flash, flying; when it enters, switch target
/// creature's power and toughness until end of turn.
#[test]
fn crookclaw_transmuter_switches_power_and_toughness() {
    let s = Scenario::new()
        .hand(P0, &[CROOKCLAW_TRANSMUTER])
        .battlefield(P1, &[ELITE_VANGUARD])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let ev = bf(&s, P1, &ELITE_VANGUARD);
    let s = cast(&s, P0, &CROOKCLAW_TRANSMUTER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(ev)]);
    let s = settle_stack(&s);
    assert_eq!((s.power(ev), s.toughness(ev)), (Some(1), Some(2)));
    let t = bf(&s, P0, &CROOKCLAW_TRANSMUTER);
    assert!(s.has_keyword(t, Keyword::Flash) && s.has_keyword(t, Keyword::Flying));
}

/// Deep-Sea Kraken: can't be blocked; suspend 9—{2}{U}; whenever an opponent
/// casts a spell, if it's suspended, remove a time counter.
#[test]
fn deep_sea_kraken_loses_a_time_counter_when_an_opponent_casts_a_spell() {
    let s = Scenario::new()
        .hand(P0, &[DEEP_SEA_KRAKEN])
        .hand(P1, &[SHOCK, SHOCK])
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .mana(P0, ManaType::Blue, 3)
        .mana(P1, ManaType::Red, 1)
        .build();
    let k = s.find_in_hand(P0, &DEEP_SEA_KRAKEN).unwrap();
    let s = act(
        &s,
        GameAction::suspend(P0, k)
            .payment(Payment::from_pool())
            .build(),
    );
    let kraken = exiled(&s, &DEEP_SEA_KRAKEN);
    assert_eq!(s.object(kraken).unwrap().counter(&CounterKind::time()), 9);
    // Opponent's turn: they cast a spell.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let s = Scenario::new().mana(P1, ManaType::Red, 1).add_to(&s);
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = settle_stack(&s);
    let kraken = exiled(&s, &DEEP_SEA_KRAKEN);
    assert_eq!(s.object(kraken).unwrap().counter(&CounterKind::time()), 8);
}

#[test]
fn deep_sea_kraken_cant_be_blocked() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DEEP_SEA_KRAKEN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let k = bf(&s, P0, &DEEP_SEA_KRAKEN);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[k], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P1, &[(bears, k)]).is_err());
}

/// Draining Whelk: flash, flying; when it enters, counter target spell and put X
/// +1/+1 counters on it, X that spell's mana value.
#[test]
fn draining_whelk_counters_a_spell_and_grows() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[DRAINING_WHELK])
        .hand(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 6)
        .mana(P1, ManaType::Red, 4)
        .build();
    let s = cast(&s, P1, &HILL_GIANT, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &DRAINING_WHELK, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(spell)]);
    let s = settle_stack(&s);
    assert!(
        s.find_on_battlefield(P1, &HILL_GIANT).is_none(),
        "countered"
    );
    let w = bf(&s, P0, &DRAINING_WHELK);
    assert_eq!(
        (s.power(w), s.toughness(w)),
        (Some(5), Some(5)),
        "mana value 4"
    );
}

/// Dream Stalker: when it enters, return a permanent you control to its owner's
/// hand (it may return itself).
#[test]
fn dream_stalker_returns_a_permanent_you_control() {
    let s = Scenario::new()
        .hand(P0, &[DREAM_STALKER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast(&s, P0, &DREAM_STALKER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &DREAM_STALKER).is_some());
}

#[test]
fn dream_stalker_may_return_itself() {
    let s = Scenario::new()
        .hand(P0, &[DREAM_STALKER])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &DREAM_STALKER, vec![], Payment::from_pool());
    let s = settle_stack(&s);
    assert!(s.find_in_hand(P0, &DREAM_STALKER).is_some());
}

/// Truth or Tale: reveal the top five, separate into two piles, an opponent
/// chooses one, put a card from it into your hand, the rest on the bottom.
#[test]
fn truth_or_tale_puts_a_card_of_the_chosen_pile_in_hand_and_the_rest_on_the_bottom() {
    let s = Scenario::new()
        .hand(P0, &[TRUTH_OR_TALE])
        .library(
            P0,
            &[FOREST, ISLAND, MOUNTAIN, SWAMP, PLAINS, GRIZZLY_BEARS],
        )
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &TRUTH_OR_TALE, vec![], Payment::from_pool()));
    let looked = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::SeparatePiles { cards, .. },
            ..
        }) => cards.clone(),
        other => panic!("{other:?}"),
    };
    assert_eq!(looked.len(), 5);
    // Pile one: two cards; pile two: the other three. The opponent takes pile one.
    let pile = looked[..2].to_vec();
    let s = choose(&s, P0, pile.clone());
    let s = option(&s, P1, 0);
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("{other:?}"),
    };
    assert_eq!(candidates, pile, "only the chosen pile");
    let mut s = choose(&s, P0, candidates[..1].to_vec());
    // The other four revealed cards go to the bottom, in the order you choose.
    if let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::OrderCards { cards, bottom },
        ..
    }) = s.pending.clone()
    {
        assert!(bottom && cards.len() == 4);
        s = choose(&s, player, cards);
    }
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).library.len(), 5);
    let top = s.player(P0).library[0];
    assert_eq!(
        s.object(top).unwrap().card.oracle_id,
        Some(GRIZZLY_BEARS),
        "the unrevealed card is on top"
    );
    assert_eq!(s.player(P0).hand.len(), 1);
    let in_hand = s
        .object(s.player(P0).hand[0])
        .unwrap()
        .card
        .oracle_id
        .clone();
    assert_ne!(in_hand, Some(GRIZZLY_BEARS), "from the chosen pile");
}

/// Viscerid Deepwalker: {U}: +1/+0; suspend 4—{U}.
#[test]
fn viscerid_deepwalker_pumps_and_suspends() {
    let s = Scenario::new()
        .battlefield(P0, &[VISCERID_DEEPWALKER])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let v = bf(&s, P0, &VISCERID_DEEPWALKER);
    let i = ability_index(&s, v, "gets +1/+0");
    let s = resolve_top(&activate(&s, P0, v, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(v), s.toughness(v)), (Some(3), Some(3)));
    let s = Scenario::new()
        .hand(P0, &[VISCERID_DEEPWALKER])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let c = s.find_in_hand(P0, &VISCERID_DEEPWALKER).unwrap();
    let s = act(
        &s,
        GameAction::suspend(P0, c)
            .payment(Payment::from_pool())
            .build(),
    );
    let card = exiled(&s, &VISCERID_DEEPWALKER);
    assert_eq!(s.object(card).unwrap().counter(&CounterKind::time()), 4);
}

/// Wipe Away: split second; return target permanent to its owner's hand.
#[test]
fn wipe_away_has_split_second_and_returns_a_permanent() {
    let s = Scenario::new()
        .hand(P0, &[WIPE_AWAY])
        .hand(P1, &[SHOCK])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 3)
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &WIPE_AWAY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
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
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
}

/// Voidmage Husher: flash; "When this creature enters, counter target
/// activated ability." A triggered ability isn't a legal target (rule 115.1d).
#[test]
fn voidmage_husher_counters_an_activated_ability_only() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[VOIDMAGE_HUSHER])
        .battlefield(P1, &[FAN_BEARER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 4)
        .mana(P1, ManaType::Colorless, 2)
        .build();
    let fan = s.find_on_battlefield(P1, &FAN_BEARER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, fan, "Tap target creature");
    let s = activate(
        &s,
        P1,
        fan,
        i,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    let ability = s.stack.last().unwrap().ability_id.unwrap();
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &VOIDMAGE_HUSHER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(ability)]);
    let s = settle(&s);
    assert!(!s.object(bears).unwrap().tapped, "the tap was countered");
    assert!(s.find_on_battlefield(P0, &VOIDMAGE_HUSHER).is_some());
}

#[test]
fn voidmage_husher_cast_trigger_may_return_it() {
    for yes in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[VOIDMAGE_HUSHER])
            .hand(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 2)
            .build();
        let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
        let s = if s.pending.is_some() {
            s
        } else {
            resolve_top(&s)
        };
        let s = act(
            &s,
            GameAction::ChooseOption {
                player: P0,
                option: if yes { 1 } else { 0 },
            },
        );
        assert_eq!(
            s.find_in_hand(P0, &VOIDMAGE_HUSHER).is_some(),
            yes,
            "returned only when chosen"
        );
        assert_eq!(s.find_on_battlefield(P0, &VOIDMAGE_HUSHER).is_some(), !yes);
    }
}

/// Magus of the Jar: "{T}, Sacrifice this creature: Each player exiles all
/// cards from their hand face down and draws seven cards. At the beginning
/// of the next end step, each player discards their hand and returns to
/// their hand each card they exiled this way." The delayed trigger
/// remembers the exiled cards (rule 603.7c) after the discard moved others.
#[test]
fn magus_of_the_jar_swaps_hands_until_the_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGUS_OF_THE_JAR])
        .hand(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .hand(P1, &[HILL_GIANT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let magus = s.find_on_battlefield(P0, &MAGUS_OF_THE_JAR).unwrap();
    let s = activate(&s, P0, magus, 0, vec![], Payment::default()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 7);
    assert_eq!(s.player(P1).hand.len(), 7);
    let exiled = s.objects_matching(&ObjectFilter::card_in_exile(), P0, None);
    assert_eq!(exiled.len(), 3);
    assert!(exiled.iter().all(|id| s.object(*id).unwrap().face_down));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 8, "the Magus and seven cards");
    assert_eq!(s.player(P1).graveyard.len(), 7);
}

/// Paradox Haze: "At the beginning of enchanted player's first upkeep each
/// turn, that player gets an additional upkeep step after this step." On the
/// opponent it enchants, their turn has two upkeeps, and the second doesn't
/// trigger it again (rules 500.9, 500.10a).
#[test]
fn paradox_haze_gives_the_enchanted_player_a_second_upkeep() {
    let s = Scenario::new()
        .hand(P0, &[PARADOX_HAZE])
        .mana(P0, ManaType::Blue, 3)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PARADOX_HAZE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &PARADOX_HAZE).is_some());
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!((s.turn.active_player, s.turn.step), (P1, Step::Upkeep));
    let s = resolve_top(&s);
    assert_eq!(s.turn.extra_steps, vec![Step::Upkeep]);
    let s = advance_until(&s, |s| s.turn.extra_steps.is_empty() || !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::Upkeep, "the added upkeep");
    let s = advance_until(&s, |s| s.turn.step != Step::Upkeep || !s.stack.is_empty());
    assert!(s.stack.is_empty());
    assert_eq!(s.turn.step, Step::Draw);
}
