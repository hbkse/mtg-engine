//! Omen cards (rule 721): casting a card as its Omen, the spell's
//! characteristics on the stack, and shuffling it into its owner's library
//! as it resolves (721.3d). A test omen card whose Omen is an instant, and
//! Tarkir: Dragonstorm's Dirgur Island Dragon // Skimming Strike, are the
//! vehicles.

use crate::cards;
use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// A 4/4 for {4}{G} whose Omen is an instant: "Test Portent {1}{G}: You
/// gain 3 life."
fn test_omen_card() -> CardDefinition {
    let id = OracleId::new("test-omen-card");
    CardDefinition::creature(id.clone(), "Test Omen Beast", "{4}{G}", &["Beast"], 4, 4).with_omen(
        CardDefinition::instant(id, "Test Portent", "{1}{G}")
            .with_subtypes(&["Omen"])
            .spell(vec![], Effect::gain_life(3)),
    )
}

fn library_names(s: &GameState, player: PlayerId) -> Vec<String> {
    s.player(player)
        .library
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect()
}

/// Rules 721.3 / 721.3a / 721.3b / 601.3e: cast as an Omen, the spell has
/// only the Omen's characteristics, and only those are evaluated to see if
/// it can be cast: the instant Omen is cast in the upkeep, when the creature
/// card can't be.
#[test]
fn an_omen_spell_has_only_the_omens_characteristics() {
    let s = Scenario::new()
        .card_in_hand(P0, test_omen_card())
        .mana(P0, ManaType::Green, 2)
        .step(Step::Upkeep)
        .build();
    let card = s.find_in_hand_named(P0, "Test Omen Beast").unwrap();
    assert_eq!(
        cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap_err(),
        InvalidAction::SorceryTiming
    );
    let s = cast_omen(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    assert!(s.player(P0).mana_pool.is_empty(), "{{1}}{{G}} paid");
    let spell = spell_at(&s, 0);
    let card = &s.object(spell).unwrap().card;
    assert_eq!(card.name, "Test Portent");
    assert_eq!(card.types, vec![CardType::Instant]);
    assert_eq!(card.subtypes, vec!["Omen".to_string()]);
    assert!(card.is_omen());
    assert!(!card.is_adventure());
    assert_eq!(card.mana_value(), 2);
    assert!(!s.is_creature(spell));
}

/// Rule 721.3d: as an Omen resolves, its controller shuffles it into its
/// owner's library: it goes neither to the graveyard nor to exile, and
/// nothing lets it be cast afterwards (unlike an Adventure, 716.3d).
#[test]
fn a_resolved_omen_is_shuffled_into_its_owners_library() {
    let s = Scenario::new()
        .card_in_hand(P0, test_omen_card())
        .library(P0, &[BEAR_CUB, BEAR_CUB, BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let card = s.find_in_hand_named(P0, "Test Omen Beast").unwrap();
    let s = resolve_top(&cast_omen(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 23);
    assert!(s.stack.is_empty());
    assert!(s.player(P0).graveyard.is_empty());
    assert!(s.exile.is_empty());
    let names = library_names(&s, P0);
    assert_eq!(names.len(), 4);
    assert_eq!(
        names.iter().filter(|n| *n == "Test Omen Beast").count(),
        1,
        "in the library with its normal characteristics (721.4)"
    );
    let in_library = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Test Omen Beast")
        .unwrap();
    assert!(s.object(in_library).unwrap().original_card.is_none());
    assert!(s.object(in_library).unwrap().on_adventure.is_none());
    // Rule 701.24a: the library was shuffled.
    assert!(
        s.history
            .this_turn
            .iter()
            .any(|e| matches!(e, GameEvent::Shuffled { player, .. } if *player == P0)),
        "{:?}",
        s.history.this_turn
    );
}

/// Rule 721.4: an Omen that doesn't resolve (countered) goes to its
/// owner's graveyard as the card with its normal characteristics.
#[test]
fn a_countered_omen_goes_to_the_graveyard_as_the_card() {
    let s = Scenario::new()
        .card_in_hand(P0, test_omen_card())
        .hand(P1, &[CANCEL])
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Blue, 3)
        .build();
    let card = s.find_in_hand_named(P0, "Test Omen Beast").unwrap();
    let s = cast_omen(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    let spell = spell_at(&s, 0);
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &CANCEL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    let card = s.find_in_graveyard_named(P0, "Test Omen Beast").unwrap();
    let obj = s.object(card).unwrap();
    assert!(!obj.card.is_omen() && obj.original_card.is_none());
    assert!(s.player(P0).library.is_empty());
}

/// Rule 721.3c: a copy of an Omen spell is an Omen too; it ceases to exist
/// as it leaves the stack (707.10a), so only the card is shuffled into the
/// library.
#[test]
fn a_copy_of_an_omen_is_an_omen() {
    let s = Scenario::new()
        .battlefield(P0, &[LITHOFORM_ENGINE])
        .card_in_hand(P0, test_omen_card())
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let engine = s.find_on_battlefield(P0, &LITHOFORM_ENGINE).unwrap();
    let card = s.find_in_hand_named(P0, "Test Omen Beast").unwrap();
    let s = cast_omen(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    let spell = spell_at(&s, 0);
    let s = activate(
        &s,
        P0,
        engine,
        1,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 2, "the copy and the original");
    let copy = s.object(spell_at(&s, 1)).unwrap();
    assert!(copy.is_copy);
    assert!(copy.card.is_omen());
    assert_eq!(copy.card.name, "Test Portent");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 26);
    assert_eq!(library_names(&s, P0), vec!["Test Omen Beast".to_string()]);
}

/// Rule 721.3: only a card with an Omen (or an Adventure) can be cast as
/// one.
#[test]
fn a_card_without_an_omen_cant_be_cast_as_one() {
    let s = Scenario::new()
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    assert!(matches!(
        cast_omen(&s, P0, bear, vec![], Payment::from_pool()),
        Err(InvalidAction::InvalidChoice { .. })
    ));
}

/// Rules 721.3a-b / 205.3k / 106.6: "spend this mana only to cast an Omen
/// spell" pays for an omen card cast as its Omen (it's an Omen spell from
/// the proposal on), not for the card cast normally.
#[test]
fn omen_only_mana_pays_for_an_omen_spell() {
    let land = CardDefinition::land(OracleId::new("test-omen-land"), "Omen Spring").with_ability(
        Ability::Activated(ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![],
                Effect::ProduceMana {
                    mana: ManaProduce::Fixed(vec![ManaType::Green, ManaType::Green]),
                    restriction: Some(mtg_engine::mana::ManaRestriction {
                        spells: Some(ObjectFilter::spell().subtype("Omen")),
                        ..Default::default()
                    }),
                    rider: None,
                    persistent: false,
                },
            )
        }),
    );
    let s = Scenario::new()
        .permanent(P0, land)
        .card_in_hand(P0, test_omen_card())
        .mana(P0, ManaType::Green, 3)
        .build();
    let spring = s.find_on_battlefield_named(P0, "Omen Spring").unwrap();
    let card = s.find_in_hand_named(P0, "Test Omen Beast").unwrap();
    let s = act(&s, GameAction::activate(P0, spring, 0).build());
    assert!(
        cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err(),
        "{{4}}{{G}}: only three mana may pay for the creature"
    );
    let s = cast_omen(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    assert_eq!(
        s.player(P0).mana_pool.total(),
        3,
        "the Omen used the spring's mana"
    );
}

/// Rule 721.5: a player choosing a card name may choose an Omen's.
#[test]
fn an_omens_name_may_be_chosen() {
    assert_eq!(
        cards::card_name("skimming strike").as_deref(),
        Some("Skimming Strike")
    );
}

/// Rules 721.3a-b with a real omen card: Skimming Strike taps up to one
/// target creature and draws a card, then goes back into the library.
#[test]
fn skimming_strike_is_cast_as_an_omen_and_shuffled_away() {
    let s = Scenario::new()
        .hand(P0, &[DIRGUR_ISLAND_DRAGON_SKIMMING_STRIKE])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let card = s
        .find_in_hand(P0, &DIRGUR_ISLAND_DRAGON_SKIMMING_STRIKE)
        .unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast_omen(
        &s,
        P0,
        card,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.object(bear).unwrap().tapped);
    assert_eq!(s.player(P0).hand.len(), 1, "drew the Bear Cub");
    assert!(
        find_in_library(&s, P0, &DIRGUR_ISLAND_DRAGON_SKIMMING_STRIKE).is_some(),
        "shuffled into the library"
    );
}
