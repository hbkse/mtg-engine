//! Zones (rules 400-408): owners' zones, positions in a library; an
//! object's owner (108.3).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::effect::{CardDestination, CardSource, RestDestination};
use mtg_engine::*;

/// Rule 400.3: a creature someone else controls goes to its owner's
/// graveyard when it dies, and to its owner's hand when it's bounced.
#[test]
fn a_stolen_creature_goes_to_its_owners_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND; 6])
        .battlefield(P0, &[MOUNTAIN])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[CONFISCATE, LIGHTNING_BOLT])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONFISCATE,
        vec![Target::Object(bear)],
        Payment::tap(&islands),
    ));
    assert_eq!(s.object(bear).unwrap().controller, P0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::tap(&[mountain]),
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_none());
}

/// Rule 108.3: "[this]'s owner draws a card" names its owner, not the
/// player who controls it and activated the ability.
#[test]
fn this_objects_owner_is_a_player_its_effects_name() {
    let heirloom =
        CardDefinition::creature(OracleId::new("test-heirloom"), "Heirloom", "{1}", &[], 1, 1)
            .with_ability(Ability::activated(
                vec![],
                vec![],
                Effect::DrawCards {
                    player: PlayerRef::OwnerOfThis,
                    count: Amount::Fixed(1),
                },
            ));
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND; 6])
        .permanent(P1, heirloom)
        .hand(P0, &[CONFISCATE])
        .unknown_library(P0, 2)
        .unknown_library(P1, 2)
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let heirloom = s.find_on_battlefield_named(P1, "Heirloom").unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONFISCATE,
        vec![Target::Object(heirloom)],
        Payment::tap(&islands),
    ));
    assert_eq!(s.object(heirloom).unwrap().controller, P0);
    let hands = (s.player(P0).hand.len(), s.player(P1).hand.len());
    let s = resolve_top(&activate(&s, P0, heirloom, 0, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).hand.len(), hands.0);
    assert_eq!(s.player(P1).hand.len(), hands.1 + 1, "its owner draws");
}

/// Rule 401.7: Oust puts the creature second from the top of its owner's
/// library; its controller gains 3 life.
#[test]
fn oust_puts_the_creature_second_from_the_top() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS])
        .battlefield(P1, &[BEAR_CUB])
        .library(P1, &[FOREST, MOUNTAIN, ISLAND])
        .hand(P0, &[OUST])
        .build();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let before = s.player(P1).library.clone();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OUST,
        vec![Target::Object(bear)],
        Payment::tap(&[plains]),
    ));
    let library = &s.player(P1).library;
    assert_eq!(library.len(), 4);
    assert_eq!(library[0], before[0]);
    assert_eq!(s.object(library[1]).unwrap().card.oracle_id, Some(BEAR_CUB));
    assert_eq!(&library[2..], &before[1..]);
    assert_eq!(s.player(P1).life, 23);
}

/// Rule 401.7: "Nth from the top" in a library with fewer than N cards
/// means the bottom.
#[test]
fn nth_from_the_top_of_a_short_library_is_the_bottom() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[OUST])
        .build();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OUST,
        vec![Target::Object(bear)],
        Payment::tap(&[plains]),
    ));
    let library = &s.player(P1).library;
    assert_eq!(library.len(), 1);
    assert_eq!(s.object(library[0]).unwrap().card.oracle_id, Some(BEAR_CUB));
}

/// Rule 400.3 with "its controller" (608.2h, last known information): Oust
/// on a stolen creature puts it into its owner's library, and the player
/// who controlled it gains the life.
#[test]
fn oust_on_a_stolen_creature_uses_its_owners_library() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND; 6])
        .battlefield(P0, &[PLAINS])
        .battlefield(P1, &[BEAR_CUB])
        .library(P1, &[FOREST, MOUNTAIN])
        .hand(P0, &[CONFISCATE, OUST])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONFISCATE,
        vec![Target::Object(bear)],
        Payment::tap(&islands),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &OUST,
        vec![Target::Object(bear)],
        Payment::tap(&[plains]),
    ));
    assert!(s.player(P0).library.is_empty());
    assert_eq!(s.player(P1).library.len(), 3);
    assert_eq!(s.player(P0).life, 23, "its controller gains the life");
    assert_eq!(s.player(P1).life, 20);
}

/// Rules 406.3 / 406.3a: Doomsday Excruciator exiles cards face down; in
/// exile they have no characteristics (no name, no types).
#[test]
fn cards_exiled_face_down_have_no_characteristics() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP; 6])
        .hand(P0, &[DOOMSDAY_EXCRUCIATOR])
        .library(P0, &[FOREST; 7])
        .library(P1, &[BEAR_CUB; 8])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOOMSDAY_EXCRUCIATOR,
        vec![],
        Payment::tap(&swamps),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).library.len(), 6);
    assert_eq!(s.player(P1).library.len(), 6);
    assert_eq!(s.exile.len(), 3);
    for id in &s.exile {
        assert!(s.object(*id).unwrap().face_down);
        let chars = s.characteristics(*id).unwrap();
        assert!(chars.name.is_empty() && chars.types.is_empty() && chars.colors.is_empty());
        assert_eq!(s.power(*id), None);
    }
}

/// Rule 400.7g: flashback granted to a card in a graveyard (Sphinx of
/// Forgotten Lore) still applies to the spell the card becomes, so the
/// spell is exiled as it leaves the stack.
#[test]
fn granted_flashback_follows_the_card_onto_the_stack() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[SPHINX_OF_FORGOTTEN_LORE, MOUNTAIN])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST])
        .library(P1, &[FOREST])
        .build();
    let sphinx = s
        .find_on_battlefield(P0, &SPHINX_OF_FORGOTTEN_LORE)
        .unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[sphinx], P1);
    let s = match s.pending {
        Some(Decision::TriggerTargets { .. }) => choose_targets(&s, P0, vec![Target::Object(bolt)]),
        _ => s,
    };
    let s = resolve_top(&s);
    let s = cast_from(
        &s,
        P0,
        bolt,
        vec![Target::Player(P1)],
        Payment {
            alternative: Some(AlternativeCost::Flashback),
            ..Payment::tap(&[mountain])
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none());
    exiled(&s, &LIGHTNING_BOLT);
}

/// Rules 608.2n / 614.1a: "exile that card with a dream counter on it
/// instead of putting it into your graveyard as it resolves": the resolving
/// instant goes to exile with the counter.
#[test]
fn a_spell_exiled_instead_of_its_graveyard_as_it_resolves() {
    let dreamer = CardDefinition::enchantment(OracleId::new("test-dreamer"), "Test Dreamer", "{0}")
        .with_ability(Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Instant)),
            vec![],
            Effect::ExileAsItResolves {
                spells: Objects::Triggering,
                counters: vec![(CounterKind::Named("dream".into()), 1)],
                optional: false,
                plotted: false,
                if_you_do: None,
            },
        ));
    let s = Scenario::new()
        .permanent(P0, dreamer)
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    // The trigger resolves, then the bolt.
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P1).life, 17);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    assert_eq!(
        s.object(bolt)
            .unwrap()
            .counter(&CounterKind::Named("dream".into())),
        1
    );
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none());
}

/// Rules 400.11 / 400.11a-c: Burning Wish brings a sorcery the player owns
/// from outside the game (their sideboard) into their hand; an instant
/// there isn't a candidate, and Burning Wish is exiled.
#[test]
fn burning_wish_brings_a_sorcery_from_outside_the_game() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .hand(P0, &[BURNING_WISH])
        .sideboard(P0, &[LIGHTNING_BOLT, OUST])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BURNING_WISH,
        vec![],
        Payment::tap(&mountains),
    ));
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::FromOutsideGame { candidates, .. },
            ..
        }) => assert_eq!(candidates, &vec![1], "only the sorcery"),
        other => panic!("expected a wish, got {other:?}"),
    }
    // Rule 400.11a: how many of the cards they own outside the game would
    // do is not for the opponent.
    match s.view_for(P1).pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::FromOutsideGame { candidates, .. },
            ..
        }) => assert!(candidates.is_empty()),
        other => panic!("expected a wish, got {other:?}"),
    }
    assert!(
        apply(
            &s,
            GameAction::ChooseOption {
                player: P0,
                option: 2
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &OUST).is_some());
    assert_eq!(s.player(P0).sideboard.len(), 1);
    exiled(&s, &BURNING_WISH);
    assert!(s.player(P0).graveyard.is_empty());
}

/// Rule 400.11b: the player may choose nothing (the last option).
#[test]
fn a_wish_may_bring_in_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .hand(P0, &[BURNING_WISH])
        .sideboard(P0, &[OUST])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BURNING_WISH,
        vec![],
        Payment::tap(&mountains),
    ));
    let s = option(&s, P0, 1);
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).sideboard.len(), 1);
}

/// Rule 400.11b: "you may put a card you own from outside the game on top
/// of your library": the chosen card comes into the game there.
#[test]
fn a_card_from_outside_the_game_onto_the_top_of_the_library() {
    let tutor = CardDefinition::sorcery(OracleId::new("test-tutor"), "Test Tutor", "{0}").spell(
        vec![],
        Effect::from_outside_game_to_library_top(ObjectFilter::in_zone(FilterZone::Any)),
    );
    let s = Scenario::new()
        .card_in_hand(P0, tutor)
        .library(P0, &[ISLAND])
        .sideboard(P0, &[OUST])
        .build();
    let tutor = s.find_in_hand_named(P0, "Test Tutor").unwrap();
    let s = resolve_top(&cast_from(&s, P0, tutor, vec![], Payment::from_pool()).unwrap());
    let s = option(&s, P0, 0);
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.oracle_id, Some(OUST));
    assert_eq!(s.player(P0).library.len(), 2);
    assert!(s.player(P0).sideboard.is_empty());
    assert!(s.player(P0).hand.is_empty());
}

/// Courser of Kruphix: a land on top of the library may be played, and a
/// land entering gains 1 life.
#[test]
fn courser_plays_lands_from_the_top_of_the_library() {
    let s = Scenario::new()
        .battlefield(P0, &[COURSER_OF_KRUPHIX])
        .library(P0, &[FOREST, BEAR_CUB])
        .build();
    let courser = s.find_on_battlefield(P0, &COURSER_OF_KRUPHIX).unwrap();
    assert!(
        s.characteristics(courser)
            .unwrap()
            .has_type(CardType::Enchantment)
    );
    assert!(s.top_card_revealed(P0));
    let forest = s.player(P0).library[0];
    let s = apply(
        &s,
        GameAction::play_land(P0, forest).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
    // The Bear Cub on top now isn't a land: it can't be played.
    let bear = s.player(P0).library[0];
    assert!(cast_from(&s, P0, bear, vec![], Payment::from_pool()).is_err());
}

/// Rule 401.6: shuffling hides the revealed top card for a while; when the
/// same card is revealed on top again, it's a new object.
#[test]
fn a_revealed_top_card_that_is_shuffled_becomes_a_new_object() {
    let s = Scenario::new()
        .battlefield(P0, &[COURSER_OF_KRUPHIX, EVOLVING_WILDS])
        .library(P0, &[BEAR_CUB])
        .build();
    let wilds = s.find_on_battlefield(P0, &EVOLVING_WILDS).unwrap();
    let top = s.player(P0).library[0];
    // Search for a basic land, find none, shuffle.
    let s = resolve_top(&activate(&s, P0, wilds, 0, vec![], Payment::from_pool()).unwrap());
    let now = s.player(P0).library[0];
    assert_ne!(now, top, "a new object");
    assert!(s.object(top).is_none());
    assert_eq!(s.object(now).unwrap().card.oracle_id, Some(BEAR_CUB));
}

/// Rules 406.3 / 406.3b / 400.7h: Gonti exiles one of the opponent's top
/// four cards face down; its controller may cast it (and only they may),
/// and mana of any type can be spent on the spell the card becomes.
#[test]
fn gonti_casts_a_face_down_exiled_card_with_any_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP; 6])
        .hand(P0, &[GONTI_LORD_OF_LUXURY])
        .library(P1, &[LIGHTNING_BOLT, BEAR_CUB, FOREST, MOUNTAIN, PLAINS])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = resolve_top(&cast(
        &s,
        P0,
        &GONTI_LORD_OF_LUXURY,
        vec![],
        Payment::tap(&swamps[..4]),
    ));
    let s = match s.pending {
        Some(Decision::TriggerTargets { .. }) => choose_targets(&s, P0, vec![Target::Player(P1)]),
        _ => s,
    };
    let s = resolve_top(&s);
    let bear = s.player(P1).library[1];
    let s = choose(&s, P0, vec![bear]);
    assert_eq!(s.exile.len(), 1);
    let exiled = s.exile[0];
    assert!(s.object(exiled).unwrap().face_down);
    assert!(s.characteristics(exiled).unwrap().name.is_empty());
    let library = &s.player(P1).library;
    assert_eq!(library.len(), 4);
    assert_eq!(
        s.object(library[0]).unwrap().card.oracle_id,
        Some(PLAINS),
        "the other three went to the bottom"
    );
    // Cast it with black mana: any type can be spent on that spell.
    let s = resolve_top(&cast_from(&s, P0, exiled, vec![], Payment::tap(&swamps[4..])).unwrap());
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.object(bear).unwrap().owner, P1);
    assert!(!s.object(bear).unwrap().face_down);
}

/// Rule 406.3b: without an effect letting them, nobody can cast a
/// face-down exiled card, not even its owner.
#[test]
fn a_face_down_exiled_card_needs_a_permission_to_be_cast() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP; 3])
        .hand(P0, &[PRAETORS_GRASP])
        .library(P1, &[FOREST, BEAR_CUB])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PRAETORS_GRASP,
        vec![Target::Player(P1)],
        Payment::tap(&swamps),
    ));
    let forest = s.player(P1).library[0];
    let s = choose(&s, P0, vec![forest]);
    let exiled = s.exile[0];
    assert!(s.object(exiled).unwrap().face_down);
    assert_eq!(s.player(P1).library.len(), 1);
    // Praetor's Grasp lets P0 play it: here, as their land for the turn.
    let s = apply(
        &s,
        GameAction::play_land(P0, exiled).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert_eq!(s.object(forest).unwrap().owner, P1);
    assert_eq!(s.lands_played_this_turn(P0), 1);
}

/// Rule 406.3b: Doomsday Excruciator's face-down cards can't be cast by
/// anyone, their owner included; nothing lets them.
#[test]
fn a_face_down_card_without_permission_cant_be_cast_by_its_owner() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP; 6])
        .battlefield(P0, &[FOREST, FOREST])
        .hand(P0, &[DOOMSDAY_EXCRUCIATOR])
        .library(
            P0,
            &[BEAR_CUB, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS],
        )
        .library(P1, &[PLAINS; 6])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOOMSDAY_EXCRUCIATOR,
        vec![],
        Payment::tap(&swamps),
    ));
    let s = resolve_top(&s);
    let bear = s.exile[0];
    assert_eq!(s.object(bear).unwrap().card.oracle_id, Some(BEAR_CUB));
    assert!(matches!(
        cast_from(&s, P0, bear, vec![], Payment::tap(&forests)),
        Err(InvalidAction::WrongZone { .. })
    ));
}

/// Rule 400.7c: Hallow prevents all damage a creature spell would deal this
/// turn; the effect goes on applying to the permanent the spell becomes,
/// so its "enters" damage is prevented and Hallow's controller gains that
/// much life (615.5).
#[test]
fn prevention_on_a_permanent_spell_follows_it_onto_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[PLAINS])
        .hand(P0, &[VIASHINO_PYROMANCER])
        .hand(P1, &[HALLOW])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let plains = s.find_on_battlefield(P1, &PLAINS).unwrap();
    let s = cast(
        &s,
        P0,
        &VIASHINO_PYROMANCER,
        vec![],
        Payment::tap(&mountains),
    );
    let spell = match s.stack[0].source {
        mtg_engine::stack::StackSource::Spell(id) => id,
        _ => panic!("expected a spell"),
    };
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &HALLOW,
        vec![Target::Object(spell)],
        Payment::tap(&[plains]),
    ));
    let s = resolve_top(&s);
    let s = match s.pending {
        Some(Decision::TriggerTargets { .. }) => choose_targets(&s, P0, vec![Target::Player(P1)]),
        _ => s,
    };
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &VIASHINO_PYROMANCER).is_some());
    assert_eq!(s.player(P1).life, 22, "2 prevented, 2 gained");
}

/// Lightstall Inquisitor: the opponent exiles a card from their hand and
/// may play it. The rest of the effect finds what the card becomes: a land
/// played this way enters tapped (rule 400.7i) and a spell cast this way
/// costs {1} more (400.7h).
fn lightstall(choice: OracleId) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS])
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P0, &[LIGHTSTALL_INQUISITOR])
        .hand(P1, &[FOREST, BEAR_CUB])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .build();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &LIGHTSTALL_INQUISITOR,
        vec![],
        Payment::tap(&[plains]),
    )));
    let card = s.find_in_hand(P1, &choice).unwrap();
    let s = choose(&s, P1, vec![card]);
    assert!(s.player(P1).hand.len() == 1);
    advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    })
}

#[test]
fn a_land_played_this_way_enters_tapped() {
    let s = lightstall(FOREST);
    let exiled = exiled(&s, &FOREST);
    let s = apply(
        &s,
        GameAction::play_land(P1, exiled).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    assert_eq!(forests.len(), 3);
    assert_eq!(
        forests
            .iter()
            .filter(|f| s.object(**f).unwrap().tapped)
            .count(),
        1
    );
}

#[test]
fn a_spell_cast_this_way_costs_one_more() {
    let s = lightstall(BEAR_CUB);
    let bear = exiled(&s, &BEAR_CUB);
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    assert!(
        cast_from(&s, P1, bear, vec![], Payment::tap(&forests)).is_err(),
        "{{1}}{{G}} plus {{1}}"
    );
    let s = play_land(&s, P1, &FOREST);
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    let s = resolve_top(&cast_from(&s, P1, bear, vec![], Payment::tap(&forests)).unwrap());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// Rule 701.24d: "shuffle your graveyard into your library" shuffles the
/// library even when the graveyard is empty.
#[test]
fn shuffling_a_set_of_no_objects_still_shuffles() {
    let s = Scenario::new()
        .battlefield(P0, &[FELDONS_CANE])
        .library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN, PLAINS, BEAR_CUB])
        .build();
    let cane = s.find_on_battlefield(P0, &FELDONS_CANE).unwrap();
    let activated = activate(&s, P0, cane, 0, vec![], Payment::from_pool()).unwrap();
    let before = activated.rng.clone();
    let s = resolve_top(&activated);
    assert_ne!(s.rng, before, "the library was shuffled");
    assert_eq!(s.player(P0).library.len(), 6);
}

/// Rule 701.24d: "target player shuffles their graveyard into their library"
/// shuffles that player's library when the graveyard is empty, not the
/// controller's.
#[test]
fn a_target_player_with_nothing_to_shuffle_in_shuffles_their_own_library() {
    let id = OracleId::new("test-shuffle-back");
    let spell = CardDefinition::sorcery(id.clone(), "Shuffle Back", "{0}").spell(
        vec![TargetSpec::player()],
        Effect::PutIntoLibrary {
            what: Objects::Matching(ObjectFilter::card_in_graveyard().controlled_by_target(0)),
            position: LibraryPosition::Shuffled,
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, spell)
        .library(P0, &[FOREST; 5])
        .library(P1, &[ISLAND; 5])
        .build();
    for player in [P0, P1] {
        let s = resolve_top(&cast(
            &s,
            P0,
            &id,
            vec![Target::Player(player)],
            Payment::default(),
        ));
        let shuffled: Vec<PlayerId> = s
            .history
            .this_turn
            .iter()
            .filter_map(|e| match e {
                GameEvent::Shuffled { player, .. } => Some(*player),
                _ => None,
            })
            .collect();
        assert_eq!(shuffled, [player]);
    }
}

/// Rules 701.24c-d: "each player shuffles their hand and graveyard into
/// their library" (Timetwister) shuffles each player's own library, even
/// a player with no cards to put there.
#[test]
fn each_player_shuffles_their_own_library_even_with_nothing_to_add() {
    let s = Scenario::new()
        .hand(P0, &[TIMETWISTER, BEAR_CUB])
        .library(P0, &[FOREST; 10])
        .library(P1, &[ISLAND; 10])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &TIMETWISTER, vec![], Payment::from_pool()));
    let shuffled: Vec<PlayerId> = s
        .history
        .this_turn
        .iter()
        .filter_map(|e| match e {
            GameEvent::Shuffled { player, .. } => Some(*player),
            _ => None,
        })
        .collect();
    assert_eq!(shuffled, vec![P0, P1]);
}

/// Rule 701.23f: Aven Mindcensor has an opponent search only the top four
/// cards of the library; the search's other instructions still apply, so
/// the whole library is shuffled.
#[test]
fn aven_mindcensor_limits_a_search_to_the_top_four() {
    let s = Scenario::new()
        .battlefield(P0, &[EVOLVING_WILDS])
        .battlefield(P1, &[AVEN_MINDCENSOR])
        .library(P0, &[BEAR_CUB, BEAR_CUB, BEAR_CUB, FOREST, SWAMP, ISLAND])
        .build();
    let wilds = s.find_on_battlefield(P0, &EVOLVING_WILDS).unwrap();
    let s = resolve_top(&activate(&s, P0, wilds, 0, vec![], Payment::from_pool()).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards {
            candidates, looked, ..
        },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the search, got {:?}", s.pending);
    };
    assert_eq!(looked.len(), 4);
    assert_eq!(candidates.len(), 1, "only the Forest is among the top four");
    let before = s.rng.clone();
    let s = choose(&s, P0, candidates);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert_ne!(s.rng, before, "the library was shuffled");
    assert_eq!(s.player(P0).library.len(), 5);
    // Its controller's own searches aren't limited.
    let s = Scenario::new()
        .battlefield(P0, &[EVOLVING_WILDS, AVEN_MINDCENSOR])
        .library(P0, &[BEAR_CUB, BEAR_CUB, BEAR_CUB, FOREST, SWAMP, ISLAND])
        .build();
    let wilds = s.find_on_battlefield(P0, &EVOLVING_WILDS).unwrap();
    let s = resolve_top(&activate(&s, P0, wilds, 0, vec![], Payment::from_pool()).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the search");
    };
    assert_eq!(candidates.len(), 3);
}

/// Rule 701.24e: shuffling an empty library still triggers "whenever an
/// opponent shuffles their library" (Cosi's Trickster).
#[test]
fn shuffling_an_empty_library_triggers_cosis_trickster() {
    let s = Scenario::new()
        .battlefield(P0, &[FELDONS_CANE])
        .battlefield(P1, &[COSIS_TRICKSTER])
        .build();
    let cane = s.find_on_battlefield(P0, &FELDONS_CANE).unwrap();
    let trickster = s.find_on_battlefield(P1, &COSIS_TRICKSTER).unwrap();
    let s = resolve_top(&activate(&s, P0, cane, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.stack.len(), 1, "the trigger");
    let s = option(&resolve_top(&s), P1, 1);
    assert_eq!(s.power(trickster), Some(2));
}

/// Rule 701.23i: Field of Ruin has each player search; they choose in APNAP
/// order, the active player first.
#[test]
fn field_of_ruin_each_player_searches_in_apnap_order() {
    let s = Scenario::new()
        .battlefield(P0, &[FIELD_OF_RUIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[ROGUES_PASSAGE])
        .library(P0, &[FOREST])
        .library(P1, &[ISLAND])
        .build();
    let field = s.find_on_battlefield(P0, &FIELD_OF_RUIN).unwrap();
    let passage = s.find_on_battlefield(P1, &ROGUES_PASSAGE).unwrap();
    let wastes = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            field,
            1,
            vec![Target::Object(passage)],
            Payment::tap(&wastes),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &ROGUES_PASSAGE).is_some());
    let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a search, got {:?}", s.pending);
    };
    assert_eq!(player, P0, "the active player first");
    let s = choose(&s, P0, candidates);
    let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected P1's search, got {:?}", s.pending);
    };
    assert_eq!(player, P1);
    let s = choose(&s, P1, candidates);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(s.find_on_battlefield(P1, &ISLAND).is_some());
}

/// Rules 401.4 / 401.7: "the owner of target creature puts it into their
/// library second from the top or on the bottom": the owner chooses.
#[test]
fn owner_chooses_second_from_the_top_or_the_bottom() {
    let days = CardDefinition::instant(OracleId::new("test-days"), "Test Days", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position: LibraryPosition::OwnerChoosesNthFromTopOrBottom(2),
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, days)
        .battlefield(P1, &[BEAR_CUB])
        .library(P1, &[FOREST, ISLAND, SWAMP])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let card = s.find_in_hand_named(P0, "Test Days").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::TopOrBottom { from_top, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the owner's choice, got {:?}", s.pending);
    };
    assert_eq!((*player, *from_top), (P1, Some(2)));
    let second = option(&s, P1, 0);
    let lib = &second.player(P1).library;
    assert_eq!(second.object(lib[1]).unwrap().card.name, "Bear Cub");
    assert_eq!(second.object(lib[0]).unwrap().card.name, "Forest");
    let bottom = option(&s, P1, 1);
    let lib = &bottom.player(P1).library;
    assert_eq!(bottom.object(lib[3]).unwrap().card.name, "Bear Cub");
}

/// Casts a Lightning Bolt at player 1 and, holding priority, a {0} instant
/// putting target spell into its owner's library at `position`; returns
/// the position once the instant has resolved.
fn bolt_put_into_library(position: LibraryPosition) -> GameState {
    let lapse = CardDefinition::instant(OracleId::new("test-lapse"), "Test Lapse", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::spell())],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position,
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, lapse)
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST, ISLAND])
        .battlefield(P0, &[MOUNTAIN])
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::tap(&[mountain]),
    );
    let mtg_engine::stack::StackSource::Spell(bolt) = s.stack[0].source else {
        panic!("expected the bolt on the stack");
    };
    let card = s.find_in_hand_named(P0, "Test Lapse").unwrap();
    resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bolt)],
            Payment::from_pool(),
        )
        .unwrap(),
    )
}

/// Rule 405.1: "put target spell on top of its owner's library": the card
/// leaves the stack, its stack entry with it, so nothing resolves.
#[test]
fn a_spell_put_on_top_of_its_owners_library_leaves_the_stack() {
    let s = bolt_put_into_library(LibraryPosition::Top);
    assert!(s.stack.is_empty(), "no stack entry left: {:?}", s.stack);
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Lightning Bolt");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 20);
}

/// Rules 401.4 / 405.1: "the owner of target spell puts it on their choice
/// of the top or bottom of their library": the owner chooses, and the
/// spell's stack entry goes with the card.
#[test]
fn a_spell_its_owner_puts_on_the_bottom_leaves_the_stack() {
    let s = bolt_put_into_library(LibraryPosition::OwnerChooses);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::TopOrBottom { .. },
            ..
        })
    ));
    let s = option(&s, P0, 1);
    assert!(s.stack.is_empty(), "no stack entry left: {:?}", s.stack);
    let lib = &s.player(P0).library;
    assert_eq!(s.object(lib[2]).unwrap().card.name, "Lightning Bolt");
    assert_eq!(s.player(P1).life, 20);
}

/// Rule 110.2a: "exile it, then return it to the battlefield under an
/// opponent's control": the effect states who controls it.
#[test]
fn put_onto_the_battlefield_under_another_players_control() {
    let turncoat = CardDefinition::creature(
        OracleId::new("test-turncoat"),
        "Test Turncoat",
        "{0}",
        &["Human"],
        2,
        3,
    )
    .with_ability(Ability::activated(
        vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::This).named("exiled"),
            Effect::PutOntoBattlefield {
                what: Objects::named("exiled"),
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: Some(PlayerRef::EachOpponent),
                attached_to: None,
            },
        ]),
    ));
    let s = Scenario::new().permanent(P0, turncoat).build();
    let me = s.find_on_battlefield_named(P0, "Test Turncoat").unwrap();
    let s = resolve_top(&activate(&s, P0, me, 0, vec![], Payment::default()).unwrap());
    assert!(s.find_on_battlefield_named(P0, "Test Turncoat").is_none());
    let now = s.find_on_battlefield_named(P1, "Test Turncoat").unwrap();
    let o = s.object(now).unwrap();
    assert_eq!((o.controller, o.owner), (P1, P0));
}

/// Rule 114.2: "Target opponent gets an emblem with ...": the emblem is
/// owned and controlled by that player, so "you" in it is them.
#[test]
fn an_emblem_given_to_another_player_is_theirs() {
    let curse = CardDefinition::sorcery(OracleId::new("test-curse"), "Test Curse", "{0}").spell(
        vec![TargetSpec::opponent()],
        Effect::CreateEmblem {
            abilities: vec![Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Fixed(1),
                },
            )],
            player: PlayerRef::Target(0),
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, curse)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let card = s.find_in_hand_named(P0, "Test Curse").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    let emblem = s.object(s.command[0]).unwrap();
    assert_eq!((emblem.owner, emblem.controller), (P1, P1));
    let s = advance_until(&s, |s| s.turn.active_player == P1 && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);
}

/// Rule 400.7: "{0}: Exile this artifact. If you do, you gain 4 life." A
/// source that leaves the battlefield while its ability waits on the stack
/// is a new object in its graveyard, which the ability doesn't find: it
/// isn't exiled, and nothing is gained.
#[test]
fn an_ability_doesnt_find_its_source_after_it_changes_zones() {
    let idol = CardDefinition::artifact(OracleId::new("test-idol"), "Test Idol", "{0}")
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::This).named("exiled"),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("exiled"),
                            n: 1,
                        },
                        Effect::gain_life(4),
                    ),
                ]),
            )
            .with_text("{0}: Exile this artifact. If you do, you gain 4 life."),
        );
    let smash = CardDefinition::instant(OracleId::new("test-smash"), "Test Smash", "{0}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        )],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .permanent(P0, idol)
        .card_in_hand(P0, smash)
        .build();
    let idol = s.find_on_battlefield_named(P0, "Test Idol").unwrap();
    let s = activate(&s, P0, idol, 0, vec![], Payment::from_pool()).unwrap();
    // Without the response, it's exiled and pays off.
    let undisturbed = resolve_top(&s);
    assert_eq!(undisturbed.exile.len(), 1);
    assert_eq!(undisturbed.player(P0).life, 24);
    let smash = s.find_in_hand_named(P0, "Test Smash").unwrap();
    let s = cast_from(
        &s,
        P0,
        smash,
        vec![Target::Object(idol)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&resolve_top(&s));
    assert!(
        s.exile.is_empty(),
        "the card in the graveyard is a new object"
    );
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(s.player(P0).life, 20);
}

/// Rule 400.7e: an ability that triggers on its source moving ("when this
/// creature dies, return it to its owner's hand") finds the new object in
/// the zone it moved to.
#[test]
fn a_leaves_the_battlefield_trigger_finds_the_new_object() {
    let phoenix = CardDefinition::creature(
        OracleId::new("test-phoenix"),
        "Test Phoenix",
        "{0}",
        &[],
        1,
        1,
    )
    .with_ability(Ability::triggered(
        Trigger::dies(ObjectFilter::attached_self()),
        vec![],
        Effect::ReturnToHand(Objects::This),
    ));
    let smash = CardDefinition::instant(OracleId::new("test-smash"), "Test Smash", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .permanent(P0, phoenix)
        .card_in_hand(P0, smash)
        .build();
    let phoenix = s.find_on_battlefield_named(P0, "Test Phoenix").unwrap();
    let smash = s.find_in_hand_named(P0, "Test Smash").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            smash,
            vec![Target::Object(phoenix)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = resolve_top(&s);
    assert!(s.find_in_hand_named(P0, "Test Phoenix").is_some());
}

/// Rules 401.4 / 608.2c: "for each attacking creature, its owner puts it on
/// their choice of the top or bottom of their library" (Aetherspouts): each
/// owner chooses for their own, in the order they choose, and every one
/// moves at once.
#[test]
fn owners_put_several_objects_on_the_top_or_bottom_of_their_libraries() {
    let spouts = CardDefinition::instant(OracleId::new("test-spouts"), "Test Spouts", "{0}").spell(
        vec![],
        Effect::PutIntoLibrary {
            what: Objects::Matching(ObjectFilter::creature()),
            position: LibraryPosition::OwnerChooses,
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, spouts)
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS, LLANOWAR_ELVES])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[FOREST])
        .library(P1, &[FOREST])
        .build();
    let mine = |card: &OracleId| s.find_on_battlefield(P0, card).unwrap();
    let (bear, lions, elves) = (
        mine(&BEAR_CUB),
        mine(&SAVANNAH_LIONS),
        mine(&LLANOWAR_ELVES),
    );
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let card = s.find_in_hand_named(P0, "Test Spouts").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    // P0 first (APNAP): the Bear on top; the other two on the bottom, in
    // the order asked next.
    let s = choose(&s, P0, vec![bear]);
    assert_eq!(s.permanents().count(), 4, "nothing has moved yet");
    let s = choose(&s, P0, vec![elves, lions]);
    let s = choose(&s, P1, vec![]);
    assert_eq!(s.permanents().count(), 0);
    let names = |p: PlayerId| -> Vec<String> {
        s.player(p)
            .library
            .iter()
            .map(|id| s.object(*id).unwrap().card.name.clone())
            .collect()
    };
    assert_eq!(
        names(P0),
        vec!["Bear Cub", "Forest", "Llanowar Elves", "Savannah Lions"]
    );
    assert_eq!(names(P1), vec!["Forest", "Bear Cub"]);
    assert!(s.object(theirs).is_none());
}

/// "You gain life equal to target creature card in your graveyard's
/// power", for the test below.
fn graveyard_power_gainer() -> CardDefinition {
    CardDefinition::sorcery(
        OracleId::new("test-graveyard-power-gainer"),
        "Graveyard Power Gainer",
        "{0}",
    )
    .spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .with(Predicate::Type(vec![CardType::Creature]))
                .you_control(),
        )],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Quantity {
                of: Objects::Target(0),
                what: Quantity::Power,
            },
        },
    )
}

/// Rules 400.7 / 608.2h: a creature card in a graveyard is a new object;
/// a target chosen there is read as the card, not as the permanent it was
/// before it died this turn (a 2/2 that died with a +1/+1 counter has power
/// 2 in the graveyard).
#[test]
fn a_target_card_in_a_graveyard_is_read_as_the_card() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .card_in_hand(P0, graveyard_power_gainer())
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let card = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-graveyard-power-gainer"),
        vec![Target::Object(card)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 22, "the card's power, 2, not 3");
}

/// Rules 400.7 / 608.2h: "return target creature card from your graveyard to
/// your hand. If it's a Zombie card, ...": the card, not the permanent it
/// was before it died this turn, asked before it moves or after.
#[test]
fn what_a_target_card_in_a_graveyard_is_doesnt_look_back_at_the_permanent() {
    let shambling = Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached_self(),
        changes: CharacteristicChanges {
            add_subtypes: vec!["Zombie".into()],
            ..Default::default()
        },
    });
    let creature =
        CardDefinition::creature(OracleId::new("golem"), "Golem", "{3}", &["Golem"], 2, 2)
            .with_ability(shambling);
    let gain_if = |subtype: &str, life| {
        Effect::when(
            Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::in_zone(FilterZone::Any).subtype(subtype),
            },
            Effect::gain_life(life),
        )
    };
    let recruit = CardDefinition::sorcery(OracleId::new("test-recruit"), "Test Recruit", "{0}")
        .spell(
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::seq(vec![
                gain_if("Zombie", 1),
                gain_if("Golem", 10),
                Effect::ReturnToHand(Objects::Target(0)),
                gain_if("Zombie", 100),
                gain_if("Golem", 1000),
            ]),
        );
    let s = Scenario::new()
        .permanent(P0, creature)
        .hand(P0, &[LIGHTNING_BOLT])
        .card_in_hand(P0, recruit)
        .mana(P0, ManaType::Red, 1)
        .build();
    let golem = OracleId::new("golem");
    let permanent = s.find_on_battlefield(P0, &golem).unwrap();
    let bolt = vec![Target::Object(permanent)];
    let s = resolve_top(&cast(&s, P0, &LIGHTNING_BOLT, bolt, Payment::from_pool()));
    let card = s.find_in_graveyard(P0, &golem).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-recruit"),
        vec![Target::Object(card)],
        Payment::default(),
    ));
    assert!(s.find_in_hand(P0, &golem).is_some());
    assert_eq!(s.player(P0).life, 1030, "a Golem and no Zombie, both times");
}

/// Rules 608.2h / 400.7: "return target creature card from your graveyard
/// to your hand ... damage equal to that card's power": the card's power as
/// it last existed in the graveyard, even when it died this turn with
/// counters on it (that permanent was a different object).
#[test]
fn a_card_that_left_the_graveyard_is_judged_as_it_was_there() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 3)
        .hand(P0, &[DOOM_BLADE, LIE_IN_WAIT])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert_eq!(s.power(bears), Some(5));
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOOM_BLADE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let card = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIE_IN_WAIT,
        vec![Target::Object(card), Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(
        s.object(angel).map(|o| o.damage),
        Some(2),
        "the card's 2 power"
    );
}

/// Rules 608.2n / 603.7: "exile that card instead of putting it into your
/// graveyard as it resolves. If you do, return it to your hand at the
/// beginning of the next end step" (`ExileAsItResolves::if_you_do`): the
/// card comes back at the end step.
#[test]
fn a_spell_exiled_as_it_resolves_returns_at_the_next_end_step() {
    let feather = CardDefinition::enchantment(OracleId::new("test-feather"), "Test Feather", "{0}")
        .with_ability(Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Instant)),
            vec![],
            Effect::ExileAsItResolves {
                spells: Objects::Triggering,
                counters: vec![],
                optional: false,
                plotted: false,
                if_you_do: Some(Box::new(Effect::delayed(
                    mtg_engine::state::DelayedAt::NextEndStep,
                    Effect::ReturnToHand(Objects::named("exiled")),
                ))),
            },
        ));
    let s = Scenario::new()
        .permanent(P0, feather)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none());
    assert!(
        s.find_in_hand(P0, &LIGHTNING_BOLT).is_none(),
        "exiled for now"
    );
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(
        s.find_in_hand(P0, &LIGHTNING_BOLT).is_some(),
        "back at the end step"
    );
}

/// Rules 400.11b / 406.3: "reveal an artifact card you own from outside
/// the game or choose a face-up artifact card you own in exile. Put that
/// card into your hand": the exiled artifact is offered after the
/// sideboard's, and choosing it moves it from exile.
#[test]
fn a_card_from_outside_the_game_or_from_exile() {
    let wish = CardDefinition::sorcery(OracleId::new("test-wish"), "Test Wish", "{0}").spell(
        vec![],
        Effect::from_outside_game_to_hand(
            ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
        )
        .or_choose(
            ObjectFilter::in_zone(FilterZone::Exile)
                .you_own()
                .face_down(false)
                .with_type(CardType::Artifact),
        ),
    );
    let s = Scenario::new()
        .card_in_hand(P0, wish)
        .sideboard(P0, &[SOL_RING, LIGHTNING_BOLT])
        .exile(P0, &[MIND_STONE])
        .exile(P1, &[SOL_RING])
        .build();
    let card = s.find_in_hand_named(P0, "Test Wish").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let Some(Decision::EffectChoice {
        choice:
            EffectChoice::FromOutsideGame {
                candidates,
                objects,
                ..
            },
        ..
    }) = &s.pending
    else {
        panic!("a wish: {:?}", s.pending);
    };
    assert_eq!(candidates, &vec![0], "the Sol Ring outside the game");
    assert_eq!(
        objects.len(),
        1,
        "P0's exiled Mind Stone, not P1's Sol Ring"
    );
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &MIND_STONE).is_some());
    assert_eq!(s.player(P0).sideboard.len(), 2);
}

/// Rule 401.7: "put target creature into its owner's library just beneath
/// the top X cards, where X is the number of Plains you control": N is
/// computed as it's put there (X + 1 from the top), and in a library with
/// fewer cards it goes on the bottom.
#[test]
fn rule_401_7_nth_from_the_top_with_a_computed_n() {
    let quarry = CardDefinition::sorcery(OracleId::new("test-quarry"), "Test Quarry", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position: LibraryPosition::NthFromTopAmount(Amount::Plus(
                Box::new(Amount::Aggregate {
                    over: Objects::Matching(
                        ObjectFilter::permanent().subtype("Plains").you_control(),
                    ),
                    what: Aggregate::Count,
                }),
                1,
            )),
        },
    );
    let build = |library: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[PLAINS, PLAINS])
            .battlefield(P1, &[BEAR_CUB])
            .library(P1, library)
            .card_in_hand(P0, quarry.clone())
            .build()
    };
    let put = |s: &GameState| {
        let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        let card = s.find_in_hand_named(P0, "Test Quarry").unwrap();
        resolve_top(
            &cast_from(s, P0, card, vec![Target::Object(bear)], Payment::default()).unwrap(),
        )
    };
    let s = build(&[FOREST, MOUNTAIN, ISLAND, SWAMP]);
    let before = s.player(P1).library.clone();
    let s = put(&s);
    let library = &s.player(P1).library;
    assert_eq!(&library[..2], &before[..2], "beneath the top two");
    assert_eq!(s.object(library[2]).unwrap().card.oracle_id, Some(BEAR_CUB));
    let s = put(&build(&[FOREST]));
    let library = &s.player(P1).library;
    assert_eq!(library.len(), 2);
    assert_eq!(
        s.object(library[1]).unwrap().card.oracle_id,
        Some(BEAR_CUB),
        "the bottom"
    );
}

/// Rules 701.24a / 608.2n: a resolving spell that shuffles "[this spell]
/// and [its targets] into their owners' libraries" names itself on the
/// stack (`ObjectFilter::in_zone(FilterZone::Any).this()`, not the
/// permanent-only `attached_self()`): it goes to its owner's library with
/// the targets, and not to the graveyard as it finishes resolving.
#[test]
fn rule_608_2n_a_resolving_spell_shuffles_itself_and_its_targets_away() {
    let remember = CardDefinition::sorcery(OracleId::new("test-remember"), "Remember", "{0}")
        .spell(
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::PutIntoLibrary {
                what: Objects::Matching(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                    ObjectFilter::in_zone(FilterZone::Any).this(),
                    ObjectFilter::in_zone(FilterZone::Any).among_targets(),
                ])),
                position: LibraryPosition::Shuffled,
            },
        );
    let s = Scenario::new()
        .card_in_hand(P0, remember)
        .graveyard(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-remember"),
        vec![Target::Object(bears)],
        Payment::default(),
    ));
    assert!(s.stack.is_empty());
    assert!(s.player(P0).graveyard.is_empty());
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(s.player(P1).library.len(), 1);
    assert!(s.player(P1).graveyard.is_empty());
}

/// Rule 400.11b: "up to N cards you own from outside the game" (Research
/// // Development): chosen one at a time, at most N, and the player may
/// stop early.
#[test]
fn rule_400_11b_up_to_n_cards_from_outside_the_game() {
    let wish = CardDefinition::sorcery(OracleId::new("test-two-wishes"), "Test Two Wishes", "{0}")
        .spell(
            vec![],
            Effect::from_outside_game_to_hand(ObjectFilter::in_zone(FilterZone::Any))
                .up_to_cards(2),
        );
    let start = || {
        let s = Scenario::new()
            .card_in_hand(P0, wish.clone())
            .sideboard(P0, &[FOREST, ISLAND, MOUNTAIN])
            .build();
        let card = s.find_in_hand_named(P0, "Test Two Wishes").unwrap();
        resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap())
    };
    let s = start();
    assert_prompt_readable("first of two", &s);
    let s = option(&s, P0, 1);
    let Some(Decision::EffectChoice {
        choice:
            EffectChoice::FromOutsideGame {
                candidates,
                remaining,
                ..
            },
        ..
    }) = &s.pending
    else {
        panic!("the second card: {:?}", s.pending);
    };
    assert_eq!((candidates.len(), *remaining), (2, 1));
    let s = option(&s, P0, 1);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).sideboard.len(), 1);

    // Stopping after the first.
    let s = option(&start(), P0, 0);
    let s = option(&s, P0, 2);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Rules 401.4 / 608.2d: "choose two cards from [target player's hand]. Put
/// them on top of that player's library in any order" (Agonizing
/// Memories): the text has the spell's controller put them there, so the
/// controller orders them, though another player owns them.
#[test]
fn rule_608_2d_in_any_order_is_ordered_by_the_player_putting_them() {
    let memories = CardDefinition::sorcery(OracleId::new("test-memories"), "Test Memories", "{0}")
        .spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Target(0)),
                    filter: ObjectFilter::card_in_hand(),
                    min: 2,
                    max: 2,
                    destination: CardDestination::Stay,
                    rest: RestDestination::Stay,
                    together: vec![],
                }
                .named("taken"),
                Effect::PutIntoLibrary {
                    what: Objects::named("taken"),
                    position: LibraryPosition::TopInAnyOrder,
                },
            ]),
        );
    let s = Scenario::new()
        .card_in_hand(P0, memories)
        .hand(P1, &[BEAR_CUB, FOREST])
        .library(P1, &[ISLAND])
        .build();
    let card = s.find_in_hand_named(P0, "Test Memories").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    let bear = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let s = choose(&s, P0, vec![bear, forest]);
    let Some(Decision::EffectChoice {
        player: P0,
        choice: EffectChoice::OrderCards { .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("the caster orders them: {:?}", s.pending);
    };
    let s = choose(&s, P0, vec![forest, bear]);
    let names: Vec<String> = s
        .player(P1)
        .library
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(names, vec!["Forest", "Bear Cub", "Island"]);
}

/// Rule 401.4: "put all creatures on the bottom of their owners'
/// libraries" (Hallowed Burial) says nobody to order them: each owner
/// arranges the cards going into their own library, in APNAP order.
#[test]
fn rule_401_4_the_owner_arranges_cards_put_together_into_their_library() {
    let burial = CardDefinition::sorcery(OracleId::new("test-burial"), "Test Burial", "{0}").spell(
        vec![],
        Effect::PutIntoLibrary {
            what: Objects::Matching(ObjectFilter::creature()),
            position: LibraryPosition::BottomArrangedByOwner,
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, burial)
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB, LLANOWAR_ELVES])
        .library(P0, &[FOREST])
        .library(P1, &[FOREST])
        .build();
    let card = s.find_in_hand_named(P0, "Test Burial").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let order = |s: &GameState, p: PlayerId| -> GameState {
        let Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::OrderCards { cards, bottom },
            ..
        }) = s.pending.clone()
        else {
            panic!("{p:?} orders their cards: {:?}", s.pending);
        };
        assert_eq!(player, p);
        assert!(bottom);
        assert!(cards.iter().all(|id| s.object(*id).unwrap().owner == p));
        let mut cards = cards;
        cards.sort_by_key(|id| s.object(*id).unwrap().card.name.clone());
        choose(s, p, cards)
    };
    let s = order(&s, P0);
    let s = order(&s, P1);
    assert!(s.pending.is_none());
    assert_eq!(s.permanents().count(), 0);
    let names = |p: PlayerId| -> Vec<String> {
        s.player(p)
            .library
            .iter()
            .map(|id| s.object(*id).unwrap().card.name.clone())
            .collect()
    };
    // The first named ends up on top of the cards put on the bottom.
    assert_eq!(names(P0), vec!["Forest", "Bear Cub", "Savannah Lions"]);
    assert_eq!(names(P1), vec!["Forest", "Bear Cub", "Llanowar Elves"]);
}

/// Rule 404.2: "reorder your graveyard at random": the same cards in an
/// order nobody chose; the other graveyard stays as it is.
#[test]
fn rule_404_2_reorder_a_graveyard_at_random() {
    let mix = CardDefinition::instant(OracleId::new("test-mix"), "Mix", "{0}").spell(
        vec![],
        Effect::ReorderGraveyardAtRandom(PlayerRef::Controller),
    );
    let mut orders = std::collections::BTreeSet::new();
    for seed in 0..12 {
        let s = Scenario::new()
            .seed(seed)
            .graveyard(P0, &[BEAR_CUB, FOREST, ISLAND, MOUNTAIN])
            .graveyard(P1, &[FOREST, ISLAND, MOUNTAIN])
            .card_in_hand(P0, mix.clone())
            .build();
        let card = s.find_in_hand_named(P0, "Mix").unwrap();
        let after = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
        assert!(after.pending.is_none());
        assert_eq!(after.player(P1).graveyard, s.player(P1).graveyard);
        let order = after.player(P0).graveyard[..4].to_vec();
        let mut sorted = order.clone();
        sorted.sort();
        let mut was = s.player(P0).graveyard.clone();
        was.sort();
        assert_eq!(sorted, was, "the same cards, the spell on top of them");
        orders.insert(order);
    }
    assert!(orders.len() > 1);
}

/// Rule 408.1: a filter over the command zone: the emblems a player owns
/// (114.1), not the other player's nor anything in another zone.
#[test]
fn rule_408_1_objects_in_the_command_zone() {
    let emblem = |player| Effect::CreateEmblem {
        abilities: vec![],
        player,
    };
    let count = CardDefinition::instant(OracleId::new("test-count"), "Count", "{0}").spell(
        vec![],
        Effect::seq(vec![
            emblem(PlayerRef::Controller),
            emblem(PlayerRef::Controller),
            emblem(PlayerRef::EachOpponent),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::in_zone(FilterZone::Command).you_own()),
                    what: Aggregate::Count,
                },
            },
        ]),
    );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .graveyard(P0, &[FOREST])
        .card_in_hand(P0, count)
        .build();
    let card = s.find_in_hand_named(P0, "Count").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_eq!(s.command.len(), 3);
    assert_eq!(s.player(P0).life, 22);
}

/// Rules 608.2n / 614.1a: "you may exile that spell instead of putting it
/// into its owner's graveyard as it resolves. If you do, ...": asked as it
/// finishes resolving; declined, it goes to the graveyard and nothing more
/// happens.
#[test]
fn you_may_exile_a_spell_as_it_resolves() {
    let foundry = CardDefinition::enchantment(OracleId::new("test-keep"), "Test Keep", "{0}")
        .with_ability(Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Instant)),
            vec![],
            Effect::ExileAsItResolves {
                spells: Objects::Triggering,
                counters: vec![],
                optional: true,
                plotted: false,
                if_you_do: Some(Box::new(Effect::gain_life(5))),
            },
        ));
    let s = Scenario::new()
        .permanent(P0, foundry)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P1).life, 17);
    assert!(s.pending.is_some(), "asked");
    assert_prompt_readable("exile it instead", &s);
    let yes = option(&s, P0, 1);
    exiled(&yes, &LIGHTNING_BOLT);
    assert_eq!(yes.player(P0).life, 25);
    assert!(yes.stack.is_empty() && yes.pending.is_none());
    let no = option(&s, P0, 0);
    assert!(no.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(no.player(P0).life, 20);
    assert!(no.stack.is_empty() && no.pending.is_none());
}

/// Rules 408.3 / 903.9 / 113.6: an effect may put a permanent into the
/// command zone and another put the card from there onto the battlefield. In
/// between, it's a card there and not an emblem: no static or activated
/// ability of it works, and an effect about its zone finds it. It enters as
/// its own text says (614.12), a new object (400.7).
#[test]
fn a_card_goes_to_the_command_zone_and_back() {
    let general = || {
        CardDefinition::creature(
            OracleId::new("test-general"),
            "General",
            "{0}",
            &["Soldier"],
            2,
            2,
        )
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::anthem(
            ObjectFilter::creature().you_control(),
            1,
            1,
        ))
        .with_ability(
            Ability::activated(vec![], vec![], Effect::gain_life(1))
                .with_text("{0}: You gain 1 life."),
        )
    };
    let retreat = CardDefinition::instant(OracleId::new("test-retreat"), "Retreat", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::PutIntoCommandZone(Objects::Target(0)),
    );
    let muster = CardDefinition::instant(OracleId::new("test-muster"), "Muster", "{0}").spell(
        vec![],
        Effect::PutOntoBattlefield {
            what: Objects::Matching(ObjectFilter::in_zone(FilterZone::Command).you_own()),
            owner_controls: false,
            tapped: false,
            counters: vec![],
            under: None,
            attached_to: None,
        },
    );
    let s = Scenario::new()
        .permanent(P0, general())
        .battlefield(P0, &[BEAR_CUB])
        .card_in_command_zone(P1, general())
        .card_in_hand(P0, retreat)
        .card_in_hand(P0, muster)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let there = s.find_on_battlefield_named(P0, "General").unwrap();
    assert_eq!(pt(&s, cub), (3, 3), "the other General isn't in play");
    let hand = |s: &GameState, name| s.find_in_hand_named(P0, name).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            hand(&s, "Retreat"),
            vec![Target::Object(there)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.object(there).is_none());
    let general = s
        .objects
        .values()
        .find(|o| o.owner == P0 && o.zone == Zone::Command)
        .expect("in the command zone")
        .id;
    assert!(s.card_in_command_zone(general));
    assert_eq!(s.command.len(), 2, "with the other General");
    assert_eq!(pt(&s, cub), (2, 2));
    assert!(activate(&s, P0, general, 2, vec![], Payment::default()).is_err());
    let emblems = ObjectFilter::emblem();
    assert_eq!(
        s.evaluate_amount(
            &Amount::Aggregate {
                over: Objects::Matching(emblems),
                what: Aggregate::Count,
            },
            P0,
            None
        ),
        0
    );
    let s =
        resolve_top(&cast_from(&s, P0, hand(&s, "Muster"), vec![], Payment::default()).unwrap());
    let back = s.find_on_battlefield_named(P0, "General").unwrap();
    assert!(back != general && s.object(back).unwrap().tapped);
    assert_eq!(pt(&s, cub), (3, 3));
    assert!(s.find_on_battlefield_named(P1, "General").is_none());
}
