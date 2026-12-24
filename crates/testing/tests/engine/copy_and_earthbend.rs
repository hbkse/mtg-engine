//! Entering as a copy (rules 614.1c, 707.5, 707.9b) with Superior
//! Spider-Man, earthbend (701.66a) with Dai Li Agents, Restless Reef,
//! Reanimate, Doomsday Excruciator, and the lethal line they make together.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// The bottom six cards of the opponent's library in the scenarios below.
const BOTTOM_SIX: [OracleId; 6] = [ISLAND, SWAMP, MOUNTAIN, PLAINS, BEAR_CUB, SAVANNAH_LIONS];

/// 14 Forests on top of `BOTTOM_SIX`: a 20-card library.
fn twenty_card_library() -> Vec<OracleId> {
    let mut cards = vec![FOREST; 14];
    cards.extend(BOTTOM_SIX);
    cards
}

fn oracle(s: &GameState, id: ObjectId) -> OracleId {
    s.object(id).unwrap().card.oracle_id.clone().unwrap()
}

fn library_oracles(s: &GameState, p: PlayerId) -> Vec<OracleId> {
    s.player(p)
        .library
        .iter()
        .map(|id| oracle(s, *id))
        .collect()
}

/// Superior Spider-Man in P0's hand with mana for it, Doomsday Excruciator
/// in the opponent's graveyard, and known libraries.
fn spider_man_position() -> GameState {
    Scenario::new()
        .hand(P0, &[SUPERIOR_SPIDER_MAN])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 3)
        .graveyard(P1, &[DOOMSDAY_EXCRUCIATOR])
        .library(P0, &[FOREST; 10])
        .library(P1, &twenty_card_library())
        .build()
}

/// Casts and resolves Superior Spider-Man; the game then asks whether he
/// enters as a copy.
fn spider_man_entering() -> (GameState, ObjectId, Vec<ObjectId>) {
    let s = spider_man_position();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUPERIOR_SPIDER_MAN,
        vec![],
        Payment::from_pool(),
    ));
    let Some(Decision::EnterAsCopy {
        player,
        object,
        candidates,
        ..
    }) = s.pending.clone()
    else {
        panic!("expected an enter-as-copy decision, got {:?}", s.pending);
    };
    assert_eq!(player, P0);
    (s, object, candidates)
}

#[test]
fn spider_man_enters_as_a_copy_of_a_graveyard_creature() {
    let (s, spidey, candidates) = spider_man_entering();
    let excruciator = s.find_in_graveyard(P1, &DOOMSDAY_EXCRUCIATOR).unwrap();
    assert_eq!(
        candidates,
        vec![excruciator],
        "any graveyard's creature cards"
    );

    let s = choose(&s, P0, vec![excruciator]);
    // Rule 707.9b: the copied values with the exceptions.
    let chars = s.characteristics(spidey).unwrap();
    assert_eq!(chars.name, "Superior Spider-Man");
    assert_eq!(s.power(spidey), Some(4));
    assert_eq!(s.toughness(spidey), Some(4));
    for t in ["Demon", "Spider", "Human", "Hero"] {
        assert!(
            chars.subtypes.iter().any(|x| x == t),
            "{t} in {:?}",
            chars.subtypes
        );
    }
    assert!(s.has_keyword(spidey, Keyword::Flying));
    assert!(!chars.is_legendary(), "the copied card's supertypes");
    assert_eq!(chars.mana_value(), 6);

    // The reflexive "exile that card" and the copied "if it was cast" ETB
    // are both on the stack.
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    assert!(s.player(P1).graveyard.is_empty());
    exiled(&s, &DOOMSDAY_EXCRUCIATOR);
    assert_eq!(library_oracles(&s, P1), BOTTOM_SIX.to_vec());
    assert_eq!(s.player(P0).library.len(), 6);
    assert_eq!(s.exile.len(), 1 + 14 + 4);
}

#[test]
fn declining_the_copy_leaves_a_plain_spider_man() {
    let (s, spidey, _) = spider_man_entering();
    let s = choose(&s, P0, vec![]);
    let chars = s.characteristics(spidey).unwrap();
    assert_eq!(chars.oracle_id, Some(SUPERIOR_SPIDER_MAN));
    assert!(chars.is_legendary());
    assert_eq!(s.power(spidey), Some(4));
    assert!(s.stack.is_empty());
    assert!(s.pending.is_none(), "the decline isn't asked again");
    assert_eq!(s.player(P1).library.len(), 20);
    assert!(s.find_in_graveyard(P1, &DOOMSDAY_EXCRUCIATOR).is_some());
}

#[test]
fn no_creature_card_in_a_graveyard_means_no_question() {
    let s = Scenario::new()
        .hand(P0, &[SUPERIOR_SPIDER_MAN])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 3)
        .graveyard(P1, &[SWAMP])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUPERIOR_SPIDER_MAN,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P0, &SUPERIOR_SPIDER_MAN).is_some());
}

#[test]
fn a_copy_that_dies_is_superior_spider_man_again() {
    let s = Scenario::new()
        .hand(P0, &[SUPERIOR_SPIDER_MAN, STAB, STAB])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 5)
        .graveyard(P1, &[DOOMSDAY_EXCRUCIATOR])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUPERIOR_SPIDER_MAN,
        vec![],
        Payment::from_pool(),
    ));
    let Some(Decision::EnterAsCopy {
        object, candidates, ..
    }) = s.pending.clone()
    else {
        panic!("expected an enter-as-copy decision");
    };
    let mut s = choose(&s, P0, candidates);
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    for _ in 0..2 {
        s = resolve_top(&cast(
            &s,
            P0,
            &STAB,
            vec![Target::Object(object)],
            Payment::from_pool(),
        ));
    }
    // Rules 400.7 / 707.5: the card in the graveyard is Spider-Man again.
    let card = s.find_in_graveyard(P0, &SUPERIOR_SPIDER_MAN).expect("died");
    let obj = s.object(card).unwrap();
    assert_eq!(obj.card.name, "Superior Spider-Man");
    assert!(obj.original_card.is_none());
    assert!(obj.card.is_legendary());
}

#[test]
fn a_token_copy_of_the_copy_copies_the_copied_values() {
    // Rule 707.3: the copy's copiable values are the copied ones, with the
    // exceptions.
    let (s, spidey, candidates) = spider_man_entering();
    let mut s = choose(&s, P0, candidates);
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    let s = Scenario::new()
        .hand(P0, &[SELF_REFLECTION])
        .mana(P0, ManaType::Blue, 6)
        .add_to(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SELF_REFLECTION,
        vec![Target::Object(spidey)],
        Payment::from_pool(),
    ));
    let token = *s
        .battlefield
        .iter()
        .find(|id| s.object(**id).unwrap().card.is_token)
        .expect("a token copy");
    let chars = s.characteristics(token).unwrap();
    assert_eq!(chars.name, "Superior Spider-Man");
    assert_eq!(s.power(token), Some(4));
    assert!(chars.subtypes.iter().any(|t| t == "Demon"));
    assert!(s.has_keyword(token, Keyword::Flying));
}

#[test]
fn doomsday_excruciator_put_onto_the_battlefield_exiles_nothing() {
    // "If it was cast" (601.2i): Reanimate puts it onto the battlefield.
    let s = Scenario::new()
        .hand(P0, &[REANIMATE])
        .mana(P0, ManaType::Black, 1)
        .graveyard(P0, &[DOOMSDAY_EXCRUCIATOR])
        .library(P1, &twenty_card_library())
        .build();
    let excruciator = s.find_in_graveyard(P0, &DOOMSDAY_EXCRUCIATOR).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REANIMATE,
        vec![Target::Object(excruciator)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &DOOMSDAY_EXCRUCIATOR).is_some());
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P1).library.len(), 20);
    assert_eq!(s.player(P0).life, 14, "lost 6 life for its mana value");
}

#[test]
fn reanimate_takes_a_creature_from_an_opponents_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[REANIMATE])
        .mana(P0, ManaType::Black, 1)
        .graveyard(P1, &[DAI_LI_AGENTS])
        .build();
    let agents = s.find_in_graveyard(P1, &DAI_LI_AGENTS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REANIMATE,
        vec![Target::Object(agents)],
        Payment::from_pool(),
    ));
    let on_bf = s
        .find_on_battlefield(P0, &DAI_LI_AGENTS)
        .expect("under P0's control");
    assert_eq!(s.object(on_bf).unwrap().owner, P1);
    assert_eq!(s.player(P0).life, 15, "mana value 5");
    assert!(s.player(P1).graveyard.is_empty());
}

/// Rule 400.7: "that card's mana value" is the card's, "that permanent's"
/// the copy's it entered as (Essence of the Wild, mana value 6).
#[test]
fn a_reanimated_card_that_enters_as_a_copy_keeps_the_cards_mana_value() {
    let life = |what: Quantity| {
        let raise = CardDefinition::sorcery(OracleId::new("raise"), "Raise", "{0}").spell(
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::seq(vec![
                Effect::put_onto_battlefield(Objects::Target(0)),
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::Target(0),
                        what,
                    },
                },
            ]),
        );
        let s = Scenario::new()
            .card_in_hand(P0, raise)
            .battlefield(P0, &[ESSENCE_OF_THE_WILD])
            .graveyard(P0, &[GRIZZLY_BEARS])
            .build();
        let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &OracleId::new("raise"),
            vec![Target::Object(bears)],
            Payment::default(),
        ));
        s.player(P0).life
    };
    assert_eq!(life(Quantity::CardManaValue), 18);
    assert_eq!(life(Quantity::ManaValue), 14);
}

#[test]
fn restless_reef_enters_tapped_and_taps_for_blue_or_black() {
    let s = Scenario::new().hand(P0, &[RESTLESS_REEF]).build();
    let s = play_land(&s, P0, &RESTLESS_REEF);
    let reef = s.find_on_battlefield(P0, &RESTLESS_REEF).unwrap();
    assert!(s.object(reef).unwrap().tapped);

    let s = Scenario::new().battlefield(P0, &[RESTLESS_REEF]).build();
    let reef = s.find_on_battlefield(P0, &RESTLESS_REEF).unwrap();
    let s = activate_for_mana(&s, P0, reef, 1, Payment::default(), ManaType::Black).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 1);
}

#[test]
fn restless_reef_becomes_a_deathtouch_shark_until_end_of_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[RESTLESS_REEF])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 2)
        .build();
    let reef = s.find_on_battlefield(P0, &RESTLESS_REEF).unwrap();
    let s = resolve_top(&activate(&s, P0, reef, 2, vec![], Payment::from_pool()).unwrap());
    let chars = s.characteristics(reef).unwrap();
    assert!(chars.is_creature() && chars.is_land(), "it's still a land");
    assert!(chars.subtypes.iter().any(|t| t == "Shark"));
    assert_eq!(chars.colors, vec![Color::Blue, Color::Black]);
    assert_eq!((s.power(reef), s.toughness(reef)), (Some(4), Some(4)));
    assert!(s.has_keyword(reef, Keyword::Deathtouch));

    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(!s.is_creature(reef));
}

/// Dai Li Agents in P0's graveyard, Reanimate in hand, two Restless Reefs.
fn agents_position() -> GameState {
    Scenario::new()
        .hand(P0, &[REANIMATE])
        .mana(P0, ManaType::Black, 1)
        .graveyard(P0, &[DAI_LI_AGENTS])
        .battlefield(P0, &[RESTLESS_REEF, RESTLESS_REEF])
        .library(P0, &[FOREST; 5])
        .library(P1, &twenty_card_library())
        .build()
}

/// Reanimates Dai Li Agents and answers its earthbend targets.
fn reanimate_agents(s: &GameState, lands: [ObjectId; 2]) -> GameState {
    let agents = s.find_in_graveyard(P0, &DAI_LI_AGENTS).unwrap();
    let s = resolve_top(&cast(
        s,
        P0,
        &REANIMATE,
        vec![Target::Object(agents)],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = choose_targets(&s, P0, lands.iter().map(|l| Target::Object(*l)).collect());
    resolve_top(&s)
}

#[test]
fn dai_li_agents_earthbends_two_lands() {
    let s = agents_position();
    let reefs = s.find_all_on_battlefield(P0, &RESTLESS_REEF);
    let s = reanimate_agents(&s, [reefs[0], reefs[1]]);
    for reef in &reefs {
        let chars = s.characteristics(*reef).unwrap();
        assert!(chars.is_creature() && chars.is_land());
        assert_eq!((s.power(*reef), s.toughness(*reef)), (Some(1), Some(1)));
        assert!(s.has_keyword(*reef, Keyword::Haste));
    }
    // Rule 611.2a: still creatures on later turns.
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(s.is_creature(reefs[0]));
}

#[test]
fn earthbend_may_target_the_same_land_twice() {
    // Rule 115.3: each "target" is a separate instance of the word.
    let s = agents_position();
    let reefs = s.find_all_on_battlefield(P0, &RESTLESS_REEF);
    let s = reanimate_agents(&s, [reefs[0], reefs[0]]);
    assert_eq!(s.power(reefs[0]), Some(2));
    assert!(!s.is_creature(reefs[1]));
}

#[test]
fn an_earthbent_land_that_dies_returns_tapped() {
    let s = Scenario::new()
        .hand(P0, &[REANIMATE, STAB])
        .mana(P0, ManaType::Black, 2)
        .graveyard(P0, &[DAI_LI_AGENTS])
        .battlefield(P0, &[RESTLESS_REEF, RESTLESS_REEF])
        .build();
    let reefs = s.find_all_on_battlefield(P0, &RESTLESS_REEF);
    let s = reanimate_agents(&s, [reefs[0], reefs[1]]);
    let s = resolve_top(&cast(
        &s,
        P0,
        &STAB,
        vec![Target::Object(reefs[0])],
        Payment::from_pool(),
    ));
    // It died; the delayed trigger (701.66a) is on the stack.
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let back = s.find_all_on_battlefield(P0, &RESTLESS_REEF);
    assert_eq!(back.len(), 2);
    let new = *back.iter().find(|id| **id != reefs[1]).unwrap();
    assert_ne!(new, reefs[0], "a new object (400.7)");
    let obj = s.object(new).unwrap();
    assert!(obj.tapped);
    assert!(!s.is_creature(new), "a new object isn't earthbent any more");
    assert!(
        s.player(P0)
            .graveyard
            .iter()
            .all(|id| oracle(&s, *id) != RESTLESS_REEF)
    );
}

#[test]
fn earthbent_reefs_attack_at_once_and_mill() {
    let s = agents_position();
    let reefs = s.find_all_on_battlefield(P0, &RESTLESS_REEF);
    let s = reanimate_agents(&s, [reefs[0], reefs[1]]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let mut s = attack(&s, P0, &reefs, P1);
    for _ in 0..2 {
        s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    }
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).library.len(), 12, "milled four twice");
    assert_eq!(s.player(P1).graveyard.len(), 8);
}

#[test]
fn dai_li_agents_drains_for_each_creature_with_a_counter() {
    let s = agents_position();
    let reefs = s.find_all_on_battlefield(P0, &RESTLESS_REEF);
    let s = reanimate_agents(&s, [reefs[0], reefs[1]]);
    let agents = s.find_on_battlefield(P0, &DAI_LI_AGENTS).unwrap();
    // Next turn it can attack.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[agents], P1);
    let life = (s.player(P0).life, s.player(P1).life);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, life.1 - 2);
    assert_eq!(s.player(P0).life, life.0 + 2);
}

/// The lethal line: Spider-Man copies Doomsday Excruciator (each library
/// down to six), Reanimate brings back Dai Li Agents to earthbend both
/// Restless Reefs, whose attack triggers mill the rest.
#[test]
fn lethal_line_spider_man_excruciator_reefs_mill_the_opponent_out() {
    let s = Scenario::new()
        .hand(P0, &[SUPERIOR_SPIDER_MAN, REANIMATE])
        .graveyard(P0, &[DOOMSDAY_EXCRUCIATOR, DAI_LI_AGENTS])
        .battlefield(
            P0,
            &[
                RESTLESS_REEF,
                RESTLESS_REEF,
                ISLAND,
                ISLAND,
                SWAMP,
                SWAMP,
                SWAMP,
            ],
        )
        .library(P0, &[FOREST; 10])
        .library(P1, &twenty_card_library())
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let reefs = s.find_all_on_battlefield(P0, &RESTLESS_REEF);

    // Superior Spider-Man, copying Doomsday Excruciator.
    let pay = Payment::tap(&[islands[0], islands[1], swamps[0], swamps[1]]);
    let s = resolve_top(&cast(&s, P0, &SUPERIOR_SPIDER_MAN, vec![], pay));
    let excruciator = s.find_in_graveyard(P0, &DOOMSDAY_EXCRUCIATOR).unwrap();
    let mut s = choose(&s, P0, vec![excruciator]);
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(library_oracles(&s, P1), BOTTOM_SIX.to_vec());

    // Reanimate Dai Li Agents, earthbending both Reefs.
    let agents = s.find_in_graveyard(P0, &DAI_LI_AGENTS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REANIMATE,
        vec![Target::Object(agents)],
        Payment::tap(&[swamps[2]]),
    ));
    let s = choose_targets(&s, P0, reefs.iter().map(|r| Target::Object(*r)).collect());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 15);

    // Attack with both Reefs; each mills the opponent four.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let mut s = attack(&s, P0, &reefs, P1);
    for _ in 0..2 {
        s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    }
    let s = resolve_top(&resolve_top(&s));
    assert!(s.player(P1).library.is_empty());

    // Rule 704.5b: the opponent draws from an empty library and loses.
    let s = advance_until(&s, |s| s.is_finished());
    assert_eq!(s.turn.number, 2);
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P0) });
}
