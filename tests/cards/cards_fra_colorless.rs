//! Behaviour tests for Reality Fracture's colorless cards and nonbasic
//! lands.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

const ALL_COLORS: [ManaType; 5] = [
    ManaType::White,
    ManaType::Blue,
    ManaType::Black,
    ManaType::Red,
    ManaType::Green,
];

fn color_index(c: Color) -> usize {
    Color::ALL.iter().position(|x| *x == c).unwrap()
}

/// "{T}: Add {A} or {B}." — ability `ability` of an untapped `land` makes
/// exactly the two listed colors and nothing else.
fn taps_for_either(land: &OracleId, ability: usize, colors: [ManaType; 2]) {
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(land))
        .build();
    let id = s.find_on_battlefield(P0, land).unwrap();
    for color in ALL_COLORS {
        let result = activate_for_mana(&s, P0, id, ability, Payment::from_pool(), color);
        if colors.contains(&color) {
            let next = result.unwrap_or_else(|e| panic!("{land} for {color:?}: {e}"));
            assert_eq!(next.player(P0).mana_pool.get(color), 1);
            assert_eq!(next.player(P0).mana_pool.total(), 1);
            assert!(next.object(id).unwrap().tapped);
        } else {
            assert!(result.is_err(), "{land} can't make {color:?}");
        }
    }
}

/// Plays `land` with `others` on the battlefield; returns whether it
/// entered tapped.
fn enters_tapped_with(land: &OracleId, others: &[OracleId]) -> bool {
    let s = Scenario::new()
        .battlefield(P0, others)
        .hand(P0, std::slice::from_ref(land))
        .build();
    let s = play_land(&s, P0, land);
    let id = s.find_on_battlefield(P0, land).unwrap();
    s.object(id).unwrap().tapped
}

/// "This land enters tapped unless you control a planeswalker. {T}: Add
/// {A} or {B}."
fn planeswalker_land(land: OracleId, colors: [ManaType; 2]) {
    assert!(enters_tapped_with(&land, &[FOREST, FOREST, FOREST]));
    assert!(
        !enters_tapped_with(&land, &[AJANI_CALLER_OF_THE_PRIDE]),
        "untapped with a planeswalker"
    );
    taps_for_either(&land, 1, colors);
}

/// "This land enters tapped unless you control two or more other lands.
/// {T}: Add {A} or {B}."
fn slow_land(land: OracleId, colors: [ManaType; 2]) {
    assert!(enters_tapped_with(&land, &[]));
    assert!(enters_tapped_with(&land, &[FOREST]), "one other land");
    assert!(
        enters_tapped_with(&land, &[AJANI_CALLER_OF_THE_PRIDE, FOREST]),
        "a planeswalker isn't a land"
    );
    assert!(!enters_tapped_with(&land, &[FOREST, PLAINS]), "two others");
    taps_for_either(&land, 1, colors);
}

// ----- Lands ----------------------------------------------------------------

#[test]
fn dedicated_commons() {
    planeswalker_land(DEDICATED_COMMONS, [ManaType::Red, ManaType::White]);
}

#[test]
fn fatehold_annex() {
    planeswalker_land(FATEHOLD_ANNEX, [ManaType::White, ManaType::Blue]);
}

#[test]
fn formidable_commons() {
    planeswalker_land(FORMIDABLE_COMMONS, [ManaType::Black, ManaType::Green]);
}

#[test]
fn innovative_commons() {
    planeswalker_land(INNOVATIVE_COMMONS, [ManaType::Blue, ManaType::Red]);
}

#[test]
fn konstrari_annex() {
    planeswalker_land(KONSTRARI_ANNEX, [ManaType::Red, ManaType::Green]);
}

#[test]
fn meticulous_commons() {
    planeswalker_land(METICULOUS_COMMONS, [ManaType::White, ManaType::Black]);
}

#[test]
fn stingerquill_annex() {
    planeswalker_land(STINGERQUILL_ANNEX, [ManaType::Black, ManaType::Red]);
}

#[test]
fn theorix_annex() {
    planeswalker_land(THEORIX_ANNEX, [ManaType::Blue, ManaType::Black]);
}

#[test]
fn transformative_commons() {
    planeswalker_land(TRANSFORMATIVE_COMMONS, [ManaType::Green, ManaType::Blue]);
}

#[test]
fn vigorbloom_annex() {
    planeswalker_land(VIGORBLOOM_ANNEX, [ManaType::Green, ManaType::White]);
}

#[test]
fn deserted_beach() {
    slow_land(DESERTED_BEACH, [ManaType::White, ManaType::Blue]);
}

#[test]
fn haunted_ridge() {
    slow_land(HAUNTED_RIDGE, [ManaType::Black, ManaType::Red]);
}

#[test]
fn overgrown_farmland() {
    slow_land(OVERGROWN_FARMLAND, [ManaType::Green, ManaType::White]);
}

#[test]
fn rockfall_vale() {
    slow_land(ROCKFALL_VALE, [ManaType::Red, ManaType::Green]);
}

#[test]
fn shipwreck_marsh() {
    slow_land(SHIPWRECK_MARSH, [ManaType::Blue, ManaType::Black]);
}

/// Plays `land` from hand, answering its triggered ability's target with
/// `target` if it asks.
fn play_and_target(s: &GameState, land: &OracleId, target: ObjectId) -> GameState {
    let s = play_land(s, P0, land);
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(target)])
    } else {
        s
    }
}

#[test]
fn roiling_canopy_pumps_when_a_forest_enters_beside_five_others() {
    // "This land enters tapped."
    assert!(enters_tapped_with(&ROILING_CANOPY, &[FOREST, FOREST]));
    // "{T}: Add {G}."
    let s = Scenario::new().battlefield(P0, &[ROILING_CANOPY]).build();
    let canopy = s.find_on_battlefield(P0, &ROILING_CANOPY).unwrap();
    let s = activate(&s, P0, canopy, 2, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);

    // A Forest enters while you control five others: +3/+3.
    let s = Scenario::new()
        .battlefield(P0, &[ROILING_CANOPY, LLANOWAR_ELVES])
        .battlefield(P0, &[FOREST; 5])
        .hand(P0, &[FOREST])
        .build();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let s = play_and_target(&s, &FOREST, elves);
    assert_eq!(s.stack.len(), 1, "the ability triggers");
    let s = resolve_top(&s);
    assert_eq!((s.power(elves), s.toughness(elves)), (Some(4), Some(4)));

    // Only four others: no trigger.
    let s = Scenario::new()
        .battlefield(P0, &[ROILING_CANOPY, LLANOWAR_ELVES])
        .battlefield(P0, &[FOREST; 4])
        .hand(P0, &[FOREST])
        .build();
    let s = play_and_target(&s, &FOREST, elves);
    assert!(s.stack.is_empty(), "only four other Forests");
}

#[test]
fn room_of_refuge_taps_for_the_chosen_color_and_grows_a_creature() {
    // "This land enters tapped. As it enters, choose a color."
    let s = Scenario::new()
        .hand(P0, &[ROOM_OF_REFUGE])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .build();
    let s = play_land(&s, P0, &ROOM_OF_REFUGE);
    let room = enter_choice_for(&s, &ROOM_OF_REFUGE);
    let s = option(&s, P0, color_index(Color::Blue));
    assert!(s.object(room).unwrap().tapped);
    // "{T}: Add one mana of the chosen color."
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let s = activate(&s, P0, room, 2, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert_eq!(s.player(P0).mana_pool.total(), 1);

    // "{5}, {T}, Sacrifice this land: Put two +1/+1 counters on target
    // creature. Activate only as a sorcery."
    let s = Scenario::new()
        .battlefield(P0, &[ROOM_OF_REFUGE])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let room = s.find_on_battlefield(P0, &ROOM_OF_REFUGE).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let s = activate(
        &s,
        P0,
        room,
        3,
        vec![Target::Object(elves)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(s.find_in_graveyard(P0, &ROOM_OF_REFUGE).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.power(elves), Some(3), "any creature, two counters");
}

#[test]
fn room_of_refuge_ability_is_sorcery_speed() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .battlefield(P0, &[ROOM_OF_REFUGE, LLANOWAR_ELVES])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let room = s.find_on_battlefield(P0, &ROOM_OF_REFUGE).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    assert!(
        activate(
            &s,
            P0,
            room,
            3,
            vec![Target::Object(elves)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn hall_of_echoes_copies_a_creature_until_end_of_turn_ignoring_the_legend_rule() {
    // "{T}: Add {C}."
    let s = Scenario::new().battlefield(P0, &[HALL_OF_ECHOES]).build();
    let hall = s.find_on_battlefield(P0, &HALL_OF_ECHOES).unwrap();
    let s = activate(&s, P0, hall, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);

    // "{5}: This land becomes a copy of target creature you control until
    // end of turn. The "legend rule" doesn't apply to permanents you
    // control this turn."
    let s = Scenario::new()
        .battlefield(P0, &[HALL_OF_ECHOES, KARN_ARGENT_DEFENDER])
        .mana(P0, ManaType::Colorless, 5)
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .build();
    let karn = s.find_on_battlefield(P0, &KARN_ARGENT_DEFENDER).unwrap();
    let s = activate(
        &s,
        P0,
        hall,
        1,
        vec![Target::Object(karn)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(
        s.pending.is_none(),
        "no legend rule choice: {:?}",
        s.pending
    );
    let c = s.characteristics(hall).unwrap();
    assert_eq!(c.name, "Karn, Argent Defender");
    assert!(c.is_creature() && !c.is_land());
    assert!(s.object(karn).is_some() && s.object(hall).is_some());

    // At the cleanup step it's Hall of Echoes again.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    let c = s.characteristics(hall).unwrap();
    assert_eq!(c.name, "Hall of Echoes");
    assert!(c.is_land() && !c.is_creature());
}

#[test]
fn the_legend_rule_still_applies_without_hall_of_echoes() {
    // Control: two Karns without the Hall's effect ask for the legend rule.
    let s = Scenario::new()
        .battlefield(P0, &[KARN_ARGENT_DEFENDER])
        .hand(P0, &[KARN_ARGENT_DEFENDER])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KARN_ARGENT_DEFENDER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::LegendRule { .. })));
}

#[test]
fn hexhaven_dueling_arena_prepares_a_creature_that_attacked() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[HEXHAVEN_DUELING_ARENA, EMERGENCY_PHYTOMEDIC_SEED_SUTURE],
        )
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let arena = s.find_on_battlefield(P0, &HEXHAVEN_DUELING_ARENA).unwrap();
    let medic = s
        .find_on_battlefield(P0, &EMERGENCY_PHYTOMEDIC_SEED_SUTURE)
        .unwrap();
    let s1 = activate(&s, P0, arena, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s1.player(P0).mana_pool.total(), 3, "{{T}}: Add {{C}}");
    assert!(
        activate(
            &s,
            P0,
            arena,
            1,
            vec![Target::Object(medic)],
            Payment::from_pool()
        )
        .is_err(),
        "it hasn't attacked"
    );
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    let s = attack(&s, P0, &[medic], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    // Activate only as a sorcery; the mana emptied, so add it again.
    let s = Scenario::new().mana(P0, ManaType::Colorless, 2).add_to(&s);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            arena,
            1,
            vec![Target::Object(medic)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(is_prepared(&s, medic));
}

#[test]
fn theorists_sanctum_enters_tapped_unless_you_behold_a_jace_and_empowers_jace() {
    // Nothing to behold: it enters tapped.
    let s = Scenario::new().hand(P0, &[THEORISTS_SANCTUM]).build();
    let s = play_land(&s, P0, &THEORISTS_SANCTUM);
    let sanctum = s.find_on_battlefield(P0, &THEORISTS_SANCTUM).unwrap();
    assert!(s.object(sanctum).unwrap().tapped);

    let with_jace = Scenario::new()
        .hand(P0, &[THEORISTS_SANCTUM])
        .card_in_hand(P0, test_jace())
        .build();
    let s = play_land(&with_jace, P0, &THEORISTS_SANCTUM);
    let entering = enter_choice_for(&s, &THEORISTS_SANCTUM);
    let beheld = option(&s, P0, 1);
    assert!(!beheld.object(entering).unwrap().tapped);
    let declined = option(&s, P0, 0);
    assert!(declined.object(entering).unwrap().tapped);

    // {2}{U}, {T}: Empower Jace 2.
    let s = Scenario::new()
        .battlefield(P0, &[THEORISTS_SANCTUM])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let sanctum = s.find_on_battlefield(P0, &THEORISTS_SANCTUM).unwrap();
    let s = resolve_top(&activate(&s, P0, sanctum, 2, vec![], Payment::from_pool()).unwrap());
    let jace = jace_token(&s, P0).expect("a Jace token");
    assert_eq!(s.object(jace).unwrap().counter(&CounterKind::Loyalty), 2);
    // The token's loyalty abilities: [−1]: Surveil 1.
    let s = Scenario::new().library(P0, &[FOREST]).add_to(&s);
    let s = keep_all(&resolve_top(
        &activate(&s, P0, jace, 0, vec![], Payment::default()).unwrap(),
    ));
    assert_eq!(s.object(jace).unwrap().counter(&CounterKind::Loyalty), 1);
}

// ----- Colorless cards ------------------------------------------------------

#[test]
fn emrakul_untaps_your_lands_when_cast() {
    let s = Scenario::new()
        .hand(P0, &[EMRAKUL_THE_EXIGENT_DOOM])
        .battlefield_tapped(P0, &[FOREST, FOREST])
        .battlefield_tapped(P1, &[FOREST])
        .mana(P0, ManaType::Colorless, 10)
        .build();
    let s = cast(
        &s,
        P0,
        &EMRAKUL_THE_EXIGENT_DOOM,
        vec![],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the cast trigger is above the spell");
    let s = resolve_top(&s);
    for id in s.find_all_on_battlefield(P0, &FOREST) {
        assert!(!s.object(id).unwrap().tapped, "your lands untap");
    }
    let theirs = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(s.object(theirs).unwrap().tapped, "only yours");
    let s = resolve_top(&s);
    let emrakul = s
        .find_on_battlefield(P0, &EMRAKUL_THE_EXIGENT_DOOM)
        .unwrap();
    assert_eq!(
        (s.power(emrakul), s.toughness(emrakul)),
        (Some(12), Some(12))
    );
    assert!(s.has_keyword(emrakul, Keyword::Flying));
    assert!(s.has_keyword(emrakul, Keyword::Trample));
    assert!(s.characteristics(emrakul).unwrap().is_legendary());
}

#[test]
fn emrakul_ward_asks_for_three_permanents() {
    let base = Scenario::new()
        .active_player(P1)
        .mana(P1, ManaType::Green, 1)
        .hand(P1, &[GIANT_GROWTH])
        .battlefield(P0, &[EMRAKUL_THE_EXIGENT_DOOM]);
    // With three permanents, the opponent may sacrifice them.
    let s = base
        .clone()
        .battlefield(P1, &[FOREST, FOREST, PLAINS])
        .build();
    let emrakul = s
        .find_on_battlefield(P0, &EMRAKUL_THE_EXIGENT_DOOM)
        .unwrap();
    let s = cast(
        &s,
        P1,
        &GIANT_GROWTH,
        vec![Target::Object(emrakul)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "ward triggers");
    let s = resolve_top(&s);
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice:
                EffectChoice::Sacrifice {
                    count: 3,
                    candidates,
                    ..
                },
            ..
        }) => candidates.clone(),
        other => panic!("expected a sacrifice of three, got {other:?}"),
    };
    let s = choose(&s, P1, candidates);
    assert!(
        s.battlefield
            .iter()
            .all(|id| s.object(*id).unwrap().controller == P0)
    );
    let s = resolve_top(&s);
    assert_eq!(s.power(emrakul), Some(15), "the spell resolves");

    // With only two, the spell is countered.
    let s = base.battlefield(P1, &[FOREST, FOREST]).build();
    let emrakul = s
        .find_on_battlefield(P0, &EMRAKUL_THE_EXIGENT_DOOM)
        .unwrap();
    let s = cast(
        &s,
        P1,
        &GIANT_GROWTH,
        vec![Target::Object(emrakul)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.stack.is_empty(), "countered");
    assert_eq!(s.power(emrakul), Some(12));
    assert_eq!(s.find_all_on_battlefield(P1, &FOREST).len(), 2);
}

#[test]
fn emrakul_exiled_from_hand_gives_a_land_colorless_mana_until_cast() {
    // "{3}, Exile this card from your hand: Target land gains "{T}: Add
    // {C}{C}" until this card is cast from exile. You may cast this card
    // for as long as it remains exiled."
    let s = Scenario::new()
        .hand(P0, &[EMRAKUL_THE_EXIGENT_DOOM])
        .battlefield(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 3)
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .build();
    let card = s.find_in_hand(P0, &EMRAKUL_THE_EXIGENT_DOOM).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = activate(
        &s,
        P0,
        card,
        4,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    )
    .unwrap();
    let exiled_card = exiled(&s, &EMRAKUL_THE_EXIGENT_DOOM);
    let s = resolve_top(&s);
    assert_eq!(s.characteristics(forest).unwrap().abilities.len(), 2);
    let tapped = activate(&s, P0, forest, 1, vec![], Payment::from_pool()).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::Colorless), 2);

    // It lasts past the turn, and the card can be cast from exile.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    assert_eq!(s.characteristics(forest).unwrap().abilities.len(), 2);
    let s = Scenario::new().mana(P0, ManaType::Colorless, 10).add_to(&s);
    let s = cast_from(&s, P0, exiled_card, vec![], Payment::from_pool()).unwrap();
    assert_eq!(
        s.characteristics(forest).unwrap().abilities.len(),
        1,
        "the land loses the ability once the card is cast"
    );
}

#[test]
fn emrakul_ability_works_only_from_the_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[EMRAKUL_THE_EXIGENT_DOOM, FOREST])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let emrakul = s
        .find_on_battlefield(P0, &EMRAKUL_THE_EXIGENT_DOOM)
        .unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(
        activate(
            &s,
            P0,
            emrakul,
            4,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn afterthought_sentry_flies_for_two_and_exiles_from_graveyards() {
    let s = Scenario::new()
        .battlefield(P0, &[AFTERTHOUGHT_SENTRY])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let sentry = s.find_on_battlefield(P0, &AFTERTHOUGHT_SENTRY).unwrap();
    assert_eq!((s.power(sentry), s.toughness(sentry)), (Some(2), Some(2)));
    assert!(!s.has_keyword(sentry, Keyword::Flying));
    let s = resolve_top(&activate(&s, P0, sentry, 0, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(sentry, Keyword::Flying));

    // "Whenever this creature attacks, exile up to one target card from a
    // graveyard."
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AFTERTHOUGHT_SENTRY])
        .graveyard(P1, &[GIANT_GROWTH])
        .build();
    let card = s.player(P1).graveyard[0];
    let s = attack(&s, P0, &[sentry], P1);
    let s = choose_targets(&s, P0, vec![Target::Object(card)]);
    let s = resolve_top(&s);
    assert!(s.player(P1).graveyard.is_empty());
    assert!(
        s.exile
            .iter()
            .any(|id| { s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&GIANT_GROWTH) })
    );
}

#[test]
fn archive_arbiter_destroys_a_noncreature_nonland_permanent_or_gains_life() {
    let base = Scenario::new()
        .hand(P0, &[ARCHIVE_ARBITER])
        .mana(P0, ManaType::Colorless, 6)
        .battlefield(P1, &[GILDED_LOTUS, LLANOWAR_ELVES, FOREST]);
    let s = resolve_top(&cast(
        &base.clone().build(),
        P0,
        &ARCHIVE_ARBITER,
        vec![],
        Payment::from_pool(),
    ));
    let arbiter = s.find_on_battlefield(P0, &ARCHIVE_ARBITER).unwrap();
    assert!(s.has_keyword(arbiter, Keyword::Flying));
    assert_eq!((s.power(arbiter), s.toughness(arbiter)), (Some(4), Some(4)));
    let Some(Decision::TriggerMode { available, .. }) = s.pending.clone() else {
        panic!("expected a mode choice, got {:?}", s.pending);
    };
    assert_eq!(available, vec![0, 1]);

    // Mode 1: destroy target noncreature, nonland permanent.
    let destroy = option(&s, P0, 0);
    let lotus = s.find_on_battlefield(P1, &GILDED_LOTUS).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    for bad in [elves, forest] {
        assert!(
            apply(
                &destroy,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)],
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "creatures and lands can't be targeted"
        );
    }
    let destroyed = resolve_top(&choose_targets(&destroy, P0, vec![Target::Object(lotus)]));
    assert!(destroyed.find_in_graveyard(P1, &GILDED_LOTUS).is_some());

    // Mode 2: you gain 4 life.
    let gained = resolve_top(&option(&s, P0, 1));
    assert_eq!(gained.player(P0).life, 24);
}

#[test]
fn codie_copies_prepared_spells_and_prepares_the_team() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                CODIE_RAVENOUS_CODEX,
                EMERGENCY_PHYTOMEDIC_SEED_SUTURE,
                BEAR_CUB,
            ],
        )
        .prepared(P0, &EMERGENCY_PHYTOMEDIC_SEED_SUTURE)
        .mana(P0, ManaType::Green, 1)
        .build();
    let codie = s.find_on_battlefield(P0, &CODIE_RAVENOUS_CODEX).unwrap();
    let medic = s
        .find_on_battlefield(P0, &EMERGENCY_PHYTOMEDIC_SEED_SUTURE)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast_prepared(
        &s,
        P0,
        medic,
        vec![Target::Object(medic)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(s.stack.len(), 2, "Codie triggered");
    let s = resolve_top(&s);
    // Rule 707.10c: new targets for the copy.
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.power(bear), Some(3), "the copy");
    assert_eq!(s.power(medic), Some(2), "the original");
    assert_eq!(s.player(P0).life, 22);

    // A spell that isn't a prepare spell doesn't trigger it.
    let s2 = Scenario::new()
        .battlefield(P0, &[CODIE_RAVENOUS_CODEX])
        .hand(P0, &[EMERGENCY_PHYTOMEDIC_SEED_SUTURE])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s2 = cast(
        &s2,
        P0,
        &EMERGENCY_PHYTOMEDIC_SEED_SUTURE,
        vec![],
        Payment::from_pool(),
    );
    assert_eq!(s2.stack.len(), 1);

    // {W}{U}{B}{R}{G}, {T}: each creature you control becomes prepared.
    let s = Scenario::new()
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .add_to(&s);
    let s = resolve_top(&activate(&s, P0, codie, 1, vec![], Payment::from_pool()).unwrap());
    assert!(is_prepared(&s, medic));
    assert!(!is_prepared(&s, bear), "no prepare spell");
    assert!(!is_prepared(&s, codie));
}

#[test]
fn the_echoverse_fulcrum_loots_and_wipes_the_board() {
    // "When The Echoverse Fulcrum enters, draw a card, then discard a card."
    let s = Scenario::new()
        .hand(P0, &[THE_ECHOVERSE_FULCRUM, GIANT_GROWTH])
        .library(P0, &[PLAINS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_ECHOVERSE_FULCRUM,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        s.characteristics(s.find_on_battlefield(P0, &THE_ECHOVERSE_FULCRUM).unwrap())
            .unwrap()
            .is_legendary()
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2, "drew a card");
    let growth = s.find_in_hand(P0, &GIANT_GROWTH).unwrap();
    let s = choose(&s, P0, vec![growth]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_graveyard(P0, &GIANT_GROWTH).is_some());

    // "{5}, {T}, Exile The Echoverse Fulcrum: Destroy all creatures.
    // Activate only as a sorcery."
    let s = Scenario::new()
        .battlefield(P0, &[THE_ECHOVERSE_FULCRUM, LLANOWAR_ELVES])
        .battlefield(P1, &[LLANOWAR_ELVES, GILDED_LOTUS])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let fulcrum = s.find_on_battlefield(P0, &THE_ECHOVERSE_FULCRUM).unwrap();
    let s = activate(&s, P0, fulcrum, 1, vec![], Payment::from_pool()).unwrap();
    assert!(s.exile.iter().any(|id| {
        s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&THE_ECHOVERSE_FULCRUM)
    }));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_none());
    assert!(s.find_on_battlefield(P1, &LLANOWAR_ELVES).is_none());
    assert!(s.find_on_battlefield(P1, &GILDED_LOTUS).is_some());
}

#[test]
fn the_echoverse_fulcrum_wipe_is_sorcery_speed() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .battlefield(P0, &[THE_ECHOVERSE_FULCRUM])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let fulcrum = s.find_on_battlefield(P0, &THE_ECHOVERSE_FULCRUM).unwrap();
    assert!(activate(&s, P0, fulcrum, 1, vec![], Payment::from_pool()).is_err());
}

/// Eye of Jace's upkeep trigger with `graveyard` cards already there and a
/// Plains on top of the library, surveilled into the graveyard.
fn eye_of_jace_upkeep(graveyard: usize) -> GameState {
    let mut g = Game::from(
        Scenario::new()
            .active_player(P1)
            .turn(2)
            .step(Step::End)
            .battlefield(P0, &[EYE_OF_JACE])
            .graveyard(P0, &vec![FOREST; graveyard])
            .library(P0, &[PLAINS, PLAINS])
            .library(P1, &[PLAINS; 3]),
    );
    g.advance_to(3, Step::Upkeep);
    assert_eq!(g.s.stack.len(), 1, "the upkeep trigger");
    g.resolve_top();
    let looked = match &g.s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { looked },
            ..
        }) => looked.clone(),
        other => panic!("expected surveil 1, got {other:?}"),
    };
    assert_eq!(looked.len(), 1);
    g.act(GameAction::ChooseObjects {
        player: P0,
        objects: looked,
    });
    g.s
}

#[test]
fn eye_of_jace_pays_off_at_seven_cards_in_your_graveyard() {
    let s = eye_of_jace_upkeep(6);
    assert!(
        s.find_on_battlefield(P0, &EYE_OF_JACE).is_none(),
        "sacrificed"
    );
    assert!(s.find_in_graveyard(P0, &EYE_OF_JACE).is_some());
    assert_eq!(s.player(P1).life, 18, "2 damage to each opponent");
    assert_eq!(s.player(P0).life, 22, "you gain 2 life");
}

#[test]
fn eye_of_jace_waits_below_seven_cards() {
    let s = eye_of_jace_upkeep(5);
    assert_eq!(
        s.player(P0).graveyard.len(),
        6,
        "surveilled into the graveyard"
    );
    assert!(s.find_on_battlefield(P0, &EYE_OF_JACE).is_some());
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.player(P0).life, 20);
}

/// The Jace planeswalker token `player` controls, if any.
fn jace_token(s: &GameState, player: PlayerId) -> Option<ObjectId> {
    s.battlefield.iter().copied().find(|id| {
        let o = s.object(*id).unwrap();
        o.controller == player
            && o.card.is_token
            && s.characteristics(*id)
                .is_some_and(|c| c.subtypes.contains(&"Jace".to_string()))
    })
}

#[test]
fn keeper_of_the_quiet_hour_empowers_jace() {
    let s = Scenario::new()
        .hand(P0, &[KEEPER_OF_THE_QUIET_HOUR, KEEPER_OF_THE_QUIET_HOUR])
        .library(P0, &[PLAINS, PLAINS])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KEEPER_OF_THE_QUIET_HOUR,
        vec![],
        Payment::from_pool(),
    ));
    let keeper = s
        .find_on_battlefield(P0, &KEEPER_OF_THE_QUIET_HOUR)
        .unwrap();
    assert_eq!((s.power(keeper), s.toughness(keeper)), (Some(3), Some(2)));
    let s = resolve_top(&s);
    // A blue Jace planeswalker token with two loyalty counters.
    let jace = jace_token(&s, P0).expect("a Jace token");
    let c = s.characteristics(jace).unwrap();
    assert!(c.has_type(CardType::Planeswalker));
    assert_eq!(c.colors, vec![Color::Blue]);
    assert_eq!(
        s.object(jace).unwrap().counters.get(&CounterKind::Loyalty),
        Some(&2)
    );

    // A second empower adds to the same token.
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &KEEPER_OF_THE_QUIET_HOUR,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(jace_token(&s, P0), Some(jace));
    assert_eq!(
        s.object(jace).unwrap().counters.get(&CounterKind::Loyalty),
        Some(&4)
    );

    // "[−3]: Draw a card."
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&activate(&s, P0, jace, 1, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    assert_eq!(
        s.object(jace).unwrap().counters.get(&CounterKind::Loyalty),
        Some(&1)
    );
}

#[test]
fn living_library_shuffles_an_opponents_creature_into_their_library() {
    let s = Scenario::new()
        .battlefield(P0, &[LIVING_LIBRARY, LLANOWAR_ELVES])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .library(P1, &[PLAINS, PLAINS])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let library = s.find_on_battlefield(P0, &LIVING_LIBRARY).unwrap();
    assert_eq!((s.power(library), s.toughness(library)), (Some(0), Some(4)));
    let mine = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let theirs = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    assert!(
        activate(
            &s,
            P0,
            library,
            0,
            vec![Target::Object(mine)],
            Payment::from_pool()
        )
        .is_err(),
        "an opponent's creature or planeswalker"
    );
    let s = activate(
        &s,
        P0,
        library,
        0,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(
        s.find_in_graveyard(P0, &LIVING_LIBRARY).is_some(),
        "sacrificed"
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &LLANOWAR_ELVES).is_none());
    assert_eq!(
        s.player(P1).library.len(),
        3,
        "shuffled into its owner's library"
    );
}

#[test]
fn medics_kitesail_gives_power_flying_and_life_on_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LLANOWAR_ELVES])
        .attached(P0, &MEDICS_KITESAIL, P0, &LLANOWAR_ELVES)
        .build();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    assert_eq!((s.power(elves), s.toughness(elves)), (Some(2), Some(1)));
    assert!(s.has_keyword(elves, Keyword::Flying));
    let s = attack(&s, P0, &[elves], P1);
    assert_eq!(s.stack.len(), 1, "the granted attack trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);

    // Equip {2}.
    let s = Scenario::new()
        .battlefield(P0, &[MEDICS_KITESAIL, LLANOWAR_ELVES])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let sail = s.find_on_battlefield(P0, &MEDICS_KITESAIL).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    assert!(!s.has_keyword(elves, Keyword::Flying));
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sail,
            0,
            vec![Target::Object(elves)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(elves, Keyword::Flying));
    assert_eq!(s.power(elves), Some(2));
}

#[test]
fn murmuring_volume_makes_any_color_and_rummages() {
    let s = Scenario::new().battlefield(P0, &[MURMURING_VOLUME]).build();
    let volume = s.find_on_battlefield(P0, &MURMURING_VOLUME).unwrap();
    assert!(
        s.characteristics(volume)
            .unwrap()
            .subtypes
            .contains(&"Book".to_string())
    );
    for color in ALL_COLORS {
        let next = activate_for_mana(&s, P0, volume, 0, Payment::from_pool(), color).unwrap();
        assert_eq!(next.player(P0).mana_pool.get(color), 1);
    }

    // "{2}, {T}, Discard a card: Draw a card."
    let s = Scenario::new()
        .battlefield(P0, &[MURMURING_VOLUME])
        .hand(P0, &[GIANT_GROWTH])
        .library(P0, &[PLAINS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let growth = s.find_in_hand(P0, &GIANT_GROWTH).unwrap();
    let s = activate(
        &s,
        P0,
        volume,
        1,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(growth)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    assert!(s.find_in_graveyard(P0, &GIANT_GROWTH).is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
}

#[test]
fn karn_argent_defender_stops_artifacts_and_creatures_from_triggering_on_entering() {
    let s = Scenario::new()
        .battlefield(P0, &[KARN_ARGENT_DEFENDER, HINTERLAND_SANCTIFIER])
        .hand(P0, &[CAT_COLLECTOR, BLOSSOMING_SANDS])
        .mana(P0, ManaType::White, 3)
        .build();
    let karn = s.find_on_battlefield(P0, &KARN_ARGENT_DEFENDER).unwrap();
    assert_eq!((s.power(karn), s.toughness(karn)), (Some(1), Some(3)));
    let s = resolve_top(&cast(&s, P0, &CAT_COLLECTOR, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &CAT_COLLECTOR).is_some());
    assert!(
        s.stack.is_empty(),
        "neither its own nor another's enters ability triggers"
    );
    // A land entering still triggers.
    let s = play_land(&s, P0, &BLOSSOMING_SANDS);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(resolve_top(&s).player(P0).life, 21);
}

#[test]
fn creatures_entering_trigger_without_karn() {
    let s = Scenario::new()
        .battlefield(P0, &[HINTERLAND_SANCTIFIER])
        .hand(P0, &[CAT_COLLECTOR])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &CAT_COLLECTOR, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 2, "both enters abilities trigger");
}

#[test]
fn traxos_stays_tapped_until_you_cast_an_artifact_or_creature_spell() {
    let mut g = Game::from(
        Scenario::new()
            .active_player(P1)
            .turn(2)
            .step(Step::End)
            .battlefield_tapped(P0, &[TRAXOS_SCOURGE_ETERNAL])
            .hand(P0, &[EYE_OF_JACE, GIANT_GROWTH])
            .library(P0, &[PLAINS; 3])
            .library(P1, &[PLAINS; 3]),
    );
    g.advance_to(3, Step::PrecombatMain);
    let traxos = g.bf(P0, &TRAXOS_SCOURGE_ETERNAL);
    assert!(g.s.object(traxos).unwrap().tapped, "doesn't untap");
    assert!(g.s.has_keyword(traxos, Keyword::Trample));
    assert_eq!(g.s.power(traxos), Some(5));

    // An instant doesn't untap it.
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .add_to(&g.s);
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(traxos)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    // An artifact spell does.
    let s = cast(&s, P0, &EYE_OF_JACE, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert!(!s.object(traxos).unwrap().tapped);
}

#[test]
fn roiling_canopy_counts_five_others_even_if_the_entering_forest_leaves() {
    // Rule 603.4: the intervening "if" is checked again on resolution;
    // "five other Forests" still means other than the one that entered,
    // which has since returned to hand.
    let s = Scenario::new()
        .battlefield(P0, &[ROILING_CANOPY, LLANOWAR_ELVES])
        .battlefield(P0, &[FOREST; 5])
        .hand(P0, &[FOREST, MISCHIEVOUS_PUP])
        .mana(P0, ManaType::White, 3)
        .build();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let before: Vec<ObjectId> = s.find_all_on_battlefield(P0, &FOREST);
    let s = play_and_target(&s, &FOREST, elves);
    assert_eq!(s.stack.len(), 1, "the ability triggers");
    let entered = s
        .find_all_on_battlefield(P0, &FOREST)
        .into_iter()
        .find(|id| !before.contains(id))
        .unwrap();
    // In response, Mischievous Pup returns the new Forest to hand.
    let s = resolve_top(&cast(
        &s,
        P0,
        &MISCHIEVOUS_PUP,
        vec![],
        Payment::from_pool(),
    ));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(entered)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "the Forest left");
    assert_eq!(s.find_all_on_battlefield(P0, &FOREST).len(), 5);
    let s = resolve_top(&s);
    assert_eq!((s.power(elves), s.toughness(elves)), (Some(4), Some(4)));
}
