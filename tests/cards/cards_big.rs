//! Behaviour tests for The Big Score (BIG) cards and tokens: each test casts,
//! activates, triggers or attacks and checks the result against the oracle
//! text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The Map token: "{1}, {T}, Sacrifice this artifact: Target creature you
/// control explores. Activate only as a sorcery." A land goes to the hand; a
/// nonland card puts the +1/+1 counter on the target (not on the Map).
#[test]
fn map_token_makes_the_target_explore() {
    let map = || mtg_engine::cards::tokens::token(&mtg_engine::cards::token_ids::MAP).unwrap();
    let run = |top: OracleId| {
        let s = Scenario::new()
            .permanent(P0, map())
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[BEAR_CUB])
            .library(P0, &[top, FOREST])
            .mana(P0, ManaType::Green, 1)
            .build();
        let map = s.find_on_battlefield_named(P0, "Map Token").unwrap();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        let i = ability_index(&s, map, "explores");
        assert!(
            activate(
                &s,
                P0,
                map,
                i,
                vec![Target::Object(theirs)],
                Payment::from_pool()
            )
            .is_err(),
            "the target is a creature you control"
        );
        let s = resolve_top(
            &activate(
                &s,
                P0,
                map,
                i,
                vec![Target::Object(bears)],
                Payment::from_pool(),
            )
            .unwrap(),
        );
        assert!(
            s.find_on_battlefield_named(P0, "Map Token").is_none(),
            "sacrificed"
        );
        (s, bears)
    };
    let (s, bears) = run(MOUNTAIN);
    assert_eq!(s.power(bears), Some(2), "a land: no counter");
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
    let (s, bears) = run(BEAR_CUB);
    assert_eq!(s.power(bears), Some(3), "a nonland card: a counter");
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_none());
    // The card may go to the graveyard or stay on top.
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.player(P0).graveyard.len(), 0);
}

/// Memory Vessel: "{T}, Exile this artifact: Each player exiles the top
/// seven cards of their library. Until your next turn, players may play
/// cards they exiled this way, and they can't play cards from their hand.
/// Activate only as a sorcery." Each player plays only their own exiled
/// cards (lands too), nothing from their hand, until P0's next turn.
#[test]
fn memory_vessel_trades_hands_for_the_top_seven() {
    let s = Scenario::new()
        .turn(3)
        .battlefield(P0, &[MEMORY_VESSEL])
        .hand(P0, &[FOREST, LIGHTNING_BOLT])
        .hand(P1, &[FOREST])
        .library(
            P0,
            &[
                MOUNTAIN,
                LIGHTNING_BOLT,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
            ],
        )
        .library(
            P1,
            &[
                PLAINS, SHOCK, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .build();
    let vessel = s.find_on_battlefield(P0, &MEMORY_VESSEL).unwrap();
    let s = resolve_top(&activate(&s, P0, vessel, 0, vec![], Payment::default()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &MEMORY_VESSEL).is_none(),
        "exiled as a cost"
    );
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(s.player(P1).library.len(), 2);
    let mine = |s: &GameState, card: &OracleId| {
        s.exile
            .iter()
            .copied()
            .find(|id| {
                s.object(*id)
                    .is_some_and(|o| o.card.oracle_id.as_ref() == Some(card) && o.owner == P0)
            })
            .unwrap()
    };
    // Not from the hand: neither a land nor a spell.
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, forest).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    // From exile: P0's own Mountain, then P0's own Bolt with it.
    let s = act(&s, GameAction::play_land(P0, mine(&s, &MOUNTAIN)).build());
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let bolt_in_hand = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            bolt_in_hand,
            vec![Target::Player(P1)],
            Payment::tap(&[mountain])
        )
        .is_err(),
        "not the Bolt in the hand"
    );
    let bolt = mine(&s, &LIGHTNING_BOLT);
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            bolt,
            vec![Target::Player(P1)],
            Payment::tap(&[mountain]),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
    // Not P1's exiled cards.
    let shock = s
        .exile
        .iter()
        .copied()
        .find(|id| {
            s.object(*id)
                .is_some_and(|o| o.card.oracle_id == Some(SHOCK))
        })
        .unwrap();
    assert!(cast_from(&s, P0, shock, vec![Target::Player(P1)], Payment::default()).is_err());
    // P1, on their turn: their own Plains from exile, not the Forest in hand.
    let mut g = Game { s };
    g.advance_to(4, Step::PrecombatMain);
    let forest = g.s.find_in_hand(P1, &FOREST).unwrap();
    assert!(
        apply(
            &g.s,
            GameAction::play_land(P1, forest).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let plains =
        g.s.exile
            .iter()
            .copied()
            .find(|id| {
                g.s.object(*id)
                    .is_some_and(|o| o.card.oracle_id == Some(PLAINS))
            })
            .unwrap();
    g.s = act(&g.s, GameAction::play_land(P1, plains).build());
    assert!(g.s.find_on_battlefield(P1, &PLAINS).is_some());
    // P0's next turn: the permissions and the restriction are over.
    g.advance_to(5, Step::PrecombatMain);
    assert!(g.s.play_permissions.is_empty());
    let forest = g.s.find_in_hand(P0, &FOREST).unwrap();
    let s = act(&g.s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Transmutation Font: "{T}: Create your choice of a Blood token, a Clue
/// token, or a Food token."
#[test]
fn transmutation_font_makes_a_blood_clue_or_food() {
    for (choice, name) in [(0, "Blood Token"), (1, "Clue Token"), (2, "Food Token")] {
        let s = Scenario::new()
            .battlefield(P0, &[TRANSMUTATION_FONT])
            .build();
        let font = s.find_on_battlefield(P0, &TRANSMUTATION_FONT).unwrap();
        let i = ability_index(&s, font, "Create your choice");
        let s = resolve_top(&activate(&s, P0, font, i, vec![], Payment::default()).unwrap());
        let s = option(&s, P0, choice);
        let token = s.find_on_battlefield_named(P0, name).unwrap();
        assert!(s.object(token).unwrap().card.is_token, "{name}");
    }
}

/// Transmutation Font: "{3}, {T}, Sacrifice three artifact tokens with
/// different names: Search your library for an artifact card, put it onto
/// the battlefield, then shuffle. Activate only as a sorcery." Two Foods
/// share a name; a Blood, a Clue and a Food pay it.
#[test]
fn transmutation_font_sacrifices_three_differently_named_tokens() {
    let token = |id| cards::token(id).unwrap();
    let s = Scenario::new()
        .battlefield(P0, &[TRANSMUTATION_FONT])
        .permanent(P0, token(&cards::token_ids::BLOOD))
        .permanent(P0, token(&cards::token_ids::CLUE))
        .permanent(P0, token(&cards::token_ids::FOOD))
        .permanent(P0, token(&cards::token_ids::FOOD))
        .mana(P0, ManaType::Colorless, 3)
        .library(P0, &[FOREST, ORNITHOPTER, FOREST])
        .build();
    let font = s.find_on_battlefield(P0, &TRANSMUTATION_FONT).unwrap();
    let i = ability_index(&s, font, "Sacrifice three");
    let named = |name: &str| -> Vec<ObjectId> {
        s.permanents()
            .filter(|o| o.card.name == name)
            .map(|o| o.id)
            .collect()
    };
    let (blood, clue, foods) = (
        named("Blood Token")[0],
        named("Clue Token")[0],
        named("Food Token"),
    );
    let paying = |ids: &[ObjectId]| Payment {
        additional: ids
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, font, i, vec![], paying(&[clue, foods[0], foods[1]])).is_err(),
        "different names"
    );
    let s =
        resolve_top(&activate(&s, P0, font, i, vec![], paying(&[blood, clue, foods[0]])).unwrap());
    assert_eq!(s.permanents().filter(|o| o.card.is_token).count(), 1);
    let thopter = find_in_library(&s, P0, &ORNITHOPTER).unwrap();
    let s = choose(&s, P0, vec![thopter]);
    assert!(s.find_on_battlefield(P0, &ORNITHOPTER).is_some());
    assert!(
        s.history
            .this_turn
            .iter()
            .any(|e| matches!(e, GameEvent::Shuffled { .. })),
        "then shuffle"
    );
}

/// Resolves everything on the stack (both players pass each time), stopping
/// at a pending decision.
fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

/// Torpor Orb: "Creatures entering don't cause abilities to trigger." A
/// creature's enters trigger doesn't happen; a noncreature's still does.
#[test]
fn torpor_orb_stops_creature_enter_triggers() {
    let run = |orb: bool| {
        let mut sc = Scenario::new()
            .hand(P0, &[THRABEN_INSPECTOR])
            .mana(P0, ManaType::White, 1);
        if orb {
            sc = sc.battlefield(P1, &[TORPOR_ORB]);
        }
        let s = sc.build();
        let s = cast(&s, P0, &THRABEN_INSPECTOR, vec![], Payment::from_pool());
        resolve_all(&s)
    };
    assert_eq!(count_named(&run(false), P0, "Clue Token"), 1);
    assert_eq!(count_named(&run(true), P0, "Clue Token"), 0);
}

/// Pest Control: "Destroy all nonland permanents with mana value 1 or
/// less." Tokens (mana value 0) die, a two-drop and lands stay.
#[test]
fn pest_control_destroys_cheap_nonland_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[THRABEN_INSPECTOR, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .permanent(P1, cards::token(&cards::token_ids::CLUE).unwrap())
        .hand(P0, &[PEST_CONTROL])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_all(&cast(&s, P0, &PEST_CONTROL, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &THRABEN_INSPECTOR).is_none());
    assert!(s.find_on_battlefield(P1, &LLANOWAR_ELVES).is_none());
    assert_eq!(count_named(&s, P1, "Clue Token"), 0);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some(), "lands stay");
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Pest Control: "Cycling {2}".
#[test]
fn pest_control_cycles() {
    let s = Scenario::new()
        .hand(P0, &[PEST_CONTROL])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &PEST_CONTROL).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let s = resolve_all(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &PEST_CONTROL).is_some());
}

/// Rest in Peace: "When this enchantment enters, exile all graveyards. If
/// a card or token would be put into a graveyard from anywhere, exile it
/// instead."
#[test]
fn rest_in_peace_exiles_graveyards_and_replaces_new_cards() {
    let s = Scenario::new()
        .graveyard(P0, &[FOREST])
        .graveyard(P1, &[MOUNTAIN])
        .hand(P0, &[REST_IN_PEACE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_all(&cast(&s, P0, &REST_IN_PEACE, vec![], Payment::from_pool()));
    assert!(s.player(P0).graveyard.is_empty());
    assert!(s.player(P1).graveyard.is_empty());
    // A creature that dies is exiled, not put into a graveyard.
    let s = Scenario::new()
        .battlefield(P0, &[REST_IN_PEACE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_all(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.player(P1).graveyard.is_empty());
    assert!(s.player(P0).graveyard.is_empty(), "the Bolt is exiled too");
    assert_eq!(s.exile.len(), 2);
}

/// Harvester of Misery: "When this creature enters, other creatures get
/// -2/-2 until end of turn." It doesn't shrink itself.
#[test]
fn harvester_of_misery_shrinks_other_creatures() {
    let s = Scenario::new()
        .hand(P0, &[HARVESTER_OF_MISERY])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &HARVESTER_OF_MISERY,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let h = s.find_on_battlefield(P0, &HARVESTER_OF_MISERY).unwrap();
    assert_eq!(s.power(h), Some(5));
}

/// Harvester of Misery: "{1}{B}, Discard this card: Target creature gets
/// -2/-2 until end of turn."
#[test]
fn harvester_of_misery_discards_for_minus_two() {
    let s = Scenario::new()
        .hand(P0, &[HARVESTER_OF_MISERY])
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let card = s.find_in_hand(P0, &HARVESTER_OF_MISERY).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, card, "Discard this card");
    let s = resolve_all(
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
    assert!(s.find_in_graveyard(P0, &HARVESTER_OF_MISERY).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// Hostile Investigator: "When this creature enters, target opponent
/// discards a card." and "Whenever one or more players discard one or more
/// cards, investigate. This ability triggers only once each turn." The
/// discard from its own trigger investigates; a second discard the same
/// turn doesn't.
#[test]
fn hostile_investigator_discards_and_investigates_once_a_turn() {
    let s = Scenario::new()
        .hand(P0, &[HOSTILE_INVESTIGATOR, PEST_CONTROL])
        .hand(P1, &[FOREST, MOUNTAIN])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HOSTILE_INVESTIGATOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_all(&s);
    let discard = s.player(P1).hand[0];
    let s = resolve_all(&choose(&s, P1, vec![discard]));
    assert_eq!(s.player(P1).graveyard.len(), 1);
    assert_eq!(count_named(&s, P0, "Clue Token"), 1, "investigated");
    // A second discard this turn (cycling): no second Clue.
    let card = s.find_in_hand(P0, &PEST_CONTROL).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let s = resolve_all(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &PEST_CONTROL).is_some());
    assert_eq!(count_named(&s, P0, "Clue Token"), 1);
}

/// Worldwalker Helm: "If you would create one or more artifact tokens,
/// instead create those tokens plus an additional Map token." One Map per
/// event. "{1}{U}, {T}: Create a token that's a copy of target artifact
/// token you control."
#[test]
fn worldwalker_helm_adds_a_map_and_copies_artifact_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[WORLDWALKER_HELM, ORNITHOPTER])
        .hand(P0, &[THRABEN_INSPECTOR])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &THRABEN_INSPECTOR,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(count_named(&s, P0, "Clue Token"), 1);
    assert_eq!(count_named(&s, P0, "Map Token"), 1);
    let helm = s.find_on_battlefield(P0, &WORLDWALKER_HELM).unwrap();
    let clue = s.find_on_battlefield_named(P0, "Clue Token").unwrap();
    let thopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let i = ability_index(&s, helm, "copy of target artifact token");
    assert!(
        activate(
            &s,
            P0,
            helm,
            i,
            vec![Target::Object(thopter)],
            Payment::from_pool()
        )
        .is_err(),
        "a token"
    );
    let s = resolve_all(
        &activate(
            &s,
            P0,
            helm,
            i,
            vec![Target::Object(clue)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(count_named(&s, P0, "Clue Token"), 2);
    assert_eq!(
        count_named(&s, P0, "Map Token"),
        2,
        "the copy gets a Map too"
    );
}

/// Oltec Matterweaver: "Whenever you cast a creature spell, choose one —
/// create a Gnome; or create a copy of target artifact token you control."
#[test]
fn oltec_matterweaver_makes_a_gnome_or_copies_a_token() {
    let s = Scenario::new()
        .battlefield(P0, &[OLTEC_MATTERWEAVER])
        .permanent(P0, cards::token(&cards::token_ids::CLUE).unwrap())
        .hand(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    // A noncreature spell doesn't trigger it.
    let bolt = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(bolt.stack.len(), 1);
    let cast_s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    // Mode one.
    let s1 = resolve_all(&option(&cast_s, P0, 0));
    assert_eq!(count_named(&s1, P0, "Gnome Token"), 1);
    // Mode two.
    let s2 = option(&cast_s, P0, 1);
    let clue = s2.find_on_battlefield_named(P0, "Clue Token").unwrap();
    let s2 = resolve_all(&choose_targets(&s2, P0, vec![Target::Object(clue)]));
    assert_eq!(count_named(&s2, P0, "Clue Token"), 2);
    assert_eq!(count_named(&s2, P0, "Gnome Token"), 0);
}

/// Molten Duplication: "Create a token that's a copy of target artifact or
/// creature you control, except it's an artifact in addition to its other
/// types. It gains haste until end of turn. Sacrifice it at the beginning
/// of the next end step."
#[test]
fn molten_duplication_copies_with_haste_and_sacrifices_it() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[MOLTEN_DUPLICATION])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &MOLTEN_DUPLICATION,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err(),
        "you control"
    );
    let s = resolve_all(&cast(
        &s,
        P0,
        &MOLTEN_DUPLICATION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let copies: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Grizzly Bears" && o.card.is_token)
        .map(|o| o.id)
        .collect();
    assert_eq!(copies.len(), 1);
    let ch = s.characteristics(copies[0]).unwrap();
    assert!(ch.types.contains(&CardType::Artifact));
    assert!(ch.types.contains(&CardType::Creature));
    assert!(s.has_keyword(copies[0], Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_all(&s);
    assert!(
        s.permanents()
            .all(|o| !(o.card.name == "Grizzly Bears" && o.card.is_token)),
        "sacrificed at the end step"
    );
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Vaultborn Tyrant: "Whenever this creature or another creature you
/// control with power 4 or greater enters, you gain 3 life and draw a
/// card."
#[test]
fn vaultborn_tyrant_gains_and_draws_for_big_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[VAULTBORN_TYRANT])
        .hand(P0, &[HARVESTER_OF_MISERY, GRIZZLY_BEARS])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &HARVESTER_OF_MISERY,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 23);
    assert_eq!(s.player(P0).library.len(), 1);
    // Power 2: nothing.
    let s = resolve_all(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 23);
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Vaultborn Tyrant's token is a copy of it as it last existed, copiable
/// values only (707.2): a Giant Growth on it doesn't come back, a 6/6.
#[test]
fn vaultborn_tyrant_copy_leaves_other_effects_behind() {
    let s = Scenario::new()
        .battlefield(P0, &[VAULTBORN_TYRANT])
        .hand(P0, &[GIANT_GROWTH, MURDER])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Black, 3)
        .library(P0, &[FOREST])
        .build();
    let ty = s.find_on_battlefield(P0, &VAULTBORN_TYRANT).unwrap();
    let s = resolve_all(&cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(ty)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(ty), Some(9));
    let s = resolve_all(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(ty)],
        Payment::from_pool(),
    ));
    let copy = s.find_on_battlefield(P0, &VAULTBORN_TYRANT).unwrap();
    assert_eq!((s.power(copy), s.toughness(copy)), (Some(6), Some(6)));
}

/// Vaultborn Tyrant: "When this creature dies, if it's not a token, create
/// a token that's a copy of it, except it's an artifact in addition to its
/// other types." The token copy dying makes nothing.
#[test]
fn vaultborn_tyrant_leaves_an_artifact_copy_unless_a_token() {
    let s = Scenario::new()
        .battlefield(P0, &[VAULTBORN_TYRANT])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .active_player(P1)
        .mana(P1, ManaType::Red, 3)
        .library(P0, &[FOREST])
        .build();
    let ty = s.find_on_battlefield(P0, &VAULTBORN_TYRANT).unwrap();
    let kill = |s: &GameState, target: ObjectId| {
        let s = cast(
            s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(target)],
            Payment::from_pool(),
        );
        resolve_all(&s)
    };
    // 6 toughness: three bolts' worth of damage is delivered by hand.
    let mut s = s;
    s.object_mut(ty).unwrap().damage = 6;
    let s = kill(&s, ty);
    assert!(s.find_in_graveyard(P0, &VAULTBORN_TYRANT).is_some());
    let copy = s.find_on_battlefield(P0, &VAULTBORN_TYRANT).unwrap();
    assert!(s.object(copy).unwrap().card.is_token);
    assert!(
        s.characteristics(copy)
            .unwrap()
            .types
            .contains(&CardType::Artifact)
    );
    // The token dies: no further copy.
    let mut s = s;
    s.object_mut(copy).unwrap().damage = 6;
    let s = kill(&s, copy);
    assert!(s.find_on_battlefield(P0, &VAULTBORN_TYRANT).is_none());
}
/// Legion Extruder: "When this artifact enters, it deals 2 damage to any
/// target."
#[test]
fn legion_extruder_deals_two_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[LEGION_EXTRUDER])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LEGION_EXTRUDER,
        vec![],
        Payment::from_pool(),
    ));
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    let s = resolve_all(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

/// Legion Extruder: "{2}, {T}, Sacrifice another artifact: Create a 3/3
/// colorless Golem artifact creature token." Another artifact: not itself.
#[test]
fn legion_extruder_sacrifices_another_artifact_for_a_golem() {
    let s = Scenario::new()
        .battlefield(P0, &[LEGION_EXTRUDER, ORNITHOPTER])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let ext = s.find_on_battlefield(P0, &LEGION_EXTRUDER).unwrap();
    let thopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let i = ability_index(&s, ext, "Golem");
    let pay_with = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, ext, i, vec![], pay_with(ext)).is_err(),
        "another artifact"
    );
    let s = resolve_all(&activate(&s, P0, ext, i, vec![], pay_with(thopter)).unwrap());
    assert!(s.find_on_battlefield(P0, &ORNITHOPTER).is_none());
    let golem = s.find_on_battlefield_named(P0, "Golem Token").unwrap();
    assert_eq!(s.power(golem), Some(3));
}

/// Simulacrum Synthesizer: "When this artifact enters, scry 2." and
/// "Whenever another artifact you control with mana value 3 or greater
/// enters, create a 0/0 Construct ... +1/+1 for each artifact you
/// control."
#[test]
fn simulacrum_synthesizer_scries_and_makes_constructs() {
    let s = Scenario::new()
        .hand(P0, &[SIMULACRUM_SYNTHESIZER])
        .library(P0, &[FOREST, MOUNTAIN, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &SIMULACRUM_SYNTHESIZER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let _s = keep_all(&s);
    // Mana value 3 or more (and not 2 or less, and not an opponent's).
    let s = Scenario::new()
        .battlefield(P0, &[SIMULACRUM_SYNTHESIZER])
        .hand(P0, &[BASALT_MONOLITH, ORNITHOPTER])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &BASALT_MONOLITH,
        vec![],
        Payment::from_pool(),
    ));
    let c = s.find_on_battlefield_named(P0, "Construct Token").unwrap();
    assert_eq!(
        s.power(c),
        Some(3),
        "the Synthesizer, the Monolith and itself"
    );
    let s = Scenario::new()
        .battlefield(P0, &[SIMULACRUM_SYNTHESIZER])
        .hand(P0, &[ORNITHOPTER])
        .build();
    let s = resolve_all(&cast(&s, P0, &ORNITHOPTER, vec![], Payment::default()));
    assert!(s.find_on_battlefield_named(P0, "Construct Token").is_none());
}

/// Greed's Gambit: ETB draw three, gain 6, three 2/1 flying Bats; the end
/// step trigger and the leaves trigger make you discard, lose life and
/// sacrifice.
#[test]
fn greeds_gambit_enters() {
    let s = Scenario::new()
        .hand(P0, &[GREEDS_GAMBIT])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_all(&cast(&s, P0, &GREEDS_GAMBIT, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P0).life, 26);
    assert_eq!(count_named(&s, P0, "Bat Token"), 3);
}

#[test]
fn greeds_gambit_end_step_and_leaving() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .battlefield(P0, &[GREEDS_GAMBIT, GRIZZLY_BEARS])
        .hand(P0, &[FOREST])
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_all(&s);
    // The only candidates are chosen automatically when exactly enough.
    let s = if s.pending.is_some() {
        let o = s.player(P0).hand[0];
        choose(&s, P0, vec![o])
    } else {
        s
    };
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).life, 18);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.player(P0).hand.is_empty());
}

/// Ancient Cornucopia: "Whenever you cast a spell that's one or more
/// colors, you may gain 1 life for each of that spell's colors. Do this
/// only once each turn." A colorless spell doesn't trigger it; a green
/// spell gains 1, a second colored spell the same turn nothing.
#[test]
fn ancient_cornucopia_gains_life_once_a_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[ANCIENT_CORNUCOPIA])
        .hand(P0, &[ORNITHOPTER, GRIZZLY_BEARS, BEAR_CUB, BOROS_CHARM])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 1)
        .build();
    let s1 = cast(&s, P0, &ORNITHOPTER, vec![], Payment::default());
    assert_eq!(s1.stack.len(), 1, "colorless: no trigger");
    let s1 = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s1.stack.len(), 2);
    let s1 = resolve_top(&s1);
    let s1 = option(&s1, P0, 1);
    assert_eq!(s1.player(P0).life, 21);
    // The second colored spell this turn: it triggers but gains nothing.
    let s2 = cast(
        &resolve_all(&s1),
        P0,
        &BEAR_CUB,
        vec![],
        Payment::from_pool(),
    );
    let s2 = resolve_top(&s2);
    assert!(s2.pending.is_none(), "nothing to decide");
    assert_eq!(s2.player(P0).life, 21);
    // Declining doesn't use it up; a two-colored spell gains 2.
    let s3 = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let s3 = option(&s3, P0, 0);
    assert_eq!(s3.player(P0).life, 20);
    let s3 = resolve_all(&s3);
    let s3 = cast_mode(
        &s3,
        P0,
        &BOROS_CHARM,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(0),
    );
    let s3 = resolve_top(&s3);
    let s3 = option(&s3, P0, 1);
    assert_eq!(s3.player(P0).life, 22);
}

/// Ancient Cornucopia: "{T}: Add one mana of any color."
#[test]
fn ancient_cornucopia_taps_for_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[ANCIENT_CORNUCOPIA])
        .build();
    let c = s.find_on_battlefield(P0, &ANCIENT_CORNUCOPIA).unwrap();
    let s = (0..4)
        .find_map(|i| activate_for_mana(&s, P0, c, i, Payment::default(), ManaType::Blue).ok())
        .expect("a mana ability");
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

/// Hides `hidden` away with Collector's Cage (Hideaway 5) and returns the
/// state and the Cage.
fn cage_with(hidden: &OracleId, creatures: &[OracleId]) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .hand(P0, &[COLLECTORS_CAGE])
        .battlefield(P0, creatures)
        .library(
            P0,
            &[hidden.clone(), PLAINS, ISLAND, SWAMP, MOUNTAIN, FOREST],
        )
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &COLLECTORS_CAGE,
        vec![],
        Payment::from_pool(),
    ));
    let card = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(hidden))
        .unwrap();
    let s = choose(&s, P0, vec![card]);
    let cage = s.find_on_battlefield(P0, &COLLECTORS_CAGE).unwrap();
    (s, cage)
}

/// Collector's Cage: "{1}, {T}: Put a +1/+1 counter on target creature you
/// control. Then if you control three or more creatures with different
/// powers, you may play the exiled card without paying its mana cost." The
/// counter is put first: 1, 2 and 5 become 1, 2 and 6 on the big one.
#[test]
fn collectors_cage_plays_the_hidden_card_with_three_different_powers() {
    let (s, cage) = cage_with(
        &FOREST,
        &[THRABEN_INSPECTOR, GRIZZLY_BEARS, HARVESTER_OF_MISERY],
    );
    assert_eq!(s.player(P0).library.len(), 5);
    let i = ability_index(&s, cage, "play the exiled card");
    let harvester = s.find_on_battlefield(P0, &HARVESTER_OF_MISERY).unwrap();
    let inspector = s.find_on_battlefield(P0, &THRABEN_INSPECTOR).unwrap();
    // The counter on the 1-power creature leaves only two different powers.
    let s_no = resolve_all(
        &activate(
            &s,
            P0,
            cage,
            i,
            vec![Target::Object(inspector)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s_no.pending.is_none(), "1, 2 and 5 → 2, 2 and 5: only two");
    assert!(s_no.find_on_battlefield(P0, &FOREST).is_none());
    let s = resolve_top(
        &activate(
            &s,
            P0,
            cage,
            i,
            vec![Target::Object(harvester)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(harvester), Some(6));
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Lost Jitte: "Whenever equipped creature deals combat damage, put a charge
/// counter on Lost Jitte."
#[test]
fn lost_jitte_charges_when_the_equipped_creature_deals_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &LOST_JITTE, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_all(&hit_unblocked(&s, bears));
    let jitte = s.find_on_battlefield(P0, &LOST_JITTE).unwrap();
    assert_eq!(
        s.object(jitte).unwrap().counter(&named_counter("charge")),
        1
    );
}

fn named_counter(name: &str) -> CounterKind {
    CounterKind::Named(name.into())
}

/// Lost Jitte: "Remove a charge counter from Lost Jitte: Choose one —
/// untap target land; target creature can't block this turn; put a +1/+1
/// counter on equipped creature."
#[test]
fn lost_jitte_modes() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield_tapped(P0, &[FOREST])
        .battlefield(P1, &[BEAR_CUB])
        .attached(P0, &LOST_JITTE, P0, &GRIZZLY_BEARS)
        .counters(P0, &LOST_JITTE, named_counter("charge"), 1)
        .build();
    let jitte = s.find_on_battlefield(P0, &LOST_JITTE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, jitte, "Choose one");
    let run = |mode: usize, targets: Vec<Target>| {
        let s = act(
            &s,
            GameAction::activate(P0, jitte, i)
                .targets(targets)
                .mode(mode)
                .build(),
        );
        assert_eq!(
            s.object(jitte).unwrap().counter(&named_counter("charge")),
            0,
            "paid"
        );
        resolve_all(&s)
    };
    let s1 = run(0, vec![Target::Object(forest)]);
    assert!(!s1.object(forest).unwrap().tapped);
    let s2 = run(2, vec![]);
    assert_eq!(s2.power(bears), Some(3));
    // Can't block: the Cub can't be declared as a blocker this turn.
    let s3 = run(1, vec![Target::Object(cub)]);
    let s3 = advance_until(&s3, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s3 = attack(&s3, P0, &[bears], P1);
    let s3 = advance_until(&s3, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s3,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: cub,
                    attacker: bears
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "can't block"
    );
    // A land is a legal target only for the first mode.
    assert!(
        s.object(forest).is_some()
            && apply(
                &s,
                GameAction::activate(P0, jitte, i)
                    .targets(vec![Target::Object(bears)])
                    .mode(0)
                    .build(),
                &ApplyFlags::NONE
            )
            .is_err(),
        "untap targets a land"
    );
}

/// Lotus Ring: "Indestructible. Equipped creature gets +3/+3 and has
/// vigilance and '{T}, Sacrifice this creature: Add three mana of any one
/// color.' Equip {3}"
#[test]
fn lotus_ring_gives_power_vigilance_and_a_mana_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &LOTUS_RING, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(5));
    assert!(s.has_keyword(bears, Keyword::Vigilance));
    let s = (0..8)
        .find_map(|i| activate_for_mana(&s, P0, bears, i, Payment::default(), ManaType::Red).ok())
        .expect("the granted mana ability");
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 3);
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none(),
        "sacrificed"
    );
    assert!(s.find_on_battlefield(P0, &LOTUS_RING).is_some());
}

/// Sword of Wealth and Power: "Equipped creature gets +2/+2 and has
/// protection from instants and from sorceries." The opponent's instant
/// can't target it.
#[test]
fn sword_of_wealth_and_power_protects_from_instants() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SWORD_OF_WEALTH_AND_POWER, P0, &GRIZZLY_BEARS)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(4));
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Sword of Wealth and Power: "Whenever equipped creature deals combat
/// damage to a player, create a Treasure token. When you next cast an
/// instant or sorcery spell this turn, copy that spell."
#[test]
fn sword_of_wealth_and_power_makes_a_treasure_and_copies_the_next_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SWORD_OF_WEALTH_AND_POWER, P0, &GRIZZLY_BEARS)
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mountains: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Mountain")
        .map(|o| o.id)
        .collect();
    let s = hit_unblocked(&s, bears);
    let s = resolve_top(&s);
    assert_eq!(count_named(&s, P0, "Treasure Token"), 1);
    assert_eq!(s.player(P1).life, 16, "4 combat damage");
    // The next instant is copied (the delayed trigger, then the copy).
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::tap(&mountains[..1]),
    );
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        // "You may choose new targets": keep them.
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_all(&s);
    assert_eq!(s.player(P1).life, 10, "the Bolt and its copy: 6 more");
    // Only the next one: the second Bolt isn't copied.
    let s = resolve_all(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::tap(&mountains[1..]),
    ));
    assert_eq!(s.player(P1).life, 7);
}

/// Fomori Vault: "{T}: Add {C}." and "{3}, {T}, Discard a card: Look at the
/// top X cards of your library, where X is the number of artifacts you
/// control. Put one of those cards into your hand and the rest on the
/// bottom of your library in a random order."
#[test]
fn fomori_vault_looks_at_x_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[FOMORI_VAULT, ORNITHOPTER, SOL_RING])
        .hand(P0, &[GRIZZLY_BEARS])
        .library(P0, &[PLAINS, ISLAND, SWAMP, MOUNTAIN])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let vault = s.find_on_battlefield(P0, &FOMORI_VAULT).unwrap();
    let discard = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, vault, "Look at the top");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            vault,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(discard)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    // Two artifacts: only the top two (Plains, Island) are candidates.
    let island = s.player(P0).library[1];
    let swamp = s.player(P0).library[2];
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
    assert_eq!(
        s.object(s.player(P0).library[0]).unwrap().card.name,
        "Swamp",
        "the unchosen Plains went to the bottom"
    );
    let _ = swamp;
}

/// Tarnation Vista: "This land enters tapped. As it enters, choose a color.
/// {T}: Add one mana of the chosen color."
#[test]
fn tarnation_vista_enters_tapped_and_taps_for_the_chosen_color() {
    let s = Scenario::new().hand(P0, &[TARNATION_VISTA]).build();
    let s = play_land(&s, P0, &TARNATION_VISTA);
    let s = option(&s, P0, GREEN);
    let vista = s.find_on_battlefield(P0, &TARNATION_VISTA).unwrap();
    assert!(s.object(vista).unwrap().tapped);
    let mut s = s;
    s.object_mut(vista).unwrap().tapped = false;
    let s = (0..6)
        .find_map(|i| activate(&s, P0, vista, i, vec![], Payment::default()).ok())
        .expect("a mana ability");
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
}

/// Tarnation Vista: "{1}, {T}: For each color among monocolored permanents
/// you control, add one mana of that color." A gold permanent and a
/// colorless one add nothing; two green ones add one green.
#[test]
fn tarnation_vista_adds_a_mana_per_monocolored_color() {
    let gold = CardDefinition::creature(
        OracleId::new("test-gold"),
        "Gold Test",
        "{R}{W}",
        &["Test"],
        1,
        1,
    );
    let s = Scenario::new()
        .hand(P0, &[TARNATION_VISTA])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB, ORNITHOPTER, WHITE_KNIGHT])
        .permanent(P0, gold)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = play_land(&s, P0, &TARNATION_VISTA);
    let s = option(&s, P0, GREEN);
    let vista = s.find_on_battlefield(P0, &TARNATION_VISTA).unwrap();
    let mut s = s;
    s.object_mut(vista).unwrap().tapped = false;
    let s = (0..6)
        .find_map(|i| {
            let n = activate(&s, P0, vista, i, vec![], Payment::from_pool()).ok()?;
            (n.player(P0).mana_pool.get(ManaType::Green) == 1
                && n.player(P0).mana_pool.get(ManaType::White) == 1)
                .then_some(n)
        })
        .expect("one green and one white");
    assert_eq!(
        s.player(P0).mana_pool.get(ManaType::Red),
        0,
        "gold doesn't count"
    );
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 0);
}

/// Sandstorm Salvager: "When this creature enters, create a 3/3 Golem." and
/// "{2}, {T}: Put a +1/+1 counter on each creature token you control. They
/// gain trample until end of turn."
#[test]
fn sandstorm_salvager_makes_a_golem_and_pumps_tokens() {
    let s = Scenario::new()
        .hand(P0, &[SANDSTORM_SALVAGER])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &SANDSTORM_SALVAGER,
        vec![],
        Payment::from_pool(),
    ));
    let golem = s.find_on_battlefield_named(P0, "Golem Token").unwrap();
    assert_eq!(s.power(golem), Some(3));
    // Unsick it and activate (a fresh position: the Salvager is summoning sick).
    let s = Scenario::new()
        .battlefield(P0, &[SANDSTORM_SALVAGER, GRIZZLY_BEARS])
        .permanent(
            P0,
            cards::token(&cards::token_ids::GOLEM_3_3_COLORLESS_ARTIFACT).unwrap(),
        )
        .permanent(
            P1,
            cards::token(&cards::token_ids::GOLEM_3_3_COLORLESS_ARTIFACT).unwrap(),
        )
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let salvager = s.find_on_battlefield(P0, &SANDSTORM_SALVAGER).unwrap();
    let i = ability_index(&s, salvager, "Put a +1/+1 counter");
    let s = resolve_all(&activate(&s, P0, salvager, i, vec![], Payment::from_pool()).unwrap());
    let golems: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Golem Token")
        .map(|o| o.id)
        .collect();
    let mine = golems
        .iter()
        .copied()
        .find(|g| s.object(*g).unwrap().controller == P0)
        .unwrap();
    let theirs = golems
        .iter()
        .copied()
        .find(|g| s.object(*g).unwrap().controller == P1)
        .unwrap();
    assert_eq!(s.power(mine), Some(4));
    assert!(s.has_keyword(mine, Keyword::Trample));
    assert_eq!(s.power(theirs), Some(3), "only your tokens");
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(2), "not a token");
    assert_eq!(s.power(salvager), Some(1), "not a token");
}

/// Esoteric Duplicator: "Whenever you sacrifice this artifact or another
/// artifact, you may pay {2}. If you do, at the beginning of the next end
/// step, create a token that's a copy of that artifact." Sacrificing
/// itself (as a Clue: "{2}, Sacrifice this artifact: Draw a card").
#[test]
fn esoteric_duplicator_copies_itself_when_sacrificed() {
    let s = Scenario::new()
        .battlefield(P0, &[ESOTERIC_DUPLICATOR])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let dup = s.find_on_battlefield(P0, &ESOTERIC_DUPLICATOR).unwrap();
    let i = ability_index(&s, dup, "Draw a card");
    let s = activate(&s, P0, dup, i, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2, "the draw and the sacrifice trigger");
    // The trigger resolves first: pay {2}.
    let s = resolve_top(&s);
    let paid = pay(&s, P0, Some(Payment::from_pool()));
    let declined = pay(&s, P0, None);
    for (s, expect) in [(paid, 1), (declined, 0)] {
        let s = resolve_all(&s);
        assert!(s.find_in_hand(P0, &FOREST).is_some(), "drew");
        assert!(s.find_on_battlefield(P0, &ESOTERIC_DUPLICATOR).is_none());
        // At the beginning of the next end step.
        let s = advance_until(&s, |s| s.turn.step == Step::End);
        let s = resolve_all(&s);
        let copies = s
            .permanents()
            .filter(|o| o.card.name == "Esoteric Duplicator" && o.card.is_token)
            .count();
        assert_eq!(copies, expect);
    }
}

/// Esoteric Duplicator: another artifact sacrificed (a Clue token): the
/// token comes back as a copy.
#[test]
fn esoteric_duplicator_copies_another_sacrificed_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[ESOTERIC_DUPLICATOR])
        .permanent(P0, cards::token(&cards::token_ids::CLUE).unwrap())
        .battlefield(P1, &[ORNITHOPTER])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let clue = s.find_on_battlefield_named(P0, "Clue Token").unwrap();
    let i = ability_index(&s, clue, "Draw a card");
    let s = activate(&s, P0, clue, i, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = resolve_all(&s);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = resolve_all(&s);
    assert_eq!(
        count_named(&s, P0, "Clue Token"),
        1,
        "a copy of the Clue token"
    );
    assert!(
        s.permanents()
            .any(|o| o.card.name == "Clue Token" && o.card.is_token)
    );
}

/// Esoteric Duplicator: a Clue token sacrificed in the opponent's end step
/// comes back at the next end step, on your turn: the delayed trigger
/// still knows the token as it last existed (603.7c, 608.2h), though it
/// was gone before that turn began.
#[test]
fn esoteric_duplicator_copies_a_token_at_the_next_turns_end_step() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[ESOTERIC_DUPLICATOR])
        .permanent(P0, cards::token(&cards::token_ids::CLUE).unwrap())
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let clue = s.find_on_battlefield_named(P0, "Clue Token").unwrap();
    let i = ability_index(&s, clue, "Draw a card");
    let s = activate(&s, P0, clue, i, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = resolve_all(&s);
    assert_eq!(count_named(&s, P0, "Clue Token"), 0);
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::End);
    let s = resolve_all(&s);
    assert_eq!(
        count_named(&s, P0, "Clue Token"),
        1,
        "the copy, a turn later"
    );
}

/// Sacrifices `victim` to Ashnod's Altar, pays Esoteric Duplicator's {2}
/// with that mana, and goes to the end step's copy.
fn duplicate_through_the_altar(s: &GameState, victim: ObjectId) -> GameState {
    let altar = s.find_on_battlefield(P0, &ASHNODS_ALTAR).unwrap();
    let pay_with = Payment {
        additional: vec![AdditionalCost::Sacrifice(victim)],
        ..Payment::from_pool()
    };
    let s = activate(s, P0, altar, 0, vec![], pay_with).unwrap();
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = resolve_all(&s);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    resolve_all(&s)
}

/// Esoteric Duplicator's token is a copy of the sacrificed artifact as it
/// last existed (608.2h, 707.2; ruling: "If the copied artifact was copying
/// something else when it was last on the battlefield, then the token
/// enters the battlefield as whatever that artifact copied"): Sculpting
/// Steel copying an Ornithopter comes back as an Ornithopter.
#[test]
fn esoteric_duplicator_copies_what_a_copy_was() {
    let s = Scenario::new()
        .battlefield(P0, &[ESOTERIC_DUPLICATOR, ASHNODS_ALTAR, ORNITHOPTER])
        .hand(P0, &[SCULPTING_STEEL])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let ornithopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SCULPTING_STEEL,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![ornithopter]);
    let steel = s
        .find_all_on_battlefield(P0, &ORNITHOPTER)
        .into_iter()
        .find(|id| *id != ornithopter)
        .unwrap();
    let s = duplicate_through_the_altar(&s, steel);
    let tokens: Vec<_> = s
        .permanents()
        .filter(|o| o.card.is_token)
        .map(|o| o.card.name.clone())
        .collect();
    assert_eq!(tokens, vec!["Ornithopter".to_string()]);
}

/// Esoteric Duplicator copies only copiable values (707.2): a Construct
/// token ("gets +1/+1 for each artifact you control") was 3/3 as it was
/// sacrificed, but its copy is a 0/0 with that ability, 3/3 again with the
/// Duplicator, the Altar and itself.
#[test]
fn esoteric_duplicator_copies_no_other_effects() {
    let s = Scenario::new()
        .battlefield(P0, &[ESOTERIC_DUPLICATOR, ASHNODS_ALTAR])
        .permanent(
            P0,
            cards::token(&cards::token_ids::CONSTRUCT_0_0_COLORLESS).unwrap(),
        )
        .build();
    let construct = s.find_on_battlefield_named(P0, "Construct Token").unwrap();
    assert_eq!(s.power(construct), Some(3));
    let s = duplicate_through_the_altar(&s, construct);
    let copy = s.find_on_battlefield_named(P0, "Construct Token").unwrap();
    assert_eq!((s.power(copy), s.toughness(copy)), (Some(3), Some(3)));
}

/// Generous Plunderer: "At the beginning of your upkeep, you may create a
/// Treasure token. When you do, target opponent creates a tapped Treasure
/// token."
#[test]
fn generous_plunderer_gives_treasure_to_both() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[GENEROUS_PLUNDERER])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty() && s.turn.step == Step::Upkeep);
    let yes = option(&resolve_top(&s), P0, 1);
    let yes = resolve_all(&if yes.pending.is_some() {
        choose_targets(&yes, P0, vec![Target::Player(P1)])
    } else {
        yes
    });
    assert_eq!(count_named(&yes, P0, "Treasure Token"), 1);
    assert_eq!(count_named(&yes, P1, "Treasure Token"), 1);
    let theirs = yes.find_on_battlefield_named(P1, "Treasure Token").unwrap();
    assert!(yes.object(theirs).unwrap().tapped);
    // Declining: neither.
    let no = resolve_all(&option(&resolve_top(&s), P0, 0));
    assert_eq!(count_named(&no, P0, "Treasure Token"), 0);
    assert_eq!(count_named(&no, P1, "Treasure Token"), 0);
}

/// Generous Plunderer: "Whenever this creature attacks, it deals damage to
/// defending player equal to the number of artifacts they control."
#[test]
fn generous_plunderer_damages_per_artifact_they_control() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GENEROUS_PLUNDERER, ORNITHOPTER])
        .battlefield(P1, &[ORNITHOPTER, SOL_RING, GRIZZLY_BEARS])
        .build();
    let p = s.find_on_battlefield(P0, &GENEROUS_PLUNDERER).unwrap();
    let s = resolve_all(&attack(&s, P0, &[p], P1));
    assert_eq!(s.player(P1).life, 18, "two of their artifacts, not mine");
}

/// Territory Forge: "When this artifact enters, if you cast it, exile
/// target artifact or land. This artifact has all activated abilities of
/// the exiled card." Sol Ring's mana ability.
#[test]
fn territory_forge_gains_the_exiled_cards_abilities() {
    let s = Scenario::new()
        .battlefield(P1, &[SOL_RING])
        .hand(P0, &[TERRITORY_FORGE])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TERRITORY_FORGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(ring)]);
    let s = resolve_all(&s);
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none(), "exiled");
    let forge = s.find_on_battlefield(P0, &TERRITORY_FORGE).unwrap();
    let s = (0..4)
        .find_map(|i| {
            activate_for_mana(&s, P0, forge, i, Payment::default(), ManaType::Colorless).ok()
        })
        .or_else(|| {
            (0..4).find_map(|i| activate(&s, P0, forge, i, vec![], Payment::default()).ok())
        })
        .expect("Sol Ring's ability");
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 2);
}

/// Bristlebud Farmer: "When this creature enters, create two Food tokens."
#[test]
fn bristlebud_farmer_makes_two_foods() {
    let s = Scenario::new()
        .hand(P0, &[BRISTLEBUD_FARMER])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &BRISTLEBUD_FARMER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(count_named(&s, P0, "Food Token"), 2);
}

/// Bristlebud Farmer: "Whenever this creature attacks, you may sacrifice a
/// Food. If you do, mill three cards. You may put a permanent card from
/// among them into your hand."
#[test]
fn bristlebud_farmer_sacrifices_food_to_mill() {
    let setup = || {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[BRISTLEBUD_FARMER])
            .permanent(P0, cards::token(&cards::token_ids::FOOD).unwrap())
            .library(P0, &[SHOCK, FOREST, BEAR_CUB, ISLAND])
            .build()
    };
    let s = setup();
    let farmer = s.find_on_battlefield(P0, &BRISTLEBUD_FARMER).unwrap();
    let food = s.find_on_battlefield_named(P0, "Food Token").unwrap();
    let s = resolve_top(&attack(&s, P0, &[farmer], P1));
    let s = choose(&s, P0, vec![food]);
    let milled = |s: &GameState| {
        s.player(P0)
            .graveyard
            .iter()
            .filter(|id| !s.object(**id).unwrap().card.is_token)
            .count()
    };
    assert_eq!(milled(&s), 3, "milled three");
    assert!(s.find_on_battlefield_named(P0, "Food Token").is_none());
    // The Shock isn't a permanent card: only the Forest and the Cub.
    let forest = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Forest")
        .unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    // Declining the sacrifice: nothing is milled.
    let s = setup();
    let s = resolve_top(&attack(&s, P0, &[farmer_of(&s)], P1));
    let s = choose(&s, P0, vec![]);
    assert!(s.player(P0).graveyard.is_empty());
    assert_eq!(s.player(P0).library.len(), 4);
    assert!(s.find_on_battlefield_named(P0, "Food Token").is_some());
}

fn farmer_of(s: &GameState) -> ObjectId {
    s.find_on_battlefield(P0, &BRISTLEBUD_FARMER).unwrap()
}

/// Omenpath Journey: "When this enchantment enters, search your library for
/// up to five land cards that have different names, exile them, then
/// shuffle. At the beginning of your end step, choose a card at random
/// exiled with this enchantment and put it onto the battlefield tapped."
#[test]
fn omenpath_journey_exiles_lands_and_puts_one_onto_the_battlefield() {
    let s = Scenario::new()
        .hand(P0, &[OMENPATH_JOURNEY])
        .library(
            P0,
            &[FOREST, FOREST, ISLAND, MOUNTAIN, PLAINS, SWAMP, BEAR_CUB],
        )
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &OMENPATH_JOURNEY,
        vec![],
        Payment::from_pool(),
    ));
    let lib: Vec<ObjectId> = s.player(P0).library.clone();
    let named = |n: &str| -> Vec<ObjectId> {
        lib.iter()
            .copied()
            .filter(|id| s.object(*id).unwrap().card.name == n)
            .collect()
    };
    let forests = named("Forest");
    // Two Forests share a name.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forests[0], forests[1]]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "different names"
    );
    let picks = vec![
        forests[0],
        named("Island")[0],
        named("Mountain")[0],
        named("Plains")[0],
        named("Swamp")[0],
    ];
    let s = choose(&s, P0, picks);
    assert_eq!(s.player(P0).library.len(), 2);
    assert_eq!(s.exile.len(), 5);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_all(&s);
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name != "Omenpath Journey")
        .map(|o| o.id)
        .collect();
    assert_eq!(lands.len(), 1);
    assert!(s.object(lands[0]).unwrap().tapped);
    assert_eq!(s.exile.len(), 4);
}

/// Loot, the Key to Everything: "At the beginning of your upkeep, exile the
/// top X cards of your library, where X is the number of card types among
/// other nonland permanents you control. You may play those cards this
/// turn." An artifact creature and a creature: two types; a land and Loot
/// itself don't count.
#[test]
fn loot_exiles_one_card_per_type_and_lets_you_play_them() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(
            P0,
            &[
                LOOT_THE_KEY_TO_EVERYTHING,
                ORNITHOPTER,
                GRIZZLY_BEARS,
                ISLAND,
            ],
        )
        .library(P0, &[FOREST, MOUNTAIN, PLAINS, SWAMP])
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty() && s.turn.step == Step::Upkeep);
    let s = resolve_all(&s);
    assert_eq!(s.exile.len(), 2, "two types");
    assert_eq!(s.player(P0).library.len(), 2);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let forest = exiled(&s, &FOREST);
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Loot's ward: "Ward {1}".
#[test]
fn loot_has_ward() {
    let s = Scenario::new()
        .battlefield(P0, &[LOOT_THE_KEY_TO_EVERYTHING])
        .hand(P1, &[LIGHTNING_BOLT])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let loot = s
        .find_on_battlefield(P0, &LOOT_THE_KEY_TO_EVERYTHING)
        .unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(loot)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the Bolt and the ward trigger");
}

/// Nexus of Becoming: "At the beginning of combat on your turn, draw a
/// card. Then you may exile an artifact or creature card from your hand. If
/// you do, create a token that's a copy of the exiled card, except it's a
/// 3/3 Golem artifact creature in addition to its other types."
#[test]
fn nexus_of_becoming_copies_an_exiled_card_as_a_golem() {
    let setup = Scenario::new()
        .battlefield(P0, &[NEXUS_OF_BECOMING])
        .hand(P0, &[HARVESTER_OF_MISERY, FOREST])
        .library(P0, &[LIGHTNING_BOLT, FOREST])
        .build();
    let s = advance_until(&setup, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 3, "drew");
    let h = s.find_in_hand(P0, &HARVESTER_OF_MISERY).unwrap();
    // The Bolt and the Forest aren't artifact or creature cards.
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bolt]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let yes = choose(&s, P0, vec![h]);
    let token = yes
        .permanents()
        .find(|o| o.card.name == "Harvester of Misery" && o.card.is_token)
        .expect("a token copy")
        .id;
    assert_eq!(yes.power(token), Some(3));
    assert_eq!(yes.toughness(token), Some(3));
    let ch = yes.characteristics(token).unwrap();
    assert!(ch.types.contains(&CardType::Artifact));
    assert!(ch.types.contains(&CardType::Creature));
    assert!(ch.has_subtype("Golem"));
    // Declining: nothing is created.
    let no = choose(&s, P0, vec![]);
    assert!(no.permanents().all(|o| !o.card.is_token));
    assert!(no.find_in_hand(P0, &HARVESTER_OF_MISERY).is_some());
}
