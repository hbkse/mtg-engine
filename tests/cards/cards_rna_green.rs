//! Ravnica Allegiance (RNA): green cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Incubation Druid: one mana of a type its lands could produce; three
/// once it has a +1/+1 counter.
#[test]
fn incubation_druid_adds_three_with_a_counter() {
    let build = |counter: bool| {
        let mut sc = Scenario::new().battlefield(P0, &[INCUBATION_DRUID, FOREST, ISLAND]);
        if counter {
            sc = sc.counters(P0, &INCUBATION_DRUID, CounterKind::PlusOnePlusOne, 1);
        }
        let s = sc.build();
        let druid = s.find_on_battlefield(P0, &INCUBATION_DRUID).unwrap();
        (s, druid)
    };
    let (s, druid) = build(false);
    let one = activate_for_mana(&s, P0, druid, 0, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(one.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert!(activate_for_mana(&s, P0, druid, 0, Payment::default(), ManaType::Black).is_err());
    let (s, druid) = build(true);
    let three = activate_for_mana(&s, P0, druid, 0, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(three.player(P0).mana_pool.get(ManaType::Green), 3);
}

use mtg_engine::cards::token_ids;

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// A free instant destroying a creature, to make things die.
fn doom() -> CardDefinition {
    CardDefinition::instant(OracleId::new("rna-g-doom"), "Test Doom", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    )
}

fn cast_named(s: &GameState, p: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    let card = s.find_in_hand_named(p, name).unwrap();
    cast_from(s, p, card, targets, Payment::from_pool()).unwrap()
}

fn on_bf(s: &GameState, id: ObjectId) -> bool {
    s.object(id).is_some_and(|o| o.zone == Zone::Battlefield)
}

fn counters_on(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

fn tokens_of(s: &GameState, p: PlayerId, token: OracleId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.oracle_id == Some(token.clone()) && o.controller == p)
        .map(|o| o.id)
        .collect()
}

fn to_declare_blockers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

fn refused(s: &GameState, p: PlayerId, targets: Vec<Target>, card: &OracleId) -> bool {
    try_cast(s, p, card, targets, Payment::from_pool()).is_err()
}

// ----- Vanilla and riot creatures -------------------------------------------

#[test]
fn axebane_beast_is_a_three_four() {
    let s = Scenario::new().battlefield(P0, &[AXEBANE_BEAST]).build();
    let id = s.find_on_battlefield(P0, &AXEBANE_BEAST).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(4)));
}

#[test]
fn rampaging_rendhorn_riot_counter_or_haste() {
    let s = Scenario::new()
        .hand(P0, &[RAMPAGING_RENDHORN])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAMPAGING_RENDHORN,
        vec![],
        Payment::from_pool(),
    ));
    let id = enter_choice_for(&s, &RAMPAGING_RENDHORN);
    let counter = option(&s, P0, 1);
    assert_eq!(
        (counter.power(id), counter.toughness(id)),
        (Some(5), Some(5))
    );
    assert!(!counter.has_keyword(id, Keyword::Haste));
    let haste = option(&s, P0, 0);
    assert_eq!(haste.power(id), Some(4));
    assert!(haste.has_keyword(id, Keyword::Haste));
}

#[test]
fn wrecking_beast_has_trample_and_riot() {
    let s = Scenario::new()
        .hand(P0, &[WRECKING_BEAST])
        .mana(P0, ManaType::Green, 7)
        .build();
    let s = resolve_top(&cast(&s, P0, &WRECKING_BEAST, vec![], Payment::from_pool()));
    let id = enter_choice_for(&s, &WRECKING_BEAST);
    let s = option(&s, P0, 1);
    assert!(s.has_keyword(id, Keyword::Trample));
    assert_eq!((s.power(id), s.toughness(id)), (Some(7), Some(7)));
}

// ----- Biogenic Ooze --------------------------------------------------------

#[test]
fn biogenic_ooze_makes_a_token_and_grows_every_ooze_at_end_step() {
    let s = Scenario::new()
        .hand(P0, &[BIOGENIC_OOZE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 5)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = settle(&cast(&s, P0, &BIOGENIC_OOZE, vec![], Payment::from_pool()));
    let ooze = s.find_on_battlefield(P0, &BIOGENIC_OOZE).unwrap();
    let tokens = tokens_of(&s, P0, token_ids::OOZE_2_2_GREEN);
    assert_eq!(tokens.len(), 1);
    assert_eq!(
        (s.power(tokens[0]), s.toughness(tokens[0])),
        (Some(2), Some(2))
    );
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert_eq!(counters_on(&s, ooze), 1);
    assert_eq!(counters_on(&s, tokens[0]), 1);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(counters_on(&s, bears), 0, "not an Ooze");
}

#[test]
fn biogenic_ooze_end_step_skips_oozes_you_do_not_control() {
    let s = Scenario::new()
        .battlefield(P0, &[BIOGENIC_OOZE])
        .battlefield(P1, &[BIOGENIC_OOZE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let theirs = s.find_on_battlefield(P1, &BIOGENIC_OOZE).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert_eq!(counters_on(&s, theirs), 0);
}

#[test]
fn biogenic_ooze_activated_ability_makes_another_token() {
    let s = Scenario::new()
        .battlefield(P0, &[BIOGENIC_OOZE])
        .mana(P0, ManaType::Green, 4)
        .build();
    let ooze = s.find_on_battlefield(P0, &BIOGENIC_OOZE).unwrap();
    let i = ability_index(&s, ooze, "Create a 2/2 green Ooze creature token");
    let s = resolve_top(&activate(&s, P0, ooze, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(tokens_of(&s, P0, token_ids::OOZE_2_2_GREEN).len(), 1);
}

// ----- End-Raze Forerunners -------------------------------------------------

#[test]
fn end_raze_forerunners_pumps_only_creatures_already_there() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[END_RAZE_FORERUNNERS, ELVISH_MYSTIC])
        .mana(P0, ManaType::Green, 11)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &END_RAZE_FORERUNNERS,
        vec![],
        Payment::from_pool(),
    ));
    let big = s.find_on_battlefield(P0, &END_RAZE_FORERUNNERS).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Vigilance));
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert_eq!(
        (s.power(big), s.toughness(big)),
        (Some(7), Some(7)),
        "other creatures"
    );
    assert_eq!(s.power(theirs), Some(2));
    assert!(!s.has_keyword(theirs, Keyword::Trample));
    // A creature that arrives later doesn't get it.
    let s = resolve_top(&cast(&s, P0, &ELVISH_MYSTIC, vec![], Payment::from_pool()));
    let giant = s.find_on_battlefield(P0, &ELVISH_MYSTIC).unwrap();
    assert_eq!(s.power(giant), Some(1));
    assert!(!s.has_keyword(giant, Keyword::Trample));
    assert!(s.has_keyword(big, Keyword::Haste));
}

// ----- Enraged Ceratok ------------------------------------------------------

#[test]
fn enraged_ceratok_cannot_be_blocked_by_power_two_or_less() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ENRAGED_CERATOK])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let rhino = s.find_on_battlefield(P0, &ENRAGED_CERATOK).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = to_declare_blockers(&act(&attack(&s, P0, &[rhino], P1), GameAction::pass(P0)));
    let attempt = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: rhino,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(attempt(bears).is_err());
    assert!(attempt(giant).is_ok());
}

// ----- Gatebreaker Ram ------------------------------------------------------

#[test]
fn gatebreaker_ram_grows_with_gates_and_gets_keywords_at_two() {
    let none = Scenario::new().battlefield(P0, &[GATEBREAKER_RAM]).build();
    let ram = none.find_on_battlefield(P0, &GATEBREAKER_RAM).unwrap();
    assert_eq!((none.power(ram), none.toughness(ram)), (Some(2), Some(2)));
    assert!(!none.has_keyword(ram, Keyword::Vigilance));
    let one = Scenario::new()
        .battlefield(P0, &[GATEBREAKER_RAM, GRUUL_GUILDGATE])
        .battlefield(P1, &[SELESNYA_GUILDGATE])
        .build();
    let ram = one.find_on_battlefield(P0, &GATEBREAKER_RAM).unwrap();
    assert_eq!(
        (one.power(ram), one.toughness(ram)),
        (Some(3), Some(3)),
        "only your Gates"
    );
    assert!(!one.has_keyword(ram, Keyword::Trample));
    let two = Scenario::new()
        .battlefield(P0, &[GATEBREAKER_RAM, GRUUL_GUILDGATE, SELESNYA_GUILDGATE])
        .build();
    let ram = two.find_on_battlefield(P0, &GATEBREAKER_RAM).unwrap();
    assert_eq!((two.power(ram), two.toughness(ram)), (Some(4), Some(4)));
    assert!(two.has_keyword(ram, Keyword::Vigilance));
    assert!(two.has_keyword(ram, Keyword::Trample));
}

// ----- Growth-Chamber Guardian ----------------------------------------------

fn guardian_adapting() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[GROWTH_CHAMBER_GUARDIAN])
        .library(P0, &[GROWTH_CHAMBER_GUARDIAN, FOREST])
        .mana(P0, ManaType::Green, 6)
        .build();
    let id = s.find_on_battlefield(P0, &GROWTH_CHAMBER_GUARDIAN).unwrap();
    let i = ability_index(&s, id, "Adapt 2");
    resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap())
}

#[test]
fn growth_chamber_guardian_adapts_and_fetches_its_namesake() {
    let s = guardian_adapting();
    let id = s.find_on_battlefield(P0, &GROWTH_CHAMBER_GUARDIAN).unwrap();
    assert_eq!(counters_on(&s, id), 2);
    assert_eq!(s.stack.len(), 1, "counter trigger");
    let s = resolve_top(&s);
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        option(&s, P0, 1)
    } else {
        s
    };
    let found = find_in_library(&s, P0, &GROWTH_CHAMBER_GUARDIAN);
    let s = if found.is_some() || s.pending.is_some() {
        // The search asks which card to take.
        let card = found.unwrap();
        choose(&s, P0, vec![card])
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &GROWTH_CHAMBER_GUARDIAN).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_none());
}

#[test]
fn growth_chamber_guardian_may_decline_the_search() {
    let s = guardian_adapting();
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &GROWTH_CHAMBER_GUARDIAN).is_none());
    assert!(s.pending.is_none());
}

#[test]
fn growth_chamber_guardian_adapt_does_nothing_with_counters_already() {
    let s = Scenario::new()
        .battlefield(P0, &[GROWTH_CHAMBER_GUARDIAN])
        .counters(P0, &GROWTH_CHAMBER_GUARDIAN, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Green, 3)
        .build();
    let id = s.find_on_battlefield(P0, &GROWTH_CHAMBER_GUARDIAN).unwrap();
    let i = ability_index(&s, id, "Adapt 2");
    let s = settle(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(counters_on(&s, id), 1);
    assert!(s.pending.is_none());
}

// ----- Gruul Beastmaster ----------------------------------------------------

#[test]
fn gruul_beastmaster_gives_another_creature_plus_x_when_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRUUL_BEASTMASTER, GRIZZLY_BEARS])
        .counters(P0, &GRUUL_BEASTMASTER, CounterKind::PlusOnePlusOne, 1)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let master = s.find_on_battlefield(P0, &GRUUL_BEASTMASTER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[master], P1);
    // Another creature only: not itself.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(master)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    assert_eq!(s.power(bears), Some(5), "+3 for a 3-power Beastmaster");
    assert_eq!(s.toughness(bears), Some(2));
}

/// Ruling: X uses the Beastmaster's power as it last existed if it left.
#[test]
fn gruul_beastmaster_uses_last_known_power_if_it_left() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRUUL_BEASTMASTER, GRIZZLY_BEARS])
        .card_in_hand(P0, doom())
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let master = s.find_on_battlefield(P0, &GRUUL_BEASTMASTER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[master], P1);
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = cast_named(&s, P0, "Test Doom", vec![Target::Object(master)]);
    let s = settle(&s);
    assert!(!on_bf(&s, master));
    assert_eq!(s.power(bears), Some(4));
}

/// Ruling: if the Beastmaster's power is negative as the ability resolves,
/// X is 0: the target doesn't lose power.
#[test]
fn gruul_beastmaster_negative_power_counts_as_zero() {
    let shrink = CardDefinition::instant(OracleId::new("rna-g-shrink"), "Test Shrink", "{0}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, -4, 0));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRUUL_BEASTMASTER, GRIZZLY_BEARS])
        .card_in_hand(P0, shrink)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let master = s.find_on_battlefield(P0, &GRUUL_BEASTMASTER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[master], P1);
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = cast_named(&s, P0, "Test Shrink", vec![Target::Object(master)]);
    let s = settle(&s);
    assert_eq!(s.power(master), Some(-2));
    assert_eq!(s.power(bears), Some(2), "X is 0, not -2");
}

#[test]
fn gruul_beastmaster_has_riot() {
    let s = Scenario::new()
        .hand(P0, &[GRUUL_BEASTMASTER])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GRUUL_BEASTMASTER,
        vec![],
        Payment::from_pool(),
    ));
    let id = enter_choice_for(&s, &GRUUL_BEASTMASTER);
    let s = option(&s, P0, 0);
    assert!(s.has_keyword(id, Keyword::Haste));
}

// ----- Guardian Project -----------------------------------------------------

fn project_position(extra_graveyard: &[OracleId]) -> GameState {
    Scenario::new()
        .battlefield(P0, &[GUARDIAN_PROJECT])
        .hand(
            P0,
            &[GRIZZLY_BEARS, GRIZZLY_BEARS, SAVANNAH_LIONS, SERRA_ANGEL],
        )
        .graveyard(P0, extra_graveyard)
        .mana(P0, ManaType::Green, 12)
        .mana(P0, ManaType::White, 3)
        .unknown_library(P0, 10)
        .build()
}

fn hand_size(s: &GameState) -> usize {
    s.player(P0).hand.len()
}

#[test]
fn guardian_project_draws_for_a_new_name_only() {
    let s = project_position(&[]);
    let before = hand_size(&s);
    // First Bears: a new name, draw (-1 for the cast, +1 for the draw).
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(hand_size(&s), before);
    // Second Bears: shares a name with a creature you control.
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(hand_size(&s), before - 1);
    // Lions: new name again.
    let s = settle(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    assert_eq!(hand_size(&s), before - 1);
}

#[test]
fn guardian_project_does_not_draw_for_a_name_in_your_graveyard() {
    let s = project_position(&[SERRA_ANGEL]);
    let before = hand_size(&s);
    let s = settle(&cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool()));
    assert_eq!(hand_size(&s), before - 1);
    assert_eq!(s.stack.len(), 0, "never triggered");
}

#[test]
fn guardian_project_ignores_tokens_and_opponents_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GUARDIAN_PROJECT])
        .hand(P0, &[BIOGENIC_OOZE])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 5)
        .unknown_library(P0, 10)
        .build();
    let before = hand_size(&s);
    // Biogenic Ooze draws (nontoken, new name); its Ooze token doesn't.
    let s = settle(&cast(&s, P0, &BIOGENIC_OOZE, vec![], Payment::from_pool()));
    let s = settle(&s);
    assert_eq!(
        hand_size(&s),
        before,
        "one draw for the card, none for the token"
    );
}

/// Ruling: if the entering creature dies with the ability on the stack, its
/// card is now a creature card in your graveyard sharing its name: no draw.
#[test]
fn guardian_project_rechecks_as_it_resolves() {
    let s = Scenario::new()
        .battlefield(P0, &[GUARDIAN_PROJECT])
        .hand(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, doom())
        .mana(P0, ManaType::Green, 2)
        .unknown_library(P0, 10)
        .build();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1, "Guardian Project's trigger");
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let hand = hand_size(&s);
    let s = cast_named(&s, P0, "Test Doom", vec![Target::Object(bears)]);
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(
        hand_size(&s),
        hand - 1,
        "no draw: only the Doom left the hand"
    );
}

// ----- Open the Gates -------------------------------------------------------

#[test]
fn open_the_gates_finds_a_basic_land_or_a_gate_only() {
    let s = Scenario::new()
        .library(P0, &[GRIZZLY_BEARS, GRUUL_GUILDGATE, FOREST])
        .hand(P0, &[OPEN_THE_GATES])
        .mana(P0, ManaType::Green, 1)
        .build();
    let gate = find_in_library(&s, P0, &GRUUL_GUILDGATE).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &OPEN_THE_GATES, vec![], Payment::from_pool()));
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature can't be found"
    );
    let with_gate = choose(&s, P0, vec![gate]);
    assert!(with_gate.find_in_hand(P0, &GRUUL_GUILDGATE).is_some());
    let with_forest = choose(&s, P0, vec![forest]);
    assert!(with_forest.find_in_hand(P0, &FOREST).is_some());
}

// ----- Rampage of the Clans -------------------------------------------------

#[test]
fn rampage_of_the_clans_gives_each_controller_a_centaur_per_permanent_destroyed() {
    let s = Scenario::new()
        .battlefield(P0, &[SOL_RING, GUARDIAN_PROJECT, GRIZZLY_BEARS])
        .battlefield(
            P1,
            &[WILDERNESS_RECLAMATION, ORNITHOPTER, DARKSTEEL_COLOSSUS],
        )
        .hand(P0, &[RAMPAGE_OF_THE_CLANS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &RAMPAGE_OF_THE_CLANS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(tokens_of(&s, P0, token_ids::CENTAUR_3_3_GREEN).len(), 2);
    // An artifact creature counts once; the indestructible one isn't destroyed.
    assert_eq!(tokens_of(&s, P1, token_ids::CENTAUR_3_3_GREEN).len(), 2);
    assert!(s.find_on_battlefield(P1, &DARKSTEEL_COLOSSUS).is_some());
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

// ----- Regenesis ------------------------------------------------------------

#[test]
fn regenesis_returns_up_to_two_permanent_cards() {
    let s = Scenario::new()
        .graveyard(P0, &[GRIZZLY_BEARS, FOREST, SOL_RING, LIGHTNING_BOLT])
        .graveyard(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[REGENESIS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let theirs = s.find_in_graveyard(P1, &SAVANNAH_LIONS).unwrap();
    for bad in [vec![bears, forest, ring], vec![bolt], vec![theirs]] {
        assert!(refused(
            &s,
            P0,
            bad.into_iter().map(Target::Object).collect(),
            &REGENESIS
        ));
    }
    let s = resolve_top(&cast(
        &s,
        P0,
        &REGENESIS,
        vec![Target::Object(forest), Target::Object(ring)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn regenesis_works_with_one_target() {
    let s = Scenario::new()
        .graveyard(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[REGENESIS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REGENESIS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

// ----- Sagittars' Volley ----------------------------------------------------

#[test]
fn sagittars_volley_destroys_a_flier_and_pings_opposing_fliers() {
    let s = Scenario::new()
        .battlefield(P0, &[ORNITHOPTER, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL, SPIRE_MANGLER, SAVANNAH_LIONS])
        .hand(P0, &[SAGITTARS_VOLLEY])
        .mana(P0, ManaType::Green, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let mangler = s.find_on_battlefield(P1, &SPIRE_MANGLER).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(refused(
        &s,
        P0,
        vec![Target::Object(bears)],
        &SAGITTARS_VOLLEY
    ));
    assert!(refused(
        &s,
        P0,
        vec![Target::Object(lions)],
        &SAGITTARS_VOLLEY
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SAGITTARS_VOLLEY,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(!on_bf(&s, angel));
    assert!(!on_bf(&s, mangler), "1 damage kills the 2/1 flier");
    assert!(on_bf(&s, lions), "not a flier");
    let ornithopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    assert_eq!(s.object(ornithopter).unwrap().damage, 0, "your own flier");
}

/// Ruling: with an illegal target the spell doesn't resolve: no damage.
#[test]
fn sagittars_volley_does_nothing_if_its_target_is_gone() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, SPIRE_MANGLER])
        .hand(P0, &[SAGITTARS_VOLLEY])
        .card_in_hand(P1, doom())
        .mana(P0, ManaType::Green, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let mangler = s.find_on_battlefield(P1, &SPIRE_MANGLER).unwrap();
    let s = cast(
        &s,
        P0,
        &SAGITTARS_VOLLEY,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&cast_named(
        &s,
        P1,
        "Test Doom",
        vec![Target::Object(angel)],
    ));
    assert!(on_bf(&s, mangler));
}

// ----- Saruli Caretaker -----------------------------------------------------

#[test]
fn saruli_caretaker_taps_itself_and_another_creature_for_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[SARULI_CARETAKER, GRIZZLY_BEARS])
        .build();
    let id = s.find_on_battlefield(P0, &SARULI_CARETAKER).unwrap();
    assert!(s.has_keyword(id, Keyword::Defender));
    assert_eq!((s.power(id), s.toughness(id)), (Some(0), Some(3)));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = s
        .abilities_of(id)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = activate_for_mana(
        &s,
        P0,
        id,
        i,
        Payment {
            additional: vec![AdditionalCost::Tap(vec![bears])],
            ..Payment::from_pool()
        },
        ManaType::Blue,
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert!(s.object(id).unwrap().tapped);
    assert!(s.object(bears).unwrap().tapped);
}

#[test]
fn saruli_caretaker_needs_another_untapped_creature() {
    let s = Scenario::new().battlefield(P0, &[SARULI_CARETAKER]).build();
    let id = s.find_on_battlefield(P0, &SARULI_CARETAKER).unwrap();
    let i = s
        .abilities_of(id)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    assert!(activate(&s, P0, id, i, vec![], Payment::from_pool()).is_err());
}

// ----- Sauroform Hybrid and Trollbred Guardian ------------------------------

#[test]
fn sauroform_hybrid_adapts_four_once() {
    let s = Scenario::new()
        .battlefield(P0, &[SAUROFORM_HYBRID])
        .mana(P0, ManaType::Green, 12)
        .build();
    let id = s.find_on_battlefield(P0, &SAUROFORM_HYBRID).unwrap();
    let i = ability_index(&s, id, "Adapt 4");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(counters_on(&s, id), 4);
    assert_eq!((s.power(id), s.toughness(id)), (Some(6), Some(6)));
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(counters_on(&s, id), 4, "already has counters");
}

#[test]
fn trollbred_guardian_adapts_and_gives_trample_to_creatures_with_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[TROLLBRED_GUARDIAN, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .counters(P0, &SAVANNAH_LIONS, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[HILL_GIANT])
        .counters(P1, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Green, 3)
        .build();
    let guardian = s.find_on_battlefield(P0, &TROLLBRED_GUARDIAN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(!s.has_keyword(guardian, Keyword::Trample));
    assert!(s.has_keyword(lions, Keyword::Trample));
    assert!(!s.has_keyword(bears, Keyword::Trample));
    assert!(!s.has_keyword(giant, Keyword::Trample), "only yours");
    let i = ability_index(&s, guardian, "Adapt 2");
    let s = resolve_top(&activate(&s, P0, guardian, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(counters_on(&s, guardian), 2);
    assert!(s.has_keyword(guardian, Keyword::Trample));
}

// ----- Silhana Wayfinder ----------------------------------------------------

#[test]
fn silhana_wayfinder_puts_a_creature_or_land_on_top_and_the_rest_below() {
    let s = Scenario::new()
        .hand(P0, &[SILHANA_WAYFINDER])
        .library(
            P0,
            &[
                LIGHTNING_BOLT,
                SHOCK,
                HILL_GIANT,
                PACIFISM,
                SAVANNAH_LIONS,
                FOREST,
            ],
        )
        .mana(P0, ManaType::Green, 2)
        .build();
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    let lions = find_in_library(&s, P0, &SAVANNAH_LIONS).unwrap();
    let bolt = find_in_library(&s, P0, &LIGHTNING_BOLT).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SILHANA_WAYFINDER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    // Only among the top four: Savannah Lions (fifth) and a noncreature
    // card are refused.
    for bad in [lions, bolt] {
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![bad]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = choose(&s, P0, vec![giant]);
    assert_eq!(s.player(P0).library[0], giant);
    assert_eq!(s.player(P0).library.len(), 6);
    // Untouched cards 5 and 6 stay above the bottomed three.
    assert_eq!(s.player(P0).library[1], lions);
}

#[test]
fn silhana_wayfinder_may_take_nothing() {
    let s = Scenario::new()
        .hand(P0, &[SILHANA_WAYFINDER])
        .library(P0, &[HILL_GIANT, SHOCK, PACIFISM, LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SILHANA_WAYFINDER,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![]);
    // All four go to the bottom (random order): the Forest is now on top.
    assert_eq!(
        s.player(P0).library[0],
        find_in_library(&s, P0, &FOREST).unwrap()
    );
    assert_ne!(s.player(P0).library[0], giant);
}

// ----- Steeple Creeper ------------------------------------------------------

#[test]
fn steeple_creeper_gains_flying_for_three_blue() {
    let s = Scenario::new()
        .battlefield(P0, &[STEEPLE_CREEPER])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let id = s.find_on_battlefield(P0, &STEEPLE_CREEPER).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(4), Some(2)));
    assert!(!s.has_keyword(id, Keyword::Flying));
    let i = ability_index(&s, id, "gains flying");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(id, Keyword::Flying));
}

#[test]
fn steeple_creeper_needs_blue_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[STEEPLE_CREEPER])
        .mana(P0, ManaType::Green, 4)
        .build();
    let id = s.find_on_battlefield(P0, &STEEPLE_CREEPER).unwrap();
    let i = ability_index(&s, id, "gains flying");
    assert!(activate(&s, P0, id, i, vec![], Payment::from_pool()).is_err());
}

// ----- Stony Strength -------------------------------------------------------

#[test]
fn stony_strength_counters_and_untaps_your_creature() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[STONY_STRENGTH])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(refused(
        &s,
        P0,
        vec![Target::Object(giant)],
        &STONY_STRENGTH
    ));
    let tapped = resolve_top(&cast(
        &s,
        P0,
        &STONY_STRENGTH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(counters_on(&tapped, bears), 1);
    assert!(!tapped.object(bears).unwrap().tapped);
    // An untapped creature is a fine target too.
    let untapped = resolve_top(&cast(
        &s,
        P0,
        &STONY_STRENGTH,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert_eq!(counters_on(&untapped, lions), 1);
}

// ----- Sylvan Brushstrider --------------------------------------------------

#[test]
fn sylvan_brushstrider_gains_two_life() {
    let s = Scenario::new()
        .hand(P0, &[SYLVAN_BRUSHSTRIDER])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &SYLVAN_BRUSHSTRIDER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 22);
}

// ----- Territorial Boar -----------------------------------------------------

#[test]
fn territorial_boar_grows_when_a_big_creature_enters_under_your_control() {
    let s = Scenario::new()
        .battlefield(P0, &[TERRITORIAL_BOAR])
        .hand(P0, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .hand(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 5)
        .mana(P0, ManaType::Green, 2)
        .build();
    let boar = s.find_on_battlefield(P0, &TERRITORIAL_BOAR).unwrap();
    // A small creature doesn't trigger it.
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.power(boar), Some(2));
    assert!(!s.has_keyword(boar, Keyword::Vigilance));
    // A 4-power one does.
    let s = settle(&cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool()));
    assert_eq!((s.power(boar), s.toughness(boar)), (Some(3), Some(3)));
    assert!(s.has_keyword(boar, Keyword::Vigilance));
}

#[test]
fn territorial_boar_ignores_opponents_big_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[TERRITORIAL_BOAR])
        .hand(P1, &[SERRA_ANGEL])
        .mana(P1, ManaType::White, 5)
        .build();
    let boar = s.find_on_battlefield(P0, &TERRITORIAL_BOAR).unwrap();
    let s = settle(&cast(&s, P1, &SERRA_ANGEL, vec![], Payment::from_pool()));
    assert_eq!(s.power(boar), Some(2));
}

// ----- Titanic Brawl --------------------------------------------------------

#[test]
fn titanic_brawl_makes_your_creature_fight_theirs() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[TITANIC_BRAWL])
        .mana(P0, ManaType::Green, 2)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(refused(
        &s,
        P0,
        vec![Target::Object(giant), Target::Object(bears)],
        &TITANIC_BRAWL
    ));
    assert!(refused(
        &s,
        P0,
        vec![Target::Object(lions), Target::Object(lions)],
        &TITANIC_BRAWL
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &TITANIC_BRAWL,
        vec![Target::Object(giant), Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(!on_bf(&s, lions));
    assert_eq!(s.object(giant).unwrap().damage, 2);
}

#[test]
fn titanic_brawl_costs_one_less_only_for_a_creature_with_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[TITANIC_BRAWL])
        .mana(P0, ManaType::Green, 1)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(refused(
        &s,
        P0,
        vec![Target::Object(giant), Target::Object(lions)],
        &TITANIC_BRAWL
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &TITANIC_BRAWL,
        vec![Target::Object(bears), Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(!on_bf(&s, lions));
}

/// Ruling: if either target is illegal as it resolves, nobody fights.
#[test]
fn titanic_brawl_does_nothing_if_a_target_is_gone() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[SAVANNAH_LIONS, GRIZZLY_BEARS])
        .hand(P0, &[TITANIC_BRAWL])
        .card_in_hand(P1, doom())
        .mana(P0, ManaType::Green, 2)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = cast(
        &s,
        P0,
        &TITANIC_BRAWL,
        vec![Target::Object(giant), Target::Object(lions)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&cast_named(
        &s,
        P1,
        "Test Doom",
        vec![Target::Object(lions)],
    ));
    assert_eq!(s.object(giant).unwrap().damage, 0);
}

// ----- Tower Defense --------------------------------------------------------

#[test]
fn tower_defense_covers_only_creatures_you_control_when_it_resolves() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[TOWER_DEFENSE, ELVISH_MYSTIC])
        .mana(P0, ManaType::Green, 6)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(&s, P0, &TOWER_DEFENSE, vec![], Payment::from_pool()));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(7)));
    assert!(s.has_keyword(bears, Keyword::Reach));
    assert_eq!(s.toughness(lions), Some(1));
    let s = resolve_top(&cast(&s, P0, &ELVISH_MYSTIC, vec![], Payment::from_pool()));
    let giant = s.find_on_battlefield(P0, &ELVISH_MYSTIC).unwrap();
    assert_eq!(s.toughness(giant), Some(1));
    assert!(!s.has_keyword(giant, Keyword::Reach));
}

// ----- Wilderness Reclamation -----------------------------------------------

#[test]
fn wilderness_reclamation_untaps_your_lands_at_your_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[WILDERNESS_RECLAMATION])
        .battlefield_tapped(P0, &[FOREST, FOREST])
        .battlefield_tapped(P1, &[FOREST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    let mine = s.find_all_on_battlefield(P0, &FOREST);
    assert!(mine.iter().all(|f| !s.object(*f).unwrap().tapped));
    let theirs = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(s.object(theirs).unwrap().tapped, "their lands stay tapped");
}
