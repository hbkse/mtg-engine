//! Avatar: The Last Airbender (TLA) red cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Redirect Lightning: "As an additional cost to cast this spell, pay 5
/// life or pay {2}. Change the target of target spell or ability with a
/// single target." Paying the life, P0 sends P1's Lightning Bolt back.
#[test]
fn redirect_lightning_sends_a_bolt_back() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MOUNTAIN])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P0, &[REDIRECT_LIGHTNING])
        .hand(P1, &[LIGHTNING_BOLT])
        .build();
    let mine = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let theirs = s.find_all_on_battlefield(P1, &MOUNTAIN);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::tap(&theirs),
    );
    let bolt = s.stack[0].source_object();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REDIRECT_LIGHTNING,
        vec![Target::Object(bolt)],
        Payment {
            additional: vec![AdditionalCost::PayLife],
            ..Payment::tap(&mine)
        },
    ));
    assert_eq!(s.player(P0).life, 15, "paid 5 life");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 15);
}

/// Fire Sages' firebending 1 (rule 702.189a): attacking adds {R}, kept
/// through the combat's steps and lost as the combat phase ends; its
/// controller firebent (702.189b).
#[test]
fn fire_sages_firebends() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FIRE_SAGES])
        .build();
    let sages = s.find_on_battlefield(P0, &FIRE_SAGES).unwrap();
    let s = attack(&s, P0, &[sages], P1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert!(s.history.this_turn.iter().any(|e| matches!(
        e,
        GameEvent::Bent {
            player: P0,
            bending: Bending::Fire
        }
    )));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(
        s.player(P0).mana_pool.get(ManaType::Red),
        1,
        "kept until end of combat"
    );
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.player(P0).mana_pool.is_empty());
}

/// Sozin's Comet: "Each creature you control gains firebending 5 until end
/// of turn. Foretell {2}{R}": foretold for {2} (a special action, 702.143b),
/// cast on a later turn for {2}{R}, and an attacking creature adds
/// {R}{R}{R}{R}{R}.
#[test]
fn sozins_comet_is_foretold_and_gives_firebending_five() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 3])
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[SOZINS_COMET])
        .library(P0, &[MOUNTAIN; 5])
        .library(P1, &[MOUNTAIN; 5])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let comet = s.find_in_hand(P0, &SOZINS_COMET).unwrap();
    let s = apply(
        &s,
        GameAction::Foretell {
            player: P0,
            card: comet,
            payment: Payment::tap(&mountains[..2]),
        },
        &ApplyFlags::NONE,
    )
    .unwrap();
    let comet = exiled(&s, &SOZINS_COMET);
    assert!(s.object(comet).unwrap().face_down);
    let mut g = Game { s };
    g.advance_to(3, Step::PrecombatMain);
    let s = cast_from(
        &g.s,
        P0,
        comet,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Foretell),
            ..Payment::tap(&mountains)
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &SOZINS_COMET).is_some());
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[bear], P1));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 5);
}

/// Boar-q-pine: a +1/+1 counter for each noncreature spell P0 casts, none
/// for a creature spell.
#[test]
fn boar_q_pine_grows_on_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[BOAR_Q_PINE])
        .hand(P0, &[OPT, BEAR_CUB])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let boar = s.find_on_battlefield(P0, &BOAR_Q_PINE).unwrap();
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    let s = keep_all(&resolve_top(&resolve_top(&s)));
    assert_eq!(s.power(boar), Some(3));
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "no trigger for a creature spell");
}

/// Bumi Bash, first mode: damage equal to the lands P0 controls (four
/// Mountains: Serra Angel dies).
#[test]
fn bumi_bash_deals_damage_per_land() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[BUMI_BASH])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &BUMI_BASH,
        vec![Target::Object(angel)],
        Payment::tap(&mountains),
        Some(0),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Bumi Bash, second mode: destroy a land creature or a nonbasic land,
/// not a basic land.
#[test]
fn bumi_bash_destroys_a_nonbasic_land_or_land_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[FOREST, EVOLVING_WILDS, DRYAD_ARBOR])
        .hand(P0, &[BUMI_BASH])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let bash = s.find_in_hand(P0, &BUMI_BASH).unwrap();
    let try_bash = |target: &OracleId| {
        let target = s.find_on_battlefield(P1, target).unwrap();
        apply(
            &s,
            GameAction::cast(P0, bash)
                .targets(vec![Target::Object(target)])
                .payment(Payment::tap(&mountains))
                .mode(Some(1))
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(try_bash(&FOREST).is_err(), "a basic land");
    let s2 = resolve_top(&try_bash(&EVOLVING_WILDS).unwrap());
    assert!(s2.find_in_graveyard(P1, &EVOLVING_WILDS).is_some());
    let s2 = resolve_top(&try_bash(&DRYAD_ARBOR).unwrap());
    assert!(s2.find_in_graveyard(P1, &DRYAD_ARBOR).is_some());
}

/// The Cave of Two Lovers, chapter I: two 1/1 Allies.
#[test]
fn the_cave_of_two_lovers_makes_two_allies() {
    let s = Scenario::new()
        .hand(P0, &[THE_CAVE_OF_TWO_LOVERS])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_CAVE_OF_TWO_LOVERS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let allies: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Ally Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(allies.len(), 2);
}

/// Chapter II: search for a Mountain or Cave card (not a Forest).
#[test]
fn the_cave_of_two_lovers_finds_a_mountain() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[THE_CAVE_OF_TWO_LOVERS])
        .library(P0, &[FOREST, FOREST, MOUNTAIN])
        .build();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    let candidates: Vec<ObjectId> = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected the search, got {other:?}"),
    };
    assert_eq!(candidates.len(), 1, "the Mountain only");
    let s = choose(&s, P0, candidates);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
}

/// Chapter III: earthbend 3, then the Saga is sacrificed.
#[test]
fn the_cave_of_two_lovers_earthbends_three() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[THE_CAVE_OF_TWO_LOVERS, MOUNTAIN])
        .counters(P0, &THE_CAVE_OF_TWO_LOVERS, CounterKind::lore(), 1)
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = advance_until(&s, |s| s.pending.is_some());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(mountain)]));
    assert_eq!(
        (s.power(mountain), s.toughness(mountain)),
        (Some(3), Some(3))
    );
    assert!(s.find_on_battlefield(P0, &THE_CAVE_OF_TWO_LOVERS).is_none());
}

/// Combustion Man: attacking, it destroys target permanent unless that
/// permanent's controller takes damage equal to his power (4).
#[test]
fn combustion_man_destroys_unless_its_controller_takes_the_damage() {
    let attack_with = |take_damage: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[COMBUSTION_MAN])
            .battlefield(P1, &[SERRA_ANGEL])
            .build();
        let man = s.find_on_battlefield(P0, &COMBUSTION_MAN).unwrap();
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[man], P1);
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
        option(&s, P1, if take_damage { 0 } else { 1 })
    };
    let s = attack_with(true);
    assert_eq!(s.player(P1).life, 16);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    let s = attack_with(false);
    assert_eq!(s.player(P1).life, 20);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Combustion Technique: 2 damage plus the Lessons in P0's graveyard, and
/// the creature is exiled if it would die.
#[test]
fn combustion_technique_counts_lessons_and_exiles() {
    let technique = |lessons: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P1, &[SERRA_ANGEL])
            .graveyard(P0, lessons)
            .hand(P0, &[COMBUSTION_TECHNIQUE])
            .mana(P0, ManaType::Red, 2)
            .build();
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        resolve_top(&cast(
            &s,
            P0,
            &COMBUSTION_TECHNIQUE,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        ))
    };
    let s = technique(&[AIRBENDING_LESSON, OZAIS_CRUELTY]);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_none(), "exiled");
    assert_eq!(exiled(&s, &SERRA_ANGEL), s.exile[0]);
    let s = technique(&[]);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert_eq!(s.object(angel).unwrap().damage, 2);
}

/// The permanents `player` controls with this name (tokens included).
fn red_permanents_named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn resolve_stack(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

/// Crescent Island Temple: entering, a Monk for each Shrine P0 controls
/// (itself and Northern Air Temple: two); another Shrine entering later
/// makes one more.
#[test]
fn crescent_island_temple_makes_monks_per_shrine() {
    let s = Scenario::new()
        .battlefield(P0, &[NORTHERN_AIR_TEMPLE])
        .hand(P0, &[CRESCENT_ISLAND_TEMPLE])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &CRESCENT_ISLAND_TEMPLE,
        vec![],
        Payment::from_pool(),
    ));
    let monks = red_permanents_named(&s, P0, "Monk Token");
    assert_eq!(monks.len(), 2);
    assert_eq!(s.power(monks[0]), Some(1));
    assert_eq!(
        s.player(P1).life,
        19,
        "Northern Air Temple saw a Shrine enter"
    );

    let s = Scenario::new()
        .battlefield(P0, &[CRESCENT_ISLAND_TEMPLE])
        .hand(P0, &[NORTHERN_AIR_TEMPLE])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &NORTHERN_AIR_TEMPLE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(red_permanents_named(&s, P0, "Monk Token").len(), 1);
}

/// Cunning Maneuver: +3/+1 and a Clue.
#[test]
fn cunning_maneuver_pumps_and_makes_a_clue() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[CUNNING_MANEUVER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CUNNING_MANEUVER,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(5), Some(3)));
    assert_eq!(red_permanents_named(&s, P0, "Clue Token").len(), 1);
}

/// Deserter's Disciple: another creature P0 controls with power 2 or less
/// can't be blocked this turn; not a bigger one, not itself, not an
/// opponent's.
#[test]
fn deserters_disciple_makes_a_small_ally_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[DESERTERS_DISCIPLE, BEAR_CUB, SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let disciple = s.find_on_battlefield(P0, &DESERTERS_DISCIPLE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, disciple, "can't be blocked");
    for wrong in [angel, disciple, theirs] {
        assert!(
            activate(
                &s,
                P0,
                disciple,
                i,
                vec![Target::Object(wrong)],
                Payment::default()
            )
            .is_err()
        );
    }
    let s = resolve_top(
        &activate(
            &s,
            P0,
            disciple,
            i,
            vec![Target::Object(bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.cant_be_blocked(bear));
    assert!(s.object(disciple).unwrap().tapped);
}

/// Fated Firepower with X = 2: two fire counters; a Lightning Bolt to the
/// opponent deals 5, to P0's own creature only 3.
#[test]
fn fated_firepower_adds_its_fire_counters_to_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .hand(P0, &[FATED_FIREPOWER, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &FATED_FIREPOWER,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let firepower = s.find_on_battlefield(P0, &FATED_FIREPOWER).unwrap();
    assert_eq!(
        s.object(firepower)
            .unwrap()
            .counter(&CounterKind::Named("fire".into())),
        2
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 15);
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(angel).unwrap().damage, 3);
}

/// Fire Nation Attacks: two 2/2 Soldiers with firebending 1, and again
/// with flashback from the graveyard.
#[test]
fn fire_nation_attacks_makes_soldiers_and_flashes_back() {
    let s = Scenario::new()
        .hand(P0, &[FIRE_NATION_ATTACKS])
        .mana(P0, ManaType::Red, 14)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FIRE_NATION_ATTACKS,
        vec![],
        Payment::from_pool(),
    ));
    let soldiers = red_permanents_named(&s, P0, "Soldier Token");
    assert_eq!(soldiers.len(), 2);
    assert_eq!(
        (s.power(soldiers[0]), s.toughness(soldiers[0])),
        (Some(2), Some(2))
    );
    let card = s.find_in_graveyard(P0, &FIRE_NATION_ATTACKS).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Flashback),
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(red_permanents_named(&s, P0, "Soldier Token").len(), 4);
    assert_eq!(exiled(&s, &FIRE_NATION_ATTACKS), s.exile[0]);
}

/// Fire Nation Cadets attacking: no firebending without a Lesson in the
/// graveyard; {R}{R} with one. Its {2} pump gives +1/+0.
#[test]
fn fire_nation_cadets_firebend_with_a_lesson() {
    let attack_with = |graveyard: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[FIRE_NATION_CADETS])
            .graveyard(P0, graveyard)
            .build();
        let cadets = s.find_on_battlefield(P0, &FIRE_NATION_CADETS).unwrap();
        let s = attack(&s, P0, &[cadets], P1);
        if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        }
    };
    let s = attack_with(&[]);
    assert!(s.player(P0).mana_pool.is_empty());
    let s = attack_with(&[AIRBENDING_LESSON]);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);

    let s = Scenario::new()
        .battlefield(P0, &[FIRE_NATION_CADETS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let cadets = s.find_on_battlefield(P0, &FIRE_NATION_CADETS).unwrap();
    let i = ability_index(&s, cadets, "+1/+0");
    let s = resolve_top(&activate(&s, P0, cadets, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(cadets), s.toughness(cadets)), (Some(2), Some(2)));
}

/// Fire Nation Raider: raid — a Clue only if P0 attacked this turn.
#[test]
fn fire_nation_raider_makes_a_clue_after_an_attack() {
    let raid = |attacked: bool| {
        let s = Scenario::new()
            .step(Step::PostcombatMain)
            .attacked_this_turn(attacked)
            .hand(P0, &[FIRE_NATION_RAIDER])
            .mana(P0, ManaType::Red, 4)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &FIRE_NATION_RAIDER,
            vec![],
            Payment::from_pool(),
        ));
        resolve_stack(&s)
    };
    assert_eq!(red_permanents_named(&raid(true), P0, "Clue Token").len(), 1);
    assert!(red_permanents_named(&raid(false), P0, "Clue Token").is_empty());
}

/// Firebender Ascension: entering, a 2/2 Soldier. A creature's attack
/// trigger (Fire Sages' firebending) adds a quest counter; at four, P0
/// may copy the trigger ({R} twice).
#[test]
fn firebender_ascension_copies_attack_triggers_at_four_quests() {
    let s = Scenario::new()
        .hand(P0, &[FIREBENDER_ASCENSION])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &FIREBENDER_ASCENSION,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(red_permanents_named(&s, P0, "Soldier Token").len(), 1);

    let attack_with = |quests: u32| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[FIREBENDER_ASCENSION, FIRE_SAGES])
            .counters(
                P0,
                &FIREBENDER_ASCENSION,
                CounterKind::Named("quest".into()),
                quests,
            )
            .build();
        let sages = s.find_on_battlefield(P0, &FIRE_SAGES).unwrap();
        let s = attack(&s, P0, &[sages], P1);
        assert_eq!(s.stack.len(), 2, "firebending and the Ascension");
        resolve_top(&s)
    };
    let s = attack_with(1);
    assert!(s.pending.is_none(), "two quest counters: no copy");
    let ascension = s.find_on_battlefield(P0, &FIREBENDER_ASCENSION).unwrap();
    assert_eq!(
        s.object(ascension)
            .unwrap()
            .counter(&CounterKind::Named("quest".into())),
        2
    );
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);

    let s = attack_with(3);
    let s = resolve_stack(&option(&s, P0, 1));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2, "copied");
}

/// Firebending Lesson: 2 damage, or 5 kicked.
#[test]
fn firebending_lesson_deals_more_when_kicked() {
    let lesson = |kick: bool| {
        let s = Scenario::new()
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[FIREBENDING_LESSON])
            .mana(P0, ManaType::Red, 5)
            .build();
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let payment = if kick {
            Payment {
                additional: vec![AdditionalCost::Kicker { times: 1 }],
                ..Payment::from_pool()
            }
        } else {
            Payment::from_pool()
        };
        let s = resolve_top(&cast(
            &s,
            P0,
            &FIREBENDING_LESSON,
            vec![Target::Object(angel)],
            payment,
        ));
        (s, angel)
    };
    let (s, angel) = lesson(false);
    assert_eq!(s.object(angel).unwrap().damage, 2);
    let (s, _) = lesson(true);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Firebending Student: firebending X with X its power, prowess included
/// (a spell cast first makes it 2).
#[test]
fn firebending_student_firebends_its_power() {
    let s = Scenario::new()
        .battlefield(P0, &[FIREBENDING_STUDENT])
        .hand(P0, &[OPT])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let student = s.find_on_battlefield(P0, &FIREBENDING_STUDENT).unwrap();
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    let s = keep_all(&resolve_top(&resolve_top(&s)));
    assert_eq!(s.power(student), Some(2));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[student], P1));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
}

/// How to Start a Riot: menace for one creature, +2/+0 for the creatures
/// the target player controls (not the other player's).
#[test]
fn how_to_start_a_riot_pumps_a_players_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[HOW_TO_START_A_RIOT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HOW_TO_START_A_RIOT,
        vec![Target::Object(bear), Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bear, Keyword::Menace));
    assert!(!s.has_keyword(angel, Keyword::Menace));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(2)));
    assert_eq!(s.power(angel), Some(6));
    assert_eq!(s.power(theirs), Some(2));
}

/// Iroh's Demonstration: 1 damage to each of the opponents' creatures, or
/// 4 to one creature.
#[test]
fn irohs_demonstration_has_two_modes() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .hand(P0, &[IROHS_DEMONSTRATION])
        .mana(P0, ManaType::Red, 2)
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s1 = resolve_top(&cast_mode(
        &s,
        P0,
        &IROHS_DEMONSTRATION,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(s1.object(theirs).unwrap().damage, 1);
    assert_eq!(s1.object(angel).unwrap().damage, 1);
    assert_eq!(s1.object(mine).unwrap().damage, 0);
    let s2 = resolve_top(&cast_mode(
        &s,
        P0,
        &IROHS_DEMONSTRATION,
        vec![Target::Object(angel)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s2.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Jeong Jeong: exhaust {3} puts a +1/+1 counter on him, and the next
/// Lesson spell P0 casts this turn is copied; only once.
#[test]
fn jeong_jeong_copies_the_next_lesson() {
    let s = Scenario::new()
        .battlefield(P0, &[JEONG_JEONG_THE_DESERTER])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[FIREBENDING_LESSON])
        .mana(P0, ManaType::Red, 7)
        .build();
    let jeong = s
        .find_on_battlefield(P0, &JEONG_JEONG_THE_DESERTER)
        .unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, jeong, "Exhaust");
    let s = resolve_top(&activate(&s, P0, jeong, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(jeong), s.toughness(jeong)), (Some(3), Some(4)));
    assert!(activate(&s, P0, jeong, i, vec![], Payment::from_pool()).is_err());
    let s = cast(
        &s,
        P0,
        &FIREBENDING_LESSON,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the Lesson and the copy trigger");
    let s = resolve_top(&s);
    // The copy: keep its target if asked.
    let s = match s.pending {
        Some(_) => choose_targets(&s, P0, vec![Target::Object(angel)]),
        None => s,
    };
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some(), "2 + 2");
}

/// Jet's Brainwashing: unkicked, the creature can't block and P0 gets a
/// Clue; kicked, P0 also gains control of it, untapped and with haste.
#[test]
fn jets_brainwashing_steals_when_kicked() {
    let brainwash = |kick: bool| {
        let s = Scenario::new()
            .battlefield_tapped(P1, &[SERRA_ANGEL])
            .hand(P0, &[JETS_BRAINWASHING])
            .mana(P0, ManaType::Red, 4)
            .build();
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let payment = if kick {
            Payment {
                additional: vec![AdditionalCost::Kicker { times: 1 }],
                ..Payment::from_pool()
            }
        } else {
            Payment::from_pool()
        };
        let s = resolve_top(&cast(
            &s,
            P0,
            &JETS_BRAINWASHING,
            vec![Target::Object(angel)],
            payment,
        ));
        (s, angel)
    };
    let (s, angel) = brainwash(false);
    assert!(s.cant_block(angel));
    assert_eq!(s.object(angel).unwrap().controller, P1);
    assert!(s.object(angel).unwrap().tapped);
    assert_eq!(red_permanents_named(&s, P0, "Clue Token").len(), 1);
    let (s, angel) = brainwash(true);
    assert_eq!(s.object(angel).unwrap().controller, P0);
    assert!(!s.object(angel).unwrap().tapped);
    assert!(s.has_keyword(angel, Keyword::Haste));
    assert_eq!(red_permanents_named(&s, P0, "Clue Token").len(), 1);
}

/// The Last Agni Kai: Serra Angel (4 power) fights a 2/2: 2 excess damage
/// adds {R}{R}, which P0 keeps as the step ends; no excess, no mana.
#[test]
fn the_last_agni_kai_adds_excess_damage_as_red_mana() {
    let fight = |mine: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&mine))
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[THE_LAST_AGNI_KAI])
            .mana(P0, ManaType::Red, 2)
            .build();
        let mine = s.find_on_battlefield(P0, &mine).unwrap();
        let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        resolve_top(&cast(
            &s,
            P0,
            &THE_LAST_AGNI_KAI,
            vec![Target::Object(mine), Target::Object(theirs)],
            Payment::from_pool(),
        ))
    };
    let s = fight(SERRA_ANGEL);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2, "kept");
    let s = fight(BEAR_CUB);
    assert!(s.player(P0).mana_pool.is_empty());
}

/// The Legend of Roku, chapter I: the top three cards are exiled and P0
/// may play them (a Mountain, played from exile).
#[test]
fn the_legend_of_roku_exiles_three_to_play() {
    let s = Scenario::new()
        .hand(P0, &[THE_LEGEND_OF_ROKU_AVATAR_ROKU])
        .library(P0, &[MOUNTAIN, OPT, ISLAND, FOREST])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_LEGEND_OF_ROKU_AVATAR_ROKU,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.exile.len(), 3);
    assert_eq!(s.player(P0).library.len(), 1);
    let mountain = exiled(&s, &MOUNTAIN);
    let s = apply(
        &s,
        GameAction::play_land(P0, mountain).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

/// Chapter II adds one mana of the color P0 chooses.
#[test]
fn the_legend_of_roku_adds_a_mana_of_any_color() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[THE_LEGEND_OF_ROKU_AVATAR_ROKU])
        .library(P0, &[MOUNTAIN, MOUNTAIN])
        .build();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    let options = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::HybridMana { options, .. },
            ..
        }) => options.clone(),
        other => panic!("expected the color choice, got {other:?}"),
    };
    let red = options.iter().position(|m| *m == ManaType::Red).unwrap();
    let s = option(&s, P0, red);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
}

/// Chapter III: the Saga returns transformed as Avatar Roku, a 4/4 with
/// firebending 4.
#[test]
fn the_legend_of_roku_becomes_avatar_roku() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[THE_LEGEND_OF_ROKU_AVATAR_ROKU])
        .counters(P0, &THE_LEGEND_OF_ROKU_AVATAR_ROKU, CounterKind::lore(), 1)
        .library(P0, &[MOUNTAIN, MOUNTAIN])
        .build();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    let roku = s
        .find_on_battlefield(P0, &THE_LEGEND_OF_ROKU_AVATAR_ROKU)
        .unwrap();
    assert_eq!(face_name(&s, roku), "Avatar Roku");
    assert_eq!((s.power(roku), s.toughness(roku)), (Some(4), Some(4)));
}

/// Avatar Roku: attacking adds {R}{R}{R}{R}; {8} makes a 4/4 flying Dragon.
#[test]
fn avatar_roku_firebends_and_makes_dragons() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[THE_LEGEND_OF_ROKU_AVATAR_ROKU])
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let roku = s
        .find_on_battlefield(P0, &THE_LEGEND_OF_ROKU_AVATAR_ROKU)
        .unwrap();
    let i = ability_index(&s, roku, "{8}");
    let s = resolve_top(&activate(&s, P0, roku, i, vec![], Payment::from_pool()).unwrap());
    let dragons = red_permanents_named(&s, P0, "Dragon Token");
    assert_eq!(dragons.len(), 1);
    assert_eq!(
        (s.power(dragons[0]), s.toughness(dragons[0])),
        (Some(4), Some(4))
    );
    assert!(s.has_keyword(dragons[0], Keyword::Flying));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[roku], P1));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 4);
}

/// Mai, Jaded Edge: exhaust {3} gives her a double strike counter, once.
#[test]
fn mai_jaded_edge_gets_double_strike_once() {
    let s = Scenario::new()
        .battlefield(P0, &[MAI_JADED_EDGE])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let mai = s.find_on_battlefield(P0, &MAI_JADED_EDGE).unwrap();
    assert!(!s.has_keyword(mai, Keyword::DoubleStrike));
    let i = ability_index(&s, mai, "Exhaust");
    let s = resolve_top(&activate(&s, P0, mai, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(mai, Keyword::DoubleStrike));
    assert!(activate(&s, P0, mai, i, vec![], Payment::from_pool()).is_err());
}

/// Mongoose Lizard: entering, 1 damage to any target; mountaincycling {2}
/// finds a Mountain.
#[test]
fn mongoose_lizard_pings_and_mountaincycles() {
    let s = Scenario::new()
        .hand(P0, &[MONGOOSE_LIZARD])
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MONGOOSE_LIZARD,
        vec![],
        Payment::from_pool(),
    ));
    let lizard = s.find_on_battlefield(P0, &MONGOOSE_LIZARD).unwrap();
    assert!(s.has_keyword(lizard, Keyword::Menace));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 19);

    let s = Scenario::new()
        .hand(P0, &[MONGOOSE_LIZARD])
        .library(P0, &[FOREST, MOUNTAIN])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let lizard = s.find_in_hand(P0, &MONGOOSE_LIZARD).unwrap();
    let i = s
        .abilities_of(lizard)
        .iter()
        .position(|a| matches!(a, Ability::Cycling { .. }))
        .unwrap();
    let s = resolve_top(&activate(&s, P0, lizard, i, vec![], Payment::from_pool()).unwrap());
    let mountain = s.player(P0).library[1];
    let s = choose(&s, P0, vec![mountain]);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
}

/// Price of Freedom: destroys an opponent's land (not P0's own); that
/// player may fetch a basic land tapped; P0 draws.
#[test]
fn price_of_freedom_destroys_and_compensates() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN])
        .battlefield(P1, &[EVOLVING_WILDS])
        .hand(P0, &[PRICE_OF_FREEDOM])
        .library(P0, &[ISLAND])
        .library(P1, &[FOREST, PLAINS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let mine = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let wilds = s.find_on_battlefield(P1, &EVOLVING_WILDS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &PRICE_OF_FREEDOM,
            vec![Target::Object(mine)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &PRICE_OF_FREEDOM,
        vec![Target::Object(wilds)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &EVOLVING_WILDS).is_some());
    // "May search": its controller chooses to.
    let s = option(&s, P1, 1);
    let forest = s.player(P1).library[0];
    let s = choose(&s, P1, vec![forest]);
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(s.object(forest).unwrap().tapped);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Ran and Shaw, cast with three Dragon and/or Lesson cards in P0's
/// graveyard: a nonlegendary token copy (both stay); with two, none.
#[test]
fn ran_and_shaw_copy_themselves_with_three_dragons_or_lessons() {
    let enter_with = |graveyard: &[OracleId]| {
        let s = Scenario::new()
            .graveyard(P0, graveyard)
            .hand(P0, &[RAN_AND_SHAW])
            .mana(P0, ManaType::Red, 5)
            .build();
        let s = resolve_top(&cast(&s, P0, &RAN_AND_SHAW, vec![], Payment::from_pool()));
        resolve_stack(&s)
    };
    let s = enter_with(&[AIRBENDING_LESSON, OZAIS_CRUELTY, SHIVAN_DRAGON]);
    let both = red_permanents_named(&s, P0, "Ran and Shaw");
    assert_eq!(both.len(), 2, "the token isn't legendary");
    assert!(both.iter().any(|id| s.object(*id).unwrap().card.is_token));
    let s = enter_with(&[AIRBENDING_LESSON, SHIVAN_DRAGON, BEAR_CUB]);
    assert_eq!(red_permanents_named(&s, P0, "Ran and Shaw").len(), 1);
}

/// Ran and Shaw's {3}{R}: Dragons P0 controls get +2/+0, others don't.
#[test]
fn ran_and_shaw_pump_dragons() {
    let s = Scenario::new()
        .battlefield(P0, &[RAN_AND_SHAW, RAPACIOUS_DRAGON, BEAR_CUB])
        .battlefield(P1, &[SHIVAN_DRAGON])
        .mana(P0, ManaType::Red, 4)
        .build();
    let ran = s.find_on_battlefield(P0, &RAN_AND_SHAW).unwrap();
    let dragon = s.find_on_battlefield(P0, &RAPACIOUS_DRAGON).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &SHIVAN_DRAGON).unwrap();
    let i = ability_index(&s, ran, "Dragons you control");
    let s = resolve_top(&activate(&s, P0, ran, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(ran), s.toughness(ran)), (Some(6), Some(4)));
    assert_eq!(s.power(dragon), Some(5));
    assert_eq!(s.power(bear), Some(2));
    assert_eq!(s.power(theirs), Some(5));
}

/// Rough Rhino Cavalry: exhaust {8} gives two +1/+1 counters and trample
/// until end of turn, once.
#[test]
fn rough_rhino_cavalry_grows_once() {
    let s = Scenario::new()
        .battlefield(P0, &[ROUGH_RHINO_CAVALRY])
        .mana(P0, ManaType::Colorless, 16)
        .build();
    let rhino = s.find_on_battlefield(P0, &ROUGH_RHINO_CAVALRY).unwrap();
    let i = ability_index(&s, rhino, "Exhaust");
    let s = resolve_top(&activate(&s, P0, rhino, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(rhino), s.toughness(rhino)), (Some(7), Some(7)));
    assert!(s.has_keyword(rhino, Keyword::Trample));
    assert!(activate(&s, P0, rhino, i, vec![], Payment::from_pool()).is_err());
}

/// Solstice Revelations: exiles down to a nonland card (Lightning Bolt,
/// past a Forest). With two Mountains (1 < 2) P0 may cast it free; with
/// one, or declining, it goes to P0's hand. The Forest stays exiled.
#[test]
fn solstice_revelations_casts_or_keeps_the_card() {
    let reveal = |mountains: usize| {
        let s = Scenario::new()
            .battlefield(P0, &vec![MOUNTAIN; mountains])
            .hand(P0, &[SOLSTICE_REVELATIONS])
            .library(P0, &[FOREST, LIGHTNING_BOLT, ISLAND])
            .mana(P0, ManaType::Red, 3)
            .build();
        resolve_top(&cast(
            &s,
            P0,
            &SOLSTICE_REVELATIONS,
            vec![],
            Payment::from_pool(),
        ))
    };
    let s = reveal(2);
    exiled(&s, &FOREST);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = resolve_top(&cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap());
    assert!(s.pending.is_none());
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_none());
    assert_eq!(s.player(P0).library.len(), 1);

    let s = option(&reveal(2), P0, 0);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some(), "declined");
    exiled(&s, &FOREST);

    let s = reveal(1);
    assert!(s.pending.is_none(), "mana value 1 isn't less than 1");
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
}

/// Tiger-Dillo can't attack or block unless P0 controls another creature
/// with power 4 or greater.
#[test]
fn tiger_dillo_needs_a_big_friend() {
    let dillo_in = |others: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[TIGER_DILLO])
            .battlefield(P0, others)
            .build();
        let dillo = s.find_on_battlefield(P0, &TIGER_DILLO).unwrap();
        (s, dillo)
    };
    let (s, dillo) = dillo_in(&[BEAR_CUB]);
    assert!(s.cant_block(dillo));
    let attack_alone = GameAction::declare_attackers(
        P0,
        vec![AttackDeclaration {
            attacker: dillo,
            target: AttackTarget::Player(P1),
        }],
    )
    .build();
    assert!(apply(&s, attack_alone, &ApplyFlags::NONE).is_err());
    let (s, dillo) = dillo_in(&[SERRA_ANGEL]);
    assert!(!s.cant_block(dillo));
    let s = attack(&s, P0, &[dillo], P1);
    assert!(s.object(dillo).unwrap().attacking.is_some());
    // An opponent's big creature doesn't count.
    let s = Scenario::new()
        .battlefield(P0, &[TIGER_DILLO])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let dillo = s.find_on_battlefield(P0, &TIGER_DILLO).unwrap();
    assert!(s.cant_block(dillo), "only a creature you control counts");
}

/// Treetop Freedom Fighters: haste, and entering makes a 1/1 Ally.
#[test]
fn treetop_freedom_fighters_bring_an_ally() {
    let s = Scenario::new()
        .hand(P0, &[TREETOP_FREEDOM_FIGHTERS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &TREETOP_FREEDOM_FIGHTERS,
        vec![],
        Payment::from_pool(),
    )));
    let fighters = s
        .find_on_battlefield(P0, &TREETOP_FREEDOM_FIGHTERS)
        .unwrap();
    assert!(s.has_keyword(fighters, Keyword::Haste));
    let ally = s
        .permanents()
        .find(|o| o.card.name == "Ally Token")
        .unwrap()
        .id;
    assert_eq!((s.power(ally), s.toughness(ally)), (Some(1), Some(1)));
}

/// Twin Blades: flashed in on the opponent's turn, it attaches to the
/// targeted creature, which gets +1/+1 and double strike this turn only.
#[test]
fn twin_blades_attaches_and_grants_double_strike() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[TWIN_BLADES])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(&s, P0, &TWIN_BLADES, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    let blades = s.find_on_battlefield(P0, &TWIN_BLADES).unwrap();
    assert_eq!(s.object(blades).unwrap().attached_to, Some(bear));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert!(s.has_keyword(bear, Keyword::DoubleStrike));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(
        !s.has_keyword(bear, Keyword::DoubleStrike),
        "until end of turn"
    );
    assert_eq!(s.power(bear), Some(3), "still equipped");
}

/// Ty Lee: attacking, paying {1} makes the reflexive trigger's target
/// unable to block; declining, nothing triggers.
#[test]
fn ty_lee_pays_to_stop_a_blocker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TY_LEE_ARTFUL_ACROBAT, MOUNTAIN])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let ty_lee = s.find_on_battlefield(P0, &TY_LEE_ARTFUL_ACROBAT).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&attack(&s, P0, &[ty_lee], P1));
    let declined = pay(&s, P0, None);
    assert!(declined.stack.is_empty());
    assert!(!declined.cant_block(bear));
    let s = pay(&s, P0, Some(Payment::tap(&[mountain])));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.cant_block(bear));
}

/// War Balloon: {1} puts a fire counter on it; with three it's an
/// artifact creature (still an artifact), with two it isn't.
#[test]
fn war_balloon_becomes_a_creature_with_three_fire_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[WAR_BALLOON])
        .mana(P0, ManaType::Red, 3)
        .build();
    let balloon = s.find_on_battlefield(P0, &WAR_BALLOON).unwrap();
    let index = ability_index(&s, balloon, "fire counter");
    let fire = |s: &GameState| {
        resolve_top(&activate(s, P0, balloon, index, vec![], Payment::from_pool()).unwrap())
    };
    let s = fire(&fire(&s));
    assert_eq!(
        s.object(balloon)
            .unwrap()
            .counter(&CounterKind::Named("fire".into())),
        2
    );
    assert!(!s.is_creature(balloon));
    let s = fire(&s);
    assert!(s.is_creature(balloon));
    let c = s.characteristics(balloon).unwrap();
    assert!(c.types.contains(&CardType::Artifact));
    assert_eq!((s.power(balloon), s.toughness(balloon)), (Some(4), Some(3)));
    assert!(s.has_keyword(balloon, Keyword::Flying));
}

/// Wartime Protestors: another Ally entering gets a +1/+1 counter and
/// haste; a non-Ally doesn't trigger it.
#[test]
fn wartime_protestors_rally_entering_allies() {
    let s = Scenario::new()
        .battlefield(P0, &[WARTIME_PROTESTORS])
        .hand(P0, &[EARTHEN_ALLY, BEAR_CUB])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &EARTHEN_ALLY, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1, "the Protestors' trigger");
    let s = resolve_top(&s);
    let ally = s.find_on_battlefield(P0, &EARTHEN_ALLY).unwrap();
    assert_eq!(
        s.object(ally)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert!(s.has_keyword(ally, Keyword::Haste));
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty(), "a Bear isn't an Ally");
}

/// Yuyan Archers: entering, discarding a card draws one; declining keeps
/// the hand as it was.
#[test]
fn yuyan_archers_may_rummage() {
    let s = Scenario::new()
        .hand(P0, &[YUYAN_ARCHERS, MOUNTAIN])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &YUYAN_ARCHERS,
        vec![],
        Payment::from_pool(),
    )));
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_in_hand(P0, &MOUNTAIN).is_some());
    assert!(declined.find_in_hand(P0, &FOREST).is_none());
    let mountain = s.find_in_hand(P0, &MOUNTAIN).unwrap();
    let s = choose(&s, P0, vec![mountain]);
    assert!(s.find_in_graveyard(P0, &MOUNTAIN).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Zhao, the Moon Slayer: nonbasic lands enter tapped (a basic doesn't);
/// with a conqueror counter ({7}), nonbasic lands are Mountains that lose
/// their other abilities.
#[test]
fn zhao_taxes_and_conquers_nonbasic_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[ZHAO_THE_MOON_SLAYER])
        .battlefield(P1, &[EVOLVING_WILDS])
        .hand(P0, &[EVOLVING_WILDS, MOUNTAIN])
        .build();
    let played = play_land(&s, P0, &EVOLVING_WILDS);
    let wilds = played.find_on_battlefield(P0, &EVOLVING_WILDS).unwrap();
    assert!(played.object(wilds).unwrap().tapped);
    let played = play_land(&s, P0, &MOUNTAIN);
    let mountain = played.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    assert!(!played.object(mountain).unwrap().tapped);

    let theirs = s.find_on_battlefield(P1, &EVOLVING_WILDS).unwrap();
    assert!(
        !s.characteristics(theirs)
            .unwrap()
            .subtypes
            .contains(&"Mountain".to_string())
    );
    let s = Scenario::new()
        .battlefield(P0, &[ZHAO_THE_MOON_SLAYER])
        .battlefield(P1, &[EVOLVING_WILDS])
        .mana(P0, ManaType::Red, 7)
        .build();
    let zhao = s.find_on_battlefield(P0, &ZHAO_THE_MOON_SLAYER).unwrap();
    let theirs = s.find_on_battlefield(P1, &EVOLVING_WILDS).unwrap();
    let index = ability_index(&s, zhao, "conqueror");
    let s = resolve_top(&activate(&s, P0, zhao, index, vec![], Payment::from_pool()).unwrap());
    let wilds = s.characteristics(theirs).unwrap();
    assert_eq!(wilds.subtypes, vec!["Mountain".to_string()]);
    let abilities = s.abilities_of(theirs);
    assert_eq!(abilities.len(), 1, "only the Mountain's mana ability");
}

/// Zuko, Exiled Prince: {3} exiles the top card, which P0 may play this
/// turn; attacking adds {R}{R}{R} (firebending 3).
#[test]
fn zuko_exiled_prince_plays_from_the_top_and_firebends() {
    let s = Scenario::new()
        .battlefield(P0, &[ZUKO_EXILED_PRINCE])
        .library(P0, &[MOUNTAIN, FOREST])
        .mana(P0, ManaType::Red, 3)
        .build();
    let zuko = s.find_on_battlefield(P0, &ZUKO_EXILED_PRINCE).unwrap();
    let index = ability_index(&s, zuko, "Exile the top card");
    let s = resolve_top(&activate(&s, P0, zuko, index, vec![], Payment::from_pool()).unwrap());
    let mountain = exiled(&s, &MOUNTAIN);
    let s = apply(
        &s,
        GameAction::play_land(P0, mountain).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ZUKO_EXILED_PRINCE])
        .build();
    let zuko = s.find_on_battlefield(P0, &ZUKO_EXILED_PRINCE).unwrap();
    let s = resolve_top(&attack(&s, P0, &[zuko], P1));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 3);
}
