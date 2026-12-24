//! Behaviour tests for the nonbasic land Marvel's Spider-Man (SPM) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn play(s: &GameState, card: ObjectId) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::play_land(P0, card).build(),
        &ApplyFlags::NONE,
    )
}

/// Urban Retreat: "This land enters tapped." and "{2}, Return a tapped
/// creature you control to its owner's hand: Put this card from your hand
/// onto the battlefield. Activate only as a sorcery." (rule 113.6m: it
/// works from the hand.)
#[test]
fn urban_retreat_enters_from_the_hand_for_a_tapped_creature() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[URBAN_RETREAT])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let retreat = s.find_in_hand(P0, &URBAN_RETREAT).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let index = ability_index(&s, retreat, "Put this card");
    let s = activate(
        &s,
        P0,
        retreat,
        index,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Return(lions)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
    let s = resolve_top(&s);
    let land = s.find_on_battlefield(P0, &URBAN_RETREAT).unwrap();
    assert!(s.object(land).unwrap().tapped, "it enters tapped");
    assert_eq!(s.lands_played_this_turn(P0), 0, "not a land play");
    // Played as a land: tapped, and it taps for {G}, {W} or {U}.
    let s = Scenario::new().hand(P0, &[URBAN_RETREAT]).build();
    let card = s.find_in_hand(P0, &URBAN_RETREAT).unwrap();
    let s = play(&s, card).unwrap();
    let land = s.find_on_battlefield(P0, &URBAN_RETREAT).unwrap();
    assert!(s.object(land).unwrap().tapped);
}

/// Oscorp Industries: "This land enters tapped. When this land enters from
/// a graveyard, you lose 2 life. {T}: Add {U}, {B}, or {R}. Mayhem":
/// discarded this turn, it's played from the graveyard (and costs 2 life).
#[test]
fn oscorp_industries_is_played_from_the_graveyard_with_mayhem() {
    let s = Scenario::new()
        .permanent(P0, discarder())
        .hand(P0, &[OSCORP_INDUSTRIES, OSCORP_INDUSTRIES])
        .build();
    // From hand: tapped, no life lost.
    let card = s.find_in_hand(P0, &OSCORP_INDUSTRIES).unwrap();
    let from_hand = play(&s, card).unwrap();
    let land = from_hand
        .find_on_battlefield(P0, &OSCORP_INDUSTRIES)
        .unwrap();
    assert!(from_hand.object(land).unwrap().tapped);
    assert_eq!(from_hand.player(P0).life, 20);
    // Discarded, then played from the graveyard.
    let s = discard_for_life(&s, card);
    let card = s.find_in_graveyard(P0, &OSCORP_INDUSTRIES).unwrap();
    let s = play(&s, card).unwrap();
    assert!(s.find_on_battlefield(P0, &OSCORP_INDUSTRIES).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 20 + 1 - 2, "gained 1 discarding, lost 2");
}

/// Oscorp Industries: a card in the graveyard that wasn't discarded this
/// turn can't be played.
#[test]
fn oscorp_industries_needs_to_have_been_discarded_this_turn() {
    let s = Scenario::new().graveyard(P0, &[OSCORP_INDUSTRIES]).build();
    let card = s.find_in_graveyard(P0, &OSCORP_INDUSTRIES).unwrap();
    assert!(play(&s, card).is_err());
}

/// Ominous Asylum, Savage Mansion, Sinister Hideout, Suburban Sanctuary,
/// University Campus: "This land enters tapped. {T}: Add {A} or {B}. {4},
/// {T}: Surveil 1."
#[test]
fn surveil_lands() {
    use ManaType::*;
    for (land, colors) in [
        (OMINOUS_ASYLUM, [Black, Red]),
        (SAVAGE_MANSION, [Red, Green]),
        (SINISTER_HIDEOUT, [Blue, Black]),
        (SUBURBAN_SANCTUARY, [Green, White]),
        (UNIVERSITY_CAMPUS, [White, Blue]),
    ] {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&land))
            .build();
        let s = play_land(&s, P0, &land);
        let id = s.find_on_battlefield(P0, &land).unwrap();
        assert!(s.object(id).unwrap().tapped, "{land}");

        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&land))
            .library(P0, &[SAVANNAH_LIONS, FOREST])
            .mana(P0, Colorless, 4)
            .build();
        let id = s.find_on_battlefield(P0, &land).unwrap();
        // Ability 0 is the enters-tapped replacement.
        assert_eq!(s.mana_choices(id, 1), colors.to_vec(), "{land}");
        let index = ability_index(&s, id, "Surveil 1");
        let s = resolve_top(&activate(&s, P0, id, index, vec![], Payment::from_pool()).unwrap());
        assert!(s.object(id).unwrap().tapped);
        let top = s.player(P0).library[0];
        let s = choose(&s, P0, vec![top]);
        assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some(), "{land}");
    }
}

fn in_library(s: &GameState, card: &OracleId) -> ObjectId {
    *s.player(P0)
        .library
        .iter()
        .find(|&&id| s.object(id).unwrap().card.oracle_id.as_ref() == Some(card))
        .unwrap()
}

/// Vibrant Cityscape: "{T}, Sacrifice this land: Search your library for a
/// basic land card, put it onto the battlefield tapped, then shuffle."
#[test]
fn vibrant_cityscape_fetches_a_tapped_basic() {
    let s = Scenario::new()
        .battlefield(P0, &[VIBRANT_CITYSCAPE])
        .library(P0, &[SAVANNAH_LIONS, ISLAND])
        .build();
    let city = s.find_on_battlefield(P0, &VIBRANT_CITYSCAPE).unwrap();
    let s = resolve_top(&activate(&s, P0, city, 0, vec![], Payment::default()).unwrap());
    assert!(s.find_in_graveyard(P0, &VIBRANT_CITYSCAPE).is_some());
    let island = in_library(&s, &ISLAND);
    let s = choose(&s, P0, vec![island]);
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    assert!(s.object(island).unwrap().tapped);
    assert_eq!(s.player(P0).library.len(), 1, "the Lions stay");
}

/// Multiversal Passage: "As this land enters, choose a basic land type.
/// Then you may pay 2 life. If you don't, it enters tapped. This land is
/// the chosen type."
#[test]
fn multiversal_passage_is_the_chosen_type() {
    let s = Scenario::new().hand(P0, &[MULTIVERSAL_PASSAGE]).build();
    let s = play_land(&s, P0, &MULTIVERSAL_PASSAGE);
    assert!(matches!(
        s.pending,
        Some(Decision::EnterChoice {
            kind: EnterChoiceKind::BasicLandType,
            ..
        })
    ));
    let s = name(&s, P0, "Swamp");
    assert!(matches!(
        s.pending,
        Some(Decision::EnterChoice {
            kind: EnterChoiceKind::PayLifeOrEnterTapped(2),
            ..
        })
    ));
    // Paid: untapped, 2 life lost, a Swamp that taps for {B}.
    let paid = option(&s, P0, 1);
    let id = paid.find_on_battlefield(P0, &MULTIVERSAL_PASSAGE).unwrap();
    assert!(!paid.object(id).unwrap().tapped);
    assert_eq!(paid.player(P0).life, 18);
    assert!(paid.characteristics(id).unwrap().has_subtype("Swamp"));
    let index = paid
        .characteristics(id)
        .unwrap()
        .abilities
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .expect("the Swamp's mana ability (rule 305.6)");
    let tapped = activate(&paid, P0, id, index, vec![], Payment::default()).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::Black), 1);
    // Declined: tapped, no life lost.
    let declined = option(&s, P0, 0);
    let id = declined
        .find_on_battlefield(P0, &MULTIVERSAL_PASSAGE)
        .unwrap();
    assert!(declined.object(id).unwrap().tapped);
    assert_eq!(declined.player(P0).life, 20);
}

/// Daily Bugle Building: "{T}: Add {C}. {1}, {T}: Add one mana of any
/// color. Smear Campaign — {1}, {T}: Target legendary creature gains
/// menace until end of turn. Activate only as a sorcery."
#[test]
fn daily_bugle_building() {
    let s = Scenario::new()
        .battlefield(P0, &[DAILY_BUGLE_BUILDING])
        .battlefield(P0, &[SILVER_SABLE_MERCENARY_LEADER, SAVANNAH_LIONS])
        .build();
    let bugle = s.find_on_battlefield(P0, &DAILY_BUGLE_BUILDING).unwrap();
    let sable = s
        .find_on_battlefield(P0, &SILVER_SABLE_MERCENARY_LEADER)
        .unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let c = activate(&s, P0, bugle, 0, vec![], Payment::default()).unwrap();
    assert_eq!(c.player(P0).mana_pool.get(ManaType::Colorless), 1);

    let s = Scenario::new().mana(P0, ManaType::Colorless, 1).add_to(&s);
    assert_eq!(s.mana_choices(bugle, 1).len(), 5);
    let red = activate_for_mana(&s, P0, bugle, 1, Payment::from_pool(), ManaType::Red).unwrap();
    assert_eq!(red.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(red.player(P0).mana_pool.total(), 1);

    let index = ability_index(&s, bugle, "Smear Campaign");
    assert!(
        activate(
            &s,
            P0,
            bugle,
            index,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err(),
        "not a legendary creature"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bugle,
            index,
            vec![Target::Object(sable)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(sable, Keyword::Menace));
}
