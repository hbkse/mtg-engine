//! Choices a replacement effect leaves to a player as a card changes zones
//! (rules 614.1a, 616.1, 401.4): "you may [put it somewhere else]
//! instead", asked of the affected object's controller before the event
//! (`Decision::OptionalReplacement`), wherever the move happens (an
//! effect, a state-based action, a cost); and the order of several cards a
//! replacement puts into one library position at the same time, chosen by
//! their owner (`Decision::OrderLibraryCards`).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// "All Slivers have 'If this permanent would be put into a graveyard, you
/// may put it on top of its owner's library instead.'"
fn lung_sliver() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-lung-sliver"),
        "Test Lung Sliver",
        "{0}",
        &["Sliver"],
        3,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent().subtype("Sliver"),
        ability: Box::new(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::attached_self(),
            },
            instead: Instead::Optional(Box::new(Instead::PutOnTopOfLibrary)),
        })),
    }))
}

fn sliver(name: &str) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{}", name.to_lowercase().replace(' ', "-"))),
        name,
        "{0}",
        &["Sliver"],
        1,
        1,
    )
}

fn destroy_spell() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-slay"), "Test Slay", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::creature())],
        Effect::Destroy(Objects::Target(0)),
    )
}

fn wrath() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-wrath"), "Test Wrath", "{0}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
    )
}

/// "If a card would be put into enchanted player's graveyard from
/// anywhere, instead that card is revealed and put on the bottom of that
/// player's library."
fn wheel(enchanted: PlayerId, s: &mut GameState) {
    let id = s.find_on_battlefield_named(P0, "Test Wheel").unwrap();
    s.object_mut(id).unwrap().attached_to_player = Some(enchanted);
}

fn wheel_card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(
        OracleId::new("test-wheel"),
        "Test Wheel",
        "{0}",
        ControllerFilter::Any,
    )
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: ObjectFilter::in_zone(FilterZone::Any)
                .represented_by_card()
                .owned_by(ControllerFilter::EnchantedPlayer),
        },
        instead: Instead::Reveal(Box::new(Instead::PutOnBottomOfLibrary)),
    }))
}

fn cast_and_resolve(s: &GameState, name: &str, targets: Vec<Target>) -> GameState {
    let card = s.find_in_hand_named(P0, name).unwrap();
    resolve_top(&cast_from(s, P0, card, targets, Payment::default()).unwrap())
}

fn named_in_library(s: &GameState, player: PlayerId, name: &str) -> Option<usize> {
    s.player(player)
        .library
        .iter()
        .position(|id| s.object(*id).unwrap().card.name == name)
}

/// Rules 614.1a / 616.1 / 608.2: "you may put it on top of its owner's
/// library instead" is the affected permanent's controller's choice, made
/// as the event would happen: a destroy effect asks it before the
/// permanent moves; yes puts it on top of the library, no lets it go to
/// the graveyard.
#[test]
fn rule_614_1a_an_optional_replacement_asks_before_a_destroyed_permanent_moves() {
    let s = Scenario::new()
        .permanent(P1, lung_sliver())
        .card_in_hand(P0, destroy_spell())
        .library(P1, &[FOREST])
        .build();
    let target = s.find_on_battlefield_named(P1, "Test Lung Sliver").unwrap();
    let s = cast_and_resolve(&s, "Test Slay", vec![Target::Object(target)]);
    match &s.pending {
        Some(Decision::OptionalReplacement { player, object, .. }) => {
            assert_eq!(*player, P1, "the permanent's controller chooses");
            assert_eq!(*object, target);
        }
        other => panic!("expected the optional replacement, got {other:?}"),
    }
    assert!(
        s.find_on_battlefield_named(P1, "Test Lung Sliver")
            .is_some(),
        "asked before it moves"
    );
    let yes = option(&s, P1, 1);
    assert!(yes.pending.is_none());
    assert_eq!(named_in_library(&yes, P1, "Test Lung Sliver"), Some(0));
    assert!(
        yes.find_in_graveyard_named(P1, "Test Lung Sliver")
            .is_none()
    );
    assert!(
        yes.find_in_graveyard_named(P0, "Test Slay").is_some(),
        "the spell finished resolving"
    );
    let no = option(&s, P1, 0);
    assert!(no.find_in_graveyard_named(P1, "Test Lung Sliver").is_some());
    assert_eq!(named_in_library(&no, P1, "Test Lung Sliver"), None);
}

/// Rules 614.1a / 704.5g / 704.3: a creature dealt lethal damage is
/// destroyed by a state-based action; its controller is asked whether to
/// apply the optional replacement before it moves.
#[test]
fn rule_614_1a_an_optional_replacement_during_state_based_actions() {
    let s = Scenario::new()
        .permanent(P1, lung_sliver())
        .permanent(P1, sliver("Test Small Sliver"))
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let small = s
        .find_on_battlefield_named(P1, "Test Small Sliver")
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(small)],
        Payment::from_pool(),
    ));
    assert!(
        matches!(&s.pending, Some(Decision::OptionalReplacement { player, object, .. })
            if *player == P1 && *object == small),
        "{:?}",
        s.pending
    );
    let s = option(&s, P1, 1);
    assert_eq!(named_in_library(&s, P1, "Test Small Sliver"), Some(0));
    assert!(s.priority.is_some());
}

/// Rules 614.1a / 602.2b / 118.3: a permanent sacrificed to pay a cost is
/// put into a graveyard as the cost is paid; the optional replacement is
/// asked before anything of the activation happens, and the activation
/// then goes on with the answer.
#[test]
fn rule_614_1a_an_optional_replacement_on_a_sacrifice_cost() {
    let altar = CardDefinition::artifact(OracleId::new("test-altar"), "Test Altar", "{0}")
        .with_ability(Ability::Activated(ActivatedAbility::new(
            vec![Cost::SacrificeMatching(ObjectFilter::creature())],
            vec![],
            Effect::gain_life(1),
        )));
    let s = Scenario::new()
        .permanent(P0, altar)
        .permanent(P0, lung_sliver())
        .build();
    let altar = s.find_on_battlefield_named(P0, "Test Altar").unwrap();
    let lung = s.find_on_battlefield_named(P0, "Test Lung Sliver").unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(lung)],
        ..Payment::default()
    };
    let asked = activate(&s, P0, altar, 0, vec![], payment).unwrap();
    assert!(matches!(
        &asked.pending,
        Some(Decision::OptionalReplacement { player: P0, .. })
    ));
    assert!(asked.stack.is_empty(), "nothing happened yet");
    assert!(asked.object(lung).is_some());
    let s = option(&asked, P0, 1);
    assert_eq!(s.stack.len(), 1, "the ability was activated");
    assert_eq!(named_in_library(&s, P0, "Test Lung Sliver"), Some(0));
    assert_eq!(s.priority, Some(P0));
}

/// Rules 614.4 / 614.1a / 401.4 (Pulmonic Sliver's rulings): the
/// replacement the granting Sliver gives applies to it and to every Sliver
/// destroyed at the same time as it; each is its controller's choice, and
/// the owner orders the ones put on top of the library together, the
/// order known only to them.
#[test]
fn rule_401_4_slivers_destroyed_together_are_ordered_by_their_owner() {
    let s = Scenario::new()
        .permanent(P0, lung_sliver())
        .permanent(P0, sliver("Test Red Sliver"))
        .permanent(P0, sliver("Test Blue Sliver"))
        .card_in_hand(P0, wrath())
        .library(P0, &[FOREST])
        .build();
    let lung = s.find_on_battlefield_named(P0, "Test Lung Sliver").unwrap();
    let red = s.find_on_battlefield_named(P0, "Test Red Sliver").unwrap();
    let blue = s.find_on_battlefield_named(P0, "Test Blue Sliver").unwrap();
    let mut s = cast_and_resolve(&s, "Test Wrath", vec![]);
    let mut asked = vec![];
    while let Some(Decision::OptionalReplacement { object, .. }) = &s.pending {
        asked.push(*object);
        s = option(&s, P0, 1);
    }
    asked.sort();
    let mut all = vec![lung, red, blue];
    all.sort();
    assert_eq!(asked, all, "each Sliver is asked about once");
    let Some(Decision::OrderLibraryCards {
        player,
        cards,
        bottom,
        ..
    }) = &s.pending
    else {
        panic!("expected the order of the cards, got {:?}", s.pending);
    };
    assert_eq!(*player, P0);
    assert!(!bottom);
    assert_eq!(cards.len(), 3);
    let s = choose(&s, P0, vec![blue, lung, red]);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(named_in_library(&s, P0, "Test Blue Sliver"), Some(0));
    assert_eq!(named_in_library(&s, P0, "Test Lung Sliver"), Some(1));
    assert_eq!(named_in_library(&s, P0, "Test Red Sliver"), Some(2));
    assert_eq!(named_in_library(&s, P0, "Forest"), Some(3));
    let top = s.player(P0).library[0];
    assert!(s.knows(top, P0));
    assert!(!s.knows(top, P1), "the order isn't revealed (401.4)");
}

/// Rule 401.4: one card put into a library position needs no order; a
/// Sliver declined goes to the graveyard and isn't among the cards ordered.
#[test]
fn rule_401_4_no_order_for_a_single_card() {
    let s = Scenario::new()
        .permanent(P0, lung_sliver())
        .permanent(P0, sliver("Test Red Sliver"))
        .card_in_hand(P0, wrath())
        .build();
    let lung = s.find_on_battlefield_named(P0, "Test Lung Sliver").unwrap();
    let mut s = cast_and_resolve(&s, "Test Wrath", vec![]);
    while let Some(Decision::OptionalReplacement { object, .. }) = &s.pending {
        let yes = usize::from(*object == lung);
        s = option(&s, P0, yes);
    }
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(named_in_library(&s, P0, "Test Lung Sliver"), Some(0));
    assert!(s.find_in_graveyard_named(P0, "Test Red Sliver").is_some());
}

/// Rules 614.1a / 701.20a / 401.4 (Wheel of Sun and Moon's rulings):
/// several cards milled at once under "instead that card is revealed and
/// put on the bottom of that player's library" are all revealed and put
/// on the bottom at the same time, in the order their owner chooses.
#[test]
fn rule_401_4_milled_cards_go_to_the_bottom_in_the_owners_order() {
    let mill = CardDefinition::sorcery(OracleId::new("test-mill"), "Test Mill", "{0}").spell(
        vec![],
        Effect::Mill {
            player: PlayerRef::Controller,
            count: Amount::Fixed(2),
        },
    );
    let mut s = Scenario::new()
        .permanent(P0, wheel_card())
        .card_in_hand(P0, mill)
        .library(P0, &[ISLAND, MOUNTAIN, FOREST])
        .build();
    wheel(P0, &mut s);
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let mountain = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    let s = cast_and_resolve(&s, "Test Mill", vec![]);
    let Some(Decision::OrderLibraryCards {
        player,
        cards,
        bottom,
        ..
    }) = &s.pending
    else {
        panic!("expected the order of the cards, got {:?}", s.pending);
    };
    assert_eq!(*player, P0);
    assert!(bottom);
    let mut c = cards.clone();
    c.sort();
    let mut expected = vec![island, mountain];
    expected.sort();
    assert_eq!(c, expected);
    let s = choose(&s, P0, vec![mountain, island]);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    // Forest stays; the spell itself went to the bottom after them.
    assert_eq!(named_in_library(&s, P0, "Forest"), Some(0));
    assert_eq!(named_in_library(&s, P0, "Mountain"), Some(1));
    assert_eq!(named_in_library(&s, P0, "Island"), Some(2));
    assert_eq!(named_in_library(&s, P0, "Test Mill"), Some(3));
    assert!(s.player(P0).graveyard.is_empty());
    assert!(
        queries::log_text(&s).iter().any(|l| l.contains("revealed")),
        "the cards are revealed: {:?}",
        queries::log_text(&s)
    );
}

/// Rule 108.2 (Wheel of Sun and Moon's rulings): a token isn't a card, so
/// "if a card would be put into enchanted player's graveyard" leaves it
/// alone: it goes to the graveyard and ceases to exist (704.5d).
#[test]
fn rule_108_2_a_token_is_not_a_card_for_a_graveyard_replacement() {
    let token = CardDefinition::creature_token("Test Thopter", &[], &["Thopter"], 1, 1);
    let mut s = Scenario::new()
        .permanent(P0, wheel_card())
        .permanent(P0, token)
        .card_in_hand(P0, destroy_spell())
        .build();
    wheel(P0, &mut s);
    let thopter = s.find_on_battlefield_named(P0, "Test Thopter").unwrap();
    let s = cast_and_resolve(&s, "Test Slay", vec![Target::Object(thopter)]);
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield_named(P0, "Test Thopter").is_none());
    assert_eq!(named_in_library(&s, P0, "Test Thopter"), None);
    assert_eq!(
        named_in_library(&s, P0, "Test Slay"),
        Some(0),
        "the spell card is"
    );
}

/// "If damage would be dealt to this creature, sacrifice that many
/// permanents instead" (Dralnu, Lich Lord).
fn lich() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-lich"),
        "Test Lich",
        "{0}",
        &["Zombie"],
        3,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DamageDealt {
            source: ObjectFilter::in_zone(FilterZone::Any),
            opponents_only: false,
            combat: None,
            to: Some(ObjectFilter::attached_self()),
            to_player: None,
        },
        instead: Instead::Effect(Box::new(Effect::PlayerSacrifices {
            player: PlayerRef::Controller,
            filter: ObjectFilter::permanent(),
            count: Amount::EventAmount,
        })),
    }))
}

/// Rules 614.1a / 701.21a / 608.2d: a replacement effect whose instructions
/// ask a choice ("sacrifice that many permanents instead") asks it of the
/// player they name as the event would happen, before anything changes
/// (`Decision::ReplacementEffectChoice`); the event then happens with the
/// answer: the chosen permanents are sacrificed and no damage is dealt.
/// A wrong answer is refused.
#[test]
fn rule_614_1a_a_replacement_effects_instructions_ask_their_choice() {
    let s = Scenario::new()
        .permanent(P1, lich())
        .battlefield(P1, &[FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let lich = s.find_on_battlefield_named(P1, "Test Lich").unwrap();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = cast_from(
        &s,
        P0,
        bolt,
        vec![Target::Object(lich)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let candidates = match &s.pending {
        Some(Decision::ReplacementEffectChoice {
            player,
            choice: EffectChoice::Sacrifice {
                count, candidates, ..
            },
            ..
        }) => {
            assert_eq!(*player, P1, "the controller sacrifices");
            assert_eq!(*count, 3, "that many");
            assert_eq!(candidates.len(), 5, "the Lich and four Forests");
            candidates.clone()
        }
        other => panic!("expected the sacrifice choice, got {other:?}"),
    };
    assert_eq!(s.stack.len(), 1, "asked before the Bolt resolves");
    assert!(queries::pending_description(&s).is_some());
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    let choose = |objects: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(choose(forests[..2].to_vec()).is_err(), "exactly three");
    assert!(candidates.contains(&forests[0]));
    let s = choose(forests[..3].to_vec()).unwrap();
    assert!(s.pending.is_none());
    assert!(s.stack.is_empty(), "the Bolt resolved");
    assert_eq!(s.find_all_on_battlefield(P1, &FOREST).len(), 1);
    assert_eq!(s.object(lich).unwrap().damage, 0, "no damage dealt");
    assert_eq!(s.player(P1).graveyard.len(), 3);
}

/// Rule 701.21a: with no more permanents than that many, all of them are
/// sacrificed; nothing to choose.
#[test]
fn rule_701_21a_a_replacement_sacrificing_every_candidate_asks_nothing() {
    let s = Scenario::new()
        .permanent(P1, lich())
        .battlefield(P1, &[FOREST])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let lich = s.find_on_battlefield_named(P1, "Test Lich").unwrap();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = cast_from(
        &s,
        P0,
        bolt,
        vec![Target::Object(lich)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield_named(P1, "Test Lich").is_none());
    assert!(s.find_all_on_battlefield(P1, &FOREST).is_empty());
}
