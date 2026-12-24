//! Behaviour tests for the white Hour of Devastation (HOU) cards, each
//! checked against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Resolves everything on the stack, stopping at a pending decision.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

fn refuses_targets(s: &GameState, player: PlayerId, target: ObjectId) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player,
            targets: vec![Target::Object(target)],
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

fn desert() -> CardDefinition {
    CardDefinition::land(OracleId::new("hou-w-desert"), "Test Desert").with_subtypes(&["Desert"])
}

fn cycle(s: &GameState, player: PlayerId, card: ObjectId) -> GameState {
    let i = ability_index(s, card, "Cycling");
    settle(&activate(s, player, card, i, vec![], Payment::from_pool()).unwrap())
}

// ----- Act of Heroism ----------------------------------------------------------------------

/// Act of Heroism: untap target creature, +2/+2, and it can block an
/// additional creature this turn (also when it is untapped already).
#[test]
fn act_of_heroism_untaps_pumps_and_lets_it_block_two() {
    let s = Scenario::new()
        .hand(P1, &[ACT_OF_HEROISM])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .battlefield(P1, &[PLAINS, PLAINS])
        .battlefield(P0, &[SAVANNAH_LIONS, BEAR_CUB])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[lions, cub], P1);
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&cast(
        &s,
        P1,
        &ACT_OF_HEROISM,
        vec![Target::Object(bears)],
        Payment::tap(&s.find_all_on_battlefield(P1, &PLAINS)[..2]),
    ));
    assert!(!s.object(bears).unwrap().tapped);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = act(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![
                BlockDeclaration {
                    blocker: bears,
                    attacker: lions,
                },
                BlockDeclaration {
                    blocker: bears,
                    attacker: cub,
                },
            ],
        )
        .build(),
    );
    assert!(s.object(bears).is_some());
}

/// Ruling: it also works on an untapped creature, and the effects stack.
#[test]
fn act_of_heroism_stacks_for_more_blocks() {
    let s = Scenario::new()
        .hand(P1, &[ACT_OF_HEROISM, ACT_OF_HEROISM])
        .battlefield(P1, &[GRIZZLY_BEARS, PLAINS, PLAINS, PLAINS, PLAINS])
        .battlefield(P0, &[SAVANNAH_LIONS, BEAR_CUB, GRIZZLY_BEARS])
        .build();
    let blocker = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let attackers: Vec<ObjectId> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .collect::<Vec<_>>();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &attackers, P1);
    let s = act(&s, GameAction::pass(P0));
    let plains = s.find_all_on_battlefield(P1, &PLAINS);
    let s = settle(&cast(
        &s,
        P1,
        &ACT_OF_HEROISM,
        vec![Target::Object(blocker)],
        Payment::tap(&plains[..2]),
    ));
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&cast(
        &s,
        P1,
        &ACT_OF_HEROISM,
        vec![Target::Object(blocker)],
        Payment::tap(&plains[2..]),
    ));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = attackers
        .iter()
        .map(|a| BlockDeclaration {
            blocker,
            attacker: *a,
        })
        .collect();
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(P1, blocks).build(),
            &ApplyFlags::NONE
        )
        .is_ok()
    );
}

// ----- Angel of Condemnation ---------------------------------------------------------------

/// Angel of Condemnation: "{2}{W}, {T}: Exile another target creature.
/// Return that card ... at the beginning of the next end step."
#[test]
fn angel_of_condemnation_exiles_until_the_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[ANGEL_OF_CONDEMNATION])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let angel = s.find_on_battlefield(P0, &ANGEL_OF_CONDEMNATION).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(angel, Keyword::Flying));
    assert!(s.has_keyword(angel, Keyword::Vigilance));
    let i = ability_index(&s, angel, "Return that card");
    assert!(
        activate(
            &s,
            P0,
            angel,
            i,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err(),
        "another creature"
    );
    let s = settle(
        &activate(
            &s,
            P0,
            angel,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.object(angel).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// "{2}{W}, {T}, Exert this creature: Exile another target creature until
/// this creature leaves the battlefield."
#[test]
fn angel_of_condemnation_exert_ability_lasts_until_it_leaves() {
    let s = Scenario::new()
        .hand(P0, &[MURDER])
        .battlefield(P0, &[ANGEL_OF_CONDEMNATION])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Black, 3)
        .build();
    let angel = s.find_on_battlefield(P0, &ANGEL_OF_CONDEMNATION).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, angel, "until this creature leaves");
    let s = settle(
        &activate(
            &s,
            P0,
            angel,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

// ----- Angel of the God-Pharaoh ------------------------------------------------------------

#[test]
fn angel_of_the_god_pharaoh_flies_and_cycles() {
    let s = Scenario::new()
        .hand(P0, &[ANGEL_OF_THE_GOD_PHARAOH])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &ANGEL_OF_THE_GOD_PHARAOH).unwrap();
    let s = cycle(&s, P0, card);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let s = Scenario::new()
        .battlefield(P0, &[ANGEL_OF_THE_GOD_PHARAOH])
        .build();
    let angel = s
        .find_on_battlefield(P0, &ANGEL_OF_THE_GOD_PHARAOH)
        .unwrap();
    assert!(s.has_keyword(angel, Keyword::Flying));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(4), Some(4)));
}

// ----- Aven of Enduring Hope ---------------------------------------------------------------

#[test]
fn aven_of_enduring_hope_gains_three() {
    let s = Scenario::new()
        .hand(P0, &[AVEN_OF_ENDURING_HOPE])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &AVEN_OF_ENDURING_HOPE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 23);
}

// ----- Crested Sunmare ---------------------------------------------------------------------

/// Crested Sunmare: "Other Horses you control have indestructible."
#[test]
fn crested_sunmare_makes_other_horses_indestructible() {
    let s = Scenario::new()
        .battlefield(P0, &[CRESTED_SUNMARE, CRESTED_SUNMARE])
        .battlefield(P1, &[CRESTED_SUNMARE])
        .build();
    let mine = s.find_all_on_battlefield(P0, &CRESTED_SUNMARE);
    for m in &mine {
        assert!(s.has_keyword(*m, Keyword::Indestructible));
    }
    let theirs = s.find_on_battlefield(P1, &CRESTED_SUNMARE).unwrap();
    assert!(!s.has_keyword(theirs, Keyword::Indestructible));
    let s = Scenario::new().battlefield(P0, &[CRESTED_SUNMARE]).build();
    let one = s.find_on_battlefield(P0, &CRESTED_SUNMARE).unwrap();
    assert!(!s.has_keyword(one, Keyword::Indestructible), "not itself");
}

/// "At the beginning of each end step, if you gained life this turn, create
/// a 5/5 white Horse creature token."
#[test]
fn crested_sunmare_makes_a_horse_if_you_gained_life() {
    let run = |gain: bool| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[CRESTED_SUNMARE])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5);
        if gain {
            sc = sc.hand(P0, &[RENEWED_FAITH]).mana(P0, ManaType::White, 3);
        }
        let s = sc.build();
        let s = if gain {
            settle(&cast(&s, P0, &RENEWED_FAITH, vec![], Payment::from_pool()))
        } else {
            s
        };
        let s = advance_until(&s, |s| s.turn.step == Step::End);
        settle(&s)
    };
    let s = run(true);
    let horse = s
        .permanents()
        .find(|o| o.card.name == "Horse Token" && o.card.is_token)
        .map(|o| o.id)
        .expect("a Horse token");
    assert_eq!((s.power(horse), s.toughness(horse)), (Some(5), Some(5)));
    assert_eq!(count_named(&s, P0, "Horse Token"), 1);
    assert_eq!(count_named(&run(false), P0, "Horse Token"), 0);
}

// ----- Dauntless Aven ----------------------------------------------------------------------

/// Dauntless Aven: "Whenever this creature attacks, untap target creature
/// you control."
#[test]
fn dauntless_aven_untaps_a_creature_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[DAUNTLESS_AVEN])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[SAVANNAH_LIONS])
        .build();
    let aven = s.find_on_battlefield(P0, &DAUNTLESS_AVEN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[aven], P1);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(refuses_targets(&s, P0, lions), "an opponent's creature");
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(!s.object(bears).unwrap().tapped);
    assert!(s.object(lions).unwrap().tapped);
}

// ----- Desert's Hold -----------------------------------------------------------------------

/// Desert's Hold: gain 3 if you control a Desert or one is in your
/// graveyard; the enchanted creature can't attack or block and its
/// activated abilities can't be activated.
#[test]
fn deserts_hold_gains_three_with_a_desert_only() {
    let run = |battlefield: bool, graveyard: bool| {
        let mut sc = Scenario::new()
            .hand(P0, &[DESERTS_HOLD])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::White, 3);
        if battlefield {
            sc = sc.permanent(P0, desert());
        }
        if graveyard {
            sc = sc.card_in_graveyard(P0, desert());
        }
        let s = sc.build();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let s = settle(&cast(
            &s,
            P0,
            &DESERTS_HOLD,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        ));
        s.player(P0).life
    };
    assert_eq!(run(true, false), 23);
    assert_eq!(run(false, true), 23);
    assert_eq!(run(false, false), 20);
}

#[test]
fn deserts_hold_stops_attacking_blocking_and_activated_abilities() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .active_player(P1)
        .attached(P0, &DESERTS_HOLD, P1, &FAN_BEARER)
        .battlefield(P1, &[FAN_BEARER, SAVANNAH_LIONS])
        .mana(P1, ManaType::Colorless, 2)
        .build();
    let fan = s.find_on_battlefield(P1, &FAN_BEARER).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(
                P1,
                vec![AttackDeclaration {
                    attacker: fan,
                    target: AttackTarget::Player(P0),
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let i = ability_index(&s, fan, "Tap target creature");
    assert!(
        activate(
            &s,
            P1,
            fan,
            i,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Disposal Mummy ----------------------------------------------------------------------

/// Disposal Mummy: "When this creature enters, exile target card from an
/// opponent's graveyard."
#[test]
fn disposal_mummy_exiles_a_card_from_an_opponents_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[DISPOSAL_MUMMY])
        .graveyard(P0, &[FOREST])
        .graveyard(P1, &[MOUNTAIN])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &DISPOSAL_MUMMY, vec![], Payment::from_pool()));
    let own = s.find_in_graveyard(P0, &FOREST).unwrap();
    assert!(refuses_targets(&s, P0, own), "your own graveyard");
    let theirs = s.find_in_graveyard(P1, &MOUNTAIN).unwrap();
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(theirs)]));
    assert!(s.find_in_graveyard(P1, &MOUNTAIN).is_none());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

// ----- Djeru, With Eyes Open ---------------------------------------------------------------

#[test]
fn djeru_fetches_a_planeswalker() {
    let s = Scenario::new()
        .hand(P0, &[DJERU_WITH_EYES_OPEN])
        .library(P0, &[FOREST, GIDEON_OF_THE_TRIALS])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DJERU_WITH_EYES_OPEN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let gideon = find_in_library(&s, P0, &GIDEON_OF_THE_TRIALS).unwrap();
    let s = choose(&s, P0, vec![gideon]);
    assert!(s.find_in_hand(P0, &GIDEON_OF_THE_TRIALS).is_some());
}

/// "If a source would deal damage to a planeswalker you control, prevent 1
/// of that damage": only planeswalkers (not you, not creatures), for any
/// source.
#[test]
fn djeru_prevents_one_damage_to_your_planeswalkers() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[DJERU_WITH_EYES_OPEN, GIDEON_OF_THE_TRIALS, GRIZZLY_BEARS],
        )
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 3)
        .build();
    let gideon = s.find_on_battlefield(P0, &GIDEON_OF_THE_TRIALS).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(gideon)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(gideon).unwrap().counter(&CounterKind::Loyalty), 1);
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 17);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

// ----- Djeru's Renunciation ----------------------------------------------------------------

#[test]
fn djerus_renunciation_taps_up_to_two_creatures() {
    let s = Scenario::new()
        .hand(P0, &[DJERUS_RENUNCIATION])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS, BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .build();
    let ids = [
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap(),
        s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap(),
        s.find_on_battlefield(P1, &BEAR_CUB).unwrap(),
    ];
    assert!(
        try_cast(
            &s,
            P0,
            &DJERUS_RENUNCIATION,
            ids.iter().map(|i| Target::Object(*i)).collect(),
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &DJERUS_RENUNCIATION,
        vec![Target::Object(ids[0]), Target::Object(ids[1])],
        Payment::from_pool(),
    ));
    assert!(s.object(ids[0]).unwrap().tapped && s.object(ids[1]).unwrap().tapped);
    assert!(!s.object(ids[2]).unwrap().tapped);
}

#[test]
fn djerus_renunciation_cycles() {
    let s = Scenario::new()
        .hand(P0, &[DJERUS_RENUNCIATION])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 1)
        .build();
    let card = s.find_in_hand(P0, &DJERUS_RENUNCIATION).unwrap();
    let s = cycle(&s, P0, card);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Dutiful Servants --------------------------------------------------------------------

#[test]
fn dutiful_servants_is_a_two_five_zombie() {
    let s = Scenario::new().battlefield(P0, &[DUTIFUL_SERVANTS]).build();
    let id = s.find_on_battlefield(P0, &DUTIFUL_SERVANTS).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(5)));
    assert!(s.characteristics(id).unwrap().has_subtype("Zombie"));
}

// ----- Gideon's Defeat ---------------------------------------------------------------------

/// Gideon's Defeat: "Exile target white creature that's attacking or
/// blocking. If it was a Gideon planeswalker, you gain 5 life."
#[test]
fn gideons_defeat_exiles_a_white_attacker_or_blocker_only() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .active_player(P1)
        .hand(P0, &[GIDEONS_DEFEAT])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = attack(&s, P1, &[angel, bears], P0);
    let s = act(&s, GameAction::pass(P1));
    for bad in [bears, lions] {
        assert!(
            try_cast(
                &s,
                P0,
                &GIDEONS_DEFEAT,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err(),
            "not a white attacking creature"
        );
    }
    let s = settle(&cast(
        &s,
        P0,
        &GIDEONS_DEFEAT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_none(), "exiled");
    assert_eq!(s.player(P0).life, 20, "not a Gideon");
}

#[test]
fn gideons_defeat_gains_five_for_an_attacking_gideon() {
    let s = Scenario::new()
        .hand(P0, &[GIDEONS_DEFEAT])
        .battlefield(P1, &[GIDEON_OF_THE_TRIALS])
        .battlefield(P0, &[PLAINS])
        .active_player(P1)
        .build();
    let gideon = s.find_on_battlefield(P1, &GIDEON_OF_THE_TRIALS).unwrap();
    let i = ability_index(&s, gideon, "becomes a 4/4");
    let s = settle(&activate(&s, P1, gideon, i, vec![], Payment::default()).unwrap());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[gideon], P0);
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast(
        &s,
        P0,
        &GIDEONS_DEFEAT,
        vec![Target::Object(gideon)],
        Payment::tap(&s.find_all_on_battlefield(P0, &PLAINS)),
    ));
    assert!(s.find_on_battlefield(P1, &GIDEON_OF_THE_TRIALS).is_none());
    assert_eq!(s.player(P0).life, 25);
}

// ----- God-Pharaoh's Faithful --------------------------------------------------------------

#[test]
fn god_pharaohs_faithful_gains_for_blue_black_or_red_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[GOD_PHARAOHS_FAITHFUL])
        .unknown_library(P0, 5)
        .hand(
            P0,
            &[
                LIGHTNING_BOLT,
                MURDER,
                GIANT_GROWTH,
                GRIZZLY_BEARS,
                DIVINATION,
            ],
        )
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let gain = |s: &GameState| s.player(P0).life;
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(gain(&s), 21, "red");
    let s = settle(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
    assert_eq!(gain(&s), 22, "blue");
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert_eq!(gain(&s), 23, "black");
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(gain(&s), 23, "green");
}

// ----- Hour of Revelation ------------------------------------------------------------------

/// Hour of Revelation: destroys all nonland permanents; {3} less with ten or
/// more nonland permanents on the battlefield.
#[test]
fn hour_of_revelation_destroys_nonlands_and_costs_less_with_many() {
    let few = Scenario::new()
        .hand(P0, &[HOUR_OF_REVELATION])
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 3)
        .build();
    assert!(
        try_cast(&few, P0, &HOUR_OF_REVELATION, vec![], Payment::from_pool()).is_err(),
        "full price"
    );
    let many = Scenario::new()
        .hand(P0, &[HOUR_OF_REVELATION])
        .battlefield(P0, &[GRIZZLY_BEARS; 5])
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[SAVANNAH_LIONS; 5])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = settle(&cast(
        &many,
        P0,
        &HOUR_OF_REVELATION,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.permanents().all(|o| o.card.name == "Forest"));
    let s2 = Scenario::new()
        .hand(P0, &[HOUR_OF_REVELATION])
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 6)
        .build();
    let s2 = settle(&cast(
        &s2,
        P0,
        &HOUR_OF_REVELATION,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s2.permanents().count(), 1);
}

// ----- Mummy Paramount ---------------------------------------------------------------------

#[test]
fn mummy_paramount_grows_when_another_zombie_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[MUMMY_PARAMOUNT])
        .hand(P0, &[DUTIFUL_SERVANTS, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Green, 2)
        .build();
    let mummy = s.find_on_battlefield(P0, &MUMMY_PARAMOUNT).unwrap();
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.power(mummy), Some(2), "not a Zombie");
    let s = settle(&cast(
        &s,
        P0,
        &DUTIFUL_SERVANTS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(mummy), s.toughness(mummy)), (Some(3), Some(3)));
}

// ----- Oketra's Last Mercy -----------------------------------------------------------------

/// Oketra's Last Mercy: your life total becomes 20; lands you control don't
/// untap during your next untap step (even ones that enter later).
#[test]
fn oketras_last_mercy_resets_life_and_freezes_lands() {
    for (from, to) in [(5, 20), (30, 20)] {
        let s = Scenario::new()
            .hand(P0, &[OKETRAS_LAST_MERCY])
            .life(P0, from)
            .mana(P0, ManaType::White, 3)
            .build();
        let s = settle(&cast(
            &s,
            P0,
            &OKETRAS_LAST_MERCY,
            vec![],
            Payment::from_pool(),
        ));
        assert_eq!(s.player(P0).life, to);
    }
    let s = Scenario::new()
        .hand(P0, &[OKETRAS_LAST_MERCY, FOREST])
        .battlefield_tapped(P0, &[FOREST, MOUNTAIN])
        .mana(P0, ManaType::White, 3)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &OKETRAS_LAST_MERCY,
        vec![],
        Payment::from_pool(),
    ));
    let s = play_land(&s, P0, &FOREST);
    let new_forest = s
        .find_all_on_battlefield(P0, &FOREST)
        .into_iter()
        .find(|f| !s.object(*f).unwrap().tapped)
        .unwrap();
    let old = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    // Tap the new land (a land that entered after the spell resolved),
    // then pass through the opponent's turn to mine.
    let s = activate(&s, P0, new_forest, 0, vec![], Payment::default()).unwrap();
    assert!(s.object(new_forest).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Draw);
    assert!(s.object(old).unwrap().tapped, "stays tapped");
    assert!(s.object(new_forest).unwrap().tapped, "a later land too");
    let s = advance_until(&s, |s| s.turn.number == 5 && s.turn.step == Step::Draw);
    assert!(!s.object(old).unwrap().tapped, "untaps a turn later");
    assert!(!s.object(new_forest).unwrap().tapped);
}

// ----- Sandblast ---------------------------------------------------------------------------

#[test]
fn sandblast_deals_five_to_an_attacker_or_blocker_only() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .hand(P1, &[SANDBLAST])
        .battlefield(P0, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .mana(P1, ManaType::White, 3)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let s = act(&s, GameAction::pass(P0));
    assert!(
        try_cast(
            &s,
            P1,
            &SANDBLAST,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P1,
        &SANDBLAST,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

// ----- Saving Grace ------------------------------------------------------------------------

/// Saving Grace: "Flash. Enchant creature you control. When this Aura
/// enters, all damage that would be dealt this turn to you and permanents
/// you control is dealt to enchanted creature instead. +0/+3."
#[test]
fn saving_grace_redirects_damage_to_the_enchanted_creature() {
    let s = Scenario::new()
        .hand(P0, &[SAVING_GRACE])
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 2)
        .mana(P1, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SAVING_GRACE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(5)));
    let s = act(&s, GameAction::pass(P0));
    // To the player.
    let s = settle(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.object(bears).unwrap().damage, 3);
    // To another permanent of yours.
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn saving_grace_has_flash() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[SAVING_GRACE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SAVING_GRACE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &SAVING_GRACE).is_some());
}

// ----- Solemnity ---------------------------------------------------------------------------

fn counter_spell() -> CardDefinition {
    CardDefinition::instant(OracleId::new("hou-w-counters"), "Test Counters", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
        },
    )
}

/// Solemnity: players can't get counters, and counters can't be put on
/// artifacts, creatures, enchantments or lands. Counters already there stay.
#[test]
fn solemnity_stops_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[SOLEMNITY, GRIZZLY_BEARS])
        .card_in_hand(P0, counter_spell())
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &OracleId::new("hou-w-counters"),
        vec![Target::Object(bears)],
        Payment::default(),
    ));
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
    let s = Scenario::new()
        .battlefield(P0, &[SOLEMNITY, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2,
        "existing counters stay"
    );
}

// ----- Solitary Camel ----------------------------------------------------------------------

#[test]
fn solitary_camel_has_lifelink_with_a_desert() {
    let s = Scenario::new().battlefield(P0, &[SOLITARY_CAMEL]).build();
    let camel = s.find_on_battlefield(P0, &SOLITARY_CAMEL).unwrap();
    assert!(!s.has_keyword(camel, Keyword::Lifelink));
    let s = Scenario::new()
        .battlefield(P0, &[SOLITARY_CAMEL])
        .permanent(P0, desert())
        .build();
    let camel = s.find_on_battlefield(P0, &SOLITARY_CAMEL).unwrap();
    assert!(s.has_keyword(camel, Keyword::Lifelink));
    let s = Scenario::new()
        .battlefield(P0, &[SOLITARY_CAMEL])
        .card_in_graveyard(P0, desert())
        .build();
    let camel = s.find_on_battlefield(P0, &SOLITARY_CAMEL).unwrap();
    assert!(s.has_keyword(camel, Keyword::Lifelink));
    let s = Scenario::new()
        .battlefield(P0, &[SOLITARY_CAMEL])
        .card_in_graveyard(P1, desert())
        .build();
    let camel = s.find_on_battlefield(P0, &SOLITARY_CAMEL).unwrap();
    assert!(!s.has_keyword(camel, Keyword::Lifelink), "their graveyard");
}

// ----- Steward of Solidarity ---------------------------------------------------------------

/// Steward of Solidarity: "{T}, Exert this creature: Create a 1/1 white
/// Warrior creature token with vigilance." An exerted creature doesn't
/// untap during your next untap step.
#[test]
fn steward_of_solidarity_makes_a_warrior_and_stays_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[STEWARD_OF_SOLIDARITY])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let steward = s.find_on_battlefield(P0, &STEWARD_OF_SOLIDARITY).unwrap();
    let i = ability_index(&s, steward, "Warrior");
    let s = settle(&activate(&s, P0, steward, i, vec![], Payment::default()).unwrap());
    assert_eq!(count_named(&s, P0, "Warrior Token"), 1);
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert!(s.object(steward).unwrap().tapped, "exerted: no untap");
    let s = advance_until(&s, |s| s.turn.number == 5 && s.turn.step == Step::Upkeep);
    assert!(!s.object(steward).unwrap().tapped);
}

// ----- Unconventional Tactics --------------------------------------------------------------

#[test]
fn unconventional_tactics_pumps_and_gives_flying() {
    let s = Scenario::new()
        .hand(P0, &[UNCONVENTIONAL_TACTICS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &UNCONVENTIONAL_TACTICS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
    assert!(s.has_keyword(bears, Keyword::Flying));
}

/// "Whenever a Zombie you control enters, you may pay {W}. If you do,
/// return this card from your graveyard to your hand."
#[test]
fn unconventional_tactics_returns_from_the_graveyard_when_a_zombie_enters() {
    let s = Scenario::new()
        .graveyard(P0, &[UNCONVENTIONAL_TACTICS])
        .hand(P0, &[DUTIFUL_SERVANTS])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DUTIFUL_SERVANTS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    let s = resolve_top(&s);
    // Pay {W}: option 0 pays, 1 declines.
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(s.find_in_hand(P0, &UNCONVENTIONAL_TACTICS).is_some());

    // Declining leaves it in the graveyard.
    let s = Scenario::new()
        .graveyard(P0, &[UNCONVENTIONAL_TACTICS])
        .hand(P0, &[DUTIFUL_SERVANTS])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DUTIFUL_SERVANTS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    assert!(s.find_in_graveyard(P0, &UNCONVENTIONAL_TACTICS).is_some());

    // An opponent's Zombie doesn't trigger it.
    let s = Scenario::new()
        .active_player(P1)
        .graveyard(P0, &[UNCONVENTIONAL_TACTICS])
        .hand(P1, &[DUTIFUL_SERVANTS])
        .mana(P1, ManaType::White, 4)
        .build();
    let s = settle(&cast(
        &s,
        P1,
        &DUTIFUL_SERVANTS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none() && s.find_in_graveyard(P0, &UNCONVENTIONAL_TACTICS).is_some());
}

// ----- Exert as it attacks (rule 701.43d) -----

/// Oketra's Avenger: exerted, all combat damage that would be dealt to it
/// this turn is prevented: blocked by a 3/3, it survives and kills it.
#[test]
fn oketras_avenger_exerts_to_prevent_combat_damage() {
    let s = at_declare_attackers(
        &Scenario::new()
            .battlefield(P0, &[OKETRAS_AVENGER])
            .battlefield(P1, &[HILL_GIANT])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let id = s.find_on_battlefield(P0, &OKETRAS_AVENGER).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&attack_exerting(&s, P0, &[id], &[id], P1));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, giant, id);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(s.find_on_battlefield(P0, &OKETRAS_AVENGER).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

/// Vizier of the True: whenever you exert a creature (itself, as it
/// attacks), tap target creature an opponent controls.
#[test]
fn vizier_of_the_true_taps_when_you_exert() {
    let s = at_declare_attackers(
        &Scenario::new()
            .battlefield(P0, &[VIZIER_OF_THE_TRUE])
            .battlefield(P1, &[HILL_GIANT])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let id = s.find_on_battlefield(P0, &VIZIER_OF_THE_TRUE).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack_exerting(&s, P0, &[id], &[id], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.object(giant).unwrap().tapped);
}

// ----- Eternalize (rule 702.129) and afflict (rule 702.130) -----

/// Adorned Pouncer: eternalize {3}{W}{W}: a 4/4 black Zombie Cat token with double strike.
#[test]
fn adorned_pouncer_eternalizes_with_double_strike() {
    let s = Scenario::new()
        .graveyard(P0, &[ADORNED_POUNCER])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = activate_from_graveyard(&s, P0, &ADORNED_POUNCER, "Eternalize", Payment::from_pool());
    let token = s.find_on_battlefield_named(P0, "Adorned Pouncer").unwrap();
    let c = s.characteristics(token).unwrap();
    assert!(c.is_token && c.has_subtype("Zombie"));
    assert_eq!(c.colors, vec![Color::Black]);
    assert_eq!(c.mana_cost, None);
    assert_eq!((s.power(token), s.toughness(token)), (Some(4), Some(4)));
    assert!(s.has_keyword(token, Keyword::DoubleStrike));
    exiled(&s, &ADORNED_POUNCER);
}

/// Steadfast Sentinel: eternalize {4}{W}{W}: a 4/4 black Zombie token with vigilance.
#[test]
fn steadfast_sentinel_eternalizes_with_vigilance() {
    let s = Scenario::new()
        .graveyard(P0, &[STEADFAST_SENTINEL])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = activate_from_graveyard(
        &s,
        P0,
        &STEADFAST_SENTINEL,
        "Eternalize",
        Payment::from_pool(),
    );
    let token = s
        .find_on_battlefield_named(P0, "Steadfast Sentinel")
        .unwrap();
    let c = s.characteristics(token).unwrap();
    assert!(c.is_token && c.has_subtype("Zombie"));
    assert_eq!(c.colors, vec![Color::Black]);
    assert_eq!(c.mana_cost, None);
    assert_eq!((s.power(token), s.toughness(token)), (Some(4), Some(4)));
    assert!(s.has_keyword(token, Keyword::Vigilance));
    exiled(&s, &STEADFAST_SENTINEL);
}

/// Sunscourge Champion: entering, you gain life equal to its power;
/// eternalized (with a discard), the 4/4 token gains you 4.
#[test]
fn sunscourge_champion_gains_its_power_and_eternalizes_with_a_discard() {
    let s = Scenario::new()
        .hand(P0, &[SUNSCOURGE_CHAMPION, FOREST])
        .mana(P0, ManaType::White, 7)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SUNSCOURGE_CHAMPION,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).life, 22);
    let s = Scenario::new()
        .graveyard(P0, &[SUNSCOURGE_CHAMPION])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::White, 4)
        .build();
    let card = s.find_in_graveyard(P0, &SUNSCOURGE_CHAMPION).unwrap();
    let i = ability_index(&s, card, "Eternalize");
    assert!(activate(&s, P0, card, i, vec![], Payment::from_pool()).is_err());
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let pay = Payment {
        additional: vec![AdditionalCost::Discard(forest)],
        ..Payment::from_pool()
    };
    let s = activate_from_graveyard(&s, P0, &SUNSCOURGE_CHAMPION, "Eternalize", pay);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 24);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// Overwhelming Splendor: the enchanted player's creatures are 1/1 with no
/// abilities; that player can't cycle (not a mana or loyalty ability), and
/// still taps lands for mana.
#[test]
fn overwhelming_splendor_shrinks_and_silences_the_enchanted_player() {
    let s = Scenario::new()
        .hand(P0, &[OVERWHELMING_SPLENDOR])
        .mana(P0, ManaType::White, 8)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[FRONTLINE_DEVASTATOR, ISLAND])
        .hand(P1, &[LONELY_SANDBAR])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OVERWHELMING_SPLENDOR,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let devastator = s.find_on_battlefield(P1, &FRONTLINE_DEVASTATOR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(
        (s.power(devastator), s.toughness(devastator)),
        (Some(1), Some(1))
    );
    assert!(s.abilities_of(devastator).is_empty());
    assert_eq!(
        s.power(bears),
        Some(2),
        "the caster's creatures are untouched"
    );
    let s = act(&s, GameAction::pass(P0));
    let sandbar = s.find_in_hand(P1, &LONELY_SANDBAR).unwrap();
    let i = ability_index(&s, sandbar, "cycling");
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    assert!(activate(&s, P1, sandbar, i, vec![], Payment::tap(&[island])).is_err());
}
