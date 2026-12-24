//! Behaviour tests for the colorless Future Sight (FUT) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Darksteel Garrison: "Fortify {3}"; "Fortified land has indestructible";
/// "Whenever fortified land becomes tapped, target creature gets +1/+1
/// until end of turn."
#[test]
fn darksteel_garrison_fortifies_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[DARKSTEEL_GARRISON, FOREST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let garrison = s.find_on_battlefield(P0, &DARKSTEEL_GARRISON).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let fortify = ability_index(&s, garrison, "Fortify");
    assert!(
        activate(
            &s,
            P0,
            garrison,
            fortify,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "only a land"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            garrison,
            fortify,
            vec![Target::Object(forest)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(garrison).unwrap().attached_to, Some(forest));
    assert!(s.has_keyword(forest, Keyword::Indestructible));
    // Tapping the Forest for mana: the trigger targets the Bears.
    let s = act(&s, GameAction::activate(P0, forest, 0).build());
    let s = match &s.pending {
        Some(_) => choose_targets(&s, P0, vec![Target::Object(bears)]),
        None => s,
    };
    let s = resolve_top(&s);
    assert_eq!(s.power(bears), Some(3));
}

/// Cloud Key: "As this artifact enters, choose artifact, creature,
/// enchantment, instant, or sorcery." "Spells you cast of the chosen type
/// cost {1} less to cast." Land isn't offered; with creature chosen, Hill
/// Giant costs {2}{R}.
#[test]
fn cloud_key_discounts_the_chosen_type() {
    let s = Scenario::new()
        .hand(P0, &[CLOUD_KEY, HILL_GIANT])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &CLOUD_KEY, vec![], Payment::from_pool()));
    assert_prompt_readable("Cloud Key", &s);
    let Some(Decision::EnterChoice { options, .. }) = &s.pending else {
        panic!("expected the type choice, got {:?}", s.pending);
    };
    assert_eq!(options.len(), 5);
    assert!(!options.iter().any(|o| o == "Land"));
    let s = name(&s, P0, "Creature");
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .add_to(&s);
    let s = cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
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

/// Coalition Relic: taps for any color; {T} stores a charge counter; at the
/// beginning of your first main phase the counters come off and give that
/// much mana, each of any color.
#[test]
fn coalition_relic_charges_and_releases_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[COALITION_RELIC])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let relic = bf(&s, P0, &COALITION_RELIC);
    let charge = ability_index(&s, relic, "charge counter");
    let tapped = activate_for_mana(&s, P0, relic, 0, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::Red), 1);
    let mut s = settle(&activate(&s, P0, relic, charge, vec![], Payment::default()).unwrap());
    let charge_kind = CounterKind::Named("charge".into());
    assert_eq!(s.object(relic).unwrap().counter(&charge_kind), 1);
    // A second charge on a later turn: untap and charge again.
    let turn = s.turn.number;
    s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > turn && s.turn.step == Step::Upkeep
    });
    let relic = bf(&s, P0, &COALITION_RELIC);
    s = settle(&activate(&s, P0, relic, charge, vec![], Payment::default()).unwrap());
    assert_eq!(s.object(relic).unwrap().counter(&charge_kind), 2);
    s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    });
    s = resolve_top(&s);
    assert_eq!(s.object(relic).unwrap().counter(&charge_kind), 0);
    // One color per counter removed, chosen separately: white, then blue.
    s = option(&s, P0, 0);
    s = option(&s, P0, 1);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert_eq!(s.player(P0).mana_pool.total(), 2);
}

/// Coalition Relic's trigger is only the first main phase, and with no
/// charge counters it gives nothing.
#[test]
fn coalition_relic_without_counters_adds_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[COALITION_RELIC])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let turn = s.turn.number;
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > turn && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// Epochrasite: cast from hand it is a plain 1/1; when it dies it is exiled
/// with three time counters and suspended, and cast from exile (not from
/// hand) it enters with three +1/+1 counters and haste.
#[test]
fn epochrasite_dies_into_suspend_and_returns_bigger() {
    let s = Scenario::new()
        .hand(P0, &[EPOCHRASITE, LIGHTNING_BOLT])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Red, 1)
        .library(P0, &[FOREST; 12])
        .library(P1, &[FOREST; 12])
        .build();
    let s = resolve_top(&cast(&s, P0, &EPOCHRASITE, vec![], Payment::from_pool()));
    let e = bf(&s, P0, &EPOCHRASITE);
    assert_eq!((s.power(e), s.toughness(e)), (Some(1), Some(1)));
    let mut s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(e)],
        Payment::from_pool(),
    ));
    let card = exiled(&s, &EPOCHRASITE);
    assert_eq!(
        s.object(card).unwrap().counter(&CounterKind::time()),
        3,
        "exiled with three time counters"
    );
    for _ in 0..3 {
        let turn = s.turn.number;
        s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.number > turn && !s.stack.is_empty()
        });
        s = resolve_top(&s);
    }
    let s = resolve_top(&s);
    let card = exiled(&s, &EPOCHRASITE);
    let s = resolve_top(&cast_from(&s, P0, card, vec![], free()).unwrap());
    let e = bf(&s, P0, &EPOCHRASITE);
    assert_eq!((s.power(e), s.toughness(e)), (Some(4), Some(4)));
    assert!(s.has_keyword(e, Keyword::Haste));
}

/// Epochrasite put onto the battlefield without being cast (Reanimate)
/// also enters with three +1/+1 counters.
#[test]
fn epochrasite_reanimated_enters_with_counters() {
    let s = Scenario::new()
        .hand(P0, &[REANIMATE])
        .graveyard(P0, &[EPOCHRASITE])
        .mana(P0, ManaType::Black, 1)
        .build();
    let card = s.find_in_graveyard(P0, &EPOCHRASITE).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &REANIMATE,
        vec![Target::Object(card)],
        Payment::from_pool(),
    ));
    let e = bf(&s, P0, &EPOCHRASITE);
    assert_eq!((s.power(e), s.toughness(e)), (Some(4), Some(4)));
}

/// Sliversmith: {1}, {T}, discard a card: a 1/1 colorless Sliver artifact
/// creature token named Metallic Sliver.
#[test]
fn sliversmith_makes_a_metallic_sliver() {
    let s = Scenario::new()
        .battlefield(P0, &[SLIVERSMITH])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let smith = bf(&s, P0, &SLIVERSMITH);
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert!(activate(&s, P0, smith, 0, vec![], Payment::from_pool()).is_err());
    let pay = Payment {
        additional: vec![AdditionalCost::Discard(bears)],
        ..Payment::from_pool()
    };
    let s = settle(&activate(&s, P0, smith, 0, vec![], pay).unwrap());
    let sliver = s
        .permanents()
        .find(|o| o.card.name == "Metallic Sliver")
        .map(|o| o.id)
        .unwrap();
    assert_eq!((s.power(sliver), s.toughness(sliver)), (Some(1), Some(1)));
    assert!(s.object(smith).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let cost = s.object(sliver).unwrap().card.mana_cost.clone();
    assert_eq!(cost.map_or(0, |c| c.mana_value()), 0);
}

/// Soultether Golem: vanishing 1; another creature you control entering
/// adds a time counter (an opponent's doesn't); the last counter off
/// sacrifices it.
#[test]
fn soultether_golem_grows_its_clock_with_your_creatures() {
    let s = Scenario::new()
        .hand(P0, &[SOULTETHER_GOLEM, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Green, 2)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOULTETHER_GOLEM,
        vec![],
        Payment::from_pool(),
    ));
    let g = bf(&s, P0, &SOULTETHER_GOLEM);
    assert_eq!(s.object(g).unwrap().counter(&CounterKind::time()), 1);
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &GRIZZLY_BEARS,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.object(g).unwrap().counter(&CounterKind::time()), 2);
    // Upkeep: one counter off, the Golem stays.
    let turn = s.turn.number;
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > turn && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert_eq!(s.object(g).unwrap().counter(&CounterKind::time()), 1);
    // Another upkeep: the last counter comes off and it is sacrificed.
    let turn = s.turn.number;
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > turn && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &SOULTETHER_GOLEM).is_none());
    assert!(s.find_in_graveyard(P0, &SOULTETHER_GOLEM).is_some());
}

#[test]
fn soultether_golem_ignores_an_opponents_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::PrecombatMain)
        .battlefield(P0, &[SOULTETHER_GOLEM])
        .counters(P0, &SOULTETHER_GOLEM, CounterKind::time(), 1)
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = settle(&cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let g = bf(&s, P0, &SOULTETHER_GOLEM);
    assert_eq!(s.object(g).unwrap().counter(&CounterKind::time()), 1);
}

/// Sword of the Meek: equipped creature gets +1/+2 for equip {2}; whenever a
/// 1/1 creature you control enters and it is in your graveyard, you may
/// return it attached to that creature (not for a bigger creature or an
/// opponent's).
#[test]
fn sword_of_the_meek_equips() {
    let s = Scenario::new()
        .battlefield(P0, &[SWORD_OF_THE_MEEK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let sword = bf(&s, P0, &SWORD_OF_THE_MEEK);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, sword, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sword,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(4)));
}

#[test]
fn sword_of_the_meek_returns_for_a_one_one_creature() {
    for (card, cast_by_you, returns) in [
        (LLANOWAR_ELVES, true, true),
        (GRIZZLY_BEARS, true, false),
        (LLANOWAR_ELVES, false, false),
    ] {
        let (active, step) = if cast_by_you {
            (P0, Step::PrecombatMain)
        } else {
            (P1, Step::PrecombatMain)
        };
        let s = Scenario::new()
            .active_player(active)
            .step(step)
            .graveyard(P0, &[SWORD_OF_THE_MEEK])
            .hand(active, std::slice::from_ref(&card))
            .mana(active, ManaType::Green, 2)
            .build();
        let mut s = settle(&cast(&s, active, &card, vec![], Payment::from_pool()));
        if let Some(Decision::EffectChoice { .. }) = &s.pending {
            s = option(&s, P0, 1);
            s = settle(&s);
        }
        let on_bf = s.find_on_battlefield(P0, &SWORD_OF_THE_MEEK);
        assert_eq!(on_bf.is_some(), returns, "{card}, yours: {cast_by_you}");
        if let Some(sword) = on_bf {
            let host = bf(&s, P0, &LLANOWAR_ELVES);
            assert_eq!(s.object(sword).unwrap().attached_to, Some(host));
            assert_eq!((s.power(host), s.toughness(host)), (Some(2), Some(3)));
        }
    }
}

/// Sword of the Meek: if the creature is gone when the trigger resolves, the
/// Sword still returns, unattached.
#[test]
fn sword_of_the_meek_returns_unattached_if_the_creature_left() {
    let s = Scenario::new()
        .graveyard(P0, &[SWORD_OF_THE_MEEK])
        .hand(P0, &[LLANOWAR_ELVES, SHOCK])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &LLANOWAR_ELVES, vec![], Payment::from_pool()));
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    assert_eq!(s.stack.len(), 1, "the Sword's trigger");
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(elves)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &LLANOWAR_ELVES).is_some());
    let mut s = resolve_top(&s);
    if let Some(Decision::EffectChoice { .. }) = &s.pending {
        s = option(&s, P0, 1);
    }
    let s = settle(&s);
    let sword = bf(&s, P0, &SWORD_OF_THE_MEEK);
    assert_eq!(s.object(sword).unwrap().attached_to, None);
}

/// Veilstone Amulet: after you cast a spell, your creatures can't be
/// targeted by opponents' spells or abilities this turn, including those
/// that enter later; your face still can be.
#[test]
fn veilstone_amulet_protects_your_creatures_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[VEILSTONE_AMULET, GRIZZLY_BEARS])
        .battlefield(P1, &[PRODIGAL_SORCERER])
        .hand(P0, &[LLANOWAR_ELVES])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Green, 1)
        .mana(P1, ManaType::Red, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let shock = s.find_in_hand(P1, &SHOCK).unwrap();
    // Before any spell this turn: targetable.
    let s = act(&s, GameAction::pass(P0));
    assert!(
        cast_from(
            &s,
            P1,
            shock,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_ok()
    );
    let s = Scenario::new()
        .battlefield(P0, &[VEILSTONE_AMULET, GRIZZLY_BEARS])
        .battlefield(P1, &[PRODIGAL_SORCERER])
        .hand(P0, &[LLANOWAR_ELVES])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Green, 1)
        .mana(P1, ManaType::Red, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let sorcerer = bf(&s, P1, &PRODIGAL_SORCERER);
    let shock = s.find_in_hand(P1, &SHOCK).unwrap();
    let s = cast(&s, P0, &LLANOWAR_ELVES, vec![], Payment::from_pool());
    // The trigger resolves first, then the Elves enter.
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let s = if s.priority == Some(P1) {
        s
    } else {
        act(&s, GameAction::pass(P0))
    };
    for target in [bears, elves] {
        assert!(
            cast_from(
                &s,
                P1,
                shock,
                vec![Target::Object(target)],
                Payment::from_pool()
            )
            .is_err(),
            "spell on a creature"
        );
        let i = ability_index(&s, sorcerer, "1 damage");
        assert!(
            activate(
                &s,
                P1,
                sorcerer,
                i,
                vec![Target::Object(target)],
                Payment::default()
            )
            .is_err(),
            "ability on a creature"
        );
    }
    assert!(
        cast_from(
            &s,
            P1,
            shock,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Whetwheel: {X}{X}, {T}: target player mills X cards; morph {3}.
#[test]
fn whetwheel_mills_x_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[WHETWHEEL])
        .mana(P0, ManaType::Colorless, 6)
        .unknown_library(P1, 10)
        .build();
    let w = bf(&s, P0, &WHETWHEEL);
    let s = resolve_top(
        &act_x(&s, P0, w, 0, vec![Target::Player(P1)], 2).expect("activates with X = 2"),
    );
    assert_eq!(s.player(P1).library.len(), 8);
    assert_eq!(s.player(P0).mana_pool.total(), 2, "{{X}}{{X}} cost 4 mana");
}

fn act_x(
    s: &GameState,
    player: PlayerId,
    source: ObjectId,
    ability: usize,
    targets: Vec<Target>,
    x: u32,
) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::activate(player, source, ability)
            .targets(targets)
            .payment(Payment::from_pool())
            .x(x)
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Whetwheel: morph {3}: cast face down for {3} as a 2/2 creature, turned
/// face up for {3} as the artifact again.
#[test]
fn whetwheel_morphs() {
    let s = Scenario::new()
        .hand(P0, &[WHETWHEEL])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let card = s.find_in_hand(P0, &WHETWHEEL).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment {
                alternative: Some(AlternativeCost::Morph),
                ..Payment::from_pool()
            })
            .build(),
    ));
    assert_eq!(s.player(P0).mana_pool.total(), 3);
    let id = *s.battlefield.last().unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id)
            .payment(Payment {
                alternative: Some(AlternativeCost::Morph),
                ..Payment::from_pool()
            })
            .build(),
    );
    assert!(s.object(id).unwrap().card.name == "Whetwheel");
    assert_eq!(s.power(id), None, "an artifact, no longer a creature");
}
