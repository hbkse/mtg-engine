//! Behaviour tests for the colorless cards of the Jurassic World Collection
//! (REX): each test casts, activates, triggers or attacks with the card and
//! checks the result against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Dino DNA: the token is a copy of the exiled card except it's a 6/6 green
/// Dinosaur creature with trample, keeping its abilities.
#[test]
fn dino_dna_makes_a_dinosaur_of_an_exiled_creature_card() {
    let s = Scenario::new()
        .battlefield(P0, &[DINO_DNA])
        .graveyard(P0, &[ORNITHOPTER, SHOCK])
        .graveyard(P1, &[SERRA_ANGEL])
        .exile(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let imprint =
        |card: ObjectId| use_ability(&s, P0, &DINO_DNA, "Imprint", vec![Target::Object(card)]);
    assert!(imprint(s.find_in_graveyard(P0, &SHOCK).unwrap()).is_err());
    let imprinted = resolve_top(&imprint(s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap()).unwrap());
    let make = |s: &GameState, card: &OracleId| {
        let id = exiled(s, card);
        use_ability(s, P0, &DINO_DNA, "Create a token", vec![Target::Object(id)])
    };
    assert!(
        make(&imprinted, &GRIZZLY_BEARS).is_err(),
        "not exiled with it"
    );
    let made = resolve_top(&make(&imprinted, &SERRA_ANGEL).unwrap());
    let token = made.find_on_battlefield_named(P0, "Serra Angel").unwrap();
    let c = made.characteristics(token).unwrap();
    assert_eq!(pt(&made, token), (6, 6));
    assert!(c.has_subtype("Dinosaur") && !c.has_subtype("Angel"));
    assert_eq!(c.colors, vec![Color::Green]);
    for keyword in [Keyword::Trample, Keyword::Flying, Keyword::Vigilance] {
        assert!(made.has_keyword(token, keyword));
    }
    // An artifact creature card: the token is only a creature (205.1a).
    let s = resolve_top(&imprint(s.find_in_graveyard(P0, &ORNITHOPTER).unwrap()).unwrap());
    let s = resolve_top(&make(&s, &ORNITHOPTER).unwrap());
    let token = s.find_on_battlefield_named(P0, "Ornithopter").unwrap();
    assert_eq!(
        s.characteristics(token).unwrap().types,
        vec![CardType::Creature]
    );
}

/// Both abilities: "Activate only as a sorcery."
#[test]
fn dino_dna_works_only_as_a_sorcery() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DINO_DNA])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(use_ability(&s, P0, &DINO_DNA, "Imprint", vec![Target::Object(bears)]).is_err());
}
