//! Behaviour tests for the colorless Antiquities (ATQ) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Golgothian Sylex: every Antiquities permanent, itself included, is
/// sacrificed by its controller.
#[test]
fn golgothian_sylex_sacrifices_antiquities_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[GOLGOTHIAN_SYLEX, GRIZZLY_BEARS])
        .battlefield(P1, &[ORNITHOPTER, URZAS_MINE, FOREST])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let id = s.find_on_battlefield(P0, &GOLGOTHIAN_SYLEX).unwrap();
    let s = resolve_top(&activate(&s, P0, id, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.battlefield.len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 2);
}

#[test]
fn urzas_miter_draws_unless_the_artifact_was_sacrificed() {
    let s = Scenario::new()
        .hand(P0, &[DISENCHANT])
        .battlefield(P0, &[URZAS_MITER, SOL_RING, BOTTLE_GNOMES])
        .library(P0, &[SHOCK])
        .mana(P0, ManaType::White, 5)
        .build();
    let ring = Target::Object(bf(&s, P0, &SOL_RING));
    let sacrificed = use_ability(&s, P0, &BOTTLE_GNOMES, "Sacrifice", vec![]).unwrap();
    assert_eq!(sacrificed.stack.len(), 1);
    let s = resolve_top(&cast(&s, P0, &DISENCHANT, vec![ring], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1);
    let s = pay(&resolve_top(&s), P0, Some(Payment::from_pool()));
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
}

/// The exiled creature comes back tapped, with its counters and Auras.
#[test]
fn tawnoss_coffin_returns_what_it_held() {
    let s = Scenario::new()
        .hand(P0, &[DISENCHANT])
        .battlefield(P0, &[TAWNOSS_COFFIN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P1, &HOLY_STRENGTH, P1, &GRIZZLY_BEARS)
        .counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .mana(P0, ManaType::White, 5)
        .build();
    let bears = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    let s = resolve_top(
        &use_ability(
            &s,
            P0,
            &TAWNOSS_COFFIN,
            "Exile target creature",
            vec![bears],
        )
        .unwrap(),
    );
    assert_eq!(exiled_owned_by(&s, P1).len(), 2);
    let coffin = Target::Object(bf(&s, P0, &TAWNOSS_COFFIN));
    let s = resolve_stack(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![coffin],
        Payment::from_pool(),
    ));
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(s.object(bears).unwrap().tapped);
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(6)));
}

#[test]
fn tawnoss_coffin_returns_the_creature_as_it_untaps() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[TAWNOSS_COFFIN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    let mut s = resolve_top(
        &use_ability(
            &s,
            P0,
            &TAWNOSS_COFFIN,
            "Exile target creature",
            vec![bears],
        )
        .unwrap(),
    );
    for _ in 0..60 {
        if !s.stack.is_empty() {
            break;
        }
        // "You may choose not to untap": it untaps.
        s = match &s.pending {
            Some(Decision::DeclareAttackers { .. } | Decision::DeclareBlockers { .. }) | None => {
                let mut game = Game { s };
                game.step_forward();
                game.s
            }
            Some(_) => choose(&s, P0, vec![bf(&s, P0, &TAWNOSS_COFFIN)]),
        };
    }
    assert_eq!((s.turn.active_player, s.turn.step), (P0, Step::Upkeep));
    let s = resolve_top(&s);
    assert!(s.object(bf(&s, P1, &GRIZZLY_BEARS)).unwrap().tapped);
}

/// Battering Ram has banding during its controller's combat, until end of
/// combat, and destroys the Walls that block it (or its band) then.
#[test]
fn battering_ram_bands_in_combat_and_breaks_walls() {
    let s = Scenario::new()
        .battlefield(P0, &[BATTERING_RAM, GRIZZLY_BEARS])
        .battlefield(P1, &[WALL_OF_STONE, HILL_GIANT])
        .build();
    let [ram, bears] = [&BATTERING_RAM, &GRIZZLY_BEARS].map(|c| bf(&s, P0, c));
    let [wall, giant] = [&WALL_OF_STONE, &HILL_GIANT].map(|c| bf(&s, P1, c));
    assert!(!s.has_keyword(ram, Keyword::Banding));
    let s = to_declare_attackers(&s);
    assert!(s.has_keyword(ram, Keyword::Banding));
    let attacked = attack_banding(&s, P0, &[ram, bears], &[&[ram, bears]], P1);
    let blockers = to_declare_blockers(&attacked);
    // The Wall blocks the bears, and so the Ram.
    let s = try_declare_blocks(&blockers, P1, &[(wall, bears), (giant, bears)]).unwrap();
    assert_eq!(s.stack.len(), 1, "one Wall");
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(
        s.has_keyword(ram, Keyword::Banding) || s.find_on_battlefield(P0, &BATTERING_RAM).is_none()
    );
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.find_on_battlefield(P1, &WALL_OF_STONE).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    // Unblocked, it lives, and has lost banding after combat.
    let s = advance_until(&attacked, |s| s.turn.step == Step::PostcombatMain);
    assert!(!s.has_keyword(ram, Keyword::Banding));
}

/// Mishra's War Machine: discard, or be dealt 3 and it taps; with no card
/// the damage can't be avoided, and with the damage prevented it stays
/// untapped.
#[test]
fn mishras_war_machine_wants_a_card() {
    let start = |hand: &[OracleId]| {
        let s = at_upkeep_of(
            Scenario::new()
                .battlefield(P0, &[MISHRAS_WAR_MACHINE])
                .hand(P0, hand)
                .mana(P0, ManaType::White, 3),
            P0,
        );
        assert_eq!(s.stack.len(), 1);
        s
    };
    let tapped = |s: &GameState| s.object(bf(s, P0, &MISHRAS_WAR_MACHINE)).unwrap().tapped;
    let s = resolve_top(&start(&[]));
    assert!(s.pending.is_none());
    assert_eq!((s.player(P0).life, tapped(&s)), (17, true));

    let asked = resolve_top(&start(&[FOREST]));
    let forest = asked.find_in_hand(P0, &FOREST).unwrap();
    let paid = choose(&asked, P0, vec![forest]);
    assert_eq!((paid.player(P0).life, tapped(&paid)), (20, false));
    assert_eq!(paid.player(P0).graveyard.len(), 1);
    let hurt = choose(&asked, P0, vec![]);
    assert_eq!((hurt.player(P0).life, tapped(&hurt)), (17, true));
    assert_eq!(hurt.player(P0).hand.len(), 1);
}

/// "If it deals damage to you this way, tap it": not when it's prevented.
#[test]
fn mishras_war_machine_stays_untapped_when_prevented() {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[MISHRAS_WAR_MACHINE])
            .card_in_hand(
                P0,
                CardDefinition::instant(OracleId::new("test-safe"), "Safe", "{0}").spell(
                    vec![],
                    DamageShield::to(DamageTo::Players(PlayerRef::Controller)).effect(),
                ),
            ),
        P0,
    );
    let safe = s.find_in_hand_named(P0, "Safe").unwrap();
    let s = resolve_top(&cast_from(&s, P0, safe, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 20);
    assert!(!s.object(bf(&s, P0, &MISHRAS_WAR_MACHINE)).unwrap().tapped);
}

/// Urza's Avenger: the ability is chosen as it resolves; it all lasts until
/// end of turn (its ruling).
#[test]
fn urzas_avenger_takes_an_ability_for_a_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[URZAS_AVENGER])
        .unknown_library(P1, 5)
        .build();
    let avenger = bf(&s, P0, &URZAS_AVENGER);
    let keywords = [
        Keyword::Banding,
        Keyword::Flying,
        Keyword::FirstStrike,
        Keyword::Trample,
    ];
    let has = |s: &GameState| keywords.map(|k| s.has_keyword(avenger, k));
    let take = |s: &GameState, i| {
        let s = use_ability(s, P0, &URZAS_AVENGER, "banding", vec![]).unwrap();
        option(&resolve_top(&s), P0, i)
    };
    for i in 0..4 {
        let s = take(&s, i);
        assert_eq!(pt(&s, avenger), (3, 3));
        assert_eq!(has(&s), [0, 1, 2, 3].map(|k| k == i));
    }
    let s = take(&take(&s, 0), 3);
    assert_eq!(pt(&s, avenger), (2, 2));
    assert_eq!(has(&s), [true, false, false, true]);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(pt(&s, avenger), (4, 4));
    assert_eq!(has(&s), [false; 4]);
}
