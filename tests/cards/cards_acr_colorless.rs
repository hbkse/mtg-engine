//! Assassin's Creed (ACR) colorless cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn libraries(s: Scenario) -> Scenario {
    s.unknown_library(P0, 10).unknown_library(P1, 10)
}

fn creature(name: &str, types: &[&str]) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{1}",
        types,
        2,
        2,
    )
}

fn named(s: &GameState, name: &str) -> ObjectId {
    s.find_on_battlefield_named(P0, name).unwrap()
}

/// The trigger that just went on the stack, its targets chosen if asked.
fn targeting(s: &GameState, targets: Vec<Target>) -> GameState {
    match s.pending {
        Some(Decision::TriggerTargets { .. }) => choose_targets(s, P0, targets),
        _ => s.clone(),
    }
}

fn answer(s: &GameState, targets: Vec<Target>) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets,
        },
        &ApplyFlags::NONE,
    )
}

fn face_down_in_exile(s: &GameState, owner: PlayerId) -> Vec<ObjectId> {
    exiled_owned_by(s, owner)
}

/// Apple of Eden: the cards are played with any mana, each play draws its
/// owner a card, and those left go back at the end step.
#[test]
fn apple_of_eden_borrows_a_hand_for_the_turn() {
    let s = plenty(libraries(Scenario::new()), P0)
        .battlefield(P0, &[APPLE_OF_EDEN_ISU_RELIC])
        .hand(P0, &[SOL_RING])
        .hand(P1, &[AIR_ELEMENTAL, FOREST, BEAR_CUB])
        .build();
    let s = use_ability(
        &s,
        P0,
        &APPLE_OF_EDEN_ISU_RELIC,
        "Look at target opponent",
        vec![Target::Player(P1)],
    )
    .unwrap();
    assert_eq!(s.player(P0).life, 16);
    let mut s = resolve_top(&s);
    assert!(s.player(P1).hand.is_empty());
    let cards = face_down_in_exile(&s, P1);
    assert_eq!(cards.len(), 3);
    let the = |s: &GameState, name: &str| {
        *cards
            .iter()
            .find(|id| s.object(**id).is_some_and(|o| o.card.name == name))
            .unwrap()
    };
    // Your own spell isn't cast "this way".
    let own = resolve_top(&cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()));
    assert!(own.stack.is_empty() && own.player(P1).hand.is_empty());
    // Mana of any type.
    s.players[0].mana_pool = Default::default();
    s.players[0].mana_pool.add(ManaType::Colorless, 5);
    let s = cast_from(
        &s,
        P0,
        the(&s, "Air Elemental"),
        vec![],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(s.stack.len(), 2, "the spell and the trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).hand.len(), 1, "its owner draws");
    let s = resolve_top(&s);
    bf(&s, P0, &AIR_ELEMENTAL);
    let s = act(&s, GameAction::play_land(P0, the(&s, "Forest")).build());
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).hand.len(), 2);
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    bf(&s, P0, &AIR_ELEMENTAL);
}

/// Apple of Eden: "this turn", and only as a sorcery.
#[test]
fn apple_of_eden_only_as_a_sorcery() {
    let s = libraries(Scenario::new())
        .battlefield(P0, &[APPLE_OF_EDEN_ISU_RELIC])
        .build();
    let use_it = |s: &GameState| {
        use_ability(
            s,
            P0,
            &APPLE_OF_EDEN_ISU_RELIC,
            "Look at target opponent",
            vec![Target::Player(P1)],
        )
    };
    let combat = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert!(use_it(&combat).is_err());
    assert!(use_it(&s).is_ok());
}

/// Brotherhood Regalia: {1} for a legendary creature, {3} for another.
#[test]
fn brotherhood_regalia_equips_two_ways() {
    let s = libraries(Scenario::new())
        .battlefield(P0, &[BROTHERHOOD_REGALIA, ISAMARU_HOUND_OF_KONDA, BEAR_CUB])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .build();
    let regalia = bf(&s, P0, &BROTHERHOOD_REGALIA);
    let (dog, bear) = (bf(&s, P0, &ISAMARU_HOUND_OF_KONDA), bf(&s, P0, &BEAR_CUB));
    let n = s.abilities_of(regalia).len();
    let (legendary, any) = (n - 2, n - 1);
    let equip = |i, on, mana| {
        let mut s = s.clone();
        s.players[0].mana_pool.add(ManaType::Colorless, mana);
        activate(&s, P0, regalia, i, vec![obj(on)], Payment::from_pool())
    };
    assert!(equip(legendary, bear, 3).is_err());
    assert!(equip(any, bear, 1).is_err());
    let on_bear = resolve_top(&equip(any, bear, 3).unwrap());
    assert!(
        on_bear
            .characteristics(bear)
            .unwrap()
            .has_subtype("Assassin")
    );
    let s = resolve_top(&equip(legendary, dog, 1).unwrap());
    let is = s.characteristics(dog).unwrap();
    assert!(is.has_subtype("Assassin") && is.has_subtype("Dog"));
    let s = attack(&to_declare_attackers(&s), P0, &[dog], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
            || s.turn.step == Step::EndOfCombat
    });
    assert!(try_declare_blocks(&s, P1, &[(bf(&s, P1, &AIR_ELEMENTAL), dog)]).is_err());
}

#[test]
fn brotherhood_regalia_wards() {
    let s = plenty(Scenario::new(), P1)
        .active_player(P1)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &BROTHERHOOD_REGALIA, P0, &BEAR_CUB)
        .hand(P1, &[LIGHTNING_BOLT])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(bear)],
        Payment::from_pool(),
    );
    let s = pay(&resolve_top(&s), P1, None);
    assert!(s.stack.is_empty());
    bf(&s, P0, &BEAR_CUB);
}

/// Excalibur costs less by the historic permanents' mana values.
#[test]
fn excalibur_costs_less_for_historic_permanents() {
    let casts = |mana| {
        let s = Scenario::new()
            // 3 + 6 + 1 = 10; the Air Elemental isn't historic.
            .battlefield(P0, &[BALLAD_OF_THE_BLACK_FLAG, STAFF_OF_EDEN_VAULTS_KEY])
            .battlefield(P0, &[SOL_RING, AIR_ELEMENTAL])
            .battlefield(P1, &[SOL_RING])
            .hand(P0, &[EXCALIBUR_SWORD_OF_EDEN])
            .mana(P0, ManaType::Colorless, mana)
            .build();
        try_cast(
            &s,
            P0,
            &EXCALIBUR_SWORD_OF_EDEN,
            vec![],
            Payment::from_pool(),
        )
        .is_ok()
    };
    assert!(casts(2));
    assert!(!casts(1));
}

#[test]
fn excalibur_equips_legendary_creatures_only() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(
            P0,
            &[EXCALIBUR_SWORD_OF_EDEN, ISAMARU_HOUND_OF_KONDA, BEAR_CUB],
        )
        .build();
    let sword = bf(&s, P0, &EXCALIBUR_SWORD_OF_EDEN);
    let i = s.abilities_of(sword).len() - 1;
    let equip = |on| activate(&s, P0, sword, i, vec![obj(on)], Payment::from_pool());
    assert!(equip(bf(&s, P0, &BEAR_CUB)).is_err());
    let dog = bf(&s, P0, &ISAMARU_HOUND_OF_KONDA);
    let s = resolve_top(&equip(dog).unwrap());
    assert_eq!(pt(&s, dog), (12, 2));
    assert!(s.has_keyword(dog, Keyword::Vigilance));
}

#[test]
fn hidden_blade_gives_an_assassin_deathtouch() {
    let s = plenty(libraries(Scenario::new()), P0)
        .permanent(P0, creature("Killer", &["Assassin"]))
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[HIDDEN_BLADE])
        .build();
    let entered = play(&s, P0, &HIDDEN_BLADE, vec![]);
    let on = |id| {
        let s = resolve_top(&targeting(&entered, vec![obj(id)]));
        assert_eq!(pt(&s, id), (3, 2));
        assert!(s.has_keyword(id, Keyword::FirstStrike));
        s
    };
    let (killer, bear) = (named(&s, "Killer"), bf(&s, P0, &BEAR_CUB));
    assert!(!on(bear).has_keyword(bear, Keyword::Deathtouch));
    let s = on(killer);
    assert!(s.has_keyword(killer, Keyword::Deathtouch));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!s.has_keyword(killer, Keyword::Deathtouch));
}

/// Mjölnir: damage for each tapped creature, the one just tapped included.
#[test]
fn mjolnir_taps_and_strikes() {
    let s = libraries(Scenario::new())
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &MJOLNIR_STORM_HAMMER, P0, &BEAR_CUB)
        .battlefield(P1, &[AIR_ELEMENTAL])
        .battlefield_tapped(P1, &[SHIVAN_DRAGON, SOL_RING])
        .build();
    let air = bf(&s, P1, &AIR_ELEMENTAL);
    let s = attack(&s, P0, &[bf(&s, P0, &BEAR_CUB)], P1);
    let s = resolve_top(&targeting(&s, vec![obj(air)]));
    assert!(s.object(air).unwrap().tapped);
    assert_eq!(
        s.object(air)
            .unwrap()
            .counter(&CounterKind::Named("stun".into())),
        1
    );
    assert_eq!(s.player(P1).life, 18, "two tapped creatures");
}

#[test]
fn mjolnir_enters_on_a_legendary_creature() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[BEAR_CUB, ISAMARU_HOUND_OF_KONDA, SURTR_FIERY_JOTUN])
        .hand(P0, &[MJOLNIR_STORM_HAMMER])
        .build();
    let s = cast(&s, P0, &MJOLNIR_STORM_HAMMER, vec![], Payment::from_pool());
    // Surtr sees a historic spell.
    let s = resolve_top(&targeting(&s, vec![Target::Player(P1)]));
    let s = resolve_top(&s);
    assert!(answer(&s, vec![obj(bf(&s, P0, &BEAR_CUB))]).is_err());
    let dog = bf(&s, P0, &ISAMARU_HOUND_OF_KONDA);
    let s = resolve_top(&answer(&s, vec![obj(dog)]).unwrap());
    let hammer = bf(&s, P0, &MJOLNIR_STORM_HAMMER);
    assert_eq!(s.object(hammer).unwrap().attached_to, Some(dog));
}

/// Smoke Bomb: nothing can be targeted until it's sacrificed; then your
/// creature can be, by the reflexive trigger.
#[test]
fn smoke_bomb_shrouds_then_slips_past() {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[SMOKE_BOMB, BEAR_CUB])
            .battlefield(P1, &[AIR_ELEMENTAL])
            .hand(P0, &[LIGHTNING_BOLT]),
        P0,
    );
    let (bear, air) = (bf(&s, P0, &BEAR_CUB), bf(&s, P1, &AIR_ELEMENTAL));
    assert!(s.has_keyword(bear, Keyword::Shroud) && s.has_keyword(air, Keyword::Shroud));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SMOKE_BOMB).is_none());
    let s = targeting(&s, vec![obj(bear)]);
    let s = resolve_top(&s);
    let s = attack(&to_declare_attackers(&s), P0, &[bear], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
            || s.turn.step == Step::EndOfCombat
    });
    assert!(try_declare_blocks(&s, P1, &[(air, bear)]).is_err());
}

/// Staff of Eden: another player's legendary permanent card, then a card for
/// each permanent you don't own.
#[test]
fn staff_of_eden_steals_and_draws() {
    let s = plenty(libraries(Scenario::new()), P0)
        .battlefield(P0, &[SOL_RING])
        .graveyard(P0, &[STAFF_OF_EDEN_VAULTS_KEY])
        .graveyard(P1, &[ISAMARU_HOUND_OF_KONDA, BEAR_CUB])
        .hand(P0, &[STAFF_OF_EDEN_VAULTS_KEY])
        .build();
    let s = play(&s, P0, &STAFF_OF_EDEN_VAULTS_KEY, vec![]);
    let other = s.find_in_graveyard(P0, &STAFF_OF_EDEN_VAULTS_KEY).unwrap();
    let bear = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let dog = s.find_in_graveyard(P1, &ISAMARU_HOUND_OF_KONDA).unwrap();
    let s = match s.pending {
        Some(Decision::TriggerTargets { .. }) => {
            assert!(answer(&s, vec![obj(other)]).is_err(), "its own name");
            assert!(answer(&s, vec![obj(bear)]).is_err(), "not legendary");
            answer(&s, vec![obj(dog)]).unwrap()
        }
        _ => s,
    };
    let s = resolve_top(&s);
    bf(&s, P0, &ISAMARU_HOUND_OF_KONDA);
    let s = use_ability(&s, P0, &STAFF_OF_EDEN_VAULTS_KEY, "Draw a card", vec![]).unwrap();
    assert_eq!(resolve_top(&s).player(P0).hand.len(), 1);
}

/// The Animus: a remembered legend, until your next turn.
#[test]
fn the_animus_remembers_and_copies() {
    let s = libraries(Scenario::new())
        .battlefield(P0, &[THE_ANIMUS, ISAMARU_HOUND_OF_KONDA])
        .graveyard(P1, &[SURTR_FIERY_JOTUN, BEAR_CUB])
        .build();
    let dog = bf(&s, P0, &ISAMARU_HOUND_OF_KONDA);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::End && (s.pending.is_some() || !s.stack.is_empty())
    });
    let bear = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let surtr = s.find_in_graveyard(P1, &SURTR_FIERY_JOTUN).unwrap();
    assert!(answer(&s, vec![obj(bear)]).is_err());
    let s = resolve_top(&answer(&s, vec![obj(surtr)]).unwrap());
    let card = exiled(&s, &SURTR_FIERY_JOTUN);
    let memory = CounterKind::Named("memory".into());
    assert_eq!(s.object(card).unwrap().counter(&memory), 1);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let i = "becomes a copy";
    let combat = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    let targets = || vec![obj(dog), obj(card)];
    assert!(use_ability(&combat, P0, &THE_ANIMUS, i, targets()).is_err());
    let s = resolve_top(&use_ability(&s, P0, &THE_ANIMUS, i, targets()).unwrap());
    assert_eq!(s.characteristics(dog).unwrap().name, "Surtr, Fiery Jötun");
    assert_eq!(pt(&s, dog), (5, 5));
    let theirs = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::End
    });
    assert_eq!(pt(&theirs, dog), (5, 5));
    let yours = advance_until(&theirs, |s| s.turn.active_player == P0);
    assert_eq!(pt(&yours, dog), (2, 2));
}

/// The Capitoline Triad: the cost counts mana values, any number of cards.
#[test]
fn the_capitoline_triad_makes_everything_nine_nine() {
    let s = libraries(Scenario::new())
        .battlefield(P0, &[THE_CAPITOLINE_TRIAD, ISAMARU_HOUND_OF_KONDA])
        .battlefield(P1, &[BEAR_CUB])
        // 12 + 12 + 6 = 30, and one more.
        .graveyard(P0, &[EXCALIBUR_SWORD_OF_EDEN, EXCALIBUR_SWORD_OF_EDEN])
        .graveyard(P0, &[STAFF_OF_EDEN_VAULTS_KEY, SOL_RING, AIR_ELEMENTAL])
        .build();
    let triad = bf(&s, P0, &THE_CAPITOLINE_TRIAD);
    let i = ability_index(&s, triad, "Exile any number");
    let cards = |names: &[&str]| -> Vec<ObjectId> {
        s.player(P0)
            .graveyard
            .iter()
            .copied()
            .filter(|id| names.contains(&&*s.object(*id).unwrap().card.name))
            .collect()
    };
    let paying = |cards: Vec<ObjectId>| {
        let payment = Payment {
            additional: cards.into_iter().map(AdditionalCost::Exile).collect(),
            ..Payment::from_pool()
        };
        activate(&s, P0, triad, i, vec![], payment)
    };
    let (sword, staff) = ("Excalibur, Sword of Eden", "Staff of Eden, Vault's Key");
    assert!(paying(cards(&[sword])).is_err(), "24");
    assert!(
        paying(cards(&[sword, "Air Elemental"])).is_err(),
        "not historic"
    );
    assert!(
        paying(cards(&[sword, staff, "Sol Ring"])).is_ok(),
        "or greater"
    );
    let s = resolve_top(&paying(cards(&[sword, staff])).unwrap());
    assert_eq!(pt(&s, triad), (9, 9));
    assert_eq!(pt(&s, bf(&s, P0, &ISAMARU_HOUND_OF_KONDA)), (9, 9));
    assert_eq!(pt(&s, bf(&s, P1, &BEAR_CUB)), (2, 2));
}

#[test]
fn the_capitoline_triad_costs_less_for_historic_cards_in_your_graveyard() {
    let casts = |mana| {
        let s = Scenario::new()
            .graveyard(P0, &[SOL_RING, SURTR_FIERY_JOTUN, BEAR_CUB])
            .graveyard(P1, &[SOL_RING])
            .hand(P0, &[THE_CAPITOLINE_TRIAD])
            .mana(P0, ManaType::Colorless, mana)
            .build();
        try_cast(&s, P0, &THE_CAPITOLINE_TRIAD, vec![], Payment::from_pool()).is_ok()
    };
    assert!(casts(8));
    assert!(!casts(7));
}

#[test]
fn towering_viewpoint_lends_flying() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[TOWERING_VIEWPOINT, BEAR_CUB])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = use_ability(
        &s,
        P0,
        &TOWERING_VIEWPOINT,
        "Leap of Faith",
        vec![obj(bear)],
    );
    assert!(resolve_top(&s.unwrap()).has_keyword(bear, Keyword::Flying));
}

/// Yggdrasil: creature cards exiled by either ability come back, others
/// don't.
#[test]
fn yggdrasil_exiles_and_revives() {
    let s = plenty(Scenario::new(), P0)
        .graveyard(P0, &[BEAR_CUB, SOL_RING])
        .graveyard(P1, &[SHIVAN_DRAGON])
        .library(P0, &[AIR_ELEMENTAL, FOREST, OPT, ISLAND])
        .hand(P0, &[YGGDRASIL_REBIRTH_ENGINE])
        .exile(P0, &[SURTR_FIERY_JOTUN])
        .build();
    let s = resolve_top(&play(&s, P0, &YGGDRASIL_REBIRTH_ENGINE, vec![]));
    exiled(&s, &BEAR_CUB);
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_some());
    assert!(s.find_in_graveyard(P1, &SHIVAN_DRAGON).is_some());
    let engine = &YGGDRASIL_REBIRTH_ENGINE;
    let mut s = resolve_top(&use_ability(&s, P0, engine, "top three", vec![]).unwrap());
    assert_eq!(s.player(P0).library.len(), 1);
    s.object_mut(bf(&s, P0, engine)).unwrap().tapped = false;
    let s = resolve_top(&use_ability(&s, P0, engine, "Put a creature card", vec![]).unwrap());
    let pick = |id| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![id],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(exiled(&s, &OPT)).is_err());
    assert!(
        pick(exiled(&s, &SURTR_FIERY_JOTUN)).is_err(),
        "not with Yggdrasil"
    );
    assert!(pick(exiled(&s, &BEAR_CUB)).is_ok());
    let s = pick(exiled(&s, &AIR_ELEMENTAL)).unwrap();
    assert!(s.has_keyword(bf(&s, P0, &AIR_ELEMENTAL), Keyword::Haste));
}

/// Adrestia: "whenever Adrestia attacks, if an Assassin crewed it this turn,
/// draw a card. Adrestia becomes an Assassin in addition to its other types
/// until end of turn"; crewed by anyone else, nothing.
#[test]
fn adrestia_sails_for_assassins() {
    let attacked = |crew: OracleId| {
        let s = libraries(Scenario::new())
            .battlefield(P0, &[ADRESTIA, crew.clone()])
            .battlefield(P1, &[ISLAND, BEAR_CUB])
            .build();
        let (ship, crew) = (bf(&s, P0, &ADRESTIA), bf(&s, P0, &crew));
        let i = ability_index(&s, ship, "Crew 1");
        let s = resolve_top(&activate(&s, P0, ship, i, vec![], tapping(&[crew])).unwrap());
        let s = attack(&to_declare_attackers(&s), P0, &[ship], P1);
        (s, ship)
    };
    let assassin = |s: &GameState, id| s.characteristics(id).unwrap().has_subtype("Assassin");
    let (s, ship) = attacked(ASSASSIN_INITIATE);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(assassin(&s, ship));
    assert!(s.characteristics(ship).unwrap().has_subtype("Vehicle"));
    let s = to_declare_blockers(&s);
    let cub = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_declare_blocks(&s, P1, &[(cub, ship)]).is_err(),
        "islandwalk"
    );
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!assassin(&s, ship));
    let (s, ship) = attacked(GRIZZLY_BEARS);
    assert!(s.stack.is_empty() && !assassin(&s, ship));
}
