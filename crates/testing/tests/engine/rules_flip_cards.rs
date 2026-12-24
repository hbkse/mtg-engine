//! Flip cards (rule 710) and the flipped status (110.5): the bottom half's
//! characteristics apply only to a flipped permanent, with the card's mana
//! cost and color; flipping is one way and ends as it leaves; a copy copies
//! the whole card, unflipped.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

const FLIPPER: OracleId = OracleId::from_static("test-flipper");

fn free(effect: Effect) -> Ability {
    Ability::activated(
        vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
        vec![],
        effect,
    )
}

/// "Test Monk" {1}{G} 1/2 Human Monk, "{0}: Flip this creature."; bottom
/// half "Test Ogre", a legendary 4/4 Ogre with trample.
fn flipper() -> CardDefinition {
    CardDefinition::creature(FLIPPER, "Test Monk", "{1}{G}", &["Human", "Monk"], 1, 2)
        .with_ability(free(Effect::Flip(Objects::This)))
        .flips_into(
            CardDefinition::creature(FLIPPER, "Test Ogre", "", &["Ogre"], 4, 4)
                .legendary()
                .with_keywords(&[Keyword::Trample]),
        )
}

fn flipper_id(s: &GameState) -> ObjectId {
    s.find_on_battlefield(P0, &FLIPPER).unwrap()
}

fn flip(s: &GameState, id: ObjectId) -> GameState {
    resolve_top(&activate(s, P0, id, 0, vec![], Payment::default()).unwrap())
}

/// Rules 710.1a-c / 710.2: only the top half's characteristics until it
/// flips; then the bottom half's name, type line, text and power and
/// toughness, with the card's mana cost and color. It's the same object,
/// and what applied to it still does.
#[test]
fn a_flipped_permanent_has_the_bottom_halfs_characteristics() {
    let s = Scenario::new().permanent(P0, flipper()).build();
    let id = flipper_id(&s);
    let c = s.characteristics(id).unwrap();
    assert_eq!(c.name, "Test Monk");
    assert!(!c.supertypes.contains(&Supertype::Legendary));
    let mut s = s;
    s.objects
        .get_mut(&id)
        .unwrap()
        .counters
        .insert(CounterKind::PlusOnePlusOne, 1);
    let s = flip(&s, id);
    let c = s.characteristics(id).unwrap();
    assert_eq!(c.name, "Test Ogre");
    assert!(c.supertypes.contains(&Supertype::Legendary));
    assert_eq!(c.subtypes, vec!["Ogre".to_string()]);
    assert_eq!(c.mana_value(), 2);
    assert_eq!(c.colors, vec![Color::Green]);
    assert_eq!((s.power(id), s.toughness(id)), (Some(5), Some(5)));
    assert!(s.has_keyword(id, Keyword::Trample));
    assert!(s.object(id).unwrap().flipped);
    assert_eq!(c.abilities.len(), 1, "the top half's ability is gone");
}

/// Rules 201.1 / 205.1 / 710.2: a client is told a permanent's name and type
/// line as they are now.
#[test]
fn the_board_names_a_permanent_as_it_is_now() {
    let s = Scenario::new().permanent(P0, flipper()).build();
    let id = flipper_id(&s);
    let shown = |s: &GameState| {
        let view = queries::board_view(s).remove(&id.0).unwrap();
        (view.name, view.type_line)
    };
    let words = |name: &str, line: &str| (name.to_string(), line.to_string());
    assert_eq!(shown(&s), words("Test Monk", "Creature — Human Monk"));
    assert_eq!(
        shown(&flip(&s, id)),
        words("Test Ogre", "Legendary Creature — Ogre")
    );
}

/// Rule 710.4: flipping again does nothing: two activations, one flip.
#[test]
fn rule_710_4_flipping_is_one_way() {
    let s = Scenario::new().permanent(P0, flipper()).build();
    let id = flipper_id(&s);
    let s = activate(&s, P0, id, 0, vec![], Payment::default()).unwrap();
    let s = activate(&s, P0, id, 0, vec![], Payment::default()).unwrap();
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(face_name(&s, id), "Test Ogre");
}

fn sorcery(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new(name), name, "{0}").spell(targets, effect)
}

fn cast_named(s: &GameState, name: &str, targets: Vec<Target>) -> GameState {
    let card = s.find_in_hand_named(P0, name).unwrap();
    resolve_top(&cast_from(s, P0, card, targets, Payment::default()).unwrap())
}

/// Rules 710.2 / 710.4: in any other zone it's the top half, and it enters
/// again unflipped.
#[test]
fn a_flipped_permanent_that_leaves_is_unflipped() {
    let s = Scenario::new()
        .permanent(P0, flipper())
        .card_in_hand(
            P0,
            sorcery(
                "blink",
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    Effect::put_onto_battlefield(Objects::named("exiled")),
                ]),
            ),
        )
        .card_in_hand(
            P0,
            sorcery(
                "bounce",
                vec![TargetSpec::creature()],
                Effect::ReturnToHand(Objects::Target(0)),
            ),
        )
        .build();
    let id = flipper_id(&s);
    let s = flip(&s, id);
    let blinked = cast_named(&s, "blink", vec![Target::Object(id)]);
    let new = flipper_id(&blinked);
    assert_eq!(face_name(&blinked, new), "Test Monk");
    assert!(!blinked.object(new).unwrap().flipped);
    let bounced = cast_named(&s, "bounce", vec![Target::Object(id)]);
    let card = bounced.find_in_hand(P0, &FLIPPER).unwrap();
    assert_eq!(face_name(&bounced, card), "Test Monk");
}

/// Rule 110.5b: "return it to the battlefield flipped"; a card that isn't a
/// flip card enters too, its status showing nothing.
#[test]
fn rule_110_5b_a_card_can_enter_flipped() {
    let s = Scenario::new()
        .card_in_graveyard(P0, flipper())
        .graveyard(P0, &[BEAR_CUB])
        .card_in_hand(
            P0,
            sorcery(
                "return",
                vec![],
                Effect::PutOntoBattlefieldFlipped(Objects::Matching(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .with_type(CardType::Creature),
                )),
            ),
        )
        .build();
    let s = cast_named(&s, "return", vec![]);
    let id = flipper_id(&s);
    assert_eq!(face_name(&s, id), "Test Ogre");
    assert_eq!(s.power(id), Some(4));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(face_name(&s, bear), "Bear Cub");
}

fn becomes_copy(name: &str, until_end_of_turn: bool) -> CardDefinition {
    sorcery(
        name,
        vec![TargetSpec::creature(), TargetSpec::creature()],
        Effect::BecomeCopy {
            what: Objects::Target(0),
            of: Objects::Target(1),
            except: CopyExceptions::default(),
            keep_this_ability: false,
            until_end_of_turn,
        },
    )
}

/// Rules 707.2 / 110.5: status isn't copied: a copy of a flipped permanent
/// is the top half, and can flip on its own.
#[test]
fn a_copy_of_a_flipped_permanent_is_unflipped() {
    let s = Scenario::new()
        .permanent(P0, flipper())
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(P0, becomes_copy("copy", false))
        .build();
    let id = flipper_id(&s);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = flip(&s, id);
    let s = cast_named(&s, "copy", vec![Target::Object(bear), Target::Object(id)]);
    assert_eq!(face_name(&s, bear), "Test Monk");
    let s = flip(&s, bear);
    assert_eq!(face_name(&s, bear), "Test Ogre");
}

/// Rule 110.5c's example: a flipped permanent stays flipped, whatever it
/// becomes a copy of: a card with one half as it is, another flip card
/// with its bottom half; and once that ends, itself flipped again.
#[test]
fn rule_110_5c_a_flipped_permanent_that_becomes_a_copy_stays_flipped() {
    let other = OracleId::new("test-other");
    let second =
        CardDefinition::creature(other.clone(), "Test Rat", "{B}", &["Rat"], 1, 1).flips_into(
            CardDefinition::creature(other.clone(), "Test King", "", &["Rat"], 6, 6),
        );
    let s = Scenario::new()
        .permanent(P0, flipper())
        .permanent(P0, second)
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(P0, becomes_copy("copy", false))
        .card_in_hand(P0, becomes_copy("for a turn", true))
        .unknown_library(P1, 2)
        .build();
    let id = flipper_id(&s);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let rat = s.find_on_battlefield(P0, &other).unwrap();
    let s = flip(&s, id);
    let s = cast_named(&s, "copy", vec![Target::Object(id), Target::Object(bear)]);
    assert_eq!(face_name(&s, id), "Bear Cub");
    assert!(s.object(id).unwrap().flipped);
    let s = cast_named(
        &s,
        "for a turn",
        vec![Target::Object(id), Target::Object(rat)],
    );
    assert_eq!(face_name(&s, id), "Test King");
    assert_eq!(s.characteristics(id).unwrap().colors, vec![Color::Black]);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(face_name(&s, id), "Bear Cub");
}

/// Rule 704.5j: the legend rule sees the bottom half's name.
#[test]
fn two_flipped_permanents_with_one_legendary_name() {
    let s = Scenario::new()
        .permanent(P0, flipper())
        .permanent(P0, flipper())
        .build();
    let ids: Vec<ObjectId> = s.battlefield.clone();
    let s = flip(&s, ids[0]);
    assert!(s.pending.is_none());
    let s = flip(&s, ids[1]);
    assert!(matches!(s.pending, Some(Decision::LegendRule { .. })));
}

/// Rule 710.5: either half's name may be chosen as a card name.
#[test]
fn rule_710_5_the_alternative_name_can_be_chosen() {
    let namer = CardDefinition::artifact(OracleId::new("test-namer"), "Namer", "{0}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureCardName));
    let s = Scenario::new()
        .card_in_library(P0, flipper())
        .card_in_hand(P0, namer)
        .build();
    let s = cast_named(&s, "Namer", vec![]);
    let s = name(&s, P0, "Test Ogre");
    let id = s
        .find_on_battlefield(P0, &OracleId::new("test-namer"))
        .unwrap();
    assert_eq!(
        s.object(id).unwrap().chosen_name.as_deref(),
        Some("Test Ogre")
    );
}

/// A flipped permanent is the same after a save.
#[test]
fn a_flipped_permanent_survives_serialization() {
    let s = Scenario::new().permanent(P0, flipper()).build();
    let s = flip(&s, flipper_id(&s));
    let saved = serde_json::to_string(&s).unwrap();
    let loaded: GameState = serde_json::from_str(&saved).unwrap();
    assert_eq!(loaded, s);
    assert!(queries::board_view(&s)[&flipper_id(&s).0].flipped);
}
