//! Behaviour tests for the multicolor Assassin's Creed (ACR) cards, each
//! checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn lore(s: &GameState, saga: ObjectId) -> u32 {
    s.object(saga).unwrap().counter(&CounterKind::lore())
}

/// A payment that taps these creatures to crew.
fn crewed_by(crew: &[ObjectId]) -> Payment {
    tapping(crew)
}

/// Crews `vehicle` with `crew`.
fn crew(s: &GameState, vehicle: ObjectId, crew: &[ObjectId]) -> GameState {
    let i = ability_index(s, vehicle, "Crew");
    resolve_top(&activate(s, P0, vehicle, i, vec![], crewed_by(crew)).unwrap())
}

/// `attackers` attack P1 unblocked: the postcombat main phase, with every
/// trigger resolved.
fn after_hit(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = attack(&to_declare_attackers(s), P0, attackers, P1);
    advance_until(&s, |s| s.turn.step == Step::PostcombatMain)
}

/// Whether the player may choose these targets for the pending trigger.
fn can_target(s: &GameState, targets: Vec<Target>) -> bool {
    let choice = GameAction::ChooseTargets {
        player: P0,
        targets,
    };
    apply(s, choice, &ApplyFlags::NONE).is_ok()
}

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents_controlled_by(player)
        .iter()
        .filter(|&&id| s.characteristics(id).unwrap().name == name)
        .count()
}

/// Achilles Davenport: "Freerunning {U}{B}" and "Other Assassins you control
/// get +1/+1."
#[test]
fn achilles_davenport_leads_your_assassins() {
    let s = Scenario::new()
        .battlefield(P0, &[ASSASSIN_INITIATE, GRIZZLY_BEARS])
        .battlefield(P1, &[ASSASSIN_INITIATE])
        .hand(P0, &[ACHILLES_DAVENPORT])
        .build();
    let initiate = bf(&s, P0, &ASSASSIN_INITIATE);
    let mut s = after_hit(&s, &[initiate]);
    s.players[0].mana_pool.add(ManaType::Blue, 1);
    s.players[0].mana_pool.add(ManaType::Black, 1);
    let freerunning = Payment {
        alternative: Some(AlternativeCost::Freerunning),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &ACHILLES_DAVENPORT, vec![], freerunning));
    assert_eq!(pt(&s, bf(&s, P0, &ACHILLES_DAVENPORT)), (3, 3));
    assert_eq!(pt(&s, initiate), (2, 2));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P1, &ASSASSIN_INITIATE)), (1, 1));
}

/// Adéwalé: "reveal the top six cards of your library. Put an Assassin,
/// Pirate, or Vehicle card from among them into your hand": one card, and
/// not optional.
#[test]
fn adewale_finds_an_assassin_pirate_or_vehicle() {
    let s = Scenario::new()
        .hand(P0, &[ADEWALE_BREAKER_OF_CHAINS])
        .library(
            P0,
            &[
                GRIZZLY_BEARS,
                SMUGGLERS_COPTER,
                FOREST,
                ASSASSIN_INITIATE,
                ISLAND,
                SWAMP,
                HAVI_THE_ALL_FATHER,
            ],
        )
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&play(&s, P0, &ADEWALE_BREAKER_OF_CHAINS, vec![]));
    let refuse = |objects| {
        let choice = GameAction::ChooseObjects {
            player: P0,
            objects,
        };
        assert!(apply(&s, choice, &ApplyFlags::NONE).is_err());
    };
    let copter = find_in_library(&s, P0, &SMUGGLERS_COPTER).unwrap();
    let initiate = find_in_library(&s, P0, &ASSASSIN_INITIATE).unwrap();
    refuse(vec![]);
    refuse(vec![copter, initiate]);
    refuse(vec![find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap()]);
    let s = choose(&s, P0, vec![copter]);
    assert!(s.find_in_hand(P0, &SMUGGLERS_COPTER).is_some());
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 6);
    let havi = find_in_library(&s, P0, &HAVI_THE_ALL_FATHER).unwrap();
    assert_eq!(library.first(), Some(&havi), "the rest go to the bottom");
}

/// Adéwalé: "Whenever a Vehicle you control deals combat damage to a player,
/// you may return this card from your graveyard to your hand."
#[test]
fn adewale_returns_when_a_vehicle_connects() {
    let s = Scenario::new()
        .battlefield(P0, &[AETHERSPHERE_HARVESTER, GRIZZLY_BEARS])
        .graveyard(P0, &[ADEWALE_BREAKER_OF_CHAINS])
        .build();
    let harvester = bf(&s, P0, &AETHERSPHERE_HARVESTER);
    let s = crew(&s, harvester, &[bf(&s, P0, &GRIZZLY_BEARS)]);
    let s = resolve_top(&hit_unblocked(&s, harvester));
    let stayed = option(&s, P0, 0);
    assert!(
        stayed
            .find_in_graveyard(P0, &ADEWALE_BREAKER_OF_CHAINS)
            .is_some()
    );
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &ADEWALE_BREAKER_OF_CHAINS).is_some());
}

/// Altaïr attacks with these cards in P0's graveyard, `target` chosen; the
/// trigger resolved.
fn altair_attacks(s: &GameState, target: Option<&OracleId>) -> GameState {
    let altair = bf(s, P0, &ALTAIR_IBN_LAAHAD);
    let s = attack(&to_declare_attackers(s), P0, &[altair], P1);
    let targets = target
        .map(|t| Target::Object(s.find_in_graveyard(P0, t).unwrap()))
        .into_iter()
        .collect();
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, targets)
    } else {
        s
    };
    resolve_top(&s)
}

/// Altaïr: "exile up to one target Assassin creature card from your
/// graveyard with a memory counter on it. Then for each creature card you
/// own in exile with a memory counter on it, create a tapped and attacking
/// token that's a copy of it. Exile those tokens at end of combat."
#[test]
fn altair_relives_memories() {
    let memory = CounterKind::Named("memory".into());
    let s = Scenario::new()
        .battlefield(P0, &[ALTAIR_IBN_LAAHAD])
        .graveyard(P0, &[BROTHERHOOD_PATRIARCH, GRIZZLY_BEARS])
        .exile(P0, &[BEAR_CUB, SILVERCOAT_LION])
        .counters(P0, &BEAR_CUB, memory.clone(), 1)
        .build();
    let s = altair_attacks(&s, Some(&BROTHERHOOD_PATRIARCH));
    let remembered = exiled(&s, &BROTHERHOOD_PATRIARCH);
    assert_eq!(s.object(remembered).unwrap().counter(&memory), 1);
    // A copy of each creature card with a memory counter, this exile's or
    // not.
    for card in [&BROTHERHOOD_PATRIARCH, &BEAR_CUB] {
        assert!(s.object(bf(&s, P0, card)).unwrap().tapped);
    }
    assert!(s.find_on_battlefield(P0, &SILVERCOAT_LION).is_none());
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 20 - 3 - 4 - 2);
    assert!(s.find_on_battlefield(P0, &BROTHERHOOD_PATRIARCH).is_none());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    // Exiled, not dead: the Patriarch's token drained nobody.
    assert_eq!(s.player(P0).life, 20);
}

/// Altaïr with no target: the cards remembered earlier still make tokens.
#[test]
fn altair_without_a_target_still_makes_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[ALTAIR_IBN_LAAHAD])
        .graveyard(P0, &[ASSASSIN_INITIATE])
        .exile(P0, &[BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::Named("memory".into()), 1)
        .build();
    let s = altair_attacks(&s, None);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &ASSASSIN_INITIATE).is_some());
}

/// Arbaaz Mir: "Whenever Arbaaz Mir or another nontoken historic permanent
/// you control enters, Arbaaz Mir deals 1 damage to each opponent and you
/// gain 1 life."
#[test]
fn arbaaz_mir_triggers_on_historic_permanents() {
    let lives = |s: &GameState| (s.player(P0).life, s.player(P1).life);
    let s = Scenario::new()
        .hand(
            P0,
            &[ARBAAZ_MIR, MEMNITE, HISTORY_OF_BENALIA, SILVERCOAT_LION],
        )
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 6)
        .build();
    let s = resolve_stack(&play(&s, P0, &ARBAAZ_MIR, vec![]));
    assert_eq!(lives(&s), (21, 19));
    let s = resolve_stack(&play(&s, P0, &MEMNITE, vec![]));
    assert_eq!(lives(&s), (22, 18));
    let s = resolve_stack(&play(&s, P0, &SILVERCOAT_LION, vec![]));
    assert_eq!(lives(&s), (22, 18));
    let s = resolve_stack(&play(&s, P0, &HISTORY_OF_BENALIA, vec![]));
    assert_eq!(lives(&s), (23, 17));
}

/// Arbaaz Mir doesn't trigger on a historic token (a Treasure).
#[test]
fn arbaaz_mir_ignores_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[ARBAAZ_MIR])
        .hand(P0, &[PETTY_LARCENY])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = play(&s, P0, &PETTY_LARCENY, vec![Target::Player(P1)]);
    assert_eq!(count_named(&s, P0, "Treasure Token"), 1);
    assert!(s.stack.is_empty());
}

/// Arno Dorian: "Other Assassins you control get +2/+0."
#[test]
fn arno_dorian_sharpens_other_assassins() {
    let s = Scenario::new()
        .battlefield(P0, &[ARNO_DORIAN, ASSASSIN_INITIATE, GRIZZLY_BEARS])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &ARNO_DORIAN)), (3, 3));
    assert_eq!(pt(&s, bf(&s, P0, &ASSASSIN_INITIATE)), (3, 1));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
}

fn auditore_ambush() -> GameState {
    Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[AUDITORE_AMBUSH])
        .library(P0, &[FOREST, EZIO_BLADE_OF_VENGEANCE, ISLAND])
        .library(P1, &[EZIO_BLADE_OF_VENGEANCE])
        .graveyard(P1, &[EZIO_BLADE_OF_VENGEANCE])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 2)
        .build()
}

/// Casts Auditore Ambush with these modes and resolves it.
fn ambush(s: &GameState, modes: Vec<usize>, targets: Vec<Target>) -> GameState {
    let card = s.find_in_hand(P0, &AUDITORE_AMBUSH).unwrap();
    let cast = GameAction::cast(P0, card)
        .modes(modes)
        .targets(targets)
        .payment(Payment::from_pool());
    resolve_top(&act(s, cast.build()))
}

/// Auditore Ambush, both modes on yourself: the creature returns, and you
/// search your library for Ezio, Blade of Vengeance.
#[test]
fn auditore_ambush_both_modes() {
    let s = auditore_ambush();
    let bears = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    let s = ambush(&s, vec![0, 1], vec![bears, Target::Player(P0)]);
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    let s = option(&s, P0, 0);
    let ezio = find_in_library(&s, P0, &EZIO_BLADE_OF_VENGEANCE).unwrap();
    let s = choose(&s, P0, vec![ezio]);
    assert!(s.find_in_hand(P0, &EZIO_BLADE_OF_VENGEANCE).is_some());
}

/// Auditore Ambush: "Target player searches their library and/or graveyard":
/// the choices are that player's, and only from their own zones.
#[test]
fn auditore_ambush_the_target_player_searches() {
    let s = ambush(&auditore_ambush(), vec![1], vec![Target::Player(P1)]);
    let not_yours = GameAction::ChooseOption {
        player: P0,
        option: 1,
    };
    assert!(apply(&s, not_yours, &ApplyFlags::NONE).is_err());
    // Their graveyard alone: the library isn't shuffled or searched.
    let s = option(&s, P1, 1);
    let ezio = s.find_in_graveyard(P1, &EZIO_BLADE_OF_VENGEANCE).unwrap();
    let s = choose(&s, P1, vec![ezio]);
    assert!(s.find_in_hand(P1, &EZIO_BLADE_OF_VENGEANCE).is_some());
    assert_eq!(s.player(P1).library.len(), 1);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Basim Ibn Ishaq: "Whenever you cast a historic spell, draw a card. Basim
/// Ibn Ishaq can't be blocked this turn. This ability triggers only once
/// each turn." Then he grows by connecting.
#[test]
fn basim_slips_past_after_a_historic_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[BASIM_IBN_ISHAQ])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MEMNITE, ORNITHOPTER, SHOCK])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let basim = bf(&s, P0, &BASIM_IBN_ISHAQ);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    // Without the trigger he can be blocked.
    let blockable = attack(&to_declare_attackers(&s), P0, &[basim], P1);
    let blockable = to_declare_blockers(&blockable);
    assert!(try_declare_blocks(&blockable, P1, &[(bears, basim)]).is_ok());
    let s = cast(&s, P0, &MEMNITE, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).library.len(), 2);
    let s = cast(&s, P0, &ORNITHOPTER, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "once each turn");
    let s = resolve_stack(&s);
    let s = attack(&to_declare_attackers(&s), P0, &[basim], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
            || s.turn.step == Step::CombatDamage
    });
    assert!(try_declare_blocks(&s, P1, &[(bears, basim)]).is_err());
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(pt(&s, basim), (3, 3));
}

/// Bayek of Siwa: "During your turn, other historic creatures you control
/// have double strike."
#[test]
fn bayek_gives_historic_creatures_double_strike_on_your_turn() {
    let on_turn_of = |player| {
        let s = Scenario::new()
            .active_player(player)
            .battlefield(P0, &[BAYEK_OF_SIWA, MEMNITE, GRIZZLY_BEARS])
            .battlefield(P1, &[MEMNITE])
            .build();
        let has = |p, c: &OracleId| s.has_keyword(bf(&s, p, c), Keyword::DoubleStrike);
        [
            has(P0, &BAYEK_OF_SIWA),
            has(P0, &MEMNITE),
            has(P0, &GRIZZLY_BEARS),
            has(P1, &MEMNITE),
        ]
    };
    assert_eq!(on_turn_of(P0), [true, true, false, false]);
    assert_eq!(on_turn_of(P1), [true, false, false, false]);
}

/// Bureau Headmaster: Equipment spells and equip abilities cost {1} less,
/// other artifacts don't.
#[test]
fn bureau_headmaster_discounts_equipment() {
    let s = Scenario::new()
        .battlefield(P0, &[BUREAU_HEADMASTER, BONESPLITTER])
        .hand(P0, &[LEONIN_SCIMITAR, SOL_RING])
        .build();
    let headmaster = Target::Object(bf(&s, P0, &BUREAU_HEADMASTER));
    assert!(try_cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()).is_err());
    let s = play(&s, P0, &LEONIN_SCIMITAR, vec![]);
    for equipment in [&LEONIN_SCIMITAR, &BONESPLITTER] {
        let id = bf(&s, P0, equipment);
        let i = s
            .abilities_of(id)
            .iter()
            .position(|a| matches!(a, Ability::Equip(_)))
            .unwrap();
        let s = activate(&s, P0, id, i, vec![headmaster], Payment::from_pool()).unwrap();
        assert!(pt(&resolve_top(&s), bf(&s, P0, &BUREAU_HEADMASTER)).0 > 2);
    }
}

/// Cleopatra, Allies: "put a +1/+1 counter on each of up to two other target
/// legendary creatures."
#[test]
fn cleopatra_supports_her_allies() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                CLEOPATRA_EXILED_PHARAOH,
                ISAMARU_HOUND_OF_KONDA,
                GRIZZLY_BEARS,
            ],
        )
        .battlefield(P1, &[YARGLE_GLUTTON_OF_URBORG])
        .build();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let object = |p, c: &OracleId| Target::Object(bf(&s, p, c));
    let isamaru = object(P0, &ISAMARU_HOUND_OF_KONDA);
    let yargle = object(P1, &YARGLE_GLUTTON_OF_URBORG);
    assert!(!can_target(&s, vec![object(P0, &CLEOPATRA_EXILED_PHARAOH)]));
    assert!(!can_target(&s, vec![object(P0, &GRIZZLY_BEARS)]));
    assert!(can_target(&s, vec![]));
    let s = resolve_top(&choose_targets(&s, P0, vec![isamaru, yargle]));
    assert_eq!(pt(&s, bf(&s, P0, &ISAMARU_HOUND_OF_KONDA)), (3, 3));
    assert_eq!(pt(&s, bf(&s, P1, &YARGLE_GLUTTON_OF_URBORG)), (10, 4));
}

/// Cleopatra, Betrayal: "Whenever a legendary creature with counters on it
/// dies, draw a card for each counter on it. You lose 2 life": counters of
/// every kind, whoever controlled it, 2 life once.
#[test]
fn cleopatra_profits_from_a_marked_legend() {
    let kill = |card: OracleId, counters: bool| {
        let mut s = Scenario::new()
            .battlefield(P0, &[CLEOPATRA_EXILED_PHARAOH])
            .battlefield(P1, std::slice::from_ref(&card))
            .hand(P0, &[MURDER])
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Black, 3);
        if counters {
            s = s
                .counters(P1, &card, CounterKind::PlusOnePlusOne, 2)
                .counters(P1, &card, CounterKind::Named("bounty".into()), 1);
        }
        let s = s.build();
        let id = bf(&s, P1, &card);
        let s = resolve_stack(&play(&s, P0, &MURDER, vec![Target::Object(id)]));
        (s.player(P0).hand.len(), s.player(P0).life)
    };
    assert_eq!(kill(ISAMARU_HOUND_OF_KONDA, true), (3, 18));
    assert_eq!(kill(ISAMARU_HOUND_OF_KONDA, false), (0, 20));
    assert_eq!(kill(GRIZZLY_BEARS, true), (0, 20));
}

/// Edward Kenway: "create a Treasure token for each tapped Assassin, Pirate,
/// and/or Vehicle you control": an Assassin Pirate counts once.
#[test]
fn edward_kenway_counts_each_tapped_permanent_once() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[EDWARD_KENWAY, SMUGGLERS_COPTER, GRIZZLY_BEARS])
        .battlefield(P0, &[ASSASSIN_INITIATE])
        .battlefield_tapped(P1, &[ASSASSIN_INITIATE])
        .build();
    let s = through_end_step(&s);
    assert_eq!(count_named(&s, P0, "Treasure Token"), 2);
}

/// Edward Kenway: "Whenever a Vehicle you control deals combat damage to a
/// player, look at the top card of that player's library, then exile it face
/// down. You may play that card for as long as it remains exiled": for its
/// own mana, and only you may look.
#[test]
fn edward_kenway_plunders_with_a_vehicle() {
    let s = Scenario::new()
        .battlefield(P0, &[EDWARD_KENWAY, AETHERSPHERE_HARVESTER])
        .library(P1, &[GRIZZLY_BEARS, FOREST])
        .build();
    let harvester = bf(&s, P0, &AETHERSPHERE_HARVESTER);
    let s = crew(&s, harvester, &[bf(&s, P0, &EDWARD_KENWAY)]);
    let mut s = after_hit(&s, &[harvester]);
    let taken = exiled_owned_by(&s, P1);
    assert_eq!(taken.len(), 1);
    assert!(s.visible_to(taken[0], P0) && !s.visible_to(taken[0], P1));
    let mut red = s.clone();
    red.players[0].mana_pool.add(ManaType::Red, 2);
    assert!(cast_from(&red, P0, taken[0], vec![], Payment::from_pool()).is_err());
    s.players[0].mana_pool.add(ManaType::Green, 2);
    let s = resolve_top(&cast_from(&s, P0, taken[0], vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Eivor, Battle-Ready: "it deals damage equal to the number of Equipment
/// you control to each opponent."
#[test]
fn eivor_battle_ready_counts_your_equipment() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[EIVOR_BATTLE_READY, BONESPLITTER, LEONIN_SCIMITAR])
        .battlefield(P1, &[BONESPLITTER])
        .build();
    let s = resolve_top(&attack(&s, P0, &[bf(&s, P0, &EIVOR_BATTLE_READY)], P1));
    assert_eq!(s.player(P1).life, 18);
}

/// Eivor, Wolf-Kissed: "you mill that many cards. You may put a Saga card
/// and/or a land card from among them onto the battlefield": not two lands,
/// nor a card that was already in the graveyard.
#[test]
fn eivor_wolf_kissed_plays_a_milled_saga_and_land() {
    let s = Scenario::new()
        .battlefield(P0, &[EIVOR_WOLF_KISSED])
        .library(
            P0,
            &[
                FOREST,
                HISTORY_OF_BENALIA,
                ISLAND,
                GRIZZLY_BEARS,
                SHOCK,
                SHOCK,
                SHOCK,
                SHOCK,
            ],
        )
        .graveyard(P0, &[SWAMP])
        .build();
    let s = resolve_top(&hit_unblocked(&s, bf(&s, P0, &EIVOR_WOLF_KISSED)));
    assert_eq!(s.player(P0).library.len(), 1);
    let card = |c: &OracleId| s.find_in_graveyard(P0, c).unwrap();
    let (saga, forest) = (card(&HISTORY_OF_BENALIA), card(&FOREST));
    for wrong in [
        vec![forest, card(&ISLAND)],
        vec![card(&SWAMP)],
        vec![card(&GRIZZLY_BEARS)],
    ] {
        let choice = GameAction::ChooseObjects {
            player: P0,
            objects: wrong,
        };
        assert!(apply(&s, choice, &ApplyFlags::NONE).is_err());
    }
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_on_battlefield(P0, &FOREST).is_none());
    let s = choose(&s, P0, vec![saga, forest]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(s.find_on_battlefield(P0, &HISTORY_OF_BENALIA).is_some());
}

/// Ezio, Blade of Vengeance: "Whenever an Assassin you control deals combat
/// damage to a player, draw a card": one for each.
#[test]
fn ezio_blade_of_vengeance_draws_per_assassin() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[EZIO_BLADE_OF_VENGEANCE, ASSASSIN_INITIATE, GRIZZLY_BEARS],
        )
        .unknown_library(P0, 5)
        .build();
    let attackers = [EZIO_BLADE_OF_VENGEANCE, ASSASSIN_INITIATE, GRIZZLY_BEARS];
    let s = after_hit(&s, &attackers.map(|c| bf(&s, P0, &c)));
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Ezio, Brash Novice: "As long as Ezio has two or more counters on it, it
/// has first strike and is an Assassin in addition to its other types":
/// counters of any kind.
#[test]
fn ezio_brash_novice_becomes_an_assassin() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[EZIO_BRASH_NOVICE])
        .counters(
            P0,
            &EZIO_BRASH_NOVICE,
            CounterKind::Named("bounty".into()),
            1,
        )
        .build();
    let ezio = bf(&s, P0, &EZIO_BRASH_NOVICE);
    let assassin = |s: &GameState| {
        let c = s.characteristics(ezio).unwrap();
        assert!(c.has_subtype("Human"));
        assert_eq!(
            c.has_subtype("Assassin"),
            s.has_keyword(ezio, Keyword::FirstStrike)
        );
        c.has_subtype("Assassin")
    };
    assert!(!assassin(&s));
    let s = resolve_top(&attack(&s, P0, &[ezio], P1));
    assert_eq!(pt(&s, ezio), (2, 2));
    assert!(assassin(&s));
}

/// Havi: "indestructible as long as there are four or more historic cards in
/// your graveyard."
#[test]
fn havi_is_indestructible_with_four_historic_cards() {
    let with = |extra: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[HAVI_THE_ALL_FATHER])
            .graveyard(P0, &[MEMNITE, HISTORY_OF_BENALIA, ISAMARU_HOUND_OF_KONDA])
            .graveyard(P0, &[extra])
            .graveyard(P1, &[MEMNITE])
            .build();
        s.has_keyword(bf(&s, P0, &HAVI_THE_ALL_FATHER), Keyword::Indestructible)
    };
    assert!(with(SOL_RING));
    assert!(!with(GRIZZLY_BEARS));
}

/// Havi, Sage Project: "Whenever Havi or another legendary creature you
/// control dies, return target legendary creature card with lesser mana
/// value from your graveyard to the battlefield tapped."
#[test]
fn havi_trades_a_legend_for_a_lesser_one() {
    let s = Scenario::new()
        .battlefield(P0, &[HAVI_THE_ALL_FATHER, ARBAAZ_MIR, GRIZZLY_BEARS])
        .graveyard(P0, &[ISAMARU_HOUND_OF_KONDA, BASIM_IBN_ISHAQ, MEMNITE])
        .hand(P0, &[MURDER, MURDER])
        .mana(P0, ManaType::Black, 6)
        .build();
    let murder = |s: &GameState, c: &OracleId| {
        let id = Target::Object(bf(s, P0, c));
        play(s, P0, &MURDER, vec![id])
    };
    let s = murder(&s, &GRIZZLY_BEARS);
    assert!(s.stack.is_empty() && s.pending.is_none());
    let s = murder(&s, &ARBAAZ_MIR);
    let card = |c: &OracleId| Target::Object(s.find_in_graveyard(P0, c).unwrap());
    // Mana value 2: not another 2, nor a nonlegendary creature.
    assert!(!can_target(&s, vec![card(&BASIM_IBN_ISHAQ)]));
    assert!(!can_target(&s, vec![card(&ARBAAZ_MIR)]));
    assert!(!can_target(&s, vec![card(&MEMNITE)]));
    let s = resolve_top(&choose_targets(&s, P0, vec![card(&ISAMARU_HOUND_OF_KONDA)]));
    let isamaru = bf(&s, P0, &ISAMARU_HOUND_OF_KONDA);
    assert!(s.object(isamaru).unwrap().tapped);
}

/// Haytham Kenway: "Other Knights you control get +2/+2 and have protection
/// from Assassins."
#[test]
fn haytham_kenway_protects_knights_from_assassins() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HAYTHAM_KENWAY, KNIGHT_OF_GRACE, GRIZZLY_BEARS])
        .battlefield(P1, &[POISON_BLADE_MENTOR, SILVERCOAT_LION])
        .build();
    let (haytham, knight) = (bf(&s, P0, &HAYTHAM_KENWAY), bf(&s, P0, &KNIGHT_OF_GRACE));
    assert_eq!(pt(&s, haytham), (3, 3));
    // Knight of Grace is a 3/2 beside the Mentor, a black permanent.
    assert_eq!(pt(&s, knight), (5, 4));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
    // The Assassin's deathtouch damage to them is prevented.
    let (mentor, lion) = (
        bf(&s, P1, &POISON_BLADE_MENTOR),
        bf(&s, P1, &SILVERCOAT_LION),
    );
    let s = attack(&s, P1, &[mentor, lion], P0);
    let s = to_declare_blockers(&s);
    let s = try_declare_blocks(&s, P0, &[(knight, mentor), (haytham, lion)]).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.object(knight).unwrap().damage, 0);
    assert_eq!(s.object(haytham).unwrap().damage, 2);
    assert!(s.find_on_battlefield(P1, &POISON_BLADE_MENTOR).is_none());
}

/// Haytham Kenway: "for each opponent, exile up to one target creature that
/// player controls until Haytham Kenway leaves the battlefield."
#[test]
fn haytham_kenway_holds_a_creature_until_he_leaves() {
    let s = Scenario::new()
        .battlefield(P0, &[SILVERCOAT_LION])
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .hand(P0, &[HAYTHAM_KENWAY, MURDER])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = play(&s, P0, &HAYTHAM_KENWAY, vec![]);
    let object = |p, c: &OracleId| Target::Object(bf(&s, p, c));
    let bears = object(P1, &GRIZZLY_BEARS);
    assert!(can_target(&s, vec![]));
    assert!(!can_target(&s, vec![object(P0, &SILVERCOAT_LION)]));
    assert!(!can_target(&s, vec![bears, object(P1, &BEAR_CUB)]));
    let s = resolve_top(&choose_targets(&s, P0, vec![bears]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let haytham = Target::Object(bf(&s, P0, &HAYTHAM_KENWAY));
    let s = play(&s, P0, &MURDER, vec![haytham]);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Jackdaw, with `hand` in P0's hand, connects; its trigger resolved.
fn jackdaw_hits(hand: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[JACKDAW, SOL_RING, ARNO_DORIAN])
        .hand(P0, hand)
        .unknown_library(P0, 5)
        .build();
    let jackdaw = bf(&s, P0, &JACKDAW);
    let s = crew(&s, jackdaw, &[bf(&s, P0, &ARNO_DORIAN)]);
    resolve_top(&hit_unblocked(&s, jackdaw))
}

/// Jackdaw: "you may discard your hand. If you do, draw a card for each
/// artifact you control", and with no hand too (its ruling).
#[test]
fn jackdaw_refills_your_hand() {
    let s = jackdaw_hits(&[GRIZZLY_BEARS]);
    assert_eq!(s.player(P1).life, 16);
    let kept = option(&s, P0, 0);
    assert!(kept.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(kept.player(P0).hand.len(), 1);
    let s = option(&s, P0, 1);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
    let s = option(&jackdaw_hits(&[]), P0, 1);
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// A runtime card with this name: "a card named [name]" is all the search
/// asks.
fn relic(name: &str) -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-relic"), name, "{4}").legendary()
}

/// Kassandra: "search your graveyard, hand, and library for a card named The
/// Spear of Leonidas, put it onto the battlefield, then shuffle", from any of
/// them.
#[test]
fn kassandra_fetches_the_spear_from_anywhere() {
    let name = "The Spear of Leonidas";
    let base = || {
        Scenario::new()
            .hand(P0, &[KASSANDRA_EAGLE_BEARER])
            .unknown_library(P0, 3)
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::White, 1)
    };
    for s in [
        base().card_in_graveyard(P0, relic(name)),
        base().card_in_hand(P0, relic(name)),
        base().card_in_library(P0, relic(name)),
    ] {
        let s = s.build();
        let s = resolve_top(&play(&s, P0, &KASSANDRA_EAGLE_BEARER, vec![]));
        let spear = s
            .find_in_hand_named(P0, name)
            .into_iter()
            .chain(
                s.player(P0)
                    .library
                    .iter()
                    .chain(&s.player(P0).graveyard)
                    .copied(),
            )
            .find(|&id| s.object(id).unwrap().card.name == name)
            .unwrap();
        let s = choose(&s, P0, vec![spear]);
        assert!(s.find_on_battlefield_named(P0, name).is_some());
    }
}

/// Kassandra: "Whenever a creature you control with a legendary Equipment
/// attached to it deals combat damage to a player, draw a card."
#[test]
fn kassandra_draws_with_a_legendary_equipment() {
    let hit = |equipment: &OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[KASSANDRA_EAGLE_BEARER, GRIZZLY_BEARS])
            .attached(P0, equipment, P0, &GRIZZLY_BEARS)
            .unknown_library(P0, 5)
            .build();
        let attackers = [KASSANDRA_EAGLE_BEARER, GRIZZLY_BEARS];
        let s = after_hit(&s, &attackers.map(|c| bf(&s, P0, &c)));
        s.player(P0).hand.len()
    };
    assert_eq!(hit(&SHADOWSPEAR), 1);
    assert_eq!(hit(&BONESPLITTER), 0);
}

/// Lydia Frye: "can't be blocked by creatures with power 3 or greater", and
/// "surveil X, where X is the number of tapped Assassins you control."
#[test]
fn lydia_frye_evades_and_surveils() {
    let s = Scenario::new()
        .battlefield(P0, &[LYDIA_FRYE])
        .battlefield_tapped(P0, &[ASSASSIN_INITIATE, GRIZZLY_BEARS])
        .battlefield(P0, &[POISON_BLADE_MENTOR])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .unknown_library(P0, 5)
        .build();
    let lydia = bf(&s, P0, &LYDIA_FRYE);
    let s = attack(&to_declare_attackers(&s), P0, &[lydia], P1);
    let s = to_declare_blockers(&s);
    let blocks = |c: &OracleId| try_declare_blocks(&s, P1, &[(bf(&s, P1, c), lydia)]);
    assert!(blocks(&HILL_GIANT).is_err());
    assert!(blocks(&GRIZZLY_BEARS).is_ok());
    let s = through_end_step(&try_declare_blocks(&s, P1, &[]).unwrap());
    // Lydia and the Initiate.
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Surveil { looked, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a surveil, got {:?}", s.pending);
    };
    assert_eq!(looked.len(), 2);
}

/// Mary Read and Anne Bonny: "Whenever you discard an Island, Pirate, or
/// Vehicle card, create a tapped Treasure token": once for a Pirate card,
/// not for a Forest.
#[test]
fn mary_read_and_anne_bonny_turn_discards_into_treasure() {
    let discard = |card: &OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[MARY_READ_AND_ANNE_BONNY])
            .hand(P0, std::slice::from_ref(card))
            .unknown_library(P0, 2)
            .build();
        let s = use_ability(&s, P0, &MARY_READ_AND_ANNE_BONNY, "Draw a card", vec![]);
        let s = resolve_top(&s.unwrap());
        let id = s.find_in_hand(P0, card).unwrap();
        let s = resolve_stack(&choose(&s, P0, vec![id]));
        let treasure = s.find_on_battlefield_named(P0, "Treasure Token");
        assert!(treasure.is_none_or(|t| s.object(t).unwrap().tapped));
        count_named(&s, P0, "Treasure Token")
    };
    assert_eq!(discard(&ISLAND), 1);
    assert_eq!(discard(&EDWARD_KENWAY), 1);
    assert_eq!(discard(&SMUGGLERS_COPTER), 1);
    assert_eq!(discard(&FOREST), 0);
}

/// Raven Clan War-Axe: "you may search your library and/or graveyard for a
/// card named Eivor, Battle-Ready"; "Equipped creature gets +2/+0 and has
/// trample."
#[test]
fn raven_clan_war_axe_calls_eivor() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[RAVEN_CLAN_WAR_AXE])
        .library(P0, &[FOREST, EIVOR_BATTLE_READY, EIVOR_WOLF_KISSED])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&play(&s, P0, &RAVEN_CLAN_WAR_AXE, vec![]));
    let declined = option(&s, P0, 0);
    assert!(declined.player(P0).hand.is_empty() && declined.pending.is_none());
    let s = option(&option(&s, P0, 1), P0, 0);
    let eivor = |c: &OracleId| find_in_library(&s, P0, c).unwrap();
    let wrong = GameAction::ChooseObjects {
        player: P0,
        objects: vec![eivor(&EIVOR_WOLF_KISSED)],
    };
    assert!(apply(&s, wrong, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![eivor(&EIVOR_BATTLE_READY)]);
    assert!(s.find_in_hand(P0, &EIVOR_BATTLE_READY).is_some());
    let axe = bf(&s, P0, &RAVEN_CLAN_WAR_AXE);
    let equip = s
        .abilities_of(axe)
        .iter()
        .position(|a| matches!(a, Ability::Equip(_)))
        .unwrap();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let target = vec![Target::Object(bears)];
    let s = resolve_top(&activate(&s, P0, axe, equip, target, Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, bears), (4, 2));
    assert!(s.has_keyword(bears, Keyword::Trample));
}

/// Shao Jun, Leap Strike: "During your turn, Shao Jun has flying and first
/// strike." Rope Dart: tap two untapped artifacts, one that came this turn
/// too, for 1 damage to each opponent.
#[test]
fn shao_jun_leaps_and_throws() {
    let on_turn_of = |player| {
        let s = Scenario::new()
            .active_player(player)
            .battlefield(P0, &[SHAO_JUN])
            .build();
        let id = bf(&s, P0, &SHAO_JUN);
        [Keyword::Flying, Keyword::FirstStrike].map(|k| s.has_keyword(id, k))
    };
    assert_eq!(on_turn_of(P0), [true, true]);
    assert_eq!(on_turn_of(P1), [false, false]);
    let s = Scenario::new()
        .battlefield(P0, &[SHAO_JUN, SOL_RING])
        .hand(P0, &[MEMNITE])
        .build();
    let s = play(&s, P0, &MEMNITE, vec![]);
    let (shao, ring, memnite) = (
        bf(&s, P0, &SHAO_JUN),
        bf(&s, P0, &SOL_RING),
        bf(&s, P0, &MEMNITE),
    );
    let i = ability_index(&s, shao, "Rope Dart");
    let throw = |s: &GameState, with: &[ObjectId]| activate(s, P0, shao, i, vec![], tapping(with));
    assert!(throw(&s, &[ring]).is_err());
    let s = resolve_top(&throw(&s, &[ring, memnite]).unwrap());
    assert_eq!(s.player(P1).life, 19);
    assert!(throw(&s, &[ring, memnite]).is_err());
}

/// Shaun & Rebecca: "search your graveyard, hand, and library for a card
/// named The Animus and put it onto the battlefield."
#[test]
fn shaun_and_rebecca_bring_the_animus() {
    let s = Scenario::new()
        .hand(P0, &[SHAUN_REBECCA_AGENTS])
        .card_in_graveyard(P0, relic("The Animus"))
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&play(&s, P0, &SHAUN_REBECCA_AGENTS, vec![]));
    let animus = s.player(P0).graveyard[0];
    let s = choose(&s, P0, vec![animus]);
    assert!(s.find_on_battlefield_named(P0, "The Animus").is_some());
}

/// Shaun & Rebecca: "{T}: Add {C}. When you do, mill two cards": a mana
/// ability, whose reflexive trigger uses the stack, above the spell it paid
/// for.
#[test]
fn shaun_and_rebecca_mill_after_the_spell_is_cast() {
    let s = Scenario::new()
        .battlefield(P0, &[SHAUN_REBECCA_AGENTS])
        .hand(P0, &[SOL_RING])
        .unknown_library(P0, 3)
        .build();
    let agents = bf(&s, P0, &SHAUN_REBECCA_AGENTS);
    let mana_ability = s
        .abilities_of(agents)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let payment = Payment {
        mana_sources: vec![ManaSource::new(agents, mana_ability, None)],
        ..Payment::default()
    };
    let s = cast(&s, P0, &SOL_RING, vec![], payment);
    assert_eq!(s.stack.len(), 2);
    assert_eq!(s.player(P0).library.len(), 3);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).library.len(), 1);
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_none());
}

fn sigurd_attacks() -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[SIGURD_JARL_OF_RAVENSTHORPE, GRIZZLY_BEARS])
        .battlefield(P0, &[HISTORY_OF_BENALIA, MOUNTAIN])
        .battlefield(P1, &[HISTORY_OF_BENALIA])
        .build();
    let sigurd = bf(&s, P0, &SIGURD_JARL_OF_RAVENSTHORPE);
    let saga = bf(&s, P0, &HISTORY_OF_BENALIA);
    let i = ability_index(&s, sigurd, "Boast");
    let mountain = Payment::tap(&[bf(&s, P0, &MOUNTAIN)]);
    let boast = |s: &GameState, saga| {
        let target = vec![Target::Object(saga)];
        activate(s, P0, sigurd, i, target, mountain.clone())
    };
    assert!(boast(&s, saga).is_err(), "it hasn't attacked");
    let s = attack(&to_declare_attackers(&s), P0, &[sigurd], P1);
    assert!(boast(&s, bf(&s, P1, &HISTORY_OF_BENALIA)).is_err());
    let s = resolve_top(&boast(&s, saga).unwrap());
    (s, saga)
}

/// Sigurd: "Boast — {1}: Put a lore counter on target Saga you control or
/// remove one from it", and "Whenever you put a lore counter on a Saga you
/// control, put a +1/+1 counter on up to one other target creature."
#[test]
fn sigurd_advances_a_saga_and_rallies() {
    let (s, saga) = sigurd_attacks();
    let s = option(&s, P0, 0);
    assert_eq!(lore(&s, saga), 2);
    // Sigurd's trigger's target; the chapter ability is on the stack too.
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let sigurd = Target::Object(bf(&s, P0, &SIGURD_JARL_OF_RAVENSTHORPE));
    assert!(!can_target(&s, vec![sigurd]));
    assert!(can_target(&s, vec![]));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(pt(&s, bears), (3, 3));
    assert_eq!(count_named(&s, P0, "Knight Token"), 1);
}

/// Sigurd's boast removing a lore counter: nothing triggers.
#[test]
fn sigurd_rewinds_a_saga() {
    let (s, saga) = sigurd_attacks();
    let s = option(&s, P0, 1);
    assert_eq!(lore(&s, saga), 0);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Sigurd also triggers on the lore counter a Saga enters with, and on the
/// one you put on it at your precombat main phase (rules 715.3a, 715.3c, 122.6).
#[test]
fn sigurd_triggers_on_a_sagas_own_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[SIGURD_JARL_OF_RAVENSTHORPE, GRIZZLY_BEARS])
        .hand(P0, &[HISTORY_OF_BENALIA])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &HISTORY_OF_BENALIA, vec![]);
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(pt(&s, bears), (3, 3));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(s.turn.active_player, P0);
    assert_eq!(s.turn.step, Step::PrecombatMain);
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(pt(&s, bears), (4, 4));
}

/// Sokrates: "hexproof as long as it's untapped".
#[test]
fn sokrates_is_hexproof_while_untapped() {
    for (tapped, legal) in [(false, false), (true, true)] {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P1, &[SHOCK])
            .mana(P1, ManaType::Red, 1);
        let s = if tapped {
            s.battlefield_tapped(P0, &[SOKRATES_ATHENIAN_TEACHER])
        } else {
            s.battlefield(P0, &[SOKRATES_ATHENIAN_TEACHER])
        }
        .build();
        let target = vec![Target::Object(bf(&s, P0, &SOKRATES_ATHENIAN_TEACHER))];
        let cast = try_cast(&s, P1, &SHOCK, target, Payment::from_pool());
        assert_eq!(cast.is_ok(), legal);
    }
}

/// Sokrates teaches `attacker`, which then attacks P1 unblocked: the state
/// after combat.
fn sokratic_dialogue(scenario: Scenario, attacker: &OracleId) -> GameState {
    let s = scenario
        .battlefield(P0, &[SOKRATES_ATHENIAN_TEACHER])
        .battlefield(P0, std::slice::from_ref(attacker))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let id = bf(&s, P0, attacker);
    let taught = vec![Target::Object(id)];
    let s = use_ability(&s, P0, &SOKRATES_ATHENIAN_TEACHER, "Dialogue", taught).unwrap();
    after_hit(&resolve_top(&s), &[id])
}

/// Sokrates: "If this creature would deal combat damage to a player, prevent
/// that damage. This creature's controller and that player each draw half
/// that many cards, rounded down."
#[test]
fn sokrates_turns_combat_damage_into_cards() {
    let s = sokratic_dialogue(Scenario::new(), &EIVOR_BATTLE_READY);
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P1).hand.len(), 2);
}

/// Sokrates' ruling: damage that can't be prevented is dealt, and the
/// players still draw.
#[test]
fn sokrates_draws_even_for_unpreventable_damage() {
    let unpreventable = Scenario::new().battlefield(P0, &[LEYLINE_OF_PUNISHMENT]);
    let s = sokratic_dialogue(unpreventable, &EIVOR_BATTLE_READY);
    assert_eq!(s.player(P1).life, 15);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P1).hand.len(), 2);
}

/// Sokrates: only combat damage to a player; a blocked creature still fights.
#[test]
fn sokrates_doesnt_stop_damage_to_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SOKRATES_ATHENIAN_TEACHER, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .build();
    let (giant, bears) = (bf(&s, P0, &HILL_GIANT), bf(&s, P1, &GRIZZLY_BEARS));
    let taught = vec![Target::Object(giant)];
    let s = use_ability(&s, P0, &SOKRATES_ATHENIAN_TEACHER, "Dialogue", taught).unwrap();
    let s = attack(&to_declare_attackers(&resolve_top(&s)), P0, &[giant], P1);
    let s = block(&to_declare_blockers(&s), P1, bears, giant);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.player(P0).hand.is_empty());
}

/// The Assassin tokens P0 controls.
fn assassins(s: &GameState) -> Vec<ObjectId> {
    let is = |id: &ObjectId| s.characteristics(*id).unwrap().name == "Assassin Token";
    s.permanents_controlled_by(P0)
        .into_iter()
        .filter(is)
        .collect()
}

/// Aya of Alexandria: "Whenever a historic creature you control deals combat
/// damage to a player, create a 1/1 black Assassin creature token with
/// menace": one for each, not for a nonhistoric creature.
#[test]
fn aya_recruits_for_each_historic_creature() {
    let attackers = [AYA_OF_ALEXANDRIA, MEMNITE, GRIZZLY_BEARS];
    let s = Scenario::new().battlefield(P0, &attackers).build();
    let s = after_hit(&s, &attackers.map(|c| bf(&s, P0, &c)));
    let tokens = assassins(&s);
    assert_eq!(tokens.len(), 2);
    assert_eq!(pt(&s, tokens[0]), (1, 1));
    assert!(s.has_keyword(tokens[0], Keyword::Menace));
    assert_eq!(s.player(P0).life, 24, "lifelink");
}

/// Ratonhnhaké꞉ton: "As long as [he] hasn't dealt damage yet, it has
/// hexproof and can't be blocked"; the token, then a reflexive trigger
/// returning an Equipment attached to it.
#[test]
fn ratonhnhaketon_arms_his_recruit() {
    let s = Scenario::new()
        .battlefield(P0, &[RATONHNHAKETON])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P0, &[BONESPLITTER, SOL_RING])
        .build();
    let id = bf(&s, P0, &RATONHNHAKETON);
    assert!(s.has_keyword(id, Keyword::Hexproof));
    let s = attack(&to_declare_attackers(&s), P0, &[id], P1);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
            || s.turn.step == Step::CombatDamage
    });
    assert!(try_declare_blocks(&s, P1, &[(bears, id)]).is_err());
    let s = advance_until(&s, |s| s.turn.step == Step::CombatDamage);
    assert!(!s.has_keyword(id, Keyword::Hexproof));
    // No target is chosen until the token is created.
    assert!(s.pending.is_none());
    let s = resolve_top(&s);
    let token = assassins(&s)[0];
    let card = |c: &OracleId| Target::Object(s.find_in_graveyard(P0, c).unwrap());
    assert!(!can_target(&s, vec![card(&SOL_RING)]));
    let s = resolve_top(&choose_targets(&s, P0, vec![card(&BONESPLITTER)]));
    assert_eq!(pt(&s, token), (3, 1));
}

/// Rooftop Bypass: "Whenever one or more nontoken creatures you control deal
/// combat damage to a player, create a 1/1 black Assassin creature token
/// with menace": once, and not for the tokens.
#[test]
fn rooftop_bypass_recruits_once_a_hit() {
    let attackers = [GRIZZLY_BEARS, BEAR_CUB];
    let s = Scenario::new()
        .battlefield(P0, &[ROOFTOP_BYPASS])
        .battlefield(P0, &attackers)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = after_hit(&s, &attackers.map(|c| bf(&s, P0, &c)));
    let tokens = assassins(&s);
    assert_eq!(tokens.len(), 1);
    // The token alone connecting makes no other.
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let s = advance_until(&s, |s| s.turn.active_player == P0);
    let s = after_hit(&s, &tokens);
    assert_eq!(assassins(&s).len(), 1);
}

/// Bleeding Effect at the beginning of P0's combat, with this graveyard: the
/// state with its trigger resolved.
fn bleeding_effect(graveyard: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[BLEEDING_EFFECT, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .graveyard(P0, graveyard)
        .graveyard(P1, &[STORM_CROW])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    resolve_top(&s)
}

/// Bleeding Effect: "creatures you control gain flying until end of turn if a
/// creature card in your graveyard has flying. The same is true for ...":
/// the listed keywords only, from your own graveyard.
#[test]
fn bleeding_effect_shares_your_dead_creatures_keywords() {
    let s = bleeding_effect(&[SERRA_ANGEL, TYPHOID_RATS, RAGING_GOBLIN]);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let has = |k| s.has_keyword(bears, k);
    assert!(has(Keyword::Flying) && has(Keyword::Vigilance) && has(Keyword::Deathtouch));
    assert!(!has(Keyword::Haste), "haste isn't listed");
    assert!(!s.has_keyword(bf(&s, P1, &BEAR_CUB), Keyword::Flying));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!s.has_keyword(bears, Keyword::Flying));
    let s = bleeding_effect(&[]);
    assert!(!s.has_keyword(bf(&s, P0, &GRIZZLY_BEARS), Keyword::Flying));
}

/// Bleeding Effect's ruling: a variant ("hexproof from black") is gained as
/// that variant.
#[test]
fn bleeding_effect_grants_hexproof_from_a_color_as_it_is() {
    let s = bleeding_effect(&[KNIGHT_OF_GRACE]);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(!s.has_keyword(bears, Keyword::Hexproof));
    let variant = |a: &Ability| matches!(a, Ability::HexproofFrom(_));
    let abilities = &s.characteristics(bears).unwrap().abilities;
    assert!(abilities.iter().any(variant));
}

/// Shay Cormac: "{1}: Permanents your opponents control lose hexproof,
/// indestructible, protection, shroud, and ward until end of turn", then
/// "put a bounty counter on that creature" as it becomes a target, and two
/// +1/+1 counters on Shay as it dies.
#[test]
fn shay_cormac_strips_and_hunts() {
    // Protection from black, ward {3} and hexproof, one each.
    let prey = [WHITE_KNIGHT, RIMESHIELD_FROST_GIANT, SLIPPERY_BOGLE];
    for card in prey {
        let s = Scenario::new()
            .battlefield(P0, &[SHAY_CORMAC])
            .battlefield(P1, std::slice::from_ref(&card))
            .hand(P0, &[MURDER])
            .mana(P0, ManaType::Black, 4)
            .build();
        let (shay, target) = (bf(&s, P0, &SHAY_CORMAC), bf(&s, P1, &card));
        let s = resolve_top(&use_ability(&s, P0, &SHAY_CORMAC, "lose hexproof", vec![]).unwrap());
        let target = vec![Target::Object(target)];
        let s = cast(&s, P0, &MURDER, target, Payment::from_pool());
        assert_eq!(s.stack.len(), 2, "the bounty, and no ward");
        let s = resolve_top(&s);
        let id = bf(&s, P1, &card);
        let bounty = CounterKind::Named("bounty".into());
        assert_eq!(s.object(id).unwrap().counter(&bounty), 1);
        let s = resolve_stack(&s);
        assert!(s.find_on_battlefield(P1, &card).is_none());
        assert_eq!(pt(&s, shay), (3, 3));
    }
}

/// Shay Cormac: your own creatures, and creatures without a bounty, give no
/// counters.
#[test]
fn shay_cormac_wants_a_bounty() {
    let s = Scenario::new()
        .battlefield(P0, &[SHAY_CORMAC, GRIZZLY_BEARS])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = Target::Object(bf(&s, P0, &GRIZZLY_BEARS));
    let s = resolve_stack(&play(&s, P0, &MURDER, vec![bears]));
    assert_eq!(pt(&s, bf(&s, P0, &SHAY_CORMAC)), (1, 1));
}
