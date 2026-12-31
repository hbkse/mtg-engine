//! Behaviour tests for the black Champions of Kamigawa (CHK) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Kami of Lunacy: soulshift 5 returns a Spirit card with mana value 5 or
/// less from its controller's graveyard, not itself (6), a non-Spirit or an
/// opponent's card; it's a "may".
#[test]
fn kami_of_lunacy_soulshift() {
    let s = Scenario::new()
        .battlefield(P0, &[KAMI_OF_LUNACY])
        .graveyard(P0, &[KODAMA_OF_THE_CENTER_TREE, GRIZZLY_BEARS])
        .graveyard(P1, &[KODAMA_OF_THE_CENTER_TREE])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let kami = s.find_on_battlefield(P0, &KAMI_OF_LUNACY).unwrap();
    let kodama = s.player(P0).graveyard[0];
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(kami)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    for illegal in [
        s.player(P0).graveyard[1],
        s.player(P1).graveyard[0],
        *s.player(P0).graveyard.last().unwrap(),
    ] {
        let a = GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(illegal)],
        };
        assert!(apply(&s, a, &ApplyFlags::NONE).is_err());
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(kodama)]));
    let no = option(&s, P0, 0);
    assert!(no.player(P0).hand.is_empty());
    let yes = option(&s, P0, 1);
    assert_eq!(yes.player(P0).hand.len(), 1);
}

/// Nezumi Graverobber: exiling the last card of an opponent's graveyard
/// flips it; one that leaves others there doesn't. Nighteyes puts a
/// creature card from any graveyard onto the battlefield under your control.
#[test]
fn nezumi_graverobber_flips_as_the_graveyard_empties() {
    let s = Scenario::new()
        .battlefield(P0, &[NEZUMI_GRAVEROBBER_NIGHTEYES_THE_DESECRATOR])
        .graveyard(P0, &[SHIVAN_DRAGON])
        .graveyard(P1, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Black, 9)
        .build();
    let id = s
        .find_on_battlefield(P0, &NEZUMI_GRAVEROBBER_NIGHTEYES_THE_DESECRATOR)
        .unwrap();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_in_graveyard(P1, &FOREST).unwrap();
    let mine = s.find_in_graveyard(P0, &SHIVAN_DRAGON).unwrap();
    let rob = |s: &GameState, card| {
        activate(
            s,
            P0,
            id,
            0,
            vec![Target::Object(card)],
            Payment::from_pool(),
        )
    };
    assert!(rob(&s, mine).is_err(), "an opponent's graveyard");
    let s = resolve_top(&rob(&s, bears).unwrap());
    assert_eq!(face_name(&s, id), "Nezumi Graverobber");
    let s = resolve_top(&rob(&s, forest).unwrap());
    assert_eq!(face_name(&s, id), "Nighteyes the Desecrator");
    assert_eq!((s.power(id), s.toughness(id)), (Some(4), Some(2)));
    // A flipped permanent is saved as the printed card's bottom half.
    let saved = serde_json::to_value(&s).unwrap();
    assert_eq!(saved["objects"][id.0.to_string()]["card"]["flipped"], true);
    assert_eq!(serde_json::from_value::<GameState>(saved).unwrap(), s);
    let s = resolve_top(&rob(&s, mine).unwrap());
    assert!(s.find_on_battlefield(P0, &SHIVAN_DRAGON).is_some());
}

/// The card left in the graveyard when the ability has no legal target any
/// more: it doesn't resolve, so nothing flips (608.2b).
#[test]
fn nezumi_graverobber_does_nothing_without_its_target() {
    let s = Scenario::new()
        .battlefield(P0, &[NEZUMI_GRAVEROBBER_NIGHTEYES_THE_DESECRATOR])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let id = s
        .find_on_battlefield(P0, &NEZUMI_GRAVEROBBER_NIGHTEYES_THE_DESECRATOR)
        .unwrap();
    let bears = Target::Object(s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap());
    let s = activate(&s, P0, id, 0, vec![bears], Payment::from_pool()).unwrap();
    let s = activate(&s, P0, id, 0, vec![bears], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(face_name(&s, id), "Nighteyes the Desecrator");
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
}

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

fn go(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, p, card, targets, Payment::from_pool())
}

/// Iname, Life Aspect: exiling it is optional and pays for the return; it's
/// not returned itself, though it can be a target.
#[test]
fn iname_life_aspect_returns_the_other_spirits() {
    let s = Scenario::new()
        .battlefield(P0, &[INAME_LIFE_ASPECT])
        .graveyard(P0, &[LANTERN_KAMI, GRIZZLY_BEARS])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let iname = on(&s, P0, &INAME_LIFE_ASPECT);
    let s = resolve_top(&go(&s, P0, &MURDER, vec![Target::Object(iname)]));
    let kami = s.find_in_graveyard(P0, &LANTERN_KAMI).unwrap();
    let iname = s.find_in_graveyard(P0, &INAME_LIFE_ASPECT).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(kami), Target::Object(iname)]);
    let s = resolve_top(&s);
    let no = option(&s, P0, 0);
    assert!(no.player(P0).hand.is_empty() && no.exile.is_empty());
    let yes = option(&s, P0, 1);
    assert_eq!(yes.player(P0).hand.len(), 1);
    assert_eq!(exiled_owned_by(&yes, P0).len(), 1);
}

/// Struggle for Sanity: they exile, you exile, until the hand is gone; they
/// keep the ones they exiled.
#[test]
fn struggle_for_sanity_splits_the_hand() {
    let s = Scenario::new()
        .hand(P0, &[STRUGGLE_FOR_SANITY])
        .hand(P1, &[FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&go(&s, P0, &STRUGGLE_FOR_SANITY, vec![Target::Player(P1)]));
    let hand = s.player(P1).hand.clone();
    let s = choose(&s, P1, vec![hand[0]]);
    let s = choose(&s, P0, vec![hand[1]]);
    assert!(s.pending.is_none(), "one card left: no choice");
    let names = |ids: &[ObjectId]| -> Vec<String> {
        ids.iter()
            .map(|i| s.object(*i).unwrap().card.name.clone())
            .collect()
    };
    assert_eq!(s.player(P1).hand.len(), 2);
    assert_eq!(names(&s.player(P1).graveyard), ["Island"]);
}

/// Wicked Akuba's target must be a player it dealt damage to this turn.
#[test]
fn wicked_akuba_drains_only_a_player_it_damaged() {
    let s = Scenario::new()
        .battlefield(P0, &[WICKED_AKUBA, SWAMP, SWAMP])
        .build();
    let akuba = on(&s, P0, &WICKED_AKUBA);
    let swamp = on(&s, P0, &SWAMP);
    let drain = |s: &GameState, p| {
        let paid = Payment {
            mana_sources: vec![ManaSource::new(swamp, 0, None)],
            ..Payment::default()
        };
        activate(s, P0, akuba, 0, vec![Target::Player(p)], paid)
    };
    assert!(drain(&s, P1).is_err());
    let s = hit_unblocked(&s, akuba);
    assert_eq!(s.player(P1).life, 18);
    assert!(drain(&s, P0).is_err());
    let s = resolve_top(&drain(&s, P1).unwrap());
    assert_eq!(s.player(P1).life, 17);
}

/// Kokusho: you gain what was actually lost.
#[test]
fn kokusho_gains_the_life_lost() {
    let s = Scenario::new()
        .battlefield(P0, &[KOKUSHO_THE_EVENING_STAR])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let dragon = on(&s, P0, &KOKUSHO_THE_EVENING_STAR);
    let s = resolve_top(&go(&s, P0, &MURDER, vec![Target::Object(dragon)]));
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (25, 15));
}

/// Horobi, Death's Wail destroys the creature that became a target, whoever
/// targets it with whatever, before the spell does anything.
#[test]
fn horobi_destroys_what_is_targeted() {
    let s = Scenario::new()
        .battlefield(P0, &[HOROBI_DEATHS_WAIL])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = go(&s, P0, &GIANT_GROWTH, vec![Target::Object(giant)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(s.stack.len(), 1, "Giant Growth has yet to resolve");
}
