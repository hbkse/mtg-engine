//! Behaviour tests for the black Bloomburrow Commander (BLC) cards, each
//! checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// How many permanents with this name the player controls.
fn named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents_controlled_by(p)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == name)
        .count()
}

fn blood() -> CardDefinition {
    cards::token(&cards::token_ids::BLOOD).unwrap()
}

fn food() -> CardDefinition {
    cards::token(&cards::token_ids::FOOD).unwrap()
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// A Hazel's Brewmaster just cast, its enters trigger asking for targets,
/// with `graveyard` in P1's graveyard and a Tormod's Crypt on P0's side.
fn brewmaster_entering(graveyard: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[HAZELS_BREWMASTER])
        .battlefield(P0, &[TORMODS_CRYPT])
        .permanent(P1, food())
        .graveyard(P1, graveyard)
        .mana(P0, ManaType::Black, 4)
        .build();
    play(&s, P0, &HAZELS_BREWMASTER, vec![])
}

/// Hazel's Brewmaster: "Whenever this creature enters or attacks, exile up
/// to one target card from a graveyard and create a Food token. Foods you
/// control have all activated abilities of all creature cards exiled with
/// this creature."
#[test]
fn hazels_brewmaster_gives_your_foods_the_exiled_creatures_abilities() {
    let s = brewmaster_entering(&[PRODIGAL_SORCERER]);
    let sorcerer = s.find_in_graveyard(P1, &PRODIGAL_SORCERER).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(sorcerer)]));
    exiled(&s, &PRODIGAL_SORCERER);
    let mine = s.find_on_battlefield_named(P0, "Food Token").unwrap();
    let theirs = s.find_on_battlefield_named(P1, "Food Token").unwrap();
    assert!(s.abilities_of(mine).len() > s.abilities_of(theirs).len());
    // An artifact that isn't a creature has no summoning sickness (302.6).
    let ping = s.abilities_of(mine).len() - 1;
    let hit = resolve_top(
        &activate(
            &s,
            P0,
            mine,
            ping,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(hit.player(P1).life, 19);
    assert!(hit.object(mine).unwrap().tapped);
}

/// "All creature cards exiled with this creature": a noncreature card gives
/// nothing.
#[test]
fn hazels_brewmaster_exiles_any_card_but_uses_only_creature_cards() {
    let s = brewmaster_entering(&[SOL_RING]);
    let ring = s.find_in_graveyard(P1, &SOL_RING).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(ring)]));
    exiled(&s, &SOL_RING);
    let mine = s.find_on_battlefield_named(P0, "Food Token").unwrap();
    assert_eq!(s.abilities_of(mine).len(), 1);
}

/// "Up to one": with no target it still makes a Food; with one that has
/// become illegal it does nothing (608.2b).
#[test]
fn hazels_brewmaster_without_a_target_and_with_an_illegal_one() {
    let s = brewmaster_entering(&[PRODIGAL_SORCERER]);
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!(named(&none, P0, "Food Token"), 1);
    assert_eq!(none.player(P1).graveyard.len(), 1);

    let sorcerer = s.find_in_graveyard(P1, &PRODIGAL_SORCERER).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(sorcerer)]);
    let crypt = use_ability(&s, P0, &TORMODS_CRYPT, "Exile", vec![Target::Player(P1)]).unwrap();
    let s = resolve_top(&resolve_top(&crypt));
    assert_eq!(named(&s, P0, "Food Token"), 0);
}

#[test]
fn hazels_brewmaster_triggers_as_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HAZELS_BREWMASTER])
        .graveyard(P0, &[PRODIGAL_SORCERER])
        .build();
    let brewmaster = bf(&s, P0, &HAZELS_BREWMASTER);
    assert!(s.has_keyword(brewmaster, Keyword::Menace));
    let s = attack(&s, P0, &[brewmaster], P1);
    let card = s.find_in_graveyard(P0, &PRODIGAL_SORCERER).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(card)]));
    assert_eq!(named(&s, P0, "Food Token"), 1);
    exiled(&s, &PRODIGAL_SORCERER);
}

fn frugivore_entered(cards: usize) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[INSATIABLE_FRUGIVORE])
        .graveyard(P0, &vec![FOREST; cards])
        .mana(P0, ManaType::Black, 4)
        .build();
    resolve_top(&play(&s, P0, &INSATIABLE_FRUGIVORE, vec![]))
}

/// Exiles the first `n` cards of P0's graveyard for the pending offer.
fn exile_from_graveyard(s: &GameState, n: usize) -> Payment {
    Payment {
        additional: s.player(P0).graveyard[..n]
            .iter()
            .map(|id| AdditionalCost::Exile(*id))
            .collect(),
        ..Payment::default()
    }
}

/// Insatiable Frugivore: "When this creature enters, create a Food token,
/// then you may exile three cards from your graveyard. If you do, repeat
/// this process."
#[test]
fn insatiable_frugivore_repeats_while_you_exile_three_cards() {
    let s = frugivore_entered(7);
    assert_eq!(named(&s, P0, "Food Token"), 1);
    let two = Some(exile_from_graveyard(&s, 2));
    assert!(
        apply(
            &s,
            GameAction::PayCost {
                player: P0,
                payment: two
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "exactly three"
    );
    let declined = pay(&s, P0, None);
    assert!(declined.pending.is_none());
    assert_eq!(named(&declined, P0, "Food Token"), 1);
    assert_eq!(declined.player(P0).graveyard.len(), 7);

    let s = pay(&s, P0, Some(exile_from_graveyard(&s, 3)));
    assert_eq!(named(&s, P0, "Food Token"), 2);
    // The one card left can't be exiled as three: nothing more is asked.
    let s = pay(&s, P0, Some(exile_from_graveyard(&s, 3)));
    assert_eq!(named(&s, P0, "Food Token"), 3);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// "{3}{B}, Sacrifice X Foods: Creatures you control get +X/+0 and gain
/// menace until end of turn." X may be 0.
#[test]
fn insatiable_frugivore_sacrifices_x_foods() {
    let s = Scenario::new()
        .battlefield(P0, &[INSATIABLE_FRUGIVORE, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .permanent(P0, food())
        .permanent(P0, food())
        .mana(P0, ManaType::Black, 4)
        .build();
    let id = bf(&s, P0, &INSATIABLE_FRUGIVORE);
    let i = ability_index(&s, id, "Sacrifice X Foods");
    let foods: Vec<ObjectId> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|f| s.object(*f).unwrap().card.name == "Food Token")
        .collect();
    let paying = |foods: &[ObjectId]| Payment {
        additional: foods
            .iter()
            .map(|f| AdditionalCost::Sacrifice(*f))
            .collect(),
        ..Payment::from_pool()
    };
    assert!(activate_x(&s, P0, id, i, vec![], paying(&foods[..1]), 2).is_err());
    let two = resolve_top(&activate_x(&s, P0, id, i, vec![], paying(&foods), 2).unwrap());
    let cub = bf(&two, P0, &BEAR_CUB);
    assert_eq!(pt(&two, id), (4, 4));
    assert_eq!(pt(&two, cub), (4, 2));
    assert!(two.has_keyword(cub, Keyword::Menace));
    assert_eq!(pt(&two, bf(&two, P1, &BEAR_CUB)), (2, 2));
    assert_eq!(named(&two, P0, "Food Token"), 0);

    let none = resolve_top(&activate_x(&s, P0, id, i, vec![], paying(&[]), 0).unwrap());
    assert_eq!(pt(&none, id), (2, 4));
    assert!(none.has_keyword(id, Keyword::Menace));
    assert_eq!(named(&none, P0, "Food Token"), 2);
}

/// Moonstone Eulogist: "Whenever a creature an opponent controls dies, you
/// create a Blood token." Once for each that dies at the same time, and not
/// for your own.
#[test]
fn moonstone_eulogist_makes_blood_for_each_opposing_creature_that_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[MOONSTONE_EULOGIST, GRAY_OGRE])
        .battlefield(P1, &[BEAR_CUB, HILL_GIANT])
        .hand(P0, &[DAY_OF_JUDGMENT])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &DAY_OF_JUDGMENT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(named(&s, P0, "Blood Token"), 2);
    assert_eq!(named(&s, P1, "Blood Token"), 0);
}

/// "Whenever you sacrifice an artifact, put a +1/+1 counter on this creature
/// and you gain 1 life."
#[test]
fn moonstone_eulogist_grows_as_you_sacrifice_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[MOONSTONE_EULOGIST])
        .permanent(P0, blood())
        .permanent(P1, food())
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P1, ManaType::Colorless, 2)
        .build();
    let eulogist = bf(&s, P0, &MOONSTONE_EULOGIST);
    let token = s.find_on_battlefield_named(P0, "Blood Token").unwrap();
    let card = s.find_in_hand(P0, &FOREST).unwrap();
    let discarding = Payment {
        additional: vec![AdditionalCost::Discard(card)],
        ..Payment::from_pool()
    };
    let mine = activate(&s, P0, token, 0, vec![], discarding).unwrap();
    assert_eq!(mine.stack.len(), 2, "the trigger is above the ability");
    let mine = resolve_top(&mine);
    assert_eq!(plus_counters(&mine, eulogist), 1);
    assert_eq!(mine.player(P0).life, 21);

    // An opponent's sacrifice doesn't count.
    let s = act(&s, GameAction::pass(P0));
    let theirs = s.find_on_battlefield_named(P1, "Food Token").unwrap();
    let s = activate(&s, P1, theirs, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 1);
}

/// Swarmyard Massacre: "Create two 1/1 green Squirrel creature tokens. Then
/// each creature that isn't an Insect, Rat, Spider, or Squirrel gets -1/-1
/// until end of turn for each creature you control that's an Insect, Rat,
/// Spider, or Squirrel." A Rat Squirrel counts once.
#[test]
fn swarmyard_massacre_counts_each_vermin_once() {
    let s = Scenario::new()
        .battlefield(P0, &[DAGGERFANG_DUO, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL, GIANT_SPIDER])
        .hand(P0, &[SWARMYARD_MASSACRE])
        .mana(P0, ManaType::Black, 5)
        .build();
    let duo = bf(&s, P0, &DAGGERFANG_DUO);
    let before = pt(&s, duo);
    let s = play(&s, P0, &SWARMYARD_MASSACRE, vec![]);
    assert_eq!(named(&s, P0, "Squirrel Token"), 2);
    assert_eq!(pt(&s, duo), before);
    // -3/-3: the two Squirrels and the Duo (the opponent's Spider isn't
    // counted).
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(pt(&s, bf(&s, P1, &SERRA_ANGEL)), (1, 1));
    assert_eq!(pt(&s, bf(&s, P1, &GIANT_SPIDER)), (2, 4));
}
