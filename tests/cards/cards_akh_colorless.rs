//! Behaviour tests for the colourless Amonkhet (AKH) cards, each checked
//! against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Resolves everything on the stack, stopping at a pending decision.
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

fn bricks(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::Named("brick".into()))
}

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

/// Whether casting `card` with exactly `mana` in the pool is accepted.
fn castable(card: &OracleId, on_battlefield: &[OracleId], kind: ManaType, mana: u32) -> bool {
    let s = Scenario::new()
        .battlefield(P0, on_battlefield)
        .hand(P0, std::slice::from_ref(card))
        .mana(P0, kind, mana)
        .build();
    try_cast(&s, P0, card, vec![], Payment::from_pool()).is_ok()
}

// ----- The Monuments -----------------------------------------------------------------------

/// Each Monument: creature spells of its colour cost {1} less.
#[test]
fn monuments_make_creature_spells_of_their_colour_cheaper() {
    // (monument, creature, mana type, cost of the creature)
    let table = [
        (BONTUS_MONUMENT, CURSED_MINOTAUR, ManaType::Black, 3),
        (HAZORETS_MONUMENT, DEFIANT_KHENRA, ManaType::Red, 2),
        (KEFNETS_MONUMENT, ANCIENT_CRAB, ManaType::Blue, 3),
        (OKETRAS_MONUMENT, TRUEHEART_DUELIST, ManaType::White, 2),
        (RHONASS_MONUMENT, COLOSSAPEDE, ManaType::Green, 5),
    ];
    for (monument, creature, kind, cost) in table {
        assert!(
            !castable(&creature, &[], kind, cost - 1),
            "needs the full cost without the Monument"
        );
        assert!(
            castable(&creature, std::slice::from_ref(&monument), kind, cost - 1),
            "{{1}} less with the Monument"
        );
        assert!(
            !castable(&creature, std::slice::from_ref(&monument), kind, cost - 2),
            "only {{1}} less"
        );
    }
    // Only its own colour.
    assert!(!castable(
        &GRIZZLY_BEARS,
        &[BONTUS_MONUMENT],
        ManaType::Green,
        1
    ));
}

#[test]
fn bontus_monument_drains_for_any_creature_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[BONTUS_MONUMENT])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn hazorets_monument_may_loot_when_you_cast_a_creature_spell() {
    for (pays, drew) in [(true, true), (false, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[HAZORETS_MONUMENT])
            .hand(P0, &[GRIZZLY_BEARS, FOREST])
            .library(P0, &[MOUNTAIN])
            .mana(P0, ManaType::Green, 2)
            .build();
        let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
        let s = resolve_top(&s);
        let s = if pays {
            let forest = s.find_in_hand(P0, &FOREST).unwrap();
            choose(&s, P0, vec![forest])
        } else {
            choose(&s, P0, vec![])
        };
        assert_eq!(s.find_in_hand(P0, &MOUNTAIN).is_some(), drew);
    }
}

#[test]
fn kefnets_monument_freezes_an_opposing_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[KEFNETS_MONUMENT])
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = settle(&s);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert!(s.object(angel).unwrap().tapped, "doesn't untap");
}

#[test]
fn oketras_monument_makes_a_warrior_for_each_creature_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[OKETRAS_MONUMENT])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(count_named(&s, P0, "Warrior Token"), 1);
}

#[test]
fn rhonass_monument_pumps_a_creature_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[RHONASS_MONUMENT, SAVANNAH_LIONS])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = choose_targets(&s, P0, vec![Target::Object(lions)]);
    let s = settle(&s);
    assert_eq!(stats(&s, lions), (Some(4), Some(3)));
    assert!(s.has_keyword(lions, Keyword::Trample));
    // The creature spell can't be its own target.
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(stats(&s, bears), (Some(2), Some(2)));
}

// ----- Edifice of Authority ----------------------------------------------------------------

// ----- Embalmer's Tools --------------------------------------------------------------------

#[test]
fn embalmers_tools_reduce_embalm_and_mill_by_tapping_a_zombie() {
    // Embalm {4}{W} becomes {3}{W}.
    let build = |white: u32| {
        Scenario::new()
            .battlefield(P0, &[EMBALMERS_TOOLS])
            .graveyard(P0, &[UNWAVERING_INITIATE])
            .mana(P0, ManaType::White, white)
            .build()
    };
    let s = build(4);
    let card = s.find_in_graveyard(P0, &UNWAVERING_INITIATE).unwrap();
    let i = ability_index(&s, card, "Embalm");
    assert!(activate(&s, P0, card, i, vec![], Payment::from_pool()).is_ok());
    let s = build(3);
    let card = s.find_in_graveyard(P0, &UNWAVERING_INITIATE).unwrap();
    assert!(activate(&s, P0, card, i, vec![], Payment::from_pool()).is_err());

    let s = Scenario::new()
        .battlefield(P0, &[EMBALMERS_TOOLS, THOSE_WHO_SERVE])
        .unknown_library(P1, 5)
        .build();
    let tools = s.find_on_battlefield(P0, &EMBALMERS_TOOLS).unwrap();
    let zombie = s.find_on_battlefield(P0, &THOSE_WHO_SERVE).unwrap();
    let i = ability_index(&s, tools, "mills a card");
    let s = settle(
        &activate(
            &s,
            P0,
            tools,
            i,
            vec![Target::Player(P1)],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![zombie])],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).library.len(), 4);
    assert!(s.object(zombie).unwrap().tapped);
}

// ----- Gate to the Afterlife ---------------------------------------------------------------

#[test]
fn gate_to_the_afterlife_gains_life_and_may_loot_for_nontoken_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GATE_TO_THE_AFTERLIFE, GRIZZLY_BEARS])
        .hand(P0, &[MURDER, FOREST])
        .library(P0, &[MOUNTAIN])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 21);
    // "You may draw a card. If you do, discard a card."
    let s = option(&s, P0, 1);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

#[test]
fn gate_to_the_afterlife_fetches_the_gift_with_six_creature_cards() {
    let build = |yard: usize| {
        Scenario::new()
            .battlefield(P0, &[GATE_TO_THE_AFTERLIFE])
            .graveyard(P0, &vec![GRIZZLY_BEARS; yard])
            .library(P0, &[FOREST, GOD_PHARAOHS_GIFT])
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let s = build(5);
    let gate = s.find_on_battlefield(P0, &GATE_TO_THE_AFTERLIFE).unwrap();
    let i = ability_index(&s, gate, "God-Pharaoh's Gift");
    assert!(activate(&s, P0, gate, i, vec![], Payment::from_pool()).is_err());
    let s = build(6);
    let s = settle(&activate(&s, P0, gate, i, vec![], Payment::from_pool()).unwrap());
    let mut s = s;
    for _ in 0..3 {
        let is_cards = matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { .. },
                ..
            })
        );
        if is_cards || s.pending.is_none() {
            break;
        }
        s = option(&s, P0, 2);
    }
    let gift = find_in_library(&s, P0, &GOD_PHARAOHS_GIFT).unwrap();
    let s = choose(&s, P0, vec![gift]);
    assert!(s.find_on_battlefield(P0, &GOD_PHARAOHS_GIFT).is_some());
    assert!(s.find_in_graveyard(P0, &GATE_TO_THE_AFTERLIFE).is_some());
}

// ----- Honed Khopesh -----------------------------------------------------------------------

#[test]
fn honed_khopesh_equips_for_one() {
    let s = Scenario::new()
        .battlefield(P0, &[HONED_KHOPESH, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let khopesh = s.find_on_battlefield(P0, &HONED_KHOPESH).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, khopesh, "Equip");
    let s = settle(
        &activate(
            &s,
            P0,
            khopesh,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(stats(&s, bears), (Some(3), Some(3)));
}

// ----- Luxa River Shrine -------------------------------------------------------------------

// ----- Oracle's Vault ----------------------------------------------------------------------

// ----- Pyramid of the Pantheon -------------------------------------------------------------

// ----- Throne of the God-Pharaoh -----------------------------------------------------------

#[test]
fn throne_of_the_god_pharaoh_drains_for_tapped_creatures_at_your_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[THRONE_OF_THE_GOD_PHARAOH])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 18);
}

// ----- Watchers of the Dead ----------------------------------------------------------------

#[test]
fn watchers_of_the_dead_leaves_each_opponent_two_graveyard_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[WATCHERS_OF_THE_DEAD])
        .graveyard(P1, &[FOREST, MOUNTAIN, PLAINS, SWAMP])
        .graveyard(P0, &[ISLAND])
        .build();
    let watchers = s.find_on_battlefield(P0, &WATCHERS_OF_THE_DEAD).unwrap();
    assert_eq!(stats(&s, watchers), (Some(2), Some(2)));
    let i = ability_index(&s, watchers, "chooses two cards");
    let s = settle(&activate(&s, P0, watchers, i, vec![], Payment::default()).unwrap());
    let keep: Vec<ObjectId> = s.player(P1).graveyard[..2].to_vec();
    let s = choose(&s, P1, keep);
    assert_eq!(s.player(P1).graveyard.len(), 2);
    assert_eq!(s.exile.len(), 3, "this creature and the other two");
    assert_eq!(
        s.player(P0).graveyard.len(),
        1,
        "your own graveyard is untouched"
    );
}

#[test]
fn watchers_of_the_dead_exiles_nothing_from_a_small_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[WATCHERS_OF_THE_DEAD])
        .graveyard(P1, &[FOREST, MOUNTAIN])
        .build();
    let watchers = s.find_on_battlefield(P0, &WATCHERS_OF_THE_DEAD).unwrap();
    let i = ability_index(&s, watchers, "chooses two cards");
    let s = settle(&activate(&s, P0, watchers, i, vec![], Payment::default()).unwrap());
    let s = if s.pending.is_some() {
        let all = s.player(P1).graveyard.clone();
        choose(&s, P1, all)
    } else {
        s
    };
    assert_eq!(s.player(P1).graveyard.len(), 2);
}

#[test]
fn edifice_of_authority_locks_a_creature_down_with_three_bricks() {
    let s = Scenario::new()
        .battlefield(P0, &[EDIFICE_OF_AUTHORITY])
        .counters(
            P0,
            &EDIFICE_OF_AUTHORITY,
            CounterKind::Named("brick".into()),
            3,
        )
        .battlefield(P1, &[FAN_BEARER])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P1, ManaType::Colorless, 2)
        .build();
    let edifice = s.find_on_battlefield(P0, &EDIFICE_OF_AUTHORITY).unwrap();
    let fan = s.find_on_battlefield(P1, &FAN_BEARER).unwrap();
    // The abilities share a text prefix: find the second by its condition text.
    let i = ability_index(&s, edifice, "Until your next turn");
    let s = settle(
        &activate(
            &s,
            P0,
            edifice,
            i,
            vec![Target::Object(fan)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let tap = ability_index(&s, fan, "Tap target creature");
    let s = act(&s, GameAction::pass(P0));
    assert!(
        activate(
            &s,
            P1,
            fan,
            tap,
            vec![Target::Object(edifice)],
            Payment::from_pool()
        )
        .is_err()
    );
    // Without three bricks it isn't allowed.
    let s = Scenario::new()
        .battlefield(P0, &[EDIFICE_OF_AUTHORITY])
        .battlefield(P1, &[FAN_BEARER])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let edifice = s.find_on_battlefield(P0, &EDIFICE_OF_AUTHORITY).unwrap();
    let fan = s.find_on_battlefield(P1, &FAN_BEARER).unwrap();
    let i = ability_index(&s, edifice, "Until your next turn");
    assert!(
        activate(
            &s,
            P0,
            edifice,
            i,
            vec![Target::Object(fan)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn edifice_of_authority_stops_an_attacker_and_adds_bricks() {
    let s = Scenario::new()
        .battlefield(P0, &[EDIFICE_OF_AUTHORITY])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .active_player(P1)
        .build();
    let edifice = s.find_on_battlefield(P0, &EDIFICE_OF_AUTHORITY).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, edifice, "can't attack this turn");
    // On the opponent's turn: the Bears can't attack.
    let s = act(&s, GameAction::pass(P1));
    let s = settle(
        &activate(
            &s,
            P0,
            edifice,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(bricks(&s, edifice), 1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(
                P1,
                vec![AttackDeclaration {
                    attacker: bears,
                    target: AttackTarget::Player(P0)
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

#[test]
fn luxa_river_shrine_gains_life_and_improves_with_bricks() {
    let s = Scenario::new()
        .battlefield(P0, &[LUXA_RIVER_SHRINE])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let shrine = s.find_on_battlefield(P0, &LUXA_RIVER_SHRINE).unwrap();
    let small = ability_index(&s, shrine, "You gain 1 life");
    let big = ability_index(&s, shrine, "You gain 2 life");
    assert!(activate(&s, P0, shrine, big, vec![], Payment::default()).is_err());
    let s = settle(&activate(&s, P0, shrine, small, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(bricks(&s, shrine), 1);
    let s = Scenario::new()
        .battlefield(P0, &[LUXA_RIVER_SHRINE])
        .counters(
            P0,
            &LUXA_RIVER_SHRINE,
            CounterKind::Named("brick".into()),
            3,
        )
        .build();
    let shrine = s.find_on_battlefield(P0, &LUXA_RIVER_SHRINE).unwrap();
    let s = settle(&activate(&s, P0, shrine, big, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn oracles_vault_exiles_a_card_you_may_play_and_adds_a_brick() {
    let s = Scenario::new()
        .battlefield(P0, &[ORACLES_VAULT])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let vault = s.find_on_battlefield(P0, &ORACLES_VAULT).unwrap();
    let i = ability_index(&s, vault, "you may play that card. Put");
    let s = settle(&activate(&s, P0, vault, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(bricks(&s, vault), 1);
    assert_eq!(s.exile.len(), 1);
    let exiled = s.exile[0];
    let s = settle(&cast_from(&s, P0, exiled, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn oracles_vault_plays_free_with_three_bricks() {
    let s = Scenario::new()
        .battlefield(P0, &[ORACLES_VAULT])
        .counters(P0, &ORACLES_VAULT, CounterKind::Named("brick".into()), 3)
        .library(P0, &[SERRA_ANGEL, FOREST])
        .build();
    let vault = s.find_on_battlefield(P0, &ORACLES_VAULT).unwrap();
    let i = ability_index(&s, vault, "without paying its mana cost");
    let s = settle(&activate(&s, P0, vault, i, vec![], Payment::default()).unwrap());
    let exiled = s.exile[0];
    let s = settle(&cast_from(&s, P0, exiled, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    // Without the bricks it can't be used.
    let s = Scenario::new()
        .battlefield(P0, &[ORACLES_VAULT])
        .library(P0, &[FOREST])
        .build();
    let vault = s.find_on_battlefield(P0, &ORACLES_VAULT).unwrap();
    assert!(activate(&s, P0, vault, i, vec![], Payment::default()).is_err());
}

#[test]
fn pyramid_of_the_pantheon_makes_one_mana_then_three_with_bricks() {
    let s = Scenario::new()
        .battlefield(P0, &[PYRAMID_OF_THE_PANTHEON])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let pyramid = s.find_on_battlefield(P0, &PYRAMID_OF_THE_PANTHEON).unwrap();
    let (first, second) = {
        let abilities = s.abilities_of(pyramid);
        let idx: Vec<usize> = abilities
            .iter()
            .enumerate()
            .filter(|(_, a)| matches!(a, Ability::Activated(a) if a.mana_ability))
            .map(|(i, _)| i)
            .collect();
        (idx[0], idx[1])
    };
    assert!(
        activate_for_mana(&s, P0, pyramid, second, Payment::default(), ManaType::Red).is_err(),
        "needs three bricks"
    );
    let after =
        activate_for_mana(&s, P0, pyramid, first, Payment::from_pool(), ManaType::Red).unwrap();
    assert_eq!(after.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(bricks(&after, pyramid), 1);
    let s = Scenario::new()
        .battlefield(P0, &[PYRAMID_OF_THE_PANTHEON])
        .counters(
            P0,
            &PYRAMID_OF_THE_PANTHEON,
            CounterKind::Named("brick".into()),
            3,
        )
        .build();
    let pyramid = s.find_on_battlefield(P0, &PYRAMID_OF_THE_PANTHEON).unwrap();
    let s =
        activate_for_mana(&s, P0, pyramid, second, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 3);
}
