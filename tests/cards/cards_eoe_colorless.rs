//! Behaviour tests for the colourless Edge of Eternities (EOE) cards (the
//! lands are in `cards_eoe_lands.rs`).

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn warp() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Warp),
        ..Payment::from_pool()
    }
}

fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn charge() -> CounterKind {
    mtg_engine::mechanics::station::charge()
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Answers a pending choice of targets for a trigger, if there is one.
fn trigger_targets(s: &GameState, targets: Vec<Target>) -> GameState {
    match &s.pending {
        Some(Decision::TriggerTargets { player, .. }) => choose_targets(s, *player, targets),
        _ => s.clone(),
    }
}

/// Anticausal Vestige: "When this creature leaves the battlefield, draw a
/// card, then you may put a permanent card with mana value less than or
/// equal to the number of lands you control from your hand onto the
/// battlefield tapped."
#[test]
fn anticausal_vestige_leaving_draws_and_puts_a_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[ANTICAUSAL_VESTIGE, ISLAND, ISLAND])
        .hand(P0, &[UNSUMMON, BEAR_CUB, SERRA_ANGEL])
        .library(P0, &[PLAINS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let vestige = s.find_on_battlefield(P0, &ANTICAUSAL_VESTIGE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(vestige)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &PLAINS).is_some(), "drew a card");
    assert!(s.find_in_hand(P0, &ANTICAUSAL_VESTIGE).is_some());
    // Serra Angel (mana value 5) is more than the two lands.
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![angel]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let chosen = choose(&s, P0, vec![bear]);
    let bear = chosen.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(chosen.object(bear).unwrap().tapped);
    // "You may": nothing.
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_on_battlefield(P0, &BEAR_CUB).is_none());
}

/// Anticausal Vestige: "Warp {4}".
#[test]
fn anticausal_vestige_warps_for_four() {
    let s = Scenario::new()
        .hand(P0, &[ANTICAUSAL_VESTIGE])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &ANTICAUSAL_VESTIGE, vec![], warp()));
    assert!(s.find_on_battlefield(P0, &ANTICAUSAL_VESTIGE).is_some());
    assert_eq!(s.delayed_triggers.len(), 1, "exiled at the next end step");
}

/// Tezzeret, Cruel Captain: "Whenever an artifact you control enters, put a
/// loyalty counter on Tezzeret."
#[test]
fn tezzeret_gains_loyalty_as_artifacts_enter() {
    let s = Scenario::new()
        .battlefield(P0, &[TEZZERET_CRUEL_CAPTAIN])
        .hand(P0, &[CHROMATIC_SPHERE, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let tezzeret = s.find_on_battlefield(P0, &TEZZERET_CRUEL_CAPTAIN).unwrap();
    let s = resolve_all(&cast(
        &s,
        P0,
        &CHROMATIC_SPHERE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.object(tezzeret).unwrap().counter(&CounterKind::Loyalty),
        5
    );
    let s = resolve_all(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(
        s.object(tezzeret).unwrap().counter(&CounterKind::Loyalty),
        5,
        "not a creature that isn't an artifact"
    );
}

/// Tezzeret 0: "Untap target artifact or creature. If it's an artifact
/// creature, put a +1/+1 counter on it."
#[test]
fn tezzeret_zero_untaps_and_grows_artifact_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[TEZZERET_CRUEL_CAPTAIN])
        .battlefield_tapped(P0, &[VIRULENT_SILENCER, BEAR_CUB])
        .build();
    let tezzeret = s.find_on_battlefield(P0, &TEZZERET_CRUEL_CAPTAIN).unwrap();
    let silencer = s.find_on_battlefield(P0, &VIRULENT_SILENCER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, tezzeret, "0: Untap");
    let robot = resolve_top(
        &activate(
            &s,
            P0,
            tezzeret,
            i,
            vec![Target::Object(silencer)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(!robot.object(silencer).unwrap().tapped);
    assert_eq!(plus(&robot, silencer), 1);
    let beast = resolve_top(
        &activate(
            &s,
            P0,
            tezzeret,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(!beast.object(bear).unwrap().tapped);
    assert_eq!(plus(&beast, bear), 0, "not an artifact");
    assert_eq!(
        beast
            .object(tezzeret)
            .unwrap()
            .counter(&CounterKind::Loyalty),
        4
    );
}

/// Tezzeret −3: "Search your library for an artifact card with mana value 1
/// or less, reveal it, put it into your hand, then shuffle."
#[test]
fn tezzeret_minus_three_tutors_a_cheap_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[TEZZERET_CRUEL_CAPTAIN])
        .library(P0, &[VIRULENT_SILENCER, CHROMATIC_SPHERE, BEAR_CUB])
        .build();
    let tezzeret = s.find_on_battlefield(P0, &TEZZERET_CRUEL_CAPTAIN).unwrap();
    let i = ability_index(&s, tezzeret, "Search your library");
    let s = resolve_top(&activate(&s, P0, tezzeret, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        s.object(tezzeret).unwrap().counter(&CounterKind::Loyalty),
        1
    );
    let silencer = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&VIRULENT_SILENCER));
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![silencer.unwrap()]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 3"
    );
    let sphere = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&CHROMATIC_SPHERE));
    let s = choose(&s, P0, vec![sphere.unwrap()]);
    assert!(s.find_in_hand(P0, &CHROMATIC_SPHERE).is_some());
}

/// Tezzeret −7: the emblem puts three +1/+1 counters on an artifact at the
/// beginning of combat on your turn; a noncreature one becomes a 0/0 Robot
/// artifact creature (so 3/3).
#[test]
fn tezzeret_emblem_animates_an_artifact() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[TEZZERET_CRUEL_CAPTAIN, CHROMATIC_SPHERE, VIRULENT_SILENCER],
        )
        .counters(P0, &TEZZERET_CRUEL_CAPTAIN, CounterKind::Loyalty, 3)
        .build();
    let tezzeret = s.find_on_battlefield(P0, &TEZZERET_CRUEL_CAPTAIN).unwrap();
    let sphere = s.find_on_battlefield(P0, &CHROMATIC_SPHERE).unwrap();
    let silencer = s.find_on_battlefield(P0, &VIRULENT_SILENCER).unwrap();
    let i = ability_index(&s, tezzeret, "You get an emblem");
    let s = resolve_top(&activate(&s, P0, tezzeret, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &TEZZERET_CRUEL_CAPTAIN).is_none());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(s.turn.step, Step::BeginningOfCombat);

    let animated = resolve_top(&choose_targets(&s, P0, vec![Target::Object(sphere)]));
    assert_eq!(
        (animated.power(sphere), animated.toughness(sphere)),
        (Some(3), Some(3))
    );
    let c = animated.characteristics(sphere).unwrap();
    assert!(c.has_type(CardType::Artifact) && c.has_type(CardType::Creature));
    assert!(c.has_subtype("Robot"));

    let grown = resolve_top(&choose_targets(&s, P0, vec![Target::Object(silencer)]));
    assert_eq!(
        (grown.power(silencer), grown.toughness(silencer)),
        (Some(5), Some(6)),
        "already a creature: just the counters"
    );
    assert!(
        grown
            .characteristics(silencer)
            .unwrap()
            .has_subtype("Assassin")
    );
}

/// All-Fates Scroll: "{T}: Add one mana of any color." and "{7}, {T},
/// Sacrifice this artifact: Draw X cards, where X is the number of
/// differently named lands you control."
#[test]
fn all_fates_scroll_draws_per_land_name() {
    let s = Scenario::new()
        .battlefield(P0, &[ALL_FATES_SCROLL, PLAINS, PLAINS, ISLAND, FOREST])
        .battlefield(P1, &[MOUNTAIN])
        .mana(P0, ManaType::Colorless, 7)
        .unknown_library(P0, 10)
        .build();
    let scroll = s.find_on_battlefield(P0, &ALL_FATES_SCROLL).unwrap();
    assert_eq!(s.mana_choices(scroll, 0).len(), 5);
    let i = ability_index(&s, scroll, "Draw X cards");
    let s = resolve_top(&activate(&s, P0, scroll, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 3);
    assert!(s.find_in_graveyard(P0, &ALL_FATES_SCROLL).is_some());
}

/// Bygone Colossus: a 9/9 for {9}, or warped for {3}.
#[test]
fn bygone_colossus_warps_for_three() {
    let s = Scenario::new()
        .hand(P0, &[BYGONE_COLOSSUS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    assert!(try_cast(&s, P0, &BYGONE_COLOSSUS, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&cast(&s, P0, &BYGONE_COLOSSUS, vec![], warp()));
    let colossus = s.find_on_battlefield(P0, &BYGONE_COLOSSUS).unwrap();
    assert_eq!(s.power(colossus), Some(9));
    assert_eq!(s.delayed_triggers.len(), 1);
}

/// Chrome Companion: "Whenever this creature becomes tapped, you gain 1
/// life." and "{2}, {T}: Put target card from a graveyard on the bottom of
/// its owner's library." (tapping it for the ability gains the life too).
#[test]
fn chrome_companion_recycles_a_card_and_gains_life() {
    let s = Scenario::new()
        .battlefield(P0, &[CHROME_COMPANION])
        .graveyard(P1, &[SERRA_ANGEL])
        .library(P1, &[PLAINS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let companion = s.find_on_battlefield(P0, &CHROME_COMPANION).unwrap();
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, companion, "Put target card");
    let s = resolve_all(
        &activate(
            &s,
            P0,
            companion,
            i,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).life, 21);
    assert!(s.player(P1).graveyard.is_empty());
    let bottom = *s.player(P1).library.last().unwrap();
    assert_eq!(
        s.object(bottom).unwrap().card.oracle_id.as_ref(),
        Some(&SERRA_ANGEL)
    );
}

/// Chrome Companion attacking becomes tapped: 1 life.
#[test]
fn chrome_companion_gains_life_when_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CHROME_COMPANION])
        .build();
    let companion = s.find_on_battlefield(P0, &CHROME_COMPANION).unwrap();
    let s = resolve_all(&attack(&s, P0, &[companion], P1));
    assert_eq!(s.player(P0).life, 21);
}

/// Dauntless Scrapbot: "When this creature enters, exile each opponent's
/// graveyard. Create a Lander token."
#[test]
fn dauntless_scrapbot_exiles_opponents_graveyards_and_makes_a_lander() {
    let s = Scenario::new()
        .hand(P0, &[DAUNTLESS_SCRAPBOT])
        .graveyard(P0, &[BEAR_CUB])
        .graveyard(P1, &[SERRA_ANGEL, PLAINS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &DAUNTLESS_SCRAPBOT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(
        s.exile
            .iter()
            .filter(|id| s.object(**id).unwrap().owner == P1)
            .count(),
        2
    );
    assert_eq!(s.player(P0).graveyard.len(), 1, "only opponents'");
    assert!(s.find_on_battlefield_named(P0, "Lander Token").is_some());
}

/// Dawnsire, Sunstar Dreadnought: "10+ | Whenever you attack, Dawnsire deals
/// 100 damage to up to one target creature or planeswalker." and "20+ |
/// Flying" (an artifact creature at 20+).
#[test]
fn dawnsire_fires_when_you_attack_at_ten() {
    let position = |n| {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[DAWNSIRE_SUNSTAR_DREADNOUGHT, BEAR_CUB])
            .battlefield(P1, &[SERRA_ANGEL])
            .counters(P0, &DAWNSIRE_SUNSTAR_DREADNOUGHT, charge(), n)
            .build()
    };
    let s = position(9);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[bear], P1);
    assert!(s.stack.is_empty() && s.pending.is_none(), "no trigger at 9");

    let s = position(10);
    let dawnsire = s
        .find_on_battlefield(P0, &DAWNSIRE_SUNSTAR_DREADNOUGHT)
        .unwrap();
    assert!(!s.characteristics(dawnsire).unwrap().is_creature());
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack(&s, P0, &[bear], P1);
    let s = resolve_all(&trigger_targets(&s, vec![Target::Object(angel)]));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());

    let s = position(20);
    let dawnsire = s
        .find_on_battlefield(P0, &DAWNSIRE_SUNSTAR_DREADNOUGHT)
        .unwrap();
    assert!(s.characteristics(dawnsire).unwrap().is_creature());
    assert!(s.has_keyword(dawnsire, Keyword::Flying));
    assert_eq!(s.power(dawnsire), Some(20));
}

/// The Endstone: "Whenever you play a land or cast a spell, draw a card."
#[test]
fn the_endstone_draws_on_lands_and_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_ENDSTONE])
        .hand(P0, &[FOREST, BEAR_CUB])
        .library(P0, &[PLAINS, PLAINS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = apply(
        &s,
        GameAction::play_land(P0, forest).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).hand.len(), 2, "Bear Cub and a Plains");
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "the Bear and the trigger");
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).hand.len(), 2, "two Plains");
}

/// The Endstone: "At the beginning of your end step, your life total
/// becomes half your starting life total, rounded up." (up or down).
#[test]
fn the_endstone_sets_life_to_ten() {
    for (life, expected) in [(3, 10), (20, 10), (31, 10)] {
        let s = Scenario::new()
            .battlefield(P0, &[THE_ENDSTONE])
            .life(P0, life)
            .build();
        let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
        let s = resolve_top(&s);
        assert_eq!(s.player(P0).life, expected);
    }
}

/// The Eternity Elevator: "{T}: Add {C}{C}{C}." and "20+ | {T}: Add X mana
/// of any one color, where X is the number of charge counters on The
/// Eternity Elevator."
#[test]
fn the_eternity_elevator_makes_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_ETERNITY_ELEVATOR])
        .build();
    let elevator = s.find_on_battlefield(P0, &THE_ETERNITY_ELEVATOR).unwrap();
    let s2 = activate_for_mana(
        &s,
        P0,
        elevator,
        0,
        Payment::from_pool(),
        ManaType::Colorless,
    )
    .unwrap();
    assert_eq!(s2.player(P0).mana_pool.get(ManaType::Colorless), 3);
    let mana_abilities = |s: &GameState, id| {
        s.abilities_of(id)
            .iter()
            .filter(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
            .count()
    };
    let at = |n| {
        Scenario::new()
            .battlefield(P0, &[THE_ETERNITY_ELEVATOR])
            .counters(P0, &THE_ETERNITY_ELEVATOR, charge(), n)
            .build()
    };
    assert_eq!(mana_abilities(&at(19), elevator), 1);
    let s = at(21);
    let elevator = s.find_on_battlefield(P0, &THE_ETERNITY_ELEVATOR).unwrap();
    assert_eq!(mana_abilities(&s, elevator), 2);
    let i = s
        .abilities_of(elevator)
        .iter()
        .rposition(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = activate_for_mana(&s, P0, elevator, i, Payment::from_pool(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 21);
    assert!(!s.characteristics(elevator).unwrap().is_creature());
}

/// Extinguisher Battleship: "When this Spacecraft enters, destroy target
/// noncreature permanent. Then this Spacecraft deals 4 damage to each
/// creature." and "5+ | Flying, trample".
#[test]
fn extinguisher_battleship_clears_the_board() {
    let s = Scenario::new()
        .hand(P0, &[EXTINGUISHER_BATTLESHIP])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[CHROMATIC_SPHERE, SERRA_ANGEL, VIRULENT_SILENCER])
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let sphere = s.find_on_battlefield(P1, &CHROMATIC_SPHERE).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EXTINGUISHER_BATTLESHIP,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(angel)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature"
    );
    let s = resolve_all(&choose_targets(&s, P0, vec![Target::Object(sphere)]));
    assert!(s.find_on_battlefield(P1, &CHROMATIC_SPHERE).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &VIRULENT_SILENCER).is_none());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(
        s.find_on_battlefield(P0, &EXTINGUISHER_BATTLESHIP)
            .is_some()
    );

    let s = Scenario::new()
        .battlefield(P0, &[EXTINGUISHER_BATTLESHIP])
        .counters(P0, &EXTINGUISHER_BATTLESHIP, charge(), 5)
        .build();
    let ship = s.find_on_battlefield(P0, &EXTINGUISHER_BATTLESHIP).unwrap();
    assert!(s.characteristics(ship).unwrap().is_creature());
    assert!(s.has_keyword(ship, Keyword::Flying) && s.has_keyword(ship, Keyword::Trample));
}

/// Nutrient Block: indestructible Food; "{2}, {T}, Sacrifice this artifact:
/// You gain 3 life." and "When this artifact is put into a graveyard from
/// the battlefield, draw a card."
#[test]
fn nutrient_block_feeds_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[NUTRIENT_BLOCK])
        .mana(P0, ManaType::Colorless, 2)
        .library(P0, &[PLAINS])
        .build();
    let block = s.find_on_battlefield(P0, &NUTRIENT_BLOCK).unwrap();
    assert!(s.has_keyword(block, Keyword::Indestructible));
    assert!(s.characteristics(block).unwrap().has_subtype("Food"));
    let i = ability_index(&s, block, "You gain 3 life");
    let s = resolve_all(&activate(&s, P0, block, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 23);
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
}

/// Pinnacle Kill-Ship: "When this Spacecraft enters, it deals 10 damage to
/// up to one target creature." and "7+ | Flying".
#[test]
fn pinnacle_kill_ship_shoots_on_entering() {
    let position = || {
        Scenario::new()
            .hand(P0, &[PINNACLE_KILL_SHIP])
            .battlefield(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Colorless, 7)
            .build()
    };
    let s = resolve_top(&cast(
        &position(),
        P0,
        &PINNACLE_KILL_SHIP,
        vec![],
        Payment::from_pool(),
    ));
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let shot = resolve_all(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(shot.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    let spared = resolve_all(&choose_targets(&s, P0, vec![Target::Unchosen]));
    assert!(spared.find_on_battlefield(P1, &SERRA_ANGEL).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[PINNACLE_KILL_SHIP])
        .counters(P0, &PINNACLE_KILL_SHIP, charge(), 7)
        .build();
    let ship = s.find_on_battlefield(P0, &PINNACLE_KILL_SHIP).unwrap();
    assert!(s.characteristics(ship).unwrap().is_creature());
    assert!(s.has_keyword(ship, Keyword::Flying));
}

/// Survey Mechan: flying, hexproof; "{10}, Sacrifice this creature: It deals
/// 3 damage to any target. Target player draws three cards and gains 3
/// life. This ability costs {X} less to activate, where X is the number of
/// differently named lands you control."
#[test]
fn survey_mechan_costs_less_per_land_name() {
    let position = |mana| {
        Scenario::new()
            .battlefield(P0, &[SURVEY_MECHAN, PLAINS, ISLAND, ISLAND])
            .mana(P0, ManaType::Colorless, mana)
            .unknown_library(P0, 5)
            .build()
    };
    let s = position(7);
    let mechan = s.find_on_battlefield(P0, &SURVEY_MECHAN).unwrap();
    assert!(s.has_keyword(mechan, Keyword::Flying) && s.has_keyword(mechan, Keyword::Hexproof));
    let i = ability_index(&s, mechan, "It deals 3 damage");
    let targets = vec![Target::Player(P1), Target::Player(P0)];
    assert!(
        activate(&s, P0, mechan, i, targets.clone(), Payment::from_pool()).is_err(),
        "{{10}} less two names is {{8}}"
    );
    let s = position(8);
    let s = resolve_top(&activate(&s, P0, mechan, i, targets, Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P0).life, 23);
    assert!(s.find_in_graveyard(P0, &SURVEY_MECHAN).is_some());
}

/// Thaumaton Torpedo: "{6}, {T}, Sacrifice this artifact: Destroy target
/// nonland permanent. This ability costs {3} less to activate if you
/// attacked with a Spacecraft this turn."
#[test]
fn thaumaton_torpedo_is_cheaper_after_a_spacecraft_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[THAUMATON_TORPEDO, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let torpedo = s.find_on_battlefield(P0, &THAUMATON_TORPEDO).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let i = ability_index(&s, torpedo, "Destroy target");
    assert!(
        activate(
            &s,
            P0,
            torpedo,
            i,
            vec![Target::Object(angel)],
            Payment::tap(&plains)
        )
        .is_err()
    );

    // After attacking with a Spacecraft (a creature at 7+).
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                THAUMATON_TORPEDO,
                PINNACLE_KILL_SHIP,
                PLAINS,
                PLAINS,
                PLAINS,
            ],
        )
        .counters(P0, &PINNACLE_KILL_SHIP, charge(), 7)
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let torpedo = s.find_on_battlefield(P0, &THAUMATON_TORPEDO).unwrap();
    let ship = s.find_on_battlefield(P0, &PINNACLE_KILL_SHIP).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = attack(&s, P0, &[ship], P1);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            torpedo,
            i,
            vec![Target::Object(angel)],
            Payment::tap(&plains),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_in_graveyard(P0, &THAUMATON_TORPEDO).is_some());
}

/// Thrumming Hivepool: affinity for Slivers; "Slivers you control have
/// double strike and haste."; "At the beginning of your upkeep, create two
/// 1/1 colorless Sliver creature tokens."
#[test]
fn thrumming_hivepool_breeds_fast_slivers() {
    let sliver = || cards::token(&cards::token_ids::SLIVER).unwrap();
    let s = Scenario::new()
        .hand(P0, &[THRUMMING_HIVEPOOL])
        .permanent(P0, sliver())
        .permanent(P0, sliver())
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THRUMMING_HIVEPOOL,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &THRUMMING_HIVEPOOL).is_some());
    let first = s.find_on_battlefield_named(P0, "Sliver Token").unwrap();
    assert!(s.has_keyword(first, Keyword::DoubleStrike) && s.has_keyword(first, Keyword::Haste));

    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[THRUMMING_HIVEPOOL])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let slivers: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Sliver Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(slivers.len(), 2);
    assert!(s.has_keyword(slivers[0], Keyword::Haste));
    assert!(!s.has_keyword(bear, Keyword::Haste), "only Slivers");
}

/// Thrumming Hivepool without Slivers costs {6}.
#[test]
fn thrumming_hivepool_full_price_without_slivers() {
    let s = Scenario::new()
        .hand(P0, &[THRUMMING_HIVEPOOL])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    assert!(try_cast(&s, P0, &THRUMMING_HIVEPOOL, vec![], Payment::from_pool()).is_err());
}

/// Virulent Silencer: "Whenever a nontoken artifact creature you control
/// deals combat damage to a player, that player gets two poison counters."
#[test]
fn virulent_silencer_poisons_for_nontoken_artifact_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VIRULENT_SILENCER, CHROME_COMPANION, BEAR_CUB])
        .permanent(
            P0,
            cards::token(&cards::token_ids::ROBOT_2_2_COLORLESS).unwrap(),
        )
        .build();
    let silencer = s.find_on_battlefield(P0, &VIRULENT_SILENCER).unwrap();
    let companion = s.find_on_battlefield(P0, &CHROME_COMPANION).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let robot = s.find_on_battlefield_named(P0, "Robot Token").unwrap();
    let s = attack(&s, P0, &[silencer, companion, bear, robot], P1);
    let s = advance_until(&s, |s| s.player(P1).life < 20 && s.stack.is_empty());
    assert_eq!(s.player(P1).life, 12);
    assert_eq!(
        s.player(P1).poison(),
        4,
        "the Silencer and the Companion, not the Bear or the token"
    );
}

/// Wurmwall Sweeper: "When this Spacecraft enters, surveil 2." and "4+ |
/// Flying".
#[test]
fn wurmwall_sweeper_surveils_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[WURMWALL_SWEEPER])
        .library(P0, &[PLAINS, ISLAND, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &WURMWALL_SWEEPER,
        vec![],
        Payment::from_pool(),
    ));
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert!(s.find_in_graveyard(P0, &PLAINS).is_some());
    assert_eq!(s.player(P0).library.len(), 2);

    let s = Scenario::new()
        .battlefield(P0, &[WURMWALL_SWEEPER])
        .counters(P0, &WURMWALL_SWEEPER, charge(), 4)
        .build();
    let ship = s.find_on_battlefield(P0, &WURMWALL_SWEEPER).unwrap();
    assert!(s.characteristics(ship).unwrap().is_creature());
    assert!(s.has_keyword(ship, Keyword::Flying));
}

fn bracelet(mana: u32) -> (GameState, ObjectId, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &THE_DOMINION_BRACELET, P0, &GRIZZLY_BEARS)
        .mana(P0, ManaType::Colorless, mana)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let bracelet = s.find_on_battlefield(P0, &THE_DOMINION_BRACELET).unwrap();
    (s, bears, bracelet)
}

/// Its cost counts the creature's power with the Bracelet's own +1/+1 (3:
/// {12}), locked in before the Bracelet is exiled to pay it.
#[test]
fn the_dominion_bracelet_costs_less_for_the_creatures_power() {
    let control = |mana: u32| {
        let (s, bears, bracelet) = bracelet(mana);
        assert_eq!(s.power(bears), Some(3));
        let i = ability_index(&s, bears, "You control target opponent");
        let payment = Payment {
            additional: vec![AdditionalCost::Exile(bracelet)],
            ..Payment::from_pool()
        };
        activate(&s, P0, bears, i, vec![Target::Player(P1)], payment)
    };
    assert!(control(11).is_err());
    let s = control(12).unwrap();
    assert_eq!((s.exile.len(), s.player(P0).mana_pool.total()), (1, 0));
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == mtg_engine::turn::Step::Upkeep
    });
    assert_eq!(s.decides_for(P1), P0);
}
