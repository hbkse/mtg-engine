//! Day and night (rule 732) and daybound / nightbound (rule 702.145): the
//! game's designation, the untap step's check (502.2, 732.2), the
//! werewolves that transform with it, and the texts that read or change it.

use crate::common::*;
use mtg_engine::*;

const WOLF: OracleId = OracleId::from_static("test-daybound-wolf");

/// "Test Villager" {1}{G} 2/2 Human Werewolf, daybound // "Test Howler" 4/4
/// Werewolf, nightbound.
fn villager() -> CardDefinition {
    CardDefinition::creature(
        WOLF,
        "Test Villager",
        "{1}{G}",
        &["Human", "Werewolf"],
        2,
        2,
    )
    .with_ability(Ability::daybound())
    .with_back_face(
        CardDefinition::creature(WOLF, "Test Howler", "", &["Werewolf"], 4, 4)
            .with_color_indicator(&[Color::Green])
            .with_ability(Ability::nightbound()),
    )
}

fn sorcery(name: &str, effect: Effect) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new(name), name, "{0}").spell(vec![], effect)
}

fn wolf(s: &GameState) -> ObjectId {
    s.find_on_battlefield(P0, &WOLF).unwrap()
}

/// The state once P0 passes priority until the next turn's first main
/// phase (P1's turn 2), with nothing cast.
fn to_next_turn(s: &GameState) -> GameState {
    advance_until(s, |n| {
        n.turn.number == s.turn.number + 1 && n.turn.step == Step::PrecombatMain
    })
}

#[test]
fn a_game_starts_with_neither_and_a_daybound_permanent_makes_it_day() {
    // Rules 732.1 / 702.145d.
    let s = Scenario::new().build();
    assert_eq!(s.day_night, None);
    let s = Scenario::new()
        .card_in_hand(P0, villager())
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &WOLF, vec![], Payment::from_pool()));
    assert_eq!(s.day_night, Some(DayNight::Day));
    assert_eq!(face_name(&s, wolf(&s)), "Test Villager");
}

#[test]
fn it_becomes_night_after_a_turn_with_no_spells_and_daybound_transforms() {
    // Rules 502.2 / 732.2a / 702.145b: P0 cast no spell in turn 1, so as
    // turn 2's untap step checks, it becomes night; the Villager transforms.
    let s = Scenario::new()
        .permanent(P0, villager())
        .day_night(DayNight::Day)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = to_next_turn(&s);
    assert_eq!(s.day_night, Some(DayNight::Night));
    assert_eq!(face_name(&s, wolf(&s)), "Test Howler");
    assert_eq!(s.power(wolf(&s)), Some(4));
}

#[test]
fn a_turn_with_one_spell_keeps_it_day() {
    // Rule 732.2a: any spell the active player cast keeps it day.
    let s = Scenario::new()
        .permanent(P0, villager())
        .card_in_hand(P0, sorcery("Test Nothing", Effect::gain_life(1)))
        .day_night(DayNight::Day)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let card = s.find_in_hand_named(P0, "Test Nothing").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let s = to_next_turn(&s);
    assert_eq!(s.day_night, Some(DayNight::Day));
    assert_eq!(face_name(&s, wolf(&s)), "Test Villager");
}

#[test]
fn two_spells_at_night_make_it_day_and_nightbound_transforms_back() {
    // Rules 732.2b / 702.145e.
    let one = sorcery("Test One", Effect::gain_life(1));
    let two = sorcery("Test Two", Effect::gain_life(1));
    let s = Scenario::new()
        .permanent(P0, villager())
        .card_in_hand(P0, one)
        .card_in_hand(P0, two)
        .day_night(DayNight::Night)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    assert_eq!(
        face_name(&s, wolf(&s)),
        "Test Howler",
        "built back face up at night"
    );
    // One spell keeps it night.
    let card = s.find_in_hand_named(P0, "Test One").unwrap();
    let after_one = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let next = to_next_turn(&after_one);
    assert_eq!(next.day_night, Some(DayNight::Night));
    // Two make it day.
    let card = after_one.find_in_hand_named(P0, "Test Two").unwrap();
    let after_two =
        resolve_top(&cast_from(&after_one, P0, card, vec![], Payment::default()).unwrap());
    let next = to_next_turn(&after_two);
    assert_eq!(next.day_night, Some(DayNight::Day));
    assert_eq!(face_name(&next, wolf(&next)), "Test Villager");
}

#[test]
fn a_daybound_card_enters_transformed_at_night() {
    // Rule 702.145b: "If it is night ... it enters transformed".
    let s = Scenario::new()
        .card_in_hand(P0, villager())
        .mana(P0, ManaType::Green, 2)
        .day_night(DayNight::Night)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &WOLF, vec![], Payment::from_pool()));
    assert_eq!(face_name(&s, wolf(&s)), "Test Howler");
    assert_eq!(s.day_night, Some(DayNight::Night));
}

#[test]
fn a_daybound_permanent_transforms_only_with_day_and_night() {
    // Rules 702.145b / 702.145e: "can't transform except due to its
    // daybound ability".
    let flip = sorcery(
        "Test Flip",
        Effect::Transform(Objects::Matching(ObjectFilter::creature())),
    );
    let s = Scenario::new()
        .permanent(P0, villager())
        .card_in_hand(P0, flip)
        .day_night(DayNight::Day)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let card = s.find_in_hand_named(P0, "Test Flip").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_eq!(face_name(&s, wolf(&s)), "Test Villager");
}

#[test]
fn an_effect_makes_it_night_and_a_trigger_sees_the_change() {
    // Rules 732.1 / 732.1a: "it becomes night"; "whenever day becomes
    // night or night becomes day" triggers on a change, not from neither.
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Test Watcher", "{0}")
        .with_ability(Ability::triggered(
            Trigger::day_night_changes(),
            vec![],
            Effect::gain_life(1),
        ));
    let dusk = sorcery("Test Dusk", Effect::becomes_night());
    let build = |dn: Option<DayNight>| {
        let mut b = Scenario::new()
            .permanent(P0, watcher.clone())
            .card_in_hand(P0, dusk.clone());
        if let Some(dn) = dn {
            b = b.day_night(dn);
        }
        b.build()
    };
    let run = |s: GameState| {
        let card = s.find_in_hand_named(P0, "Test Dusk").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        (s.day_night, s.player(P0).life)
    };
    assert_eq!(run(build(Some(DayNight::Day))), (Some(DayNight::Night), 21));
    assert_eq!(
        run(build(None)),
        (Some(DayNight::Night), 20),
        "from neither"
    );
    assert_eq!(
        run(build(Some(DayNight::Night))),
        (Some(DayNight::Night), 20),
        "no change"
    );
}

#[test]
fn conditions_read_day_and_night() {
    // "If it's night".
    let check = sorcery(
        "Test Check",
        Effect::when(Condition::is_night(), Effect::gain_life(5)),
    );
    for (dn, life) in [
        (Some(DayNight::Night), 25),
        (Some(DayNight::Day), 20),
        (None, 20),
    ] {
        let mut b = Scenario::new().card_in_hand(P0, check.clone());
        if let Some(dn) = dn {
            b = b.day_night(dn);
        }
        let s = b.build();
        let card = s.find_in_hand_named(P0, "Test Check").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
        assert_eq!(s.player(P0).life, life, "{dn:?}");
    }
}

#[test]
fn the_turn_view_shows_day_or_night() {
    let s = Scenario::new().day_night(DayNight::Night).build();
    let view = queries::turn_view(&s);
    assert_eq!(view.day_night, Some(DayNight::Night));
    assert_eq!(view.day_night_label.as_deref(), Some("Night"));
    let view = queries::turn_view(&Scenario::new().build());
    assert_eq!(view.day_night, None);
    assert_eq!(view.day_night_label, None);
}
