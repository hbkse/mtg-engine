//! Ravnica Allegiance (RNA): white cards.

use crate::common::*;

use mtg_engine::cards::ids::*;
use mtg_engine::cards::token_ids;

use mtg_engine::*;

#[test]
fn ministrant_of_obligation_afterlife_two() {
    let doom = CardDefinition::instant(OracleId::new("rna-w-doom"), "Test Doom", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[MINISTRANT_OF_OBLIGATION])
        .card_in_hand(P1, doom)
        .build();
    let me = s
        .find_on_battlefield(P0, &MINISTRANT_OF_OBLIGATION)
        .unwrap();
    let s = act(&s, GameAction::pass(P0));
    let card = s.find_in_hand_named(P1, "Test Doom").unwrap();
    let s = resolve_top(
        &cast_from(&s, P1, card, vec![Target::Object(me)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.stack.len(), 1, "afterlife triggered");
    let s = resolve_top(&s);
    let spirits: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.oracle_id == Some(token_ids::SPIRIT_1_1_WHITE_BLACK))
        .map(|o| o.id)
        .collect();
    assert_eq!(spirits.len(), 2);
    assert!(
        spirits
            .iter()
            .all(|t| s.object(*t).unwrap().controller == P0)
    );
    assert!(s.has_keyword(spirits[0], Keyword::Flying));
}

/// Tithe Taker: during its controller's turn, opponents' spells cost {1}
/// more and their non-mana abilities cost {1} more; not on their own turn;
/// afterlife 1.
#[test]
fn tithe_taker_taxes_opponents_during_your_turn() {
    let zap = CardDefinition::instant(OracleId::new("rna-w-zap"), "Test Zap", "{R}")
        .spell(vec![TargetSpec::player()], Effect::damage(1, 0));
    let board = |active: PlayerId| {
        Scenario::new()
            .battlefield(P0, &[TITHE_TAKER])
            .card_in_hand(P1, zap.clone())
            .mana(P1, ManaType::Red, 1)
            .active_player(active)
            .build()
    };
    let s = act(&board(P0), GameAction::pass(P0));
    let card = s.find_in_hand_named(P1, "Test Zap").unwrap();
    assert!(cast_from(&s, P1, card, vec![Target::Player(P0)], Payment::from_pool()).is_err());
    let s = board(P1);
    let card = s.find_in_hand_named(P1, "Test Zap").unwrap();
    assert!(cast_from(&s, P1, card, vec![Target::Player(P0)], Payment::from_pool()).is_ok());
    let me = s.find_on_battlefield(P0, &TITHE_TAKER).unwrap();
    assert!(
        s.abilities_of(me)
            .iter()
            .any(|a| matches!(a, Ability::Triggered(_))),
        "afterlife"
    );
}

/// Forbidding Spirit: until its controller's next turn, each creature
/// attacking them costs {2}; then attacking is free again.
#[test]
fn forbidding_spirit_taxes_attacks_until_your_next_turn() {
    let s = Scenario::new()
        .hand(P0, &[FORBIDDING_SPIRIT])
        .mana(P0, ManaType::White, 3)
        .battlefield(P1, &[GRIZZLY_BEARS, PLAINS, PLAINS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FORBIDDING_SPIRIT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let at_p1s_attack = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.active_player == P1
                && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        })
    };
    let declare_p1 = |s: &GameState, attackers: &[ObjectId], payment: Payment| {
        apply(
            s,
            GameAction::declare_attackers(
                P1,
                attackers
                    .iter()
                    .map(|a| AttackDeclaration {
                        attacker: *a,
                        target: AttackTarget::Player(P0),
                    })
                    .collect(),
            )
            .payment(payment)
            .build(),
            &ApplyFlags::NONE,
        )
    };
    let s = at_p1s_attack(&s);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let plains = s.find_all_on_battlefield(P1, &PLAINS);
    assert!(declare_p1(&s, &[bears], Payment::default()).is_err());
    assert!(declare_p1(&s, &[bears], Payment::tap(&plains)).is_ok());
    let s = declare_p1(&s, &[], Payment::default()).unwrap();
    let s = advance_until(&s, |s| s.turn.active_player == P0);
    let s = at_p1s_attack(&s);
    assert!(declare_p1(&s, &[bears], Payment::default()).is_ok());
}

/// Passes until the stack is empty (or a decision is pending).
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn refused_targets(s: &GameState, target: Target) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![target],
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

fn alive(s: &GameState, id: ObjectId) -> bool {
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

fn to_declare_attackers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

fn to_declare_blockers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

// ----- Angel of Grace -----------------------------------------------------

#[test]
fn angel_of_grace_replaces_lethal_damage_with_one_life() {
    let s = Scenario::new()
        .life(P0, 2)
        .hand(P0, &[ANGEL_OF_GRACE, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = settle(&cast(&s, P0, &ANGEL_OF_GRACE, vec![], Payment::from_pool()));
    let angel = s.find_on_battlefield(P0, &ANGEL_OF_GRACE).unwrap();
    assert!(s.has_keyword(angel, Keyword::Flying));
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 1);
    // Life loss isn't damage.
    assert!(s.status == GameStatus::InProgress);
}

#[test]
fn angel_of_grace_from_the_graveyard_sets_your_life_to_ten() {
    for (before, after) in [(2, 10), (25, 10)] {
        let s = Scenario::new()
            .life(P0, before)
            .graveyard(P0, &[ANGEL_OF_GRACE])
            .mana(P0, ManaType::White, 6)
            .build();
        let id = s.find_in_graveyard(P0, &ANGEL_OF_GRACE).unwrap();
        let i = ability_index(&s, id, "Your life total becomes 10");
        let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
        assert_eq!(s.player(P0).life, after);
        assert!(s.find_in_graveyard(P0, &ANGEL_OF_GRACE).is_none(), "exiled");
    }
}

// ----- Angelic Exaltation -------------------------------------------------

#[test]
fn angelic_exaltation_pumps_a_lone_attacker_by_your_creature_count() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                ANGELIC_EXALTATION,
                GRIZZLY_BEARS,
                SAVANNAH_LIONS,
                HILL_GIANT,
            ],
        )
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let alone = settle(&attack(&to_declare_attackers(&s), P0, &[bears], P1));
    assert_eq!(
        (alone.power(bears), alone.toughness(bears)),
        (Some(5), Some(5))
    );
    let two = settle(&attack(&to_declare_attackers(&s), P0, &[bears, lions], P1));
    assert_eq!(two.power(bears), Some(2), "not alone");
}

// ----- Arrester's Zeal ----------------------------------------------------

#[test]
fn arresters_zeal_gives_flying_only_when_cast_in_your_main_phase() {
    let main = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[ARRESTERS_ZEAL])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = main.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &main,
        P0,
        &ARRESTERS_ZEAL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Flying));
    let combat = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[GRIZZLY_BEARS, PLAINS])
        .hand(P0, &[ARRESTERS_ZEAL])
        .build();
    let bears = combat.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let plains = combat.find_on_battlefield(P0, &PLAINS).unwrap();
    let s = resolve_top(&cast(
        &combat,
        P0,
        &ARRESTERS_ZEAL,
        vec![Target::Object(bears)],
        Payment::tap(&[plains]),
    ));
    assert_eq!(s.power(bears), Some(4));
    assert!(!s.has_keyword(bears, Keyword::Flying));
}

// ----- Bring to Trial -----------------------------------------------------

#[test]
fn bring_to_trial_exiles_a_creature_with_power_four_or_more() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, TRAPJAW_TYRANT])
        .hand(P0, &[BRING_TO_TRIAL])
        .mana(P0, ManaType::White, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let tyrant = s.find_on_battlefield(P1, &TRAPJAW_TYRANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &BRING_TO_TRIAL,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &BRING_TO_TRIAL,
        vec![Target::Object(tyrant)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &TRAPJAW_TYRANT).is_none());
    assert!(s.find_in_graveyard(P1, &TRAPJAW_TYRANT).is_none(), "exiled");
}

// ----- Civic Stalwart -----------------------------------------------------

#[test]
fn civic_stalwart_pumps_your_creatures_as_it_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[CIVIC_STALWART, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 5)
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = settle(&cast(&s, P0, &CIVIC_STALWART, vec![], Payment::from_pool()));
    let stalwart = s.find_on_battlefield(P0, &CIVIC_STALWART).unwrap();
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.power(stalwart), Some(4), "including itself");
    assert_eq!(s.power(theirs), Some(2));
    // Later arrivals don't get it.
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    let lions = s.find_all_on_battlefield(P0, &SAVANNAH_LIONS)[0];
    assert_eq!(s.power(lions), Some(2));
}

// ----- Expose to Daylight -------------------------------------------------

#[test]
fn expose_to_daylight_destroys_an_artifact_or_enchantment_and_scries() {
    let s = Scenario::new()
        .battlefield(P1, &[STRIDER_HARNESS, GRIZZLY_BEARS])
        .hand(P0, &[EXPOSE_TO_DAYLIGHT])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::White, 3)
        .build();
    let harness = s.find_on_battlefield(P1, &STRIDER_HARNESS).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &EXPOSE_TO_DAYLIGHT,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &EXPOSE_TO_DAYLIGHT,
        vec![Target::Object(harness)],
        Payment::from_pool(),
    ));
    assert!(!alive(&s, harness));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

// ----- Hero of Precinct One -----------------------------------------------

#[test]
fn hero_of_precinct_one_makes_a_human_for_a_multicolored_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[HERO_OF_PRECINCT_ONE])
        .hand(P0, &[LEGION_LIEUTENANT, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty(), "a mono-colored spell");
    let s = cast(&s, P0, &LEGION_LIEUTENANT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = settle(&s);
    let human = s.find_on_battlefield_named(P0, "Human Token").unwrap();
    assert!(s.object(human).unwrap().card.is_token);
    assert_eq!((s.power(human), s.toughness(human)), (Some(1), Some(1)));
}

// ----- Justiciar's Portal -------------------------------------------------

#[test]
fn justiciars_portal_blinks_your_creature_and_gives_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[JUSTICIARS_PORTAL])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &JUSTICIARS_PORTAL,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &JUSTICIARS_PORTAL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let back = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(back != bears, "a new object");
    assert_eq!(counters_on(&s, back), 0);
    assert!(s.has_keyword(back, Keyword::FirstStrike));
}

// ----- Knight of Sorrows --------------------------------------------------

#[test]
fn knight_of_sorrows_blocks_two_creatures_and_leaves_a_spirit() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KNIGHT_OF_SORROWS])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .unknown_library(P1, 3)
        .build();
    let knight = s.find_on_battlefield(P0, &KNIGHT_OF_SORROWS).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = act(&attack(&s, P1, &[bears, lions], P0), GameAction::pass(P1));
    let s = to_declare_blockers(&s);
    let double = |s: &GameState, blocker: ObjectId| {
        apply(
            s,
            GameAction::declare_blockers(
                P0,
                vec![
                    BlockDeclaration {
                        blocker,
                        attacker: bears,
                    },
                    BlockDeclaration {
                        blocker,
                        attacker: lions,
                    },
                ],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(double(&s, knight).is_ok());
    // An ordinary creature can't block two attackers.
    let other = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SAVANNAH_LIONS])
        .unknown_library(P1, 3)
        .build();
    let guard = other.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let a = other.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let b = other.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let other = to_declare_blockers(&act(&attack(&other, P1, &[a, b], P0), GameAction::pass(P1)));
    let r = apply(
        &other,
        GameAction::declare_blockers(
            P0,
            vec![
                BlockDeclaration {
                    blocker: guard,
                    attacker: a,
                },
                BlockDeclaration {
                    blocker: guard,
                    attacker: b,
                },
            ],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(r.is_err());
}

#[test]
fn knight_of_sorrows_has_afterlife() {
    let s = Scenario::new()
        .battlefield(P0, &[KNIGHT_OF_SORROWS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let knight = s.find_on_battlefield(P0, &KNIGHT_OF_SORROWS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(knight)],
        Payment::from_pool(),
    ));
    let spirit = s.find_on_battlefield_named(P0, "Spirit Token").unwrap();
    assert!(s.has_keyword(spirit, Keyword::Flying));
}

// ----- Lumbering Battlement -----------------------------------------------

#[test]
fn lumbering_battlement_exiles_creatures_for_plus_two_each_until_it_leaves() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS, HILL_GIANT])
        .hand(P0, &[LUMBERING_BATTLEMENT, IMPALE])
        .mana(P0, ManaType::White, 5)
        .mana(P0, ManaType::Black, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LUMBERING_BATTLEMENT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![bears, lions]);
    let battlement = s.find_on_battlefield(P0, &LUMBERING_BATTLEMENT).unwrap();
    assert!(s.has_keyword(battlement, Keyword::Vigilance));
    assert_eq!(
        (s.power(battlement), s.toughness(battlement)),
        (Some(8), Some(9))
    );
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    // When it leaves, they come back.
    let s = settle(&cast(
        &s,
        P0,
        &IMPALE,
        vec![Target::Object(battlement)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
}

#[test]
fn lumbering_battlement_cant_exile_tokens_or_itself() {
    let s = Scenario::new()
        .hand(P0, &[WATCHFUL_GIANT, LUMBERING_BATTLEMENT])
        .mana(P0, ManaType::White, 11)
        .build();
    let s = settle(&cast(&s, P0, &WATCHFUL_GIANT, vec![], Payment::from_pool()));
    let token = s.find_on_battlefield_named(P0, "Human Token").unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LUMBERING_BATTLEMENT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // Only the Giant is a legal choice: the token and Battlement itself aren't.
    let battlement = s.find_on_battlefield(P0, &LUMBERING_BATTLEMENT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![token],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![battlement],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

// ----- Rally to Battle ----------------------------------------------------

#[test]
fn rally_to_battle_pumps_and_untaps_your_creatures() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .hand(P0, &[RALLY_TO_BATTLE])
        .mana(P0, ManaType::White, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RALLY_TO_BATTLE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(!s.object(bears).unwrap().tapped);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(5)));
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(3), Some(4)));
    assert!(s.object(giant).unwrap().tapped);
    assert_eq!(s.power(giant), Some(3));
}

// ----- Resolute Watchdog --------------------------------------------------

#[test]
fn resolute_watchdog_sacrifices_to_protect_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[RESOLUTE_WATCHDOG, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .build();
    let dog = s.find_on_battlefield(P0, &RESOLUTE_WATCHDOG).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(dog, Keyword::Defender));
    let i = ability_index(&s, dog, "Sacrifice this creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            dog,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(!alive(&s, dog));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
}

// ----- Sky Tether ---------------------------------------------------------

#[test]
fn sky_tether_gives_defender_and_removes_flying() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SKY_TETHER])
        .mana(P0, ManaType::White, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(s.has_keyword(angel, Keyword::Flying));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SKY_TETHER,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(angel, Keyword::Defender));
    assert!(!s.has_keyword(angel, Keyword::Flying));
    assert!(s.has_keyword(angel, Keyword::Vigilance), "keeps the rest");
}

// ----- Smothering Tithe ---------------------------------------------------

#[test]
fn smothering_tithe_makes_a_treasure_unless_the_drawer_pays_two() {
    for pays in [false, true] {
        let s = Scenario::new()
            .step(Step::End)
            .battlefield(P0, &[SMOTHERING_TITHE])
            .battlefield(P1, &[ISLAND, ISLAND])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let islands = s.find_all_on_battlefield(P1, &ISLAND);
        let s = advance_until(&s, |s| {
            s.turn.active_player == P1 && s.turn.step == Step::Draw && !s.stack.is_empty()
        });
        let s = resolve_top(&s);
        let s = pay(
            &s,
            P1,
            if pays {
                Some(Payment::tap(&islands))
            } else {
                None
            },
        );
        assert_eq!(
            s.find_on_battlefield_named(P0, "Treasure Token").is_some(),
            !pays
        );
    }
}

// ----- Spirit of the Spires -----------------------------------------------

#[test]
fn spirit_of_the_spires_gives_other_fliers_extra_toughness() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[SPIRIT_OF_THE_SPIRES, SYNDICATE_MESSENGER, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let spires = s.find_on_battlefield(P0, &SPIRIT_OF_THE_SPIRES).unwrap();
    let messenger = s.find_on_battlefield(P0, &SYNDICATE_MESSENGER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert_eq!(s.toughness(spires), Some(4), "not itself");
    assert_eq!(s.toughness(messenger), Some(4));
    assert_eq!(s.toughness(bears), Some(2));
    assert_eq!(s.toughness(angel), Some(4), "not an opponent's");
}

// ----- Summary Judgment ---------------------------------------------------

#[test]
fn summary_judgment_deals_five_in_your_main_phase_and_three_otherwise() {
    let main = Scenario::new()
        .battlefield_tapped(P1, &[TRAPJAW_TYRANT, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SUMMARY_JUDGMENT])
        .mana(P0, ManaType::White, 2)
        .build();
    let tyrant = main.find_on_battlefield(P1, &TRAPJAW_TYRANT).unwrap();
    let giant = main.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &main,
            P0,
            &SUMMARY_JUDGMENT,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "untapped"
    );
    let s = resolve_top(&cast(
        &main,
        P0,
        &SUMMARY_JUDGMENT,
        vec![Target::Object(tyrant)],
        Payment::from_pool(),
    ));
    assert!(!alive(&s, tyrant), "5 damage kills the 5/5");
    let combat = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[PLAINS, PLAINS])
        .battlefield_tapped(P1, &[TRAPJAW_TYRANT])
        .hand(P0, &[SUMMARY_JUDGMENT])
        .build();
    let tyrant = combat.find_on_battlefield(P1, &TRAPJAW_TYRANT).unwrap();
    let plains = combat.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &combat,
        P0,
        &SUMMARY_JUDGMENT,
        vec![Target::Object(tyrant)],
        Payment::tap(&plains),
    ));
    assert_eq!(s.object(tyrant).unwrap().damage, 3);
}

// ----- Syndicate Messenger ------------------------------------------------

#[test]
fn syndicate_messenger_flies_and_leaves_a_spirit() {
    let s = Scenario::new()
        .battlefield(P0, &[SYNDICATE_MESSENGER])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let me = s.find_on_battlefield(P0, &SYNDICATE_MESSENGER).unwrap();
    assert!(s.has_keyword(me, Keyword::Flying));
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(me)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield_named(P0, "Spirit Token").is_some());
}

// ----- Tenth District Veteran ---------------------------------------------

#[test]
fn tenth_district_veteran_untaps_another_creature_when_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[TENTH_DISTRICT_VETERAN])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .build();
    let vet = s.find_on_battlefield(P0, &TENTH_DISTRICT_VETERAN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(vet, Keyword::Vigilance));
    let s = attack(&to_declare_attackers(&s), P0, &[vet], P1);
    assert!(refused_targets(&s, Target::Object(vet)), "another creature");
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(!s.object(bears).unwrap().tapped);
}

// ----- Twilight Panther / Watchful Giant / Elite Arrester -----------------

#[test]
fn twilight_panther_gains_deathtouch_for_black_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[TWILIGHT_PANTHER])
        .mana(P0, ManaType::Black, 1)
        .build();
    let me = s.find_on_battlefield(P0, &TWILIGHT_PANTHER).unwrap();
    assert!(!s.has_keyword(me, Keyword::Deathtouch));
    let i = ability_index(&s, me, "gains deathtouch");
    let s = resolve_top(&activate(&s, P0, me, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(me, Keyword::Deathtouch));
}

#[test]
fn watchful_giant_makes_a_human_token() {
    let s = Scenario::new()
        .hand(P0, &[WATCHFUL_GIANT])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = settle(&cast(&s, P0, &WATCHFUL_GIANT, vec![], Payment::from_pool()));
    let human = s.find_on_battlefield_named(P0, "Human Token").unwrap();
    assert_eq!((s.power(human), s.toughness(human)), (Some(1), Some(1)));
}

#[test]
fn elite_arrester_taps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[ELITE_ARRESTER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let me = s.find_on_battlefield(P0, &ELITE_ARRESTER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, me, "Tap target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            me,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(bears).unwrap().tapped);
    assert!(s.object(me).unwrap().tapped);
}

// ----- Unbreakable Formation ----------------------------------------------

#[test]
fn unbreakable_formation_adds_counters_and_vigilance_in_your_main_phase() {
    let main = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[UNBREAKABLE_FORMATION])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = main.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = main.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &main,
        P0,
        &UNBREAKABLE_FORMATION,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    assert!(s.has_keyword(bears, Keyword::Vigilance));
    assert_eq!(counters_on(&s, bears), 1);
    assert!(!s.has_keyword(lions, Keyword::Indestructible));
    let combat = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[GRIZZLY_BEARS, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[UNBREAKABLE_FORMATION])
        .build();
    let bears = combat.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let plains = combat.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &combat,
        P0,
        &UNBREAKABLE_FORMATION,
        vec![],
        Payment::tap(&plains),
    ));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    assert!(!s.has_keyword(bears, Keyword::Vigilance));
    assert_eq!(counters_on(&s, bears), 0);
}

/// Sentinel's Mark: +1/+2 and vigilance; cast in your main phase its
/// addendum grants lifelink, flashed in on the opponent's turn it doesn't.
#[test]
fn sentinels_mark_addendum_grants_lifelink_in_your_main_phase() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SENTINELS_MARK])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SENTINELS_MARK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "the addendum trigger");
    let s = resolve_top(&s);
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.toughness(bears), Some(4));
    assert!(s.has_keyword(bears, Keyword::Vigilance));
    assert!(s.has_keyword(bears, Keyword::Lifelink));

    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SENTINELS_MARK])
        .mana(P0, ManaType::White, 2)
        .active_player(P1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SENTINELS_MARK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty(), "no addendum on their turn");
    assert!(s.has_keyword(bears, Keyword::Vigilance));
    assert!(!s.has_keyword(bears, Keyword::Lifelink));
}
