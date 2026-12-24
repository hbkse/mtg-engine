//! Behaviour tests for the multicolored Final Fantasy (FIN) cards, each
//! checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

// ----- Sin, Spira's Punishment --------------------------------------------------

/// Casts Sin with `graveyard` in P0's graveyard and resolves it and its
/// enters trigger.
fn sin_enters(graveyard: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[SIN_SPIRAS_PUNISHMENT])
        .graveyard(P0, graveyard)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SIN_SPIRAS_PUNISHMENT,
        vec![],
        Payment::from_pool(),
    ));
    resolve_top(&s)
}

fn tokens(s: &GameState) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == P0 && o.card.is_token)
        .map(|o| o.id)
        .collect()
}

/// "Whenever Sin enters or attacks, exile a permanent card from your
/// graveyard at random, then create a tapped token that's a copy of that
/// card. If the exiled card is a land card, repeat this process." A land
/// exiled repeats it (the exiled card, not the token, is checked), until
/// no permanent card is left; a nonland card ends it.
#[test]
fn sin_copies_graveyard_permanents_repeating_for_lands() {
    let s = sin_enters(&[FOREST, FOREST, LIGHTNING_BOLT]);
    let made = tokens(&s);
    assert_eq!(made.len(), 2, "one Forest, then the other");
    for t in &made {
        assert!(s.object(*t).unwrap().tapped);
        assert_eq!(s.object(*t).unwrap().card.name, "Forest");
    }
    assert_eq!(s.exile.len(), 2);
    assert!(
        s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some(),
        "not a permanent card"
    );

    let s = sin_enters(&[BEAR_CUB, GRIZZLY_BEARS]);
    let made = tokens(&s);
    assert_eq!(made.len(), 1, "a creature card ends it");
    assert!(s.object(made[0]).unwrap().tapped);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Crews the Caravan with `crew` in the precombat main phase and declares
/// it as the attacker.
fn crew_caravan_and_attack(s: &GameState, crew: ObjectId) -> (GameState, ObjectId) {
    let caravan = s.find_on_battlefield(P0, &CULTIVATORS_CARAVAN).unwrap();
    let i = ability_index(s, caravan, "Crew");
    let s = resolve_top(
        &activate(
            s,
            P0,
            caravan,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![crew])],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    (attack(&s, P0, &[caravan], P1), caravan)
}

/// "Reach. Vehicles you control get +1/+1 and have reach and vigilance.
/// Whenever a Vehicle crewed by Balthier and Fran this turn attacks, if
/// it's the first combat phase of the turn, you may pay {1}{R}{G}. If you
/// do, after this phase, there is an additional combat phase."
#[test]
fn balthier_and_fran_crew_a_vehicle_for_a_second_combat() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                BALTHIER_AND_FRAN,
                CULTIVATORS_CARAVAN,
                MOUNTAIN,
                FOREST,
                SWAMP,
            ],
        )
        .build();
    let bf = s.find_on_battlefield(P0, &BALTHIER_AND_FRAN).unwrap();
    assert!(s.has_keyword(bf, Keyword::Reach));
    let lands = [
        s.find_on_battlefield(P0, &MOUNTAIN).unwrap(),
        s.find_on_battlefield(P0, &FOREST).unwrap(),
        s.find_on_battlefield(P0, &SWAMP).unwrap(),
    ];
    let (s, caravan) = crew_caravan_and_attack(&s, bf);
    assert_eq!((s.power(caravan), s.toughness(caravan)), (Some(6), Some(6)));
    assert!(s.has_keyword(caravan, Keyword::Reach));
    assert!(!s.object(caravan).unwrap().tapped, "vigilance");
    let s = resolve_top(&s);
    let declined = pay(&s, P0, None);
    let declined = advance_until(&declined, |s| {
        s.turn.number > 1 || matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert_eq!(declined.turn.number, 2, "no second combat");
    let s = pay(&s, P0, Some(Payment::tap(&lands)));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert_eq!(s.turn.number, 1, "a second combat this turn");
    assert_eq!(s.player(P1).life, 14);
    // Attacking again isn't in the first combat phase.
    let s = attack(&s, P0, &[caravan], P1);
    assert!(s.stack.is_empty());
}

/// A Vehicle crewed by another creature doesn't trigger it.
#[test]
fn balthier_and_fran_ignore_a_vehicle_crewed_by_another() {
    let s = Scenario::new()
        .battlefield(P0, &[BALTHIER_AND_FRAN, CULTIVATORS_CARAVAN, HILL_GIANT])
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let (s, _) = crew_caravan_and_attack(&s, giant);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// +1/+1 counters on a permanent (FIN multicolor tests).
fn fin_multi_plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Passes until the declare attackers decision (FIN multicolor tests).
fn fin_multi_to_attackers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

/// Absolute Virtue: protection from each opponent (they can't target you)
/// and its own spell can't be countered.
#[test]
fn absolute_virtue_protects_its_controller_from_opponents() {
    let s = Scenario::new()
        .battlefield(P0, &[ABSOLUTE_VIRTUE])
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err(),
        "an opponent can't target the player"
    );
    let v = s.find_on_battlefield(P0, &ABSOLUTE_VIRTUE).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(v)],
            Payment::from_pool()
        )
        .is_ok(),
        "the creature itself can still be targeted"
    );
    let s = Scenario::new()
        .battlefield(P0, &[ABSOLUTE_VIRTUE])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_ok(),
        "its controller can target themselves"
    );
}

#[test]
fn absolute_virtue_cant_be_countered() {
    let s = Scenario::new()
        .hand(P0, &[ABSOLUTE_VIRTUE])
        .hand(P1, &[COUNTERSPELL])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 6)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &ABSOLUTE_VIRTUE, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_on_battlefield(P0, &ABSOLUTE_VIRTUE).is_some());
}

/// Black Waltz No. 3: a noncreature spell deals 2 to each opponent; a
/// creature spell doesn't.
#[test]
fn black_waltz_no_3_pings_on_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[BLACK_WALTZ_NO_3])
        .hand(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let with = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let with = resolve_top(&with);
    assert_eq!(with.player(P1).life, 18, "the trigger resolved first");
    let without = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(without.stack.len(), 1, "no trigger for a creature spell");
    let without = resolve_top(&without);
    assert_eq!(without.player(P1).life, 20);
}

/// Judge Magister Gabranth: a counter when another creature or artifact
/// you control dies; not when an opponent's does.
#[test]
fn judge_magister_gabranth_grows_when_your_permanents_die() {
    let s = Scenario::new()
        .battlefield(P0, &[JUDGE_MAGISTER_GABRANTH, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let judge = s.find_on_battlefield(P0, &JUDGE_MAGISTER_GABRANTH).unwrap();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty(), "nothing triggers for their creature");
    assert_eq!(fin_multi_plus(&s, judge), 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(mine)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(fin_multi_plus(&s, judge), 1);
}

/// Hope Estheim: at your end step each opponent mills the life you gained.
#[test]
fn hope_estheim_mills_by_life_gained() {
    for attacks in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[HOPE_ESTHEIM])
            .unknown_library(P1, 6)
            .unknown_library(P0, 6)
            .build();
        let hope = s.find_on_battlefield(P0, &HOPE_ESTHEIM).unwrap();
        let s = if attacks {
            let s = fin_multi_to_attackers(&s);
            attack(&s, P0, &[hope], P1)
        } else {
            s
        };
        let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
        let s = resolve_top(&s);
        assert_eq!(
            s.player(P1).library.len(),
            if attacks { 4 } else { 6 },
            "milled the two life gained (attacks: {attacks})"
        );
        assert_eq!(s.player(P0).library.len(), 6);
    }
}

/// Giott: it or another Dwarf, or an Equipment, entering lets you rummage.
#[test]
fn giott_rummages_for_dwarves_and_equipment() {
    let s = Scenario::new()
        .battlefield(P0, &[GIOTT_KING_OF_THE_DWARVES])
        .hand(P0, &[DWARVEN_MAULER, ADVENTURING_GEAR, BEAR_CUB, FOREST])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::Green, 2)
        .build();
    // A Dwarf: discard the Forest, draw.
    let cast_dwarf = cast(&s, P0, &DWARVEN_MAULER, vec![], Payment::from_pool());
    let after = resolve_top(&cast_dwarf);
    let forest = after.find_in_hand(P0, &FOREST).unwrap();
    let yes = choose(&resolve_top(&after), P0, vec![forest]);
    assert!(yes.find_in_graveyard(P0, &FOREST).is_some());
    assert!(yes.find_in_hand(P0, &ISLAND).is_some());
    // Declining the discard draws nothing.
    let no = choose(&resolve_top(&after), P0, vec![]);
    assert!(no.find_in_hand(P0, &FOREST).is_some());
    assert!(no.find_in_hand(P0, &ISLAND).is_none());
    // An Equipment.
    let gear = resolve_top(&cast(
        &s,
        P0,
        &ADVENTURING_GEAR,
        vec![],
        Payment::from_pool(),
    ));
    assert!(gear.pending.is_none() && !gear.stack.is_empty());
    // A creature that isn't a Dwarf doesn't trigger.
    let bear = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(bear.stack.is_empty());
}

/// Gladiolus Amicitia: searches for a land tapped when it enters; landfall
/// pumps another creature only.
#[test]
fn gladiolus_amicitia_searches_and_pumps_on_landfall() {
    let s = Scenario::new()
        .hand(P0, &[GLADIOLUS_AMICITIA])
        .battlefield(P0, &[BEAR_CUB])
        .library(P0, &[BEAR_CUB, FOREST, ISLAND])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLADIOLUS_AMICITIA,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let land = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(land).unwrap().tapped, "it enters tapped");
    // The land entering is landfall: the other creature gets +2/+2 and trample.
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let gladiolus = s.find_on_battlefield(P0, &GLADIOLUS_AMICITIA).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(s.power(bear), Some(4), "a 2/2 plus 2");
    assert!(s.has_keyword(bear, Keyword::Trample));
    assert_eq!(s.power(gladiolus), Some(6), "another creature only");
}

/// Golbez: surveils when an artifact enters; at your end step with four
/// artifacts returns a creature card, and with eight drains its power.
#[test]
fn golbez_returns_a_creature_and_drains_with_eight_artifacts() {
    for (artifacts, drained) in [(3usize, false), (4, false), (8, true)] {
        let mut b = vec![GOLBEZ_CRYSTAL_COLLECTOR];
        b.extend(std::iter::repeat_n(ORNITHOPTER, artifacts));
        let s = Scenario::new()
            .battlefield(P0, &b)
            .graveyard(P0, &[SERRA_ANGEL])
            .build();
        let s = advance_until(&s, |s| s.turn.step == Step::End);
        let s = if s.pending.is_none() {
            assert!(s.stack.is_empty(), "no trigger below four artifacts");
            s
        } else {
            let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
            resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]))
        };
        let returned = artifacts >= 4;
        assert_eq!(
            s.find_in_hand(P0, &SERRA_ANGEL).is_some(),
            returned,
            "{artifacts} artifacts"
        );
        assert_eq!(s.player(P1).life, if drained { 16 } else { 20 });
    }
}

#[test]
fn golbez_surveils_when_an_artifact_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[GOLBEZ_CRYSTAL_COLLECTOR])
        .hand(P0, &[ORNITHOPTER, BEAR_CUB])
        .library(P0, &[ISLAND, BEAR_CUB])
        .build();
    let s = resolve_top(&cast(&s, P0, &ORNITHOPTER, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
}

/// Garnet: removes lore counters from Sagas you control as it attacks, a
/// +1/+1 counter on Garnet for each.
#[test]
fn garnet_trades_lore_counters_for_plus_one_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[GARNET_PRINCESS_OF_ALEXANDRIA, SUMMON_LEVIATHAN])
        .counters(P0, &SUMMON_LEVIATHAN, CounterKind::lore(), 1)
        .build();
    let garnet = s
        .find_on_battlefield(P0, &GARNET_PRINCESS_OF_ALEXANDRIA)
        .unwrap();
    let saga = s.find_on_battlefield(P0, &SUMMON_LEVIATHAN).unwrap();
    let before = s.object(saga).unwrap().counter(&CounterKind::lore());
    assert!(before >= 1);
    let s = attack(&fin_multi_to_attackers(&s), P0, &[garnet], P1);
    let s = resolve_top(&s);
    let yes = choose(&s, P0, vec![saga]);
    assert_eq!(fin_multi_plus(&yes, garnet), 1);
    assert_eq!(
        yes.object(saga).unwrap().counter(&CounterKind::lore()),
        before - 1
    );
    let no = choose(&s, P0, vec![]);
    assert_eq!(fin_multi_plus(&no, garnet), 0);
}

/// Cloud of Darkness: its enters trigger gives an opponent's creature -X/-X,
/// X the permanent cards in your graveyard (not the instant).
#[test]
fn cloud_of_darkness_shrinks_by_permanent_cards_in_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[CLOUD_OF_DARKNESS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .graveyard(P0, &[ISLAND, BEAR_CUB, ORNITHOPTER, LIGHTNING_BOLT])
        .graveyard(P1, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLOUD_OF_DARKNESS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(mine)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an opponent's creature only"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert_eq!(
        (s.power(angel), s.toughness(angel)),
        (Some(1), Some(1)),
        "-3/-3: three permanent cards in your graveyard"
    );
}

/// Cloud, Planet's Champion: double strike and indestructible only while
/// equipped and on your turn; equip abilities targeting it cost {2} less.
#[test]
fn cloud_planets_champion_is_tough_when_equipped_on_your_turn() {
    for (equipped, your_turn) in [(true, true), (true, false), (false, true)] {
        let mut sc = Scenario::new().battlefield(P0, &[CLOUD_PLANETS_CHAMPION]);
        if equipped {
            sc = sc.attached(P0, &ACCORDERS_SHIELD, P0, &CLOUD_PLANETS_CHAMPION);
        }
        if !your_turn {
            sc = sc.active_player(P1);
        }
        let s = sc.build();
        let cloud = s.find_on_battlefield(P0, &CLOUD_PLANETS_CHAMPION).unwrap();
        assert_eq!(
            s.has_keyword(cloud, Keyword::DoubleStrike),
            equipped && your_turn,
            "double strike (equipped {equipped}, your turn {your_turn})"
        );
        assert_eq!(
            s.has_keyword(cloud, Keyword::Indestructible),
            equipped && your_turn,
            "indestructible (equipped {equipped}, your turn {your_turn})"
        );
    }
}

#[test]
fn cloud_planets_champion_makes_equipping_it_cheaper() {
    let s = Scenario::new()
        .battlefield(P0, &[CLOUD_PLANETS_CHAMPION, BEAR_CUB, ACCORDERS_SHIELD])
        .mana(P0, ManaType::Red, 1)
        .build();
    let cloud = s.find_on_battlefield(P0, &CLOUD_PLANETS_CHAMPION).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let shield = s.find_on_battlefield(P0, &ACCORDERS_SHIELD).unwrap();
    let index = s
        .abilities_of(shield)
        .iter()
        .position(mtg_engine::mechanics::equip::is_equip)
        .unwrap();
    let equip = |target| {
        activate(
            &s,
            P0,
            shield,
            index,
            vec![Target::Object(target)],
            Payment::from_pool(),
        )
    };
    assert!(equip(bear).is_err(), "equip {{3}} with one mana");
    let s = resolve_top(&equip(cloud).unwrap());
    assert_eq!(s.object(shield).unwrap().attached_to, Some(cloud));
}

/// Exdeath: gain 3 when it enters; at your end step with six or more
/// permanent cards in your graveyard it transforms into Neo Exdeath, whose
/// power is that number.
#[test]
fn exdeath_gains_life_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[EXDEATH_VOID_WARLOCK_NEO_EXDEATH_DIMENSIONS_END])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &EXDEATH_VOID_WARLOCK_NEO_EXDEATH_DIMENSIONS_END,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).life, 23);
}

#[test]
fn exdeath_transforms_with_six_permanent_cards_in_the_graveyard() {
    for (cards, transformed) in [
        (
            &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, LIGHTNING_BOLT][..],
            false,
        ),
        (
            &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, BEAR_CUB][..],
            true,
        ),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[EXDEATH_VOID_WARLOCK_NEO_EXDEATH_DIMENSIONS_END])
            .graveyard(P0, cards)
            .build();
        let s = advance_until(&s, |s| s.turn.step == Step::End);
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        let id = s
            .find_on_battlefield(P0, &EXDEATH_VOID_WARLOCK_NEO_EXDEATH_DIMENSIONS_END)
            .unwrap();
        if transformed {
            assert_eq!(face_name(&s, id), "Neo Exdeath, Dimension's End");
            assert_eq!((s.power(id), s.toughness(id)), (Some(6), Some(3)));
            assert!(s.has_keyword(id, Keyword::Trample));
        } else {
            assert_eq!(face_name(&s, id), "Exdeath, Void Warlock");
        }
    }
}

/// Emet-Selch: loots when it enters or attacks; at your upkeep with
/// fourteen or more cards in your graveyard you may transform it.
#[test]
fn emet_selch_loots_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[EMET_SELCH_UNSUNDERED_HADES_SORCERER_OF_ELD, FOREST])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &EMET_SELCH_UNSUNDERED_HADES_SORCERER_OF_ELD,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_in_hand(P0, &ISLAND).is_some(), "drew");
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

#[test]
fn emet_selch_transforms_at_upkeep_with_fourteen_cards() {
    for (cards, yes) in [(13usize, None), (14, Some(true)), (14, Some(false))] {
        let s = Scenario::new()
            .battlefield(P0, &[EMET_SELCH_UNSUNDERED_HADES_SORCERER_OF_ELD])
            .graveyard(P0, &vec![ISLAND; cards])
            .active_player(P1)
            .step(Step::End)
            .build();
        let s = advance_until(&s, |s| {
            s.turn.step == Step::Upkeep && s.turn.active_player == P0
        });
        let s = match yes {
            Some(answer) => {
                assert_eq!(s.stack.len(), 1);
                option(&resolve_top(&s), P0, answer as usize)
            }
            None => {
                assert!(s.stack.is_empty(), "no trigger with thirteen cards");
                s
            }
        };
        let id = s
            .find_on_battlefield(P0, &EMET_SELCH_UNSUNDERED_HADES_SORCERER_OF_ELD)
            .unwrap();
        assert_eq!(
            face_name(&s, id) == "Hades, Sorcerer of Eld",
            yes == Some(true)
        );
    }
}

/// Hades: on your turn you may play cards from your graveyard (not on an
/// opponent's turn); cards and tokens that would go to your graveyard are
/// exiled instead.
#[test]
fn hades_plays_cards_from_the_graveyard_on_your_turn_only() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[EMET_SELCH_UNSUNDERED_HADES_SORCERER_OF_ELD])
        .graveyard(P0, &[LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let id = s
        .find_on_battlefield(P0, &EMET_SELCH_UNSUNDERED_HADES_SORCERER_OF_ELD)
        .unwrap();
    assert_eq!(face_name(&s, id), "Hades, Sorcerer of Eld");
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let played = act(&s, GameAction::play_land(P0, forest).build());
    assert!(played.find_on_battlefield(P0, &FOREST).is_some());
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let cast_bolt =
        cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    // It resolves and is exiled rather than returning to the graveyard.
    let done = resolve_top(&cast_bolt);
    assert_eq!(done.player(P1).life, 17);
    assert!(done.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none());
    assert!(
        done.objects_matching(&ObjectFilter::card_in_exile(), P0, None)
            .iter()
            .any(|id| done.object(*id).unwrap().card.name == "Lightning Bolt")
    );
    // On an opponent's turn (after they cast something) the permission is off.
    let s = Scenario::new()
        .battlefield_transformed(P0, &[EMET_SELCH_UNSUNDERED_HADES_SORCERER_OF_ELD])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[GIANT_GROWTH])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Green, 1)
        .active_player(P1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P1,
        &GIANT_GROWTH,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    assert!(
        cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).is_err(),
        "not during their turn"
    );
}

#[test]
fn hades_exiles_cards_and_tokens_instead_of_the_graveyard() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[EMET_SELCH_UNSUNDERED_HADES_SORCERER_OF_ELD])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(mine)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P0, &BEAR_CUB).is_none(),
        "my card is exiled"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(),
        "an opponent's graveyard is unaffected"
    );
}

/// Garland: surveils on a noncreature spell; from the graveyard it returns
/// transformed as Chaos (sorcery speed), which goes to the bottom of the
/// library when it dies.
#[test]
fn garland_surveils_when_you_cast_a_noncreature_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[GARLAND_KNIGHT_OF_CORNELIA_CHAOS_THE_ENDLESS])
        .hand(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let creature = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(creature.stack.len(), 1, "a creature spell doesn't trigger");
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
}

#[test]
fn garland_returns_from_the_graveyard_transformed() {
    let s = Scenario::new()
        .graveyard(P0, &[GARLAND_KNIGHT_OF_CORNELIA_CHAOS_THE_ENDLESS])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 3)
        .build();
    let card = s
        .find_in_graveyard(P0, &GARLAND_KNIGHT_OF_CORNELIA_CHAOS_THE_ENDLESS)
        .unwrap();
    let i = ability_index(&s, card, "Return this card");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let chaos = s
        .find_on_battlefield(P0, &GARLAND_KNIGHT_OF_CORNELIA_CHAOS_THE_ENDLESS)
        .unwrap();
    assert_eq!(face_name(&s, chaos), "Chaos, the Endless");
    assert_eq!((s.power(chaos), s.toughness(chaos)), (Some(5), Some(5)));
    assert!(s.has_keyword(chaos, Keyword::Flying));
}

#[test]
fn garland_cant_return_at_instant_speed() {
    let s = Scenario::new()
        .graveyard(P0, &[GARLAND_KNIGHT_OF_CORNELIA_CHAOS_THE_ENDLESS])
        .hand(P1, &[GIANT_GROWTH])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 3)
        .mana(P1, ManaType::Green, 1)
        .active_player(P1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P1,
        &GIANT_GROWTH,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let card = s
        .find_in_graveyard(P0, &GARLAND_KNIGHT_OF_CORNELIA_CHAOS_THE_ENDLESS)
        .unwrap();
    let i = ability_index(&s, card, "Return this card");
    assert!(
        activate(&s, P0, card, i, vec![], Payment::from_pool()).is_err(),
        "sorcery speed only"
    );
}

#[test]
fn chaos_goes_to_the_bottom_of_the_library_when_it_dies() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[GARLAND_KNIGHT_OF_CORNELIA_CHAOS_THE_ENDLESS])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .library(P0, &[ISLAND, FOREST])
        .mana(P1, ManaType::Red, 2)
        .active_player(P1)
        .build();
    let chaos = s
        .find_on_battlefield(P0, &GARLAND_KNIGHT_OF_CORNELIA_CHAOS_THE_ENDLESS)
        .unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(chaos)],
        Payment::from_pool(),
    );
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(chaos)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let s = resolve_top(&s);
    let bottom = *s.player(P0).library.last().unwrap();
    assert_eq!(
        s.object(bottom).unwrap().card.name,
        "Garland, Knight of Cornelia"
    );
    assert!(
        s.find_in_graveyard(P0, &GARLAND_KNIGHT_OF_CORNELIA_CHAOS_THE_ENDLESS)
            .is_none()
    );
}

/// Joshua: discard up to two cards, draw that many; {3}{R}{W},{T}
/// transforms it into Phoenix, whose chapters ping and then reanimate.
#[test]
fn joshua_rummages_up_to_two_cards_when_it_enters() {
    for discards in [0usize, 1, 2] {
        let s = Scenario::new()
            .hand(
                P0,
                &[
                    JOSHUA_PHOENIXS_DOMINANT_PHOENIX_WARDEN_OF_FIRE,
                    FOREST,
                    ISLAND,
                ],
            )
            .library(P0, &[BEAR_CUB, GRIZZLY_BEARS, SERRA_ANGEL])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Green, 1)
            .build();
        let s = resolve_top(&resolve_top(&cast(
            &s,
            P0,
            &JOSHUA_PHOENIXS_DOMINANT_PHOENIX_WARDEN_OF_FIRE,
            vec![],
            Payment::from_pool(),
        )));
        let hand: Vec<ObjectId> = [FOREST, ISLAND]
            .iter()
            .take(discards)
            .map(|c| s.find_in_hand(P0, c).unwrap())
            .collect();
        let s = choose(&s, P0, hand);
        assert_eq!(s.player(P0).hand.len(), 2, "draws as many as it discarded");
        assert_eq!(s.player(P0).graveyard.len(), discards);
    }
}

#[test]
fn joshua_transforms_into_phoenix_which_pings_each_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[JOSHUA_PHOENIXS_DOMINANT_PHOENIX_WARDEN_OF_FIRE])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let joshua = s
        .find_on_battlefield(P0, &JOSHUA_PHOENIXS_DOMINANT_PHOENIX_WARDEN_OF_FIRE)
        .unwrap();
    let i = ability_index(&s, joshua, "transformed");
    let s = resolve_top(&activate(&s, P0, joshua, i, vec![], Payment::from_pool()).unwrap());
    let phoenix = s
        .find_on_battlefield(P0, &JOSHUA_PHOENIXS_DOMINANT_PHOENIX_WARDEN_OF_FIRE)
        .unwrap();
    assert_eq!(face_name(&s, phoenix), "Phoenix, Warden of Fire");
    assert!(s.has_keyword(phoenix, Keyword::Flying));
    assert!(s.has_keyword(phoenix, Keyword::Lifelink));
    // Chapter I as it enters with its first lore counter.
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn phoenix_chapter_three_returns_creatures_and_itself() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[JOSHUA_PHOENIXS_DOMINANT_PHOENIX_WARDEN_OF_FIRE])
        .graveyard(P0, &[SERRA_ANGEL, BEAR_CUB, GRIZZLY_BEARS, ISLAND])
        .counters(
            P0,
            &JOSHUA_PHOENIXS_DOMINANT_PHOENIX_WARDEN_OF_FIRE,
            CounterKind::lore(),
            1,
        )
        .step(Step::Upkeep)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && (s.pending.is_some() || !s.stack.is_empty())
    });
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let grizzly = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let island = s.find_in_graveyard(P0, &ISLAND).unwrap();
    for bad in [vec![angel, bear], vec![island]] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: bad.into_iter().map(Target::Object).collect()
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "total mana value 7, or a land"
        );
    }
    let s = choose_targets(&s, P0, vec![Target::Object(bear), Target::Object(grizzly)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    let back = s
        .find_on_battlefield(P0, &JOSHUA_PHOENIXS_DOMINANT_PHOENIX_WARDEN_OF_FIRE)
        .unwrap();
    assert_eq!(face_name(&s, back), "Joshua, Phoenix's Dominant");
}

/// Kefka, Court Mage: each player discards a card, then you draw a card
/// for each card type among them; {8} makes each opponent sacrifice a
/// permanent and transforms it.
#[test]
fn kefka_court_mage_draws_for_card_types_discarded() {
    let s = Scenario::new()
        .hand(
            P0,
            &[KEFKA_COURT_MAGE_KEFKA_RULER_OF_RUIN, ORNITHOPTER, FOREST],
        )
        .hand(P1, &[ISLAND, BEAR_CUB])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &KEFKA_COURT_MAGE_KEFKA_RULER_OF_RUIN,
        vec![],
        Payment::from_pool(),
    )));
    let ornithopter = s.find_in_hand(P0, &ORNITHOPTER).unwrap();
    let s = choose(&s, P0, vec![ornithopter]);
    let island = s.find_in_hand(P1, &ISLAND).unwrap();
    let s = choose(&s, P1, vec![island]);
    // Artifact + creature (Ornithopter) + land (Island) = three card types.
    assert_eq!(s.player(P0).hand.len(), 1 + 3, "Forest kept, three drawn");
}

#[test]
fn kefka_court_mage_transforms_and_makes_an_opponent_sacrifice() {
    let s = Scenario::new()
        .battlefield(P0, &[KEFKA_COURT_MAGE_KEFKA_RULER_OF_RUIN])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 8)
        .build();
    let kefka = s
        .find_on_battlefield(P0, &KEFKA_COURT_MAGE_KEFKA_RULER_OF_RUIN)
        .unwrap();
    let i = ability_index(&s, kefka, "Each opponent sacrifices");
    let s = resolve_top(&activate(&s, P0, kefka, i, vec![], Payment::from_pool()).unwrap());
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = choose(&s, P1, vec![cub]);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    assert_eq!(face_name(&s, kefka), "Kefka, Ruler of Ruin");
}

#[test]
fn kefka_ruler_of_ruin_draws_when_an_opponent_loses_life_on_your_turn() {
    for your_turn in [true, false] {
        let mut sc = Scenario::new()
            .battlefield_transformed(P0, &[KEFKA_COURT_MAGE_KEFKA_RULER_OF_RUIN])
            .hand(P0, &[LIGHTNING_BOLT])
            .hand(P1, &[LIGHTNING_BOLT])
            .library(P0, &[FOREST, FOREST, FOREST, FOREST])
            .mana(P0, ManaType::Red, 1)
            .mana(P1, ManaType::Red, 1);
        if !your_turn {
            sc = sc.active_player(P1);
        }
        let s = sc.build();
        let s = if your_turn {
            cast(
                &s,
                P0,
                &LIGHTNING_BOLT,
                vec![Target::Player(P1)],
                Payment::from_pool(),
            )
        } else {
            cast(
                &s,
                P1,
                &LIGHTNING_BOLT,
                vec![Target::Player(P1)],
                Payment::from_pool(),
            )
        };
        let s = resolve_top(&resolve_top(&s));
        // Drawing three on your turn (1 bolt cast leaves 0 in hand).
        assert_eq!(s.player(P0).hand.len(), if your_turn { 3 } else { 1 });
    }
}

/// Kuja: a tapped Wizard token at your end step; transforms with four or
/// more Wizards. Trance Kuja doubles damage from your Wizards.
#[test]
fn kuja_creates_a_tapped_wizard_and_transforms_with_four_wizards() {
    for (others, transformed) in [
        (&[BLACK_WALTZ_NO_3][..], false),
        (&[BLACK_WALTZ_NO_3, HOPE_ESTHEIM][..], true),
    ] {
        let mut b = vec![KUJA_GENOME_SORCERER_TRANCE_KUJA_FATE_DEFIED];
        b.extend_from_slice(others);
        let s = Scenario::new().battlefield(P0, &b).build();
        let mut s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
        while !s.stack.is_empty() {
            s = resolve_top(&s);
        }
        let wizard = s
            .permanents_controlled_by(P0)
            .into_iter()
            .find(|id| s.object(*id).unwrap().card.name == "Wizard Token")
            .expect("a Wizard token");
        assert!(s.object(wizard).unwrap().tapped);
        assert_eq!((s.power(wizard), s.toughness(wizard)), (Some(0), Some(1)));
        let kuja = s
            .find_on_battlefield(P0, &KUJA_GENOME_SORCERER_TRANCE_KUJA_FATE_DEFIED)
            .unwrap();
        assert_eq!(
            face_name(&s, kuja) == "Trance Kuja, Fate Defied",
            transformed,
            "{} Wizards",
            others.len() + 2
        );
    }
}

#[test]
fn trance_kuja_doubles_damage_from_wizards_you_control() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[KUJA_GENOME_SORCERER_TRANCE_KUJA_FATE_DEFIED])
        .battlefield(P0, &[BLACK_WALTZ_NO_3])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16, "Black Waltz's 2 is doubled");
    let s = resolve_top(&s);
    assert_eq!(
        s.player(P1).life,
        13,
        "the Bolt isn't a Wizard: not doubled"
    );
}

/// Cid: artifact creatures and Heroes you control get +1/+1 per Artificer
/// you control and Artificer card in your graveyard; it cycles for {W}{U}.
#[test]
fn cid_pumps_artifact_creatures_and_heroes() {
    let hero = mtg_engine::cards::token(&mtg_engine::cards::token_ids::HERO_1_1_COLORLESS).unwrap();
    let s = Scenario::new()
        .battlefield(P0, &[CID_TIMELESS_ARTIFICER, ORNITHOPTER, SERRA_ANGEL])
        .permanent(P0, hero)
        .battlefield(P1, &[ORNITHOPTER])
        .graveyard(P0, &[AETHERSHIELD_ARTIFICER])
        .build();
    let cid = s.find_on_battlefield(P0, &CID_TIMELESS_ARTIFICER).unwrap();
    let ornithopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let theirs = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let hero = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.name == "Hero Token")
        .unwrap();
    // Cid on the battlefield and an Artificer card in the graveyard: +2/+2.
    assert_eq!(
        (s.power(ornithopter), s.toughness(ornithopter)),
        (Some(2), Some(4))
    );
    assert_eq!((s.power(hero), s.toughness(hero)), (Some(3), Some(3)));
    assert_eq!(
        (s.power(cid), s.toughness(cid)),
        (Some(4), Some(4)),
        "not an artifact or Hero"
    );
    assert_eq!(s.power(angel), Some(4));
    assert_eq!(s.power(theirs), Some(0), "only yours");
}

#[test]
fn cid_cycles_for_white_and_blue() {
    let s = Scenario::new()
        .hand(P0, &[CID_TIMELESS_ARTIFICER])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let cid = s.find_in_hand(P0, &CID_TIMELESS_ARTIFICER).unwrap();
    let i = ability_index(&s, cid, "cycling");
    let s = resolve_top(&activate(&s, P0, cid, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &CID_TIMELESS_ARTIFICER).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Choco: one trigger as Birds attack, looking at that many cards; one to
/// hand, lands from the rest onto the battlefield tapped, the rest to the
/// graveyard. Landfall: +1/+0.
#[test]
fn choco_looks_at_a_card_for_each_attacking_bird() {
    let s = Scenario::new()
        .battlefield(P0, &[CHOCO_SEEKER_OF_PARADISE, ARCTIC_AVEN, BEAR_CUB])
        .library(P0, &[FOREST, SERRA_ANGEL, ISLAND])
        .build();
    let choco = s
        .find_on_battlefield(P0, &CHOCO_SEEKER_OF_PARADISE)
        .unwrap();
    let aven = s.find_on_battlefield(P0, &ARCTIC_AVEN).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&fin_multi_to_attackers(&s), P0, &[choco, aven, bear], P1);
    assert_eq!(s.stack.len(), 1, "one trigger for both Birds");
    let s = resolve_top(&s);
    // Two cards: Forest and Serra Angel. The Angel goes to hand.
    let angel = s.player(P0).library[1];
    let s = choose(&s, P0, vec![angel]);
    let forest = s.player(P0).library[0];
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    let land = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(land).unwrap().tapped);
    assert_eq!(
        s.player(P0).library.len(),
        1,
        "the third card wasn't looked at"
    );
}

#[test]
fn choco_puts_nonlands_not_taken_into_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[CHOCO_SEEKER_OF_PARADISE])
        .library(P0, &[BEAR_CUB, ISLAND])
        .build();
    let choco = s
        .find_on_battlefield(P0, &CHOCO_SEEKER_OF_PARADISE)
        .unwrap();
    let s = attack(&fin_multi_to_attackers(&s), P0, &[choco], P1);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(
        s.player(P0).library.len(),
        1,
        "only the top card was looked at"
    );
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_none());
}

#[test]
fn choco_gets_plus_one_power_on_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[CHOCO_SEEKER_OF_PARADISE])
        .hand(P0, &[FOREST])
        .build();
    let choco = s
        .find_on_battlefield(P0, &CHOCO_SEEKER_OF_PARADISE)
        .unwrap();
    let s = resolve_top(&play_land(&s, P0, &FOREST));
    assert_eq!(s.power(choco), Some(4));
}

/// Ignis Scientia: look at six, a land to the battlefield tapped, the rest
/// on the bottom; its ability exiles a card from a graveyard, and a Food if
/// it was a creature card.
#[test]
fn ignis_scientia_puts_a_land_from_the_top_six_onto_the_battlefield() {
    let s = Scenario::new()
        .hand(P0, &[IGNIS_SCIENTIA])
        .library(
            P0,
            &[
                BEAR_CUB,
                FOREST,
                SERRA_ANGEL,
                ISLAND,
                GRIZZLY_BEARS,
                ISLAND,
                ORNITHOPTER,
            ],
        )
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &IGNIS_SCIENTIA,
        vec![],
        Payment::from_pool(),
    )));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let land = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(land).unwrap().tapped);
    assert_eq!(s.player(P0).library.len(), 6);
    // The seventh card (Ornithopter) wasn't looked at: it's now on top.
    assert_eq!(
        s.object(s.player(P0).library[0]).unwrap().card.name,
        "Ornithopter"
    );
}

#[test]
fn ignis_scientia_exiles_a_graveyard_card_and_makes_food_for_a_creature() {
    for (card, food) in [(BEAR_CUB, true), (LIGHTNING_BOLT, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[IGNIS_SCIENTIA])
            .graveyard(P1, std::slice::from_ref(&card))
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Red, 1)
            .build();
        let ignis = s.find_on_battlefield(P0, &IGNIS_SCIENTIA).unwrap();
        let target = s.find_in_graveyard(P1, &card).unwrap();
        let i = ability_index(&s, ignis, "Exile target card");
        let s = resolve_top(
            &activate(
                &s,
                P0,
                ignis,
                i,
                vec![Target::Object(target)],
                Payment::from_pool(),
            )
            .unwrap(),
        );
        assert!(s.find_in_graveyard(P1, &card).is_none());
        let foods = s
            .permanents_controlled_by(P0)
            .into_iter()
            .filter(|id| s.object(*id).unwrap().card.name == "Food Token")
            .count();
        assert_eq!(foods, usize::from(food));
    }
}

/// Jenova: at the beginning of combat on your turn, counters equal to its
/// power on another creature, which becomes a Mutant; you draw when a
/// Mutant you control dies on your turn.
#[test]
fn jenova_makes_another_creature_a_mutant_with_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[JENOVA_ANCIENT_CALAMITY, GRIZZLY_BEARS])
        .build();
    let bear = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let jenova = s.find_on_battlefield(P0, &JENOVA_ANCIENT_CALAMITY).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && s.pending.is_some()
    });
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(jenova)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "another creature"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(fin_multi_plus(&s, bear), 1);
    assert!(s.characteristics(bear).unwrap().has_subtype("Mutant"));
    assert_eq!(fin_multi_plus(&s, jenova), 0);
}

#[test]
fn jenova_draws_when_a_mutant_dies_on_your_turn_only() {
    for your_turn in [true, false] {
        let mut sc = Scenario::new()
            .battlefield(
                P0,
                &[
                    JENOVA_ANCIENT_CALAMITY,
                    KUJA_GENOME_SORCERER_TRANCE_KUJA_FATE_DEFIED,
                ],
            )
            .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
            .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
            .library(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
            .mana(P0, ManaType::Red, 2)
            .mana(P1, ManaType::Red, 2);
        if !your_turn {
            sc = sc.active_player(P1);
        }
        let s = sc.build();
        let kuja = s
            .find_on_battlefield(P0, &KUJA_GENOME_SORCERER_TRANCE_KUJA_FATE_DEFIED)
            .unwrap();
        let who = if your_turn { P0 } else { P1 };
        let s = cast(
            &s,
            who,
            &LIGHTNING_BOLT,
            vec![Target::Object(kuja)],
            Payment::from_pool(),
        );
        let s = cast(
            &s,
            who,
            &LIGHTNING_BOLT,
            vec![Target::Object(kuja)],
            Payment::from_pool(),
        );
        let hand_before = s.player(P0).hand.len();
        let s = resolve_top(&resolve_top(&s));
        // Kuja is a Human Mutant Wizard 3/4: it dies, and on your turn you
        // draw cards equal to its power (3).
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        assert!(
            s.find_on_battlefield(P0, &KUJA_GENOME_SORCERER_TRANCE_KUJA_FATE_DEFIED)
                .is_none()
        );
        let expected = if your_turn {
            hand_before + 3
        } else {
            hand_before
        };
        assert_eq!(s.player(P0).hand.len(), expected, "your turn: {your_turn}");
    }
}

/// Runs from your precombat main, attacking with `attackers` (nobody
/// blocks), until something is on the stack in a combat damage step
/// (FIN multicolor tests).
fn fin_multi_to_damage_trigger(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = attack(&fin_multi_to_attackers(s), P0, attackers, P1);
    advance_until(&s, |s| {
        matches!(
            s.turn.step,
            Step::FirstStrikeCombatDamage | Step::CombatDamage
        ) && (!s.stack.is_empty() || matches!(s.pending, Some(Decision::TriggerTargets { .. })))
    })
}

/// Lightning, Army of One: after it connects, damage to that player and
/// their permanents is doubled until your next turn.
#[test]
fn lightning_army_of_one_staggers_the_damaged_player() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                LIGHTNING_ARMY_OF_ONE,
                SERRA_ANGEL,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SHOCK, SHOCK, SHOCK])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let lightning = s.find_on_battlefield(P0, &LIGHTNING_ARMY_OF_ONE).unwrap();
    assert!(s.has_keyword(lightning, Keyword::FirstStrike));
    assert!(s.has_keyword(lightning, Keyword::Trample));
    assert!(s.has_keyword(lightning, Keyword::Lifelink));
    let s = fin_multi_to_damage_trigger(&s, &[lightning]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17, "3 first-strike damage");
    // Their creature takes double: a 2-damage Shock kills the 4/4 Angel.
    let theirs = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(theirs)],
        Payment::tap(&mountains[..1]),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none(), "doubled");
    // Their player takes double too.
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::tap(&mountains[1..2]),
    ));
    assert_eq!(s.player(P1).life, 13);
    // Your own permanents don't.
    let mine = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.name == "Serra Angel")
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(mine)],
        Payment::tap(&mountains[2..]),
    ));
    assert!(s.object(mine).is_some(), "2 damage to a 4/4 isn't doubled");
}

#[test]
fn lightning_army_of_one_doesnt_double_damage_before_it_connects() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let theirs = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// Locke Cole: deathtouch and lifelink; loots when it connects.
#[test]
fn locke_cole_loots_on_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[LOCKE_COLE])
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND])
        .build();
    let locke = s.find_on_battlefield(P0, &LOCKE_COLE).unwrap();
    assert!(s.has_keyword(locke, Keyword::Deathtouch));
    assert!(s.has_keyword(locke, Keyword::Lifelink));
    let s = fin_multi_to_damage_trigger(&s, &[locke]);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &ISLAND).is_some(), "drew");
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).life, 22, "lifelink");
}

/// Noctis: cast artifact spells from your graveyard by paying 3 life; the
/// artifact enters with a finality counter.
#[test]
fn noctis_casts_artifacts_from_the_graveyard_for_three_life() {
    let s = Scenario::new()
        .battlefield(P0, &[NOCTIS_PRINCE_OF_LUCIS])
        .graveyard(P0, &[ORNITHOPTER, BEAR_CUB])
        .build();
    let orni = s.find_in_graveyard(P0, &ORNITHOPTER).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        cast_from(&s, P0, bear, vec![], Payment::default()).is_err(),
        "artifact spells only"
    );
    let low = Scenario::new()
        .battlefield(P0, &[NOCTIS_PRINCE_OF_LUCIS])
        .graveyard(P0, &[ORNITHOPTER])
        .life(P0, 2)
        .build();
    let orni_low = low.find_in_graveyard(P0, &ORNITHOPTER).unwrap();
    assert!(
        cast_from(&low, P0, orni_low, vec![], Payment::default()).is_err(),
        "three life can't be paid at 2 life"
    );
    let s = cast_from(&s, P0, orni, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).life, 17, "three life paid");
    let s = resolve_top(&s);
    let entered = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    assert_eq!(
        s.object(entered).unwrap().counter(&CounterKind::finality()),
        1
    );
}

/// Omega: its enters trigger taps an opponent's nonland permanent with X
/// stun counters and gains X life, X the nonbasic lands you control.
#[test]
fn omega_stuns_a_permanent_and_gains_life_for_nonbasic_lands() {
    let s = Scenario::new()
        .hand(P0, &[OMEGA_HEARTLESS_EVOLUTION])
        .battlefield(P0, &[SELESNYA_GUILDGATE, SIMIC_GUILDGATE, FOREST])
        .battlefield(P1, &[SERRA_ANGEL, ISLAND])
        .mana(P0, ManaType::Green, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OMEGA_HEARTLESS_EVOLUTION,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(island)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a nonland permanent"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.object(angel).unwrap().tapped);
    assert_eq!(
        s.object(angel)
            .unwrap()
            .counter(&CounterKind::Named("stun".into())),
        2
    );
    assert_eq!(s.player(P0).life, 22, "two nonbasic lands");
}

#[test]
fn omega_gains_life_even_with_no_target() {
    let s = Scenario::new()
        .hand(P0, &[OMEGA_HEARTLESS_EVOLUTION])
        .battlefield(P0, &[SELESNYA_GUILDGATE])
        .mana(P0, ManaType::Green, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &OMEGA_HEARTLESS_EVOLUTION,
        vec![],
        Payment::from_pool(),
    );
    // No opposing nonland permanent to target: the trigger goes on the stack
    // without a choice and still gains the life.
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 21);
}

/// Rinoa Heartilly: Angelo when it enters; another target creature gets
/// +1/+1 for each creature you control when it attacks.
#[test]
fn rinoa_heartilly_creates_angelo() {
    let s = Scenario::new()
        .hand(P0, &[RINOA_HEARTILLY])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &RINOA_HEARTILLY,
        vec![],
        Payment::from_pool(),
    )));
    let angelo = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.name == "Angelo")
        .expect("Angelo");
    assert_eq!((s.power(angelo), s.toughness(angelo)), (Some(1), Some(1)));
    assert!(s.characteristics(angelo).unwrap().has_subtype("Dog"));
}

#[test]
fn rinoa_heartilly_pumps_another_creature_for_each_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[RINOA_HEARTILLY, BEAR_CUB, GRIZZLY_BEARS])
        .build();
    let rinoa = s.find_on_battlefield(P0, &RINOA_HEARTILLY).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&fin_multi_to_attackers(&s), P0, &[rinoa], P1);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(rinoa)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "another creature"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert_eq!(s.power(cub), Some(5), "2 + 3 creatures");
}

/// Rydia: landfall rummage; {X},{T} returns a Saga with mana value X from
/// the graveyard with a finality counter and haste, at sorcery speed.
#[test]
fn rydia_rummages_on_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[RYDIA_SUMMONER_OF_MIST])
        .hand(P0, &[FOREST, ISLAND])
        .library(P0, &[BEAR_CUB])
        .build();
    let s = resolve_top(&play_land(&s, P0, &FOREST));
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let yes = choose(&s, P0, vec![island]);
    assert!(yes.find_in_graveyard(P0, &ISLAND).is_some());
    assert!(yes.find_in_hand(P0, &BEAR_CUB).is_some());
    let no = choose(&s, P0, vec![]);
    assert!(no.find_in_hand(P0, &ISLAND).is_some());
}

#[test]
fn rydia_returns_a_saga_with_mana_value_x() {
    let s = Scenario::new()
        .battlefield(P0, &[RYDIA_SUMMONER_OF_MIST])
        .graveyard(P0, &[THE_SUPER_HERO_CIVIL_WAR])
        .mana(P0, ManaType::Red, 5)
        .build();
    let rydia = s.find_on_battlefield(P0, &RYDIA_SUMMONER_OF_MIST).unwrap();
    let saga = s.find_in_graveyard(P0, &THE_SUPER_HERO_CIVIL_WAR).unwrap();
    let i = ability_index(&s, rydia, "Return target Saga");
    // Rule 404.1: "your graveyard", the graveyard of the cards you own.
    let options =
        queries::target_options(&s, P0, &queries::TargetQuery::ability(rydia, i)).unwrap();
    assert_eq!(
        options[0].description,
        "target Saga card in your graveyard with mana value X"
    );
    assert!(
        activate_x(
            &s,
            P0,
            rydia,
            i,
            vec![Target::Object(saga)],
            Payment::from_pool(),
            4
        )
        .is_err(),
        "the Saga's mana value is 5, not 4"
    );
    let s = resolve_top(
        &activate_x(
            &s,
            P0,
            rydia,
            i,
            vec![Target::Object(saga)],
            Payment::from_pool(),
            5,
        )
        .unwrap(),
    );
    let back = s
        .find_on_battlefield(P0, &THE_SUPER_HERO_CIVIL_WAR)
        .unwrap();
    assert_eq!(s.object(back).unwrap().counter(&CounterKind::finality()), 1);
    assert!(s.has_keyword(back, Keyword::Haste));
}

/// Sephiroth, Planet's Heir: -2/-2 for your opponents' creatures when it
/// enters; +1/+1 counters as their creatures die.
#[test]
fn sephiroth_planets_heir_shrinks_their_creatures_and_grows() {
    let s = Scenario::new()
        .hand(P0, &[SEPHIROTH_PLANETS_HEIR])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SEPHIROTH_PLANETS_HEIR,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(2), Some(2)));
    assert_eq!(s.power(mine), Some(2), "only your opponents' creatures");
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none(), "2/2 dies");
    // The death triggers Sephiroth's counter.
    let s = resolve_top(&s);
    let sephiroth = s.find_on_battlefield(P0, &SEPHIROTH_PLANETS_HEIR).unwrap();
    assert_eq!(fin_multi_plus(&s, sephiroth), 1);
}

/// Serah Farron: the first legendary creature spell each turn costs {2}
/// less; with two other legendary creatures it may transform at the
/// beginning of combat into the artifact that gives them +2/+2.
#[test]
fn serah_farron_reduces_the_first_legendary_creature_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[SERAH_FARRON_CRYSTALLIZED_SERAH])
        .hand(
            P0,
            &[CID_TIMELESS_ARTIFICER, CID_TIMELESS_ARTIFICER, BEAR_CUB],
        )
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    // A nonlegendary creature isn't reduced.
    assert!(
        try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_ok(),
        "the Cub costs its {{1}}{{G}}"
    );
    // {2}{W}{U} costs {W}{U}.
    let s = resolve_top(&cast(
        &s,
        P0,
        &CID_TIMELESS_ARTIFICER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &CID_TIMELESS_ARTIFICER).is_some());
    // The second one costs full.
    assert!(
        try_cast(
            &s,
            P0,
            &CID_TIMELESS_ARTIFICER,
            vec![],
            Payment::from_pool()
        )
        .is_err(),
        "only the first each turn"
    );
}

#[test]
fn serah_farron_transforms_with_two_other_legendary_creatures() {
    for (others, transform) in [
        (&[JUDGE_MAGISTER_GABRANTH][..], false),
        (&[JUDGE_MAGISTER_GABRANTH, HOPE_ESTHEIM][..], true),
    ] {
        let mut b = vec![SERAH_FARRON_CRYSTALLIZED_SERAH];
        b.extend_from_slice(others);
        let s = Scenario::new().battlefield(P0, &b).build();
        let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
        let serah = s
            .find_on_battlefield(P0, &SERAH_FARRON_CRYSTALLIZED_SERAH)
            .unwrap();
        assert_eq!(
            !s.stack.is_empty(),
            transform,
            "{} other legendary creatures",
            others.len()
        );
        if transform {
            let s = option(&resolve_top(&s), P0, 1);
            assert_eq!(face_name(&s, serah), "Crystallized Serah");
            let gabranth = s.find_on_battlefield(P0, &JUDGE_MAGISTER_GABRANTH).unwrap();
            assert_eq!(
                (s.power(gabranth), s.toughness(gabranth)),
                (Some(4), Some(4))
            );
        }
    }
}

/// Shantotto: +X/+0 for the mana spent on a noncreature spell; four or
/// more also draws a card.
#[test]
fn shantotto_grows_and_draws_for_expensive_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[SHANTOTTO_TACTICIAN_MAGICIAN])
        .hand(P0, &[LIGHTNING_BOLT, BANEFIRE])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Red, 5)
        .build();
    let shantotto = s
        .find_on_battlefield(P0, &SHANTOTTO_TACTICIAN_MAGICIAN)
        .unwrap();
    let small = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let small = resolve_top(&small);
    assert_eq!(small.power(shantotto), Some(1));
    assert_eq!(small.player(P0).hand.len(), 1, "no card for one mana");
    // Banefire with X = 3: four mana spent.
    let big = cast_x(
        &s,
        P0,
        &BANEFIRE,
        vec![Target::Player(P1)],
        3,
        Payment::from_pool(),
    );
    let big = resolve_top(&big);
    assert_eq!(big.power(shantotto), Some(4));
    assert_eq!(big.player(P0).hand.len(), 1 + 1, "Bolt kept, one drawn");
}

/// Squall: a creature attacking alone gains double strike; a connecting
/// Squall returns a permanent card with mana value 3 or less.
#[test]
fn squall_gives_double_strike_to_a_lone_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[SQUALL_SEED_MERCENARY, BEAR_CUB])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let alone = attack(&fin_multi_to_attackers(&s), P0, &[cub], P1);
    let alone = resolve_top(&alone);
    assert!(alone.has_keyword(cub, Keyword::DoubleStrike));
    let squall = s.find_on_battlefield(P0, &SQUALL_SEED_MERCENARY).unwrap();
    let together = attack(&fin_multi_to_attackers(&s), P0, &[cub, squall], P1);
    assert!(together.stack.is_empty(), "two attackers: no trigger");
}

#[test]
fn squall_returns_a_cheap_permanent_card_when_it_connects() {
    let s = Scenario::new()
        .battlefield(P0, &[SQUALL_SEED_MERCENARY, BEAR_CUB])
        .graveyard(P0, &[GRIZZLY_BEARS, SERRA_ANGEL, LIGHTNING_BOLT])
        .build();
    let squall = s.find_on_battlefield(P0, &SQUALL_SEED_MERCENARY).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = fin_multi_to_damage_trigger(&s, &[squall, cub]);
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let grizzly = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    for bad in [angel, bolt] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "mana value 3 or less, permanent card"
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(grizzly)]));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Tellah: a Hero for each noncreature spell; four mana draws two; eight
/// sacrifices Tellah for that much damage to each opponent.
#[test]
fn tellah_makes_heroes_and_draws_for_four_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[TELLAH_GREAT_SAGE])
        .hand(P0, &[LIGHTNING_BOLT, BANEFIRE])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Red, 5)
        .build();
    let heroes = |s: &GameState| {
        s.permanents_controlled_by(P0)
            .into_iter()
            .filter(|id| s.object(*id).unwrap().card.name == "Hero Token")
            .count()
    };
    let small = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(heroes(&small), 1);
    assert_eq!(small.player(P0).hand.len(), 1, "no draw for one mana");
    let big = resolve_top(&cast_x(
        &s,
        P0,
        &BANEFIRE,
        vec![Target::Player(P1)],
        3,
        Payment::from_pool(),
    ));
    assert_eq!(heroes(&big), 1);
    assert_eq!(big.player(P0).hand.len(), 1 + 2, "Bolt kept, two drawn");
    assert!(big.find_on_battlefield(P0, &TELLAH_GREAT_SAGE).is_some());
}

#[test]
fn tellah_sacrifices_itself_for_eight_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[TELLAH_GREAT_SAGE])
        .hand(P0, &[BANEFIRE])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Red, 8)
        .build();
    let s = cast_x(
        &s,
        P0,
        &BANEFIRE,
        vec![Target::Player(P1)],
        7,
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &TELLAH_GREAT_SAGE).is_none());
    assert_eq!(s.player(P1).life, 12, "8 from Tellah");
    assert_eq!(s.player(P0).hand.len(), 2, "four or more also draws two");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 5, "and the Banefire's 7");
}

/// Terra: mills five and puts a milled enchantment in your hand; {4}{R}{G},
/// {T} turns it into Esper Terra, whose chapters copy your nonlegendary
/// enchantments until the end step.
#[test]
fn terra_mills_five_and_takes_a_milled_enchantment() {
    let s = Scenario::new()
        .hand(P0, &[TERRA_MAGICAL_ADEPT_ESPER_TERRA])
        .library(
            P0,
            &[
                BEAR_CUB,
                ISLAND_SANCTUARY,
                FOREST,
                ISLAND,
                GRIZZLY_BEARS,
                SERRA_ANGEL,
            ],
        )
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &TERRA_MAGICAL_ADEPT_ESPER_TERRA,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).graveyard.len(), 5);
    let sanctuary = s.find_in_graveyard(P0, &ISLAND_SANCTUARY).unwrap();
    let taken = choose(&s, P0, vec![sanctuary]);
    assert!(taken.find_in_hand(P0, &ISLAND_SANCTUARY).is_some());
    assert_eq!(taken.player(P0).graveyard.len(), 4);
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_in_hand(P0, &ISLAND_SANCTUARY).is_none());
}

#[test]
fn terra_transforms_into_esper_terra_at_sorcery_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[TERRA_MAGICAL_ADEPT_ESPER_TERRA])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 5)
        .build();
    let terra = s
        .find_on_battlefield(P0, &TERRA_MAGICAL_ADEPT_ESPER_TERRA)
        .unwrap();
    let i = ability_index(&s, terra, "Exile Terra");
    let s = resolve_top(&activate(&s, P0, terra, i, vec![], Payment::from_pool()).unwrap());
    let esper = s
        .find_on_battlefield(P0, &TERRA_MAGICAL_ADEPT_ESPER_TERRA)
        .unwrap();
    assert_eq!(face_name(&s, esper), "Esper Terra");
    assert_eq!((s.power(esper), s.toughness(esper)), (Some(6), Some(6)));
    assert!(s.has_keyword(esper, Keyword::Flying));
}

#[test]
fn esper_terra_chapter_copies_an_enchantment_with_haste_then_sacrifices_it() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[TERRA_MAGICAL_ADEPT_ESPER_TERRA])
        .battlefield(P0, &[ISLAND_SANCTUARY])
        .counters(P0, &TERRA_MAGICAL_ADEPT_ESPER_TERRA, CounterKind::lore(), 1)
        .step(Step::Upkeep)
        .build();
    let sanctuary = s.find_on_battlefield(P0, &ISLAND_SANCTUARY).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && s.pending.is_some()
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(sanctuary)]));
    let copies: Vec<ObjectId> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.is_token)
        .collect();
    assert_eq!(copies.len(), 1);
    assert_eq!(s.object(copies[0]).unwrap().card.name, "Island Sanctuary");
    assert!(s.has_keyword(copies[0], Keyword::Haste));
    // At the beginning of your next end step, it's sacrificed.
    let mut s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert!(s.object(copies[0]).is_none(), "sacrificed");
    assert!(s.object(sanctuary).is_some(), "the original stays");
}

/// Esper Terra: the token is still sacrificed at your next end step when
/// Esper Terra left the battlefield before the chapter ability resolved.
#[test]
fn esper_terra_token_is_sacrificed_even_if_terra_left_in_response() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[TERRA_MAGICAL_ADEPT_ESPER_TERRA])
        .battlefield(P0, &[ISLAND_SANCTUARY])
        .hand(P0, &[NATURALIZE])
        .battlefield(P0, &[FOREST, FOREST])
        .counters(P0, &TERRA_MAGICAL_ADEPT_ESPER_TERRA, CounterKind::lore(), 1)
        .step(Step::Upkeep)
        .build();
    let sanctuary = s.find_on_battlefield(P0, &ISLAND_SANCTUARY).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let terra = s
        .find_on_battlefield(P0, &TERRA_MAGICAL_ADEPT_ESPER_TERRA)
        .unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && s.pending.is_some()
    });
    let s = choose_targets(&s, P0, vec![Target::Object(sanctuary)]);
    let s = resolve_top(&cast(
        &s,
        P0,
        &NATURALIZE,
        vec![Target::Object(terra)],
        Payment::tap(&forests),
    ));
    assert!(
        s.find_on_battlefield(P0, &TERRA_MAGICAL_ADEPT_ESPER_TERRA)
            .is_none()
    );
    let s = resolve_top(&s);
    let token = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.is_token)
        .expect("the copy");
    let mut s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert!(s.object(token).is_none(), "sacrificed");
}

/// Esper Terra: "It gains haste" is an effect of the chapter ability (rule
/// 611.2), not part of the copy (707.9b): a copy of the token has no haste.
#[test]
fn esper_terra_token_haste_is_not_copiable() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[TERRA_MAGICAL_ADEPT_ESPER_TERRA])
        .battlefield(P0, &[ISLAND_SANCTUARY])
        .counters(P0, &TERRA_MAGICAL_ADEPT_ESPER_TERRA, CounterKind::lore(), 1)
        .step(Step::Upkeep)
        .build();
    let sanctuary = s.find_on_battlefield(P0, &ISLAND_SANCTUARY).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && s.pending.is_some()
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(sanctuary)]));
    let token = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.is_token)
        .unwrap();
    assert!(s.has_keyword(token, Keyword::Haste));
    // Applied Geometry copies the token: the copy is not hasty.
    let s = Scenario::new()
        .hand(P0, &[APPLIED_GEOMETRY])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 2)
        .add_to(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &APPLIED_GEOMETRY,
        vec![Target::Object(token)],
        Payment::from_pool(),
    ));
    let copies: Vec<ObjectId> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| *id != token && s.object(*id).unwrap().card.is_token)
        .collect();
    assert_eq!(copies.len(), 1);
    assert_eq!(s.object(copies[0]).unwrap().card.name, "Island Sanctuary");
    assert!(!s.has_keyword(copies[0], Keyword::Haste));
}

#[test]
fn esper_terra_chapter_four_adds_mana_and_returns_front_face_up() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[TERRA_MAGICAL_ADEPT_ESPER_TERRA])
        .counters(P0, &TERRA_MAGICAL_ADEPT_ESPER_TERRA, CounterKind::lore(), 2)
        .step(Step::Upkeep)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let terra = s
        .find_on_battlefield(P0, &TERRA_MAGICAL_ADEPT_ESPER_TERRA)
        .unwrap();
    assert_eq!(face_name(&s, terra), "Terra, Magical Adept");
    assert_eq!(s.player(P0).mana_pool.total(), 10, "two of each color");
}

/// The Emperor of Palamecia: its mana is for noncreature spells only; a
/// spell with four or more mana grows it, and three counters transform it
/// into The Lord Master of Hell, which deals damage when it attacks.
#[test]
fn the_emperor_of_palamecia_mana_is_for_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_EMPEROR_OF_PALAMECIA_THE_LORD_MASTER_OF_HELL])
        .hand(P0, &[LIGHTNING_BOLT, MOUNTAIN_GOAT])
        .build();
    let emperor = s
        .find_on_battlefield(P0, &THE_EMPEROR_OF_PALAMECIA_THE_LORD_MASTER_OF_HELL)
        .unwrap();
    let i = s
        .characteristics(emperor)
        .unwrap()
        .abilities
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.mana_ability))
        .expect("a mana ability");
    let s = activate_for_mana(&s, P0, emperor, i, Payment::default(), ManaType::Red).unwrap();
    assert!(
        try_cast(&s, P0, &MOUNTAIN_GOAT, vec![], Payment::from_pool()).is_err(),
        "not for a creature spell"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn the_emperor_of_palamecia_grows_and_transforms_on_expensive_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_EMPEROR_OF_PALAMECIA_THE_LORD_MASTER_OF_HELL])
        .counters(
            P0,
            &THE_EMPEROR_OF_PALAMECIA_THE_LORD_MASTER_OF_HELL,
            CounterKind::PlusOnePlusOne,
            2,
        )
        .hand(P0, &[BANEFIRE, BANEFIRE])
        .mana(P0, ManaType::Red, 7)
        .build();
    let emperor = s
        .find_on_battlefield(P0, &THE_EMPEROR_OF_PALAMECIA_THE_LORD_MASTER_OF_HELL)
        .unwrap();
    // Three mana (X = 2): nothing.
    let cheap = cast_x(
        &s,
        P0,
        &BANEFIRE,
        vec![Target::Player(P1)],
        2,
        Payment::from_pool(),
    );
    assert_eq!(cheap.stack.len(), 1, "no trigger under four mana");
    // Four mana (X = 3): a third counter, then it transforms.
    let s = cast_x(
        &s,
        P0,
        &BANEFIRE,
        vec![Target::Player(P1)],
        3,
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(fin_multi_plus(&s, emperor), 3);
    assert_eq!(face_name(&s, emperor), "The Lord Master of Hell");
    assert_eq!((s.power(emperor), s.toughness(emperor)), (Some(6), Some(6)));
}

#[test]
fn the_lord_master_of_hell_deals_damage_for_noncreature_nonland_cards() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[THE_EMPEROR_OF_PALAMECIA_THE_LORD_MASTER_OF_HELL])
        .graveyard(P0, &[LIGHTNING_BOLT, SHOCK, BEAR_CUB, ISLAND])
        .build();
    let lord = s
        .find_on_battlefield(P0, &THE_EMPEROR_OF_PALAMECIA_THE_LORD_MASTER_OF_HELL)
        .unwrap();
    assert_eq!(face_name(&s, lord), "The Lord Master of Hell");
    let s = attack(&fin_multi_to_attackers(&s), P0, &[lord], P1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18, "two noncreature, nonland cards");
}

/// Tidus: a +1/+1 counter when an artifact you control enters; taps a
/// creature an opponent controls when it attacks.
#[test]
fn tidus_grows_when_an_artifact_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[TIDUS_BLITZBALL_STAR])
        .hand(P0, &[ORNITHOPTER, BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let tidus = s.find_on_battlefield(P0, &TIDUS_BLITZBALL_STAR).unwrap();
    let cub = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(cub.stack.is_empty());
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &ORNITHOPTER,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(fin_multi_plus(&s, tidus), 1);
}

#[test]
fn tidus_taps_an_opponents_creature_when_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[TIDUS_BLITZBALL_STAR, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let tidus = s.find_on_battlefield(P0, &TIDUS_BLITZBALL_STAR).unwrap();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack(&fin_multi_to_attackers(&s), P0, &[tidus], P1);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(mine)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an opponent's creature"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.object(angel).unwrap().tapped);
}

/// Xande: menace, +1/+1 for each noncreature, nonland card in your
/// graveyard.
#[test]
fn xande_grows_with_noncreature_nonland_cards_in_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[XANDE_DARK_MAGE])
        .graveyard(P0, &[LIGHTNING_BOLT, SHOCK, BEAR_CUB, ISLAND])
        .graveyard(P1, &[LIGHTNING_BOLT])
        .build();
    let xande = s.find_on_battlefield(P0, &XANDE_DARK_MAGE).unwrap();
    assert!(s.has_keyword(xande, Keyword::Menace));
    assert_eq!((s.power(xande), s.toughness(xande)), (Some(5), Some(5)));
}

/// Yuna: on your turn it and your enchantment creatures have trample,
/// lifelink and ward {2}; returns an enchantment with a finality counter at
/// your end step.
#[test]
fn yuna_grants_keywords_to_itself_and_enchantment_creatures_on_your_turn() {
    for your_turn in [true, false] {
        // Esper Terra is an enchantment creature.
        let mut sc = Scenario::new()
            .battlefield(P0, &[YUNA_HOPE_OF_SPIRA, BEAR_CUB])
            .battlefield_transformed(P0, &[TERRA_MAGICAL_ADEPT_ESPER_TERRA]);
        if !your_turn {
            sc = sc.active_player(P1);
        }
        let s = sc.build();
        let yuna = s.find_on_battlefield(P0, &YUNA_HOPE_OF_SPIRA).unwrap();
        let esper = s
            .find_on_battlefield(P0, &TERRA_MAGICAL_ADEPT_ESPER_TERRA)
            .unwrap();
        let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        for (id, expected) in [(yuna, your_turn), (esper, your_turn), (cub, false)] {
            assert_eq!(s.has_keyword(id, Keyword::Trample), expected);
            assert_eq!(s.has_keyword(id, Keyword::Lifelink), expected);
            let ward = s
                .characteristics(id)
                .unwrap()
                .abilities
                .iter()
                .any(|a| matches!(a, Ability::Triggered(t) if t.text.as_deref().is_some_and(|t| t.contains("Ward"))));
            assert_eq!(ward, expected, "ward on {id:?} (your turn: {your_turn})");
        }
    }
}

#[test]
fn yuna_returns_an_enchantment_with_a_finality_counter_at_your_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[YUNA_HOPE_OF_SPIRA])
        .graveyard(P0, &[ISLAND_SANCTUARY, BEAR_CUB])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.pending.is_some());
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(cub)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "enchantment cards only"
    );
    let sanctuary = s.find_in_graveyard(P0, &ISLAND_SANCTUARY).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(sanctuary)]));
    let back = s.find_on_battlefield(P0, &ISLAND_SANCTUARY).unwrap();
    assert_eq!(s.object(back).unwrap().counter(&CounterKind::finality()), 1);
}

#[test]
fn esper_terra_puts_up_to_three_lore_counters_on_a_copied_saga() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[TERRA_MAGICAL_ADEPT_ESPER_TERRA])
        .battlefield(P0, &[THE_SUPER_HERO_CIVIL_WAR])
        .counters(P0, &TERRA_MAGICAL_ADEPT_ESPER_TERRA, CounterKind::lore(), 1)
        .step(Step::Upkeep)
        .build();
    let saga = s
        .find_on_battlefield(P0, &THE_SUPER_HERO_CIVIL_WAR)
        .unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && s.pending.is_some()
    });
    // The copied Saga's own chapter II (from the turn's lore counter) resolves
    // first, then Esper Terra's chapter.
    let s = resolve_top(&resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(saga)],
    )));
    // The copy is a Saga: choose how many lore counters (0 to 3).
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Number {
                min: 0,
                max: Some(3),
                ..
            },
            ..
        })
    ));
    let s = option(&s, P0, 2);
    let copy = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| *id != saga && s.object(*id).unwrap().card.name == "The Super Hero Civil War")
        .expect("a copy of the Saga");
    assert_eq!(
        s.object(copy).unwrap().counter(&CounterKind::lore()),
        1 + 2,
        "the lore counter it entered with, and two more"
    );
}

fn treasures(s: &GameState, player: PlayerId) -> usize {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == "Treasure Token")
        .count()
}

/// Zidane, Tantalus Thief: entering, it steals an opponent's creature
/// until end of turn, untapped with lifelink and haste; when the creature
/// goes back to them in the cleanup step, they gained control of it from
/// us: a Treasure.
#[test]
fn zidane_steals_a_creature_and_makes_a_treasure_when_it_goes_back() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[BEAR_CUB])
        .hand(P0, &[ZIDANE_TANTALUS_THIEF])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::White, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ZIDANE_TANTALUS_THIEF,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    let obj = s.object(cub).unwrap();
    assert_eq!(obj.controller, P0);
    assert!(!obj.tapped);
    assert!(s.has_keyword(cub, Keyword::Lifelink));
    assert!(s.has_keyword(cub, Keyword::Haste));
    assert_eq!(treasures(&s, P0), 0, "we gained control: no Treasure");
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.stack.is_empty());
    assert_eq!(s.object(cub).unwrap().controller, P1);
    assert_eq!(treasures(&s, P0), 1);
}

/// A Town land with no abilities.
fn town(n: u32) -> CardDefinition {
    let name = format!("Town {n}");
    CardDefinition::land(OracleId::new(&name), &name).with_subtypes(&["Town"])
}

fn with_towns(sc: Scenario, n: u32) -> Scenario {
    (0..n).fold(sc, |sc, i| sc.permanent(P0, town(i)))
}

/// The Wandering Minstrel: "Lands you control enter untapped": a Guildgate
/// played enters tapped by default (its own effect applied last), and
/// untapped in the other order (616.1).
#[test]
fn the_wandering_minstrel_lets_lands_enter_untapped() {
    let before = Scenario::new()
        .battlefield(P0, &[THE_WANDERING_MINSTREL])
        .hand(P0, &[SIMIC_GUILDGATE])
        .build();
    let card = before.find_in_hand(P0, &SIMIC_GUILDGATE).unwrap();
    let play = GameAction::play_land(P0, card).build();
    let s = apply(&before, play.clone(), &ApplyFlags::NONE).unwrap();
    assert_eq!(s.replacement_choices.len(), 1);
    let redo = apply(
        &before,
        play.replacement_order(vec![ReplacementOrder {
            choice: 0,
            order: vec![1, 0],
        }]),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let gate = redo.find_on_battlefield(P0, &SIMIC_GUILDGATE).unwrap();
    assert!(!redo.object(gate).unwrap().tapped);
}

/// The Wandering Minstrel: at the beginning of combat on our turn, with
/// five Towns, an all-colors 2/2 Elemental; with four, nothing.
#[test]
fn the_wandering_minstrel_makes_an_elemental_with_five_towns() {
    for (towns, made) in [(5, 1), (4, 0)] {
        let s = with_towns(
            Scenario::new().battlefield(P0, &[THE_WANDERING_MINSTREL]),
            towns,
        )
        .build();
        let s = advance_until(&s, |s| {
            s.turn.step == Step::BeginningOfCombat && s.stack.is_empty()
        });
        let elementals: Vec<ObjectId> = s
            .permanents_controlled_by(P0)
            .into_iter()
            .filter(|id| s.object(*id).unwrap().card.name == "Elemental Token")
            .collect();
        assert_eq!(elementals.len(), made, "{towns} Towns");
        if let Some(e) = elementals.first() {
            let colors = &s.characteristics(*e).unwrap().colors;
            assert_eq!(colors.len(), 5, "all colors");
        }
    }
}

/// The Wandering Minstrel: other creatures we control get +X/+X, X the
/// number of Towns we control; the Minstrel doesn't.
#[test]
fn the_wandering_minstrel_pumps_the_others_by_towns() {
    let s = with_towns(
        Scenario::new().battlefield(P0, &[THE_WANDERING_MINSTREL, BEAR_CUB]),
        3,
    )
    .battlefield(P1, &[GRIZZLY_BEARS])
    .mana(P0, ManaType::White, 1)
    .mana(P0, ManaType::Blue, 1)
    .mana(P0, ManaType::Black, 1)
    .mana(P0, ManaType::Red, 1)
    .mana(P0, ManaType::Green, 4)
    .build();
    let minstrel = s.find_on_battlefield(P0, &THE_WANDERING_MINSTREL).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, minstrel, "Other creatures you control");
    let s = resolve_top(&activate(&s, P0, minstrel, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(cub), Some(5));
    assert_eq!(s.toughness(cub), Some(5));
    assert_eq!(s.power(minstrel), Some(1));
    assert_eq!(s.power(theirs), Some(2));
}

fn ultimecia_at_end_step(graveyard: &[OracleId]) -> (GameState, Vec<ObjectId>) {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[ULTIMECIA_TIME_SORCERESS_ULTIMECIA_OMNIPOTENT])
        .battlefield(
            P0,
            &[ISLAND, ISLAND, ISLAND, ISLAND, SWAMP, SWAMP, SWAMP, SWAMP],
        )
        .graveyard(P0, graveyard)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.is_land())
        .map(|o| o.id)
        .collect();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    (resolve_top(&s), lands)
}

#[test]
fn ultimecia_pays_and_exiles_eight_to_transform_and_take_an_extra_turn() {
    let (s, lands) = ultimecia_at_end_step(&[ISLAND; 9]);
    let exiled: Vec<AdditionalCost> = s.player(P0).graveyard[..8]
        .iter()
        .map(|id| AdditionalCost::Exile(*id))
        .collect();
    let s = pay(
        &s,
        P0,
        Some(Payment {
            additional: exiled,
            ..Payment::tap(&lands)
        }),
    );
    let ultimecia = s
        .find_on_battlefield(P0, &ULTIMECIA_TIME_SORCERESS_ULTIMECIA_OMNIPOTENT)
        .unwrap();
    assert_eq!(face_name(&s, ultimecia), "Ultimecia, Omnipotent");
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert!(s.has_keyword(ultimecia, Keyword::Menace));
    assert_eq!(s.power(ultimecia), Some(7));
    // Time Compression.
    let s = resolve_top(&s);
    assert_eq!(s.turn.extra_turns.len(), 1);
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep);
    assert_eq!(s.turn.active_player, P0);
}

#[test]
fn ultimecia_needs_eight_cards_in_the_graveyard() {
    let (s, _) = ultimecia_at_end_step(&[ISLAND; 7]);
    assert!(s.pending.is_none(), "the cost can't be paid");
    let ultimecia = s
        .find_on_battlefield(P0, &ULTIMECIA_TIME_SORCERESS_ULTIMECIA_OMNIPOTENT)
        .unwrap();
    assert_eq!(face_name(&s, ultimecia), "Ultimecia, Time Sorceress");
}

#[test]
fn ultimecia_surveils_two_on_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ULTIMECIA_TIME_SORCERESS_ULTIMECIA_OMNIPOTENT])
        .library(P0, &[ISLAND, SWAMP, FOREST])
        .build();
    let ultimecia = s
        .find_on_battlefield(P0, &ULTIMECIA_TIME_SORCERESS_ULTIMECIA_OMNIPOTENT)
        .unwrap();
    let s = resolve_top(&attack(&s, P0, &[ultimecia], P1));
    let top = s.player(P0).library[..2].to_vec();
    let s = choose(&s, P0, top);
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(s.player(P0).library.len(), 1);
}

fn vivi_mana(
    s: &GameState,
    vivi: ObjectId,
    mana: Vec<ManaType>,
) -> Result<GameState, InvalidAction> {
    let index = s
        .abilities_of(vivi)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    activate(
        s,
        P0,
        vivi,
        index,
        vec![],
        Payment {
            additional: vec![AdditionalCost::ManaCombination {
                source: vivi,
                ability: index,
                mana,
            }],
            ..Payment::default()
        },
    )
}

#[test]
fn vivi_ornitier_adds_its_power_in_blue_and_red_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[VIVI_ORNITIER])
        .counters(P0, &VIVI_ORNITIER, CounterKind::PlusOnePlusOne, 2)
        .build();
    let vivi = s.find_on_battlefield(P0, &VIVI_ORNITIER).unwrap();
    assert!(
        vivi_mana(&s, vivi, vec![ManaType::Blue, ManaType::Green]).is_err(),
        "only {{U}} and/or {{R}}"
    );
    assert!(vivi_mana(&s, vivi, vec![ManaType::Blue]).is_err(), "X is 2");
    let s = vivi_mana(&s, vivi, vec![ManaType::Blue, ManaType::Red]).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert!(
        vivi_mana(&s, vivi, vec![ManaType::Red, ManaType::Red]).is_err(),
        "once each turn"
    );
}

#[test]
fn vivi_ornitier_mana_only_during_your_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[VIVI_ORNITIER])
        .counters(P0, &VIVI_ORNITIER, CounterKind::PlusOnePlusOne, 1)
        .build();
    let vivi = s.find_on_battlefield(P0, &VIVI_ORNITIER).unwrap();
    let s = act(&s, GameAction::pass(P1));
    assert!(vivi_mana(&s, vivi, vec![ManaType::Red]).is_err());
}

#[test]
fn vivi_ornitier_grows_and_pings_on_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[VIVI_ORNITIER])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let vivi = s.find_on_battlefield(P0, &VIVI_ORNITIER).unwrap();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.power(vivi), Some(1));
    assert_eq!(s.player(P1).life, 19);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
}

// ----- Ragnarok, Divine Deliverance -----------------------------------------

#[test]
fn ragnarok_dying_destroys_a_permanent_and_returns_a_nonlegendary_permanent_card() {
    let s = Scenario::new()
        .battlefield(P0, &[RAGNAROK_DIVINE_DELIVERANCE])
        .graveyard(P0, &[BEAR_CUB])
        .battlefield(P1, &[SIEGE_WURM])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let ragnarok = s
        .find_on_battlefield(P0, &RAGNAROK_DIVINE_DELIVERANCE)
        .unwrap();
    for keyword in [
        Keyword::Reach,
        Keyword::Vigilance,
        Keyword::Menace,
        Keyword::Trample,
        Keyword::Haste,
    ] {
        assert!(s.has_keyword(ragnarok, keyword));
    }
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(ragnarok)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    // Both its cards are in the graveyard; they're legendary, so only the
    // Bear Cub can be returned.
    assert!(s.find_in_graveyard(P0, &VANILLE_CHEERFUL_LCIE).is_some());
    assert!(s.find_in_graveyard(P0, &FANG_FEARLESS_LCIE).is_some());
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(wurm), Target::Object(bear)]);
    let s = resolve_top(&s);
    assert_eq!(s.find_on_battlefield(P1, &SIEGE_WURM), None);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

#[test]
fn ragnarok_cannot_return_a_legendary_card() {
    let s = Scenario::new()
        .battlefield(P0, &[RAGNAROK_DIVINE_DELIVERANCE])
        .battlefield(P1, &[SIEGE_WURM])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let ragnarok = s
        .find_on_battlefield(P0, &RAGNAROK_DIVINE_DELIVERANCE)
        .unwrap();
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(ragnarok)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    // Its only cards in the graveyard are Vanille and Fang, both legendary:
    // no legal second target, so the ability is removed (603.3d).
    assert!(s.stack.is_empty(), "{:?}", s.pending);
    assert!(s.find_on_battlefield(P1, &SIEGE_WURM).is_some());
}
