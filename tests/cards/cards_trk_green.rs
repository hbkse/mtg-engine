//! Behaviour tests for the green Star Trek (TRK) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn green(s: Scenario, n: u32) -> Scenario {
    s.mana(P0, ManaType::Green, n)
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn quest() -> CounterKind {
    CounterKind::Named("quest".into())
}

fn charge() -> CounterKind {
    mtg_engine::mechanics::station::charge()
}

fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        assert!(s.pending.is_none(), "unexpected decision {:?}", s.pending);
        s = resolve_top(&s);
    }
    s
}

fn try_mode(
    s: &GameState,
    card: &OracleId,
    targets: Vec<Target>,
    mode: usize,
) -> Result<GameState, InvalidAction> {
    let id = s.find_in_hand(P0, card).unwrap();
    apply(
        s,
        GameAction::cast(P0, id)
            .targets(targets)
            .payment(Payment::from_pool())
            .mode(Some(mode))
            .build(),
        &ApplyFlags::NONE,
    )
}

fn new_planets(s: &GameState) -> Vec<(ObjectId, bool)> {
    s.permanents()
        .filter(|o| o.controller == P0 && o.card.is_token && o.card.name == "New Planet")
        .map(|o| (o.id, o.tapped))
        .collect()
}

/// Stable Wormhole: "Whenever you attack, create a tapped Planet land token
/// named New Planet with "{T}: Add one mana of any color.""
#[test]
fn stable_wormhole_makes_a_tapped_new_planet_when_you_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[STABLE_WORMHOLE, BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_all(&attack(&s, P0, &[bear], P1));
    let planets = new_planets(&s);
    assert_eq!(planets.len(), 1);
    assert!(planets[0].1, "tapped");
    assert!(
        s.characteristics(planets[0].0)
            .unwrap()
            .has_subtype("Planet")
    );
    // Declaring no attackers doesn't trigger it.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[STABLE_WORMHOLE, BEAR_CUB])
        .build();
    let s = act(&s, GameAction::declare_attackers(P0, vec![]).build());
    assert!(new_planets(&s).is_empty());
}

/// Support Mission: "Whenever a creature you control enters, put a quest
/// counter on this enchantment. Put a +1/+1 counter on that creature. If this
/// enchantment has five or more quest counters on it, instead put two +1/+1
/// counters on that creature."
#[test]
fn support_mission_pumps_entering_creatures_more_at_five_quest_counters() {
    let run = |counters: u32| {
        let mut s = green(Scenario::new(), 2)
            .hand(P0, &[BEAR_CUB])
            .battlefield(P0, &[SUPPORT_MISSION]);
        if counters > 0 {
            s = s.counters(P0, &SUPPORT_MISSION, quest(), counters);
        }
        let s = s.build();
        let s = resolve_all(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
        let mission = s.find_on_battlefield(P0, &SUPPORT_MISSION).unwrap();
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        (s.object(mission).unwrap().counter(&quest()), plus(&s, bear))
    };
    assert_eq!(run(0), (1, 1));
    assert_eq!(run(3), (4, 1));
    assert_eq!(run(4), (5, 2), "the fifth counter: two +1/+1 counters");
    // Creatures the opponent controls don't count.
    let s = Scenario::new()
        .active_player(P1)
        .mana(P1, ManaType::Green, 2)
        .hand(P1, &[BEAR_CUB])
        .battlefield(P0, &[SUPPORT_MISSION])
        .build();
    let s = resolve_all(&cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool()));
    let mission = s.find_on_battlefield(P0, &SUPPORT_MISSION).unwrap();
    assert_eq!(s.object(mission).unwrap().counter(&quest()), 0);
}

/// Sylvia Tilly, Joy of Discovery: "When Sylvia Tilly enters, surveil 2. At
/// the beginning of combat on your turn, you may pay {1} and exile a card
/// from your graveyard. When you do, put a +1/+1 counter on target creature."
#[test]
fn sylvia_tilly_surveils_and_pays_for_counters_at_combat() {
    let s = green(Scenario::new(), 3)
        .hand(P0, &[SYLVIA_TILLY_JOY_OF_DISCOVERY])
        .library(P0, &[PLAINS, FOREST, ISLAND])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SYLVIA_TILLY_JOY_OF_DISCOVERY,
        vec![],
        Payment::from_pool(),
    )));
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let top = *s.player(P0).library.first().unwrap();
    let s = choose(&s, P0, vec![top]);
    assert_eq!(s.player(P0).graveyard.len(), 1);

    let position = || {
        Scenario::new()
            .battlefield(P0, &[SYLVIA_TILLY_JOY_OF_DISCOVERY, BEAR_CUB, FOREST])
            .graveyard(P0, &[SAVANNAH_LIONS])
            .build()
    };
    let s = position();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let paid = pay(
        &s,
        P0,
        Some(Payment {
            additional: vec![AdditionalCost::Exile(lions)],
            ..Payment::tap(&[forest])
        }),
    );
    assert!(
        matches!(paid.pending, Some(Decision::TriggerTargets { .. })),
        "{:?}",
        paid.pending
    );
    let paid = resolve_top(&choose_targets(&paid, P0, vec![obj(bear)]));
    assert_eq!(plus(&paid, bear), 1);
    assert!(paid.find_in_graveyard(P0, &SAVANNAH_LIONS).is_none());
    // Declined: nothing happens.
    let declined = pay(&s, P0, None);
    assert!(declined.pending.is_none() && declined.stack.is_empty());
    assert_eq!(plus(&declined, bear), 0);
}

/// Syndicate Liquidators: "Trample. Landfall — Whenever a land you control
/// enters, put two +1/+1 counters on target creature you control."
#[test]
fn syndicate_liquidators_put_two_counters_on_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[SYNDICATE_LIQUIDATORS, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[FOREST])
        .build();
    let liquidators = s.find_on_battlefield(P0, &SYNDICATE_LIQUIDATORS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(s.has_keyword(liquidators, Keyword::Trample));
    let s = play_land(&s, P0, &FOREST);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(angel)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature you control"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    assert_eq!(plus(&s, bear), 2);
}

/// Temporal Conqueror: "When this creature enters, mill three cards. Then
/// return a land card from your graveyard to your hand. If you can't, create
/// a Treasure token."
#[test]
fn temporal_conqueror_returns_a_land_or_makes_a_treasure() {
    let position = |library: &[OracleId], graveyard: &[OracleId]| {
        let s = green(Scenario::new(), 3)
            .hand(P0, &[TEMPORAL_CONQUEROR])
            .library(P0, library)
            .graveyard(P0, graveyard)
            .build();
        resolve_top(&resolve_top(&cast(
            &s,
            P0,
            &TEMPORAL_CONQUEROR,
            vec![],
            Payment::from_pool(),
        )))
    };
    let treasures = |s: &GameState| {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.is_token && o.card.name == "Treasure Token")
            .count()
    };
    // Two lands in the graveyard after the mill: choose one.
    let s = position(&[FOREST, PLAINS, BEAR_CUB, ISLAND], &[]);
    assert!(
        matches!(s.pending, Some(Decision::EffectChoice { .. })),
        "{:?}",
        s.pending
    );
    let plains = s.find_in_graveyard(P0, &PLAINS).unwrap();
    let s = choose(&s, P0, vec![plains]);
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    assert_eq!(treasures(&s), 0);
    // A land already in the graveyard counts.
    let s = position(&[BEAR_CUB, BEAR_CUB, BEAR_CUB, ISLAND], &[SWAMP]);
    // The only land card is the one candidate; the choice is still offered.
    let swamp = s.find_in_graveyard(P0, &SWAMP).unwrap();
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { .. },
            ..
        })
    ));
    let s = choose(&s, P0, vec![swamp]);
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
    assert_eq!(treasures(&s), 0);
    // No land: a Treasure instead.
    let s = position(&[BEAR_CUB, BEAR_CUB, BEAR_CUB, ISLAND], &[]);
    assert_eq!(treasures(&s), 1);
    assert_eq!(s.player(P0).hand.len(), 0);
    // An opponent's land card in their graveyard can't be returned.
    let s = green(Scenario::new(), 3)
        .hand(P0, &[TEMPORAL_CONQUEROR])
        .library(P0, &[BEAR_CUB, BEAR_CUB, BEAR_CUB, ISLAND])
        .graveyard(P1, &[SWAMP])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &TEMPORAL_CONQUEROR,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.pending.is_none());
    assert_eq!(treasures(&s), 1, "none of yours: a Treasure");
    assert!(s.find_in_graveyard(P1, &SWAMP).is_some());
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Test of Courage: "Choose one — Alter the Past: exile target card from a
/// graveyard, you gain 2 life; Obliterate the Transwarp Network: destroy
/// target artifact or enchantment with mana value 3 or less."
#[test]
fn test_of_courage_exiles_a_card_or_destroys_a_cheap_permanent() {
    let s = green(Scenario::new(), 1)
        .hand(P0, &[TEST_OF_COURAGE])
        .graveyard(P1, &[SERRA_ANGEL])
        .battlefield(
            P1,
            &[
                ENTERPRISE_NX_01,
                SUPPORT_MISSION,
                SUPPORT_MISSION,
                WARP_SPEED,
            ],
        )
        .battlefield(P1, &[U_S_S_DISCOVERY_AT_BLACK_ALERT])
        .build();
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    let cheap = s.find_on_battlefield(P1, &SUPPORT_MISSION).unwrap();
    let nx = s.find_on_battlefield(P1, &ENTERPRISE_NX_01).unwrap();
    let discovery = s
        .find_on_battlefield(P1, &U_S_S_DISCOVERY_AT_BLACK_ALERT)
        .unwrap();
    let a = resolve_top(&try_mode(&s, &TEST_OF_COURAGE, vec![obj(angel)], 0).unwrap());
    exiled(&a, &SERRA_ANGEL);
    assert_eq!(a.player(P0).life, 22);
    let b = resolve_top(&try_mode(&s, &TEST_OF_COURAGE, vec![obj(cheap)], 1).unwrap());
    assert!(b.object(cheap).is_none_or(|o| o.zone != Zone::Battlefield));
    assert!(
        try_mode(&s, &TEST_OF_COURAGE, vec![obj(nx)], 1).is_err(),
        "mana value 4"
    );
    assert!(
        try_mode(&s, &TEST_OF_COURAGE, vec![obj(discovery)], 1).is_err(),
        "mana value 5"
    );
}

/// U.S.S. Discovery, at Black Alert: "Whenever U.S.S. Discovery enters or
/// attacks, discover 5. Station. 6+ | Flying"
#[test]
fn uss_discovery_discovers_when_it_enters() {
    let s = green(Scenario::new(), 5)
        .hand(P0, &[U_S_S_DISCOVERY_AT_BLACK_ALERT])
        .library(P0, &[FOREST, BEAR_CUB, PLAINS])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &U_S_S_DISCOVERY_AT_BLACK_ALERT,
        vec![],
        Payment::from_pool(),
    )));
    // The Forest is exiled on the way to the Bear (mana value 2), which may be
    // cast free or put into hand; the Forest goes to the bottom.
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::CastIfAble { .. },
                ..
            })
        ),
        "{:?}",
        s.pending
    );
    // Declining puts the Bear into hand.
    let declined = option(&s, P0, 0);
    assert!(declined.pending.is_none());
    assert!(declined.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(declined.stack.is_empty());
    let bottom = *declined.player(P0).library.last().unwrap();
    assert_eq!(
        declined.object(bottom).unwrap().card.oracle_id,
        Some(FOREST)
    );
    // Casting it free puts the spell on the stack and then the Bear onto
    // the battlefield; it never reaches the hand.
    let bear = exiled(&s, &BEAR_CUB);
    let cast = cast_from(&s, P0, bear, vec![], free()).unwrap();
    assert_eq!(cast.stack.len(), 1);
    let cast = resolve_top(&cast);
    assert!(cast.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(cast.find_in_hand(P0, &BEAR_CUB).is_none());
    // Flying at 6 charge counters.
    let s = Scenario::new()
        .battlefield(P0, &[U_S_S_DISCOVERY_AT_BLACK_ALERT])
        .counters(P0, &U_S_S_DISCOVERY_AT_BLACK_ALERT, charge(), 6)
        .build();
    let ship = s
        .find_on_battlefield(P0, &U_S_S_DISCOVERY_AT_BLACK_ALERT)
        .unwrap();
    assert!(s.is_creature(ship) && s.has_keyword(ship, Keyword::Flying));
}

/// U.S.S. Voyager, Lone Wanderer: "When U.S.S. Voyager enters, reveal cards
/// from the top of your library until you reveal two land cards. Put those
/// land cards onto the battlefield tapped and the rest on the bottom of your
/// library in a random order."
#[test]
fn uss_voyager_puts_two_lands_onto_the_battlefield_tapped() {
    let s = green(Scenario::new(), 4)
        .hand(P0, &[U_S_S_VOYAGER_LONE_WANDERER])
        .library(P0, &[BEAR_CUB, FOREST, SAVANNAH_LIONS, PLAINS, MOUNTAIN])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &U_S_S_VOYAGER_LONE_WANDERER,
        vec![],
        Payment::from_pool(),
    )));
    assert!(
        s.pending.is_none(),
        "the rest go to the bottom in a random order: nothing to decide"
    );
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    assert!(s.object(forest).unwrap().tapped && s.object(plains).unwrap().tapped);
    assert!(
        s.find_on_battlefield(P0, &MOUNTAIN).is_none(),
        "only two lands"
    );
    assert_eq!(s.player(P0).library.len(), 3);
    let top = s.object(s.player(P0).library[0]).unwrap();
    assert_eq!(
        top.card.oracle_id,
        Some(MOUNTAIN),
        "the unrevealed card stays on top"
    );
}

/// Warp Speed: "Lands you control enter untapped. When this enchantment
/// enters, search your library for a basic land card or Planet card, reveal
/// it, put it into your hand, then shuffle. Strange new worlds — {7}{U}{U},
/// Sacrifice this enchantment: Draw two cards. This ability costs {X} less to
/// activate, where X is the number of differently named lands you control."
#[test]
fn warp_speed_untaps_lands_searches_and_draws() {
    let s = green(Scenario::new(), 3)
        .hand(P0, &[WARP_SPEED])
        .library(P0, &[COMMAND_TOWER, ISLAND])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &WARP_SPEED,
        vec![],
        Payment::from_pool(),
    )));
    let command = find_in_library(&s, P0, &COMMAND_TOWER).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![command]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a basic land or a Planet"
    );
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    // Lands enter untapped.
    let s = Scenario::new()
        .battlefield(P0, &[WARP_SPEED])
        .hand(P0, &[EVOLVING_WILDS])
        .build();
    let s = play_land(&s, P0, &EVOLVING_WILDS);
    let wilds = s.find_on_battlefield(P0, &EVOLVING_WILDS).unwrap();
    assert!(!s.object(wilds).unwrap().tapped);
    // Four names: {3}{U}{U}.
    let s = Scenario::new()
        .battlefield(P0, &[WARP_SPEED, PLAINS, PLAINS, ISLAND, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 2)
        .unknown_library(P0, 4)
        .build();
    let ws = s.find_on_battlefield(P0, &WARP_SPEED).unwrap();
    let i = ability_index(&s, ws, "Draw two");
    assert!(
        activate(&s, P0, ws, i, vec![], Payment::from_pool()).is_err(),
        "costs 5 with four names"
    );
    let s = Scenario::new()
        .battlefield(P0, &[WARP_SPEED, PLAINS, PLAINS, ISLAND, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 3)
        .unknown_library(P0, 4)
        .build();
    let ws = s.find_on_battlefield(P0, &WARP_SPEED).unwrap();
    let s = resolve_top(&activate(&s, P0, ws, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(
        s.find_on_battlefield(P0, &WARP_SPEED).is_none(),
        "sacrificed"
    );
}

/// Xenobotanist: "{T}: Add one mana of any color."
#[test]
fn xenobotanist_taps_for_any_color() {
    let s = Scenario::new().battlefield(P0, &[XENOBOTANIST]).build();
    let x = s.find_on_battlefield(P0, &XENOBOTANIST).unwrap();
    let i = s
        .abilities_of(x)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = activate_for_mana(&s, P0, x, i, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 1);
    assert!(s.object(x).unwrap().tapped);
}

/// Xindi Surveyors: "Landfall — Whenever a land you control enters, put a
/// +1/+1 counter on this creature."
#[test]
fn xindi_surveyors_grows_on_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[XINDI_SURVEYORS])
        .hand(P0, &[FOREST])
        .build();
    let xindi = s.find_on_battlefield(P0, &XINDI_SURVEYORS).unwrap();
    let s = resolve_all(&play_land(&s, P0, &FOREST));
    assert_eq!(plus(&s, xindi), 1);
    assert_eq!((s.power(xindi), s.toughness(xindi)), (Some(4), Some(3)));
}

fn in_hand(s: &GameState, p: PlayerId, id: &OracleId) -> usize {
    s.player(p)
        .hand
        .iter()
        .filter(|h| s.object(**h).unwrap().card.oracle_id.as_ref() == Some(id))
        .count()
}

fn drain(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Amok Time: "I — Target creature you control fights up to one target
/// creature an opponent controls. II — You gain 3 life. III — Return target
/// creature card from your graveyard to your hand."
#[test]
fn amok_time_fights_gains_life_and_returns_a_creature() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 3)
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P0, &[BEAR_CUB, SHOCK])
        .hand(P0, &[AMOK_TIME])
        .unknown_library(P0, 12)
        .unknown_library(P1, 12)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let grizzly = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let c = resolve_top(&cast(&s, P0, &AMOK_TIME, vec![], Payment::from_pool()));
    let c = drain(&choose_targets(&c, P0, vec![obj(giant), obj(grizzly)]));
    assert!(
        c.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
        "the Bears lost the fight"
    );
    assert_eq!(
        c.object(c.find_on_battlefield(P0, &HILL_GIANT).unwrap())
            .unwrap()
            .damage,
        2
    );
    let c = advance_until(&c, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.stack.len() == 1
    });
    let life = c.player(P0).life;
    let c = resolve_top(&c);
    assert_eq!(c.player(P0).life, life + 3);
    let c = advance_until(&c, |s| {
        s.turn.number == 5 && matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let shock = c.find_in_graveyard(P0, &SHOCK).unwrap();
    let cub = c.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &c,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(shock)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature card"
    );
    let c = drain(&choose_targets(&c, P0, vec![obj(cub)]));
    assert_eq!(in_hand(&c, P0, &BEAR_CUB), 1);
}

#[test]
fn amok_time_fight_needs_no_second_target() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 3)
        .battlefield(P0, &[HILL_GIANT])
        .hand(P0, &[AMOK_TIME])
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let c = resolve_top(&cast(&s, P0, &AMOK_TIME, vec![], Payment::from_pool()));
    let c = drain(&choose_targets(&c, P0, vec![obj(giant)]));
    assert_eq!(c.object(giant).unwrap().damage, 0);
}

/// Astute Terraformer: "Strange new worlds — {6}: This creature gets +2/+2 until
/// end of turn. This ability costs {X} less to activate, where X is the number
/// of differently named lands you control. Activate only once each turn."
#[test]
fn astute_terraformer_costs_less_per_land_name_once_a_turn() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 8)
        .battlefield(P0, &[ASTUTE_TERRAFORMER, PLAINS, PLAINS, FOREST])
        .build();
    let id = s.find_on_battlefield(P0, &ASTUTE_TERRAFORMER).unwrap();
    let i = ability_index(&s, id, "gets +2/+2");
    let c = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(c.power(id), Some(4));
    // Two names: {4}, so six mana was too much and the rest stays in the pool.
    assert!(
        activate(&c, P0, id, i, vec![], Payment::from_pool()).is_err(),
        "once each turn"
    );
    let few = Scenario::new()
        .mana(P0, ManaType::Colorless, 3)
        .battlefield(P0, &[ASTUTE_TERRAFORMER, PLAINS, FOREST])
        .build();
    let id = few.find_on_battlefield(P0, &ASTUTE_TERRAFORMER).unwrap();
    assert!(
        activate(&few, P0, id, i, vec![], Payment::from_pool()).is_err(),
        "needs {{4}}"
    );
}

/// Branching Timeline: "Strange new worlds — Reveal the top X cards of your
/// library, where X is the number of differently named lands you control. Put
/// all permanent cards revealed this way onto the battlefield tapped and the
/// rest on the bottom of your library in a random order."
#[test]
fn branching_timeline_puts_revealed_permanents_onto_the_battlefield_tapped() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 8)
        .battlefield(P0, &[PLAINS, ISLAND, FOREST])
        .library(P0, &[BEAR_CUB, SHOCK, MOUNTAIN, TERROR, SWAMP])
        .hand(P0, &[BRANCHING_TIMELINE])
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &BRANCHING_TIMELINE,
        vec![],
        Payment::from_pool(),
    ));
    let bear = c
        .find_on_battlefield(P0, &BEAR_CUB)
        .expect("a permanent card");
    assert!(c.object(bear).unwrap().tapped);
    let mountain = c.find_on_battlefield(P0, &MOUNTAIN).expect("a land card");
    assert!(c.object(mountain).unwrap().tapped);
    // The Shock went to the bottom; the cards beyond the third stay on top.
    assert!(c.find_in_graveyard(P0, &SHOCK).is_none());
    assert_eq!(c.player(P0).library.len(), 3);
    assert!(c.find_on_battlefield(P0, &SWAMP).is_none());
    let top = c.player(P0).library[0];
    assert_eq!(
        c.object(top).unwrap().card.oracle_id.as_ref(),
        Some(&TERROR),
        "the fourth card is now on top"
    );
}

/// Captain Jonathan Archer: "When Captain Archer enters, create Porthos, a
/// legendary 1/1 green Dog creature token. Federation — {G}, {T}: Target
/// creature you control gets +X/+X until end of turn, where X is the number of
/// creature types among non-Borg creatures you control. Activate only as a
/// sorcery."
#[test]
fn captain_archer_makes_porthos_and_pumps_by_creature_types() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 4)
        .hand(P0, &[CAPTAIN_JONATHAN_ARCHER])
        .build();
    let c = drain(&cast(
        &s,
        P0,
        &CAPTAIN_JONATHAN_ARCHER,
        vec![],
        Payment::from_pool(),
    ));
    let porthos = c
        .permanents()
        .find(|o| o.card.oracle_id == Some(cards::token_ids::PORTHOS))
        .expect("Porthos")
        .id;
    assert_eq!((c.power(porthos), c.toughness(porthos)), (Some(1), Some(1)));
    assert!(c.characteristics(porthos).unwrap().has_subtype("Dog"));
}

#[test]
fn captain_archer_federation_ignores_borg_and_is_sorcery_speed() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 2)
        .battlefield(
            P0,
            &[CAPTAIN_JONATHAN_ARCHER, BEAR_CUB, ASSEMBLY_SPECIALIST],
        )
        .build();
    let archer = s.find_on_battlefield(P0, &CAPTAIN_JONATHAN_ARCHER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // Human, Officer, Bear; the Borg's type is ignored.
    let i = ability_index(&s, archer, "creature types among non-Borg");
    let c =
        resolve_top(&activate(&s, P0, archer, i, vec![obj(bear)], Payment::from_pool()).unwrap());
    assert_eq!((c.power(bear), c.toughness(bear)), (Some(5), Some(5)));
    let late = Scenario::new()
        .mana(P0, ManaType::Green, 2)
        .battlefield(P0, &[CAPTAIN_JONATHAN_ARCHER, BEAR_CUB])
        .step(Step::BeginningOfCombat)
        .build();
    let archer = late
        .find_on_battlefield(P0, &CAPTAIN_JONATHAN_ARCHER)
        .unwrap();
    let bear = late.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(activate(&late, P0, archer, i, vec![obj(bear)], Payment::from_pool()).is_err());
}

/// Casts `card` from hand with the pool and lets it resolve: the
/// permanent is on the battlefield, its enters trigger waiting (a decision
/// or on the stack).
fn enter(s: &GameState, card: &OracleId) -> GameState {
    resolve_top(&cast(s, P0, card, vec![], Payment::from_pool()))
}

/// Chooses the targets of a trigger waiting for them, then resolves it.
fn target_and_resolve(s: &GameState, targets: Vec<Target>) -> GameState {
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "expected a target choice, got {:?}",
        s.pending
    );
    resolve_all(&choose_targets(s, P0, targets))
}

/// Whether choosing `target` for the pending trigger is refused.
fn refused_targets(s: &GameState, target: ObjectId) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![obj(target)],
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

fn block_action(blocker: ObjectId, attacker: ObjectId) -> GameAction {
    GameAction::declare_blockers(P1, vec![BlockDeclaration { blocker, attacker }]).build()
}

fn count_named(s: &GameState, name: &str) -> usize {
    s.battlefield
        .iter()
        .filter(|id| s.object(**id).unwrap().card.name == name)
        .count()
}

/// Moopsy: "{2}: This creature gains reach until end of turn."
#[test]
fn moopsy_gains_reach_for_two_until_end_of_turn() {
    let s = green(Scenario::new(), 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .battlefield(P0, &[MOOPSY])
        .build();
    let moopsy = s.find_on_battlefield(P0, &MOOPSY).unwrap();
    assert!(s.has_keyword(moopsy, Keyword::Deathtouch));
    assert!(!s.has_keyword(moopsy, Keyword::Reach));
    let index = ability_index(&s, moopsy, "gains reach");
    let s = resolve_top(&activate(&s, P0, moopsy, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(moopsy, Keyword::Reach));
    assert!(s.player(P0).mana_pool.is_empty(), "paid {{2}}");
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(!s.has_keyword(moopsy, Keyword::Reach), "until end of turn");
}

/// Mugato: "Reach, vigilance, deathtouch".
#[test]
fn mugato_has_reach_vigilance_and_deathtouch() {
    let s = Scenario::new().battlefield(P0, &[MUGATO]).build();
    let mugato = s.find_on_battlefield(P0, &MUGATO).unwrap();
    for keyword in [Keyword::Reach, Keyword::Vigilance, Keyword::Deathtouch] {
        assert!(s.has_keyword(mugato, keyword), "{keyword:?}");
    }
    assert_eq!((s.power(mugato), s.toughness(mugato)), (Some(6), Some(6)));
}

/// Saru, Unthreatened: "Flash. When Saru enters, another target creature
/// you control gains hexproof until end of turn."
#[test]
fn saru_gives_another_creature_you_control_hexproof() {
    let s = green(Scenario::new(), 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .hand(P0, &[SARU_UNTHREATENED])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = enter(&s, &SARU_UNTHREATENED);
    let saru = s.find_on_battlefield(P0, &SARU_UNTHREATENED).unwrap();
    assert!(refused_targets(&s, saru), "another creature");
    assert!(refused_targets(&s, theirs), "you control");
    let s = target_and_resolve(&s, vec![obj(bears)]);
    assert!(s.has_keyword(bears, Keyword::Hexproof));
    assert!(!s.has_keyword(saru, Keyword::Hexproof));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(
        !s.has_keyword(bears, Keyword::Hexproof),
        "until end of turn"
    );
}

/// Saru has flash: it can be cast on the opponent's turn.
#[test]
fn saru_can_be_cast_at_instant_speed() {
    let s = green(Scenario::new(), 3)
        .active_player(P1)
        .hand(P0, &[SARU_UNTHREATENED])
        .build();
    let s = act(&s, GameAction::pass(P1));
    assert!(try_cast(&s, P0, &SARU_UNTHREATENED, vec![], Payment::from_pool()).is_ok());
}

/// Neelix, Moral Support: "When Neelix enters, create a Food token.
/// Whenever you gain life, put a +1/+1 counter on Neelix."
#[test]
fn neelix_makes_a_food_and_grows_when_you_gain_life() {
    let s = green(Scenario::new(), 2)
        .hand(P0, &[NEELIX_MORAL_SUPPORT])
        .build();
    let s = resolve_all(&enter(&s, &NEELIX_MORAL_SUPPORT));
    let neelix = s.find_on_battlefield(P0, &NEELIX_MORAL_SUPPORT).unwrap();
    assert_eq!(count_named(&s, "Food Token"), 1);
    assert_eq!(plus(&s, neelix), 0);
    let food = *s
        .battlefield
        .iter()
        .find(|id| s.object(**id).unwrap().card.name == "Food Token")
        .unwrap();
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Green, 2);
    let index = ability_index(&s, food, "gain 3 life");
    let s = resolve_all(&activate(&s, P0, food, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 23);
    assert_eq!(plus(&s, neelix), 1);
}

/// Neelix only grows when its controller gains life.
#[test]
fn neelix_ignores_an_opponent_gaining_life() {
    let food = mtg_engine::cards::token(&mtg_engine::cards::token_ids::FOOD).unwrap();
    let mut s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[NEELIX_MORAL_SUPPORT])
        .permanent(P1, food)
        .build();
    s.player_mut(P1).mana_pool.add(ManaType::Green, 2);
    let neelix = s.find_on_battlefield(P0, &NEELIX_MORAL_SUPPORT).unwrap();
    let food = *s
        .battlefield
        .iter()
        .find(|id| s.object(**id).unwrap().card.name == "Food Token")
        .unwrap();
    let index = ability_index(&s, food, "gain 3 life");
    let s = resolve_all(&activate(&s, P1, food, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, 23);
    assert_eq!(plus(&s, neelix), 0);
}

/// Rok-Tahk, Budding Scientist: "Creatures you control have '{T}: Add
/// {G}{G}.' When Rok-Tahk enters, create Murf, a legendary 0/1 green Ooze
/// Slug creature token with indestructible."
#[test]
fn rok_tahk_grants_mana_to_your_creatures_and_makes_murf() {
    let s = green(Scenario::new(), 6)
        .hand(P0, &[ROK_TAHK_BUDDING_SCIENTIST])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let s = resolve_all(&enter(&s, &ROK_TAHK_BUDDING_SCIENTIST));
    let murf = *s
        .battlefield
        .iter()
        .find(|id| s.object(**id).unwrap().card.name == "Murf")
        .expect("Murf");
    assert!(s.has_keyword(murf, Keyword::Indestructible));
    assert_eq!(
        (s.power(murf), s.toughness(murf)),
        (Some(0), Some(1)),
        "0/1"
    );
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let mana_ability = |s: &GameState, id: ObjectId| {
        s.abilities_of(id)
            .iter()
            .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
    };
    let index = mana_ability(&s, bears).expect("granted mana ability");
    assert!(mana_ability(&s, theirs).is_none(), "only your creatures");
    let before = s.player(P0).mana_pool.get(ManaType::Green);
    let s = act(&s, GameAction::activate(P0, bears, index).build());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), before + 2);
}

/// Photosynthetic Physician: "Reach. {G}, Exile this card from your
/// graveyard: Create a 1/1 red Officer creature token. Activate only as a
/// sorcery."
#[test]
fn photosynthetic_physician_exiles_itself_for_an_officer() {
    let s = green(Scenario::new(), 2)
        .graveyard(P0, &[PHOTOSYNTHETIC_PHYSICIAN])
        .build();
    let card = s.find_in_graveyard(P0, &PHOTOSYNTHETIC_PHYSICIAN).unwrap();
    let index = ability_index(&s, card, "Officer");
    let s = resolve_all(&activate(&s, P0, card, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &PHOTOSYNTHETIC_PHYSICIAN).is_none());
    assert_eq!(count_named(&s, "Officer Token"), 1);
}

/// The Physician's ability is sorcery-speed: not with a spell on the stack
/// or on the opponent's turn.
#[test]
fn photosynthetic_physician_ability_is_sorcery_speed() {
    let s = green(Scenario::new(), 2)
        .active_player(P1)
        .graveyard(P0, &[PHOTOSYNTHETIC_PHYSICIAN])
        .build();
    let s = act(&s, GameAction::pass(P1));
    let card = s.find_in_graveyard(P0, &PHOTOSYNTHETIC_PHYSICIAN).unwrap();
    let index = ability_index(&s, card, "Officer");
    assert!(activate(&s, P0, card, index, vec![], Payment::from_pool()).is_err());
}

/// MACO Strike Team: "Whenever a creature you control becomes the target
/// of a spell or ability an opponent controls, create a tapped 1/1 red
/// Officer creature token."
#[test]
fn maco_strike_team_makes_a_tapped_officer_when_an_opponent_targets() {
    let s = Scenario::new()
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .battlefield(P0, &[MACO_STRIKE_TEAM, GRIZZLY_BEARS])
        .hand(P1, &[SHOCK])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(&s, P1, &SHOCK, vec![obj(bears)], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "the trigger above the spell");
    let s = resolve_top(&s);
    let officer = *s
        .battlefield
        .iter()
        .find(|id| s.object(**id).unwrap().card.name == "Officer Token")
        .expect("an Officer");
    assert!(s.object(officer).unwrap().tapped);
    assert_eq!(s.object(officer).unwrap().controller, P0);
}

/// You targeting your own creature doesn't trigger it.
#[test]
fn maco_strike_team_ignores_your_own_targeting() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[MACO_STRIKE_TEAM, GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(&s, P0, &SHOCK, vec![obj(bears)], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "no trigger");
}

/// An opponent targeting their own creature doesn't trigger it either.
#[test]
fn maco_strike_team_ignores_opponents_creatures_being_targeted() {
    let s = Scenario::new()
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .battlefield(P0, &[MACO_STRIKE_TEAM])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[SHOCK])
        .build();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(&s, P1, &SHOCK, vec![obj(theirs)], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "no trigger");
}

/// Common Goal: "One or two target creatures you control each deal damage
/// equal to their power to target creature an opponent controls."
#[test]
fn common_goal_two_creatures_each_deal_their_power() {
    let s = green(Scenario::new(), 2)
        .hand(P0, &[COMMON_GOAL])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .battlefield(P1, &[MUGATO])
        .build();
    let a = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let b = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let big = s.find_on_battlefield(P1, &MUGATO).unwrap();
    let power_a = s.power(a).unwrap();
    let power_b = s.power(b).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &COMMON_GOAL,
        vec![obj(a), obj(b), obj(big)],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.object(big).unwrap().damage,
        power_a + power_b,
        "each deals damage equal to its power"
    );
}

/// Rule 120.4a: both creatures deal their damage at the same time, one
/// damage event, so Ripjaw Raptor's "whenever this creature is dealt
/// damage" triggers once.
#[test]
fn common_goal_deals_the_damage_at_once() {
    let s = green(Scenario::new(), 2)
        .hand(P0, &[COMMON_GOAL])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .battlefield(P1, &[RIPJAW_RAPTOR])
        .unknown_library(P1, 5)
        .build();
    let a = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let b = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let raptor = s.find_on_battlefield(P1, &RIPJAW_RAPTOR).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &COMMON_GOAL,
        vec![obj(a), obj(b), obj(raptor)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(raptor).unwrap().damage, 4);
    assert_eq!(s.stack.len(), 1, "one enrage trigger");
}

/// With one chosen creature, only it deals damage; the second target is
/// optional; the damaged creature must be an opponent's.
#[test]
fn common_goal_one_creature_and_refused_targets() {
    let s = green(Scenario::new(), 2)
        .hand(P0, &[COMMON_GOAL])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .battlefield(P1, &[MUGATO])
        .build();
    let a = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let b = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let big = s.find_on_battlefield(P1, &MUGATO).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &COMMON_GOAL,
            vec![obj(a), Target::Unchosen, obj(b)],
            Payment::from_pool()
        )
        .is_err(),
        "the damaged creature is an opponent's"
    );
    assert!(
        try_cast(
            &s,
            P0,
            &COMMON_GOAL,
            vec![obj(big), Target::Unchosen, obj(big)],
            Payment::from_pool()
        )
        .is_err(),
        "the dealers are yours"
    );
    let power_a = s.power(a).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &COMMON_GOAL,
        vec![obj(a), Target::Unchosen, obj(big)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(big).unwrap().damage, power_a);
}

/// Cold-Blooded Crew: "When this creature enters, put two +1/+1 counters on
/// target creature. This creature can't be blocked by creatures with power
/// 2 or less. Basic landcycling {2}."
#[test]
fn cold_blooded_crew_puts_two_counters_on_a_creature() {
    let s = green(Scenario::new(), 6)
        .hand(P0, &[COLD_BLOODED_CREW])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = enter(&s, &COLD_BLOODED_CREW);
    let s = target_and_resolve(&s, vec![obj(bears)]);
    assert_eq!(plus(&s, bears), 2);
}

#[test]
fn cold_blooded_crew_cant_be_blocked_by_power_two_or_less() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[COLD_BLOODED_CREW])
        .battlefield(P1, &[GRIZZLY_BEARS, MUGATO])
        .build();
    let crew = s.find_on_battlefield(P0, &COLD_BLOODED_CREW).unwrap();
    let small = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let big = s.find_on_battlefield(P1, &MUGATO).unwrap();
    let s = attack(&s, P0, &[crew], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(&s, block_action(small, crew), &ApplyFlags::NONE).is_err(),
        "power 2 can't block"
    );
    assert!(
        apply(&s, block_action(big, crew), &ApplyFlags::NONE).is_ok(),
        "power 6 can"
    );
}

#[test]
fn cold_blooded_crew_basic_landcycles() {
    let s = green(Scenario::new(), 2)
        .hand(P0, &[COLD_BLOODED_CREW])
        .library(P0, &[BEAR_CUB, FOREST])
        .build();
    let crew = s.find_in_hand(P0, &COLD_BLOODED_CREW).unwrap();
    let index = ability_index(&s, crew, "cycling");
    let s = resolve_top(&activate(&s, P0, crew, index, vec![], Payment::from_pool()).unwrap());
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let bear = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bear]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only a basic land card"
    );
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &COLD_BLOODED_CREW).is_some());
}

/// Captain Kathryn Janeway: "You may play an additional land on each of
/// your turns."
#[test]
fn janeway_allows_an_additional_land_drop() {
    let s = Scenario::new()
        .battlefield(P0, &[CAPTAIN_KATHRYN_JANEWAY])
        .hand(P0, &[FOREST, MOUNTAIN, PLAINS])
        .build();
    let s = play_land(&s, P0, &FOREST);
    let s = play_land(&s, P0, &MOUNTAIN);
    let third = s.find_in_hand(P0, &PLAINS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, third).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "only two lands"
    );
}

/// Janeway: "Whenever Captain Janeway or another creature you control
/// enters, that creature explores." A land goes to hand; a nonland puts a
/// +1/+1 counter on the entering creature.
#[test]
fn janeway_makes_another_entering_creature_explore() {
    let run = |top: OracleId| {
        let s = green(Scenario::new(), 2)
            .battlefield(P0, &[CAPTAIN_KATHRYN_JANEWAY])
            .hand(P0, &[GRIZZLY_BEARS])
            .library(P0, &[top, FOREST])
            .build();
        let s = resolve_all(&enter(&s, &GRIZZLY_BEARS));
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        (s, bears)
    };
    let (s, bears) = run(MOUNTAIN);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some(), "a land to hand");
    assert_eq!(plus(&s, bears), 0);
    let (s, bears) = run(BEAR_CUB);
    assert_eq!(plus(&s, bears), 1, "the entering creature explored");
    let janeway = s.find_on_battlefield(P0, &CAPTAIN_KATHRYN_JANEWAY).unwrap();
    assert_eq!(plus(&s, janeway), 0);
}

#[test]
fn janeway_explores_when_she_enters_herself() {
    let s = green(Scenario::new(), 4)
        .hand(P0, &[CAPTAIN_KATHRYN_JANEWAY])
        .library(P0, &[BEAR_CUB, FOREST])
        .build();
    let s = resolve_all(&enter(&s, &CAPTAIN_KATHRYN_JANEWAY));
    let janeway = s.find_on_battlefield(P0, &CAPTAIN_KATHRYN_JANEWAY).unwrap();
    assert_eq!(plus(&s, janeway), 1);
}

#[test]
fn janeway_ignores_opponents_creatures_entering() {
    let s = Scenario::new()
        .active_player(P1)
        .mana(P1, ManaType::Green, 2)
        .battlefield(P0, &[CAPTAIN_KATHRYN_JANEWAY])
        .hand(P1, &[GRIZZLY_BEARS])
        .library(P1, &[BEAR_CUB, FOREST])
        .build();
    let s = resolve_top(&cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty(), "no trigger");
}

/// Captain Pike, Fullness of Time: "Strange new worlds — power and
/// toughness each equal to the number of differently named lands you
/// control. You may play lands from the top of your library."
#[test]
fn pike_counts_differently_named_lands_you_control() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[CAPTAIN_PIKE_FULLNESS_OF_TIME, FOREST, FOREST, MOUNTAIN],
        )
        .battlefield(P1, &[PLAINS, SWAMP])
        .build();
    let pike = s
        .find_on_battlefield(P0, &CAPTAIN_PIKE_FULLNESS_OF_TIME)
        .unwrap();
    assert_eq!(
        (s.power(pike), s.toughness(pike)),
        (Some(2), Some(2)),
        "two Forests are one name; the opponent's lands don't count"
    );
}

#[test]
fn pike_plays_lands_from_the_top_of_the_library() {
    let s = Scenario::new()
        .battlefield(P0, &[CAPTAIN_PIKE_FULLNESS_OF_TIME])
        .library(P0, &[FOREST, GRIZZLY_BEARS])
        .build();
    let top = s.player(P0).library[0];
    let s2 = act(&s, GameAction::play_land(P0, top).build());
    assert!(s2.find_on_battlefield(P0, &FOREST).is_some());
    // A nonland top card can't be cast from there; the second card isn't
    // on top.
    let s3 = Scenario::new()
        .battlefield(P0, &[CAPTAIN_PIKE_FULLNESS_OF_TIME])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let top = s3.player(P0).library[0];
    assert!(cast_from(&s3, P0, top, vec![], Payment::from_pool()).is_err());
    let second = s3.player(P0).library[1];
    assert!(
        apply(
            &s3,
            GameAction::play_land(P0, second).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "only the top card"
    );
}

/// Culber and Stamets, Star-Crossed: "When Culber and Stamets enter, choose
/// one — Put a +1/+1 counter on target creature. / Add two mana of any one
/// color."
#[test]
fn culber_and_stamets_puts_a_counter_on_a_creature() {
    let s = green(Scenario::new(), 4)
        .hand(P0, &[CULBER_AND_STAMETS_STAR_CROSSED])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = enter(&s, &CULBER_AND_STAMETS_STAR_CROSSED);
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    let s = option(&s, P0, 0);
    let s = target_and_resolve(&s, vec![obj(bears)]);
    assert_eq!(plus(&s, bears), 1);
}

#[test]
fn culber_and_stamets_adds_two_mana_of_one_color() {
    let s = green(Scenario::new(), 4)
        .hand(P0, &[CULBER_AND_STAMETS_STAR_CROSSED])
        .build();
    let s = enter(&s, &CULBER_AND_STAMETS_STAR_CROSSED);
    let s = option(&s, P0, 1);
    let mut s = resolve_top(&s);
    if s.pending.is_some() {
        s = option(&s, P0, 0);
    }
    assert_eq!(s.player(P0).mana_pool.total(), 2, "two mana");
    let kinds = ManaType::ALL
        .iter()
        .filter(|m| s.player(P0).mana_pool.get(**m) > 0)
        .count();
    assert_eq!(kinds, 1, "of one color");
}

/// Dathon and Picard at El-Adrel: "Choose one — Target creature gets +3/+3
/// and gains trample until end of turn. / Each opponent sacrifices a
/// nontoken artifact or enchantment of their choice."
#[test]
fn dathon_and_picard_pumps_and_grants_trample() {
    let s = green(Scenario::new(), 3)
        .hand(P0, &[DATHON_AND_PICARD_AT_EL_ADREL])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &DATHON_AND_PICARD_AT_EL_ADREL,
        vec![obj(bears)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(s.power(bears), Some(5));
    assert_eq!(s.toughness(bears), Some(5));
    assert!(s.has_keyword(bears, Keyword::Trample));
}

#[test]
fn dathon_and_picard_makes_the_opponent_sacrifice_a_nontoken_artifact() {
    let treasure = mtg_engine::cards::token(&mtg_engine::cards::token_ids::TREASURE).unwrap();
    let s = green(Scenario::new(), 3)
        .hand(P0, &[DATHON_AND_PICARD_AT_EL_ADREL])
        .permanent(P1, treasure)
        .battlefield(P1, &[MIND_STONE, GRIZZLY_BEARS])
        .battlefield(P0, &[VEXING_DRONE])
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &DATHON_AND_PICARD_AT_EL_ADREL,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(
        s.find_on_battlefield(P1, &MIND_STONE).is_none(),
        "sacrificed"
    );
    assert_eq!(count_named(&s, "Treasure Token"), 1, "the token stays");
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(
        s.find_on_battlefield(P0, &VEXING_DRONE).is_some(),
        "yours stays"
    );
}

#[test]
fn dathon_and_picard_lets_the_opponent_choose_which() {
    let s = green(Scenario::new(), 3)
        .hand(P0, &[DATHON_AND_PICARD_AT_EL_ADREL])
        .battlefield(P1, &[MIND_STONE, VEXING_DRONE])
        .build();
    let drone = s.find_on_battlefield(P1, &VEXING_DRONE).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &DATHON_AND_PICARD_AT_EL_ADREL,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(matches!(s.pending, Some(Decision::EffectChoice { player, .. }) if player == P1));
    let s = choose(&s, P1, vec![drone]);
    assert!(s.find_on_battlefield(P1, &VEXING_DRONE).is_none());
    assert!(s.find_on_battlefield(P1, &MIND_STONE).is_some());
}

/// David and Carol Marcus, Creators: "When David and Carol Marcus enter,
/// create a tapped Planet land token named New Planet with '{T}: Add one
/// mana of any color.'"
#[test]
fn david_and_carol_marcus_create_a_tapped_new_planet() {
    let s = green(Scenario::new(), 3)
        .hand(P0, &[DAVID_AND_CAROL_MARCUS_CREATORS])
        .build();
    let s = resolve_all(&enter(&s, &DAVID_AND_CAROL_MARCUS_CREATORS));
    let planet = *s
        .battlefield
        .iter()
        .find(|id| s.object(**id).unwrap().card.name == "New Planet")
        .expect("New Planet");
    let o = s.object(planet).unwrap();
    assert!(o.tapped);
    assert_eq!(o.controller, P0);
    let c = s.characteristics(planet).unwrap();
    assert!(c.has_subtype("Planet"));
    assert!(c.types.contains(&CardType::Land));
}

/// Dominion Assault Force: "Vigilance. When this creature enters, choose
/// one — Exile target card from a graveyard. / Surveil 1."
#[test]
fn dominion_assault_force_exiles_a_card_from_a_graveyard() {
    let s = green(Scenario::new(), 4)
        .hand(P0, &[DOMINION_ASSAULT_FORCE])
        .graveyard(P1, &[BEAR_CUB])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .build();
    let theirs = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let s = enter(&s, &DOMINION_ASSAULT_FORCE);
    let force = s.find_on_battlefield(P0, &DOMINION_ASSAULT_FORCE).unwrap();
    assert!(s.has_keyword(force, Keyword::Vigilance));
    let s = option(&s, P0, 0);
    let s = target_and_resolve(&s, vec![obj(theirs)]);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_none());
    assert_eq!(s.exile.len(), 1);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn dominion_assault_force_surveils_one() {
    let s = green(Scenario::new(), 4)
        .hand(P0, &[DOMINION_ASSAULT_FORCE])
        .library(P0, &[BEAR_CUB, FOREST])
        .build();
    let s = enter(&s, &DOMINION_ASSAULT_FORCE);
    let s = resolve_top(&option(&s, P0, 1));
    let top = *s.player(P0).library.first().unwrap();
    let s = choose(&s, P0, vec![top]);
    assert_eq!(s.player(P0).library.len(), 1);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// Dominion Supervisor: "When this creature enters, put a +1/+1 counter on
/// target creature. Creatures you control with counters on them have
/// trample."
#[test]
fn dominion_supervisor_counters_a_creature_and_grants_trample() {
    let s = green(Scenario::new(), 3)
        .hand(P0, &[DOMINION_SUPERVISOR])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .battlefield(P1, &[MUGATO])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &MUGATO).unwrap();
    let s = enter(&s, &DOMINION_SUPERVISOR);
    let s = target_and_resolve(&s, vec![obj(bears)]);
    assert_eq!(plus(&s, bears), 1);
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert!(!s.has_keyword(cub, Keyword::Trample), "no counters");
    let supervisor = s.find_on_battlefield(P0, &DOMINION_SUPERVISOR).unwrap();
    assert!(!s.has_keyword(supervisor, Keyword::Trample));
    assert!(!s.has_keyword(theirs, Keyword::Trample));
}

#[test]
fn dominion_supervisor_can_counter_an_opponents_creature_without_giving_it_trample() {
    let s = green(Scenario::new(), 3)
        .hand(P0, &[DOMINION_SUPERVISOR])
        .battlefield(P1, &[MUGATO])
        .build();
    let theirs = s.find_on_battlefield(P1, &MUGATO).unwrap();
    let s = enter(&s, &DOMINION_SUPERVISOR);
    let s = target_and_resolve(&s, vec![obj(theirs)]);
    assert_eq!(plus(&s, theirs), 1);
    assert!(!s.has_keyword(theirs, Keyword::Trample), "only yours");
}

/// Dr. Joseph M'Benga: "Other creatures you control with counters on them
/// have hexproof. If you would put one or more counters on a creature you
/// control, put twice that many of each of those kinds of counters on that
/// creature instead."
#[test]
fn m_benga_doubles_counters_on_your_creatures_and_grants_hexproof() {
    let s = green(Scenario::new(), 1)
        .hand(P0, &[IM_A_DOCTOR_NOT_A])
        .battlefield(P0, &[DR_JOSEPH_MBENGA, GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let benga = s.find_on_battlefield(P0, &DR_JOSEPH_MBENGA).unwrap();
    assert!(!s.has_keyword(bears, Keyword::Hexproof), "no counters yet");
    let s = resolve_top(&cast(
        &s,
        P0,
        &IM_A_DOCTOR_NOT_A,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(plus(&s, bears), 2, "one counter doubled");
    assert!(s.has_keyword(bears, Keyword::Hexproof));
    assert!(!s.has_keyword(benga, Keyword::Hexproof), "other creatures");
}

#[test]
fn m_benga_doubles_counters_put_by_an_enters_trigger() {
    let s = green(Scenario::new(), 6)
        .hand(P0, &[COLD_BLOODED_CREW])
        .battlefield(P0, &[DR_JOSEPH_MBENGA, GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = enter(&s, &COLD_BLOODED_CREW);
    let s = target_and_resolve(&s, vec![obj(bears)]);
    assert_eq!(plus(&s, bears), 4, "twice two");
}

#[test]
fn m_benga_does_not_double_counters_on_an_opponents_creature() {
    let s = green(Scenario::new(), 3)
        .hand(P0, &[DOMINION_SUPERVISOR])
        .battlefield(P0, &[DR_JOSEPH_MBENGA])
        .battlefield(P1, &[MUGATO])
        .build();
    let theirs = s.find_on_battlefield(P1, &MUGATO).unwrap();
    let s = enter(&s, &DOMINION_SUPERVISOR);
    let s = target_and_resolve(&s, vec![obj(theirs)]);
    assert_eq!(plus(&s, theirs), 1, "not a creature you control");
    assert!(!s.has_keyword(theirs, Keyword::Hexproof));
}

/// Dr. Leonard "Bones" McCoy: "Flash. When Dr. McCoy enters, choose one —
/// Return target non-Doctor permanent card from your graveyard to your
/// hand. / Choose up to one other target creature. When it dies this turn,
/// return that card to the battlefield under its owner's control with a
/// +1/+1 counter on it at the beginning of the next end step."
#[test]
fn mccoy_returns_a_non_doctor_permanent_card() {
    let s = green(Scenario::new(), 3)
        .hand(P0, &[DR_LEONARD_BONES_MCCOY])
        .graveyard(P0, &[BEAR_CUB, DR_JOSEPH_MBENGA, SHOCK])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .build();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let doctor = s.find_in_graveyard(P0, &DR_JOSEPH_MBENGA).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let theirs = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let s = enter(&s, &DR_LEONARD_BONES_MCCOY);
    let s = option(&s, P0, 0);
    assert!(refused_targets(&s, doctor), "a Doctor");
    assert!(refused_targets(&s, shock), "not a permanent card");
    assert!(refused_targets(&s, theirs), "your graveyard");
    let s = target_and_resolve(&s, vec![obj(cub)]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

#[test]
fn mccoy_has_flash() {
    let s = green(Scenario::new(), 3)
        .active_player(P1)
        .hand(P0, &[DR_LEONARD_BONES_MCCOY])
        .build();
    let s = act(&s, GameAction::pass(P1));
    assert!(
        try_cast(
            &s,
            P0,
            &DR_LEONARD_BONES_MCCOY,
            vec![],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// The second mode: the creature returns at the next end step, under its
/// owner's control, with a +1/+1 counter, if it dies this turn.
#[test]
fn mccoy_returns_the_chosen_creature_at_end_step_if_it_dies() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[DR_LEONARD_BONES_MCCOY, SHOCK])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = enter(&s, &DR_LEONARD_BONES_MCCOY);
    let s = option(&s, P0, 1);
    let s = target_and_resolve(&s, vec![obj(theirs)]);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![obj(theirs)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(), "died");
    let s = through_end_step(&s);
    let back = s
        .find_on_battlefield(P1, &GRIZZLY_BEARS)
        .expect("returned under its owner's control");
    assert_eq!(plus(&s, back), 1);
}

#[test]
fn mccoy_does_not_return_a_creature_that_does_not_die() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 3)
        .hand(P0, &[DR_LEONARD_BONES_MCCOY])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = enter(&s, &DR_LEONARD_BONES_MCCOY);
    let s = option(&s, P0, 1);
    let s = target_and_resolve(&s, vec![obj(theirs)]);
    let s = through_end_step(&s);
    assert_eq!(plus(&s, theirs), 0);
    assert_eq!(count_named(&s, "Grizzly Bears"), 1);
}

#[test]
fn mccoy_second_mode_may_choose_no_creature() {
    let s = green(Scenario::new(), 3)
        .hand(P0, &[DR_LEONARD_BONES_MCCOY])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let s = enter(&s, &DR_LEONARD_BONES_MCCOY);
    let s = option(&s, P0, 1);
    let s = resolve_all(&choose_targets(&s, P0, vec![Target::Unchosen]));
    assert!(s.stack.is_empty());
}

#[test]
fn mccoy_second_mode_cant_target_himself() {
    let s = green(Scenario::new(), 3)
        .hand(P0, &[DR_LEONARD_BONES_MCCOY])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let s = enter(&s, &DR_LEONARD_BONES_MCCOY);
    let s = option(&s, P0, 1);
    let mccoy = s.find_on_battlefield(P0, &DR_LEONARD_BONES_MCCOY).unwrap();
    assert!(refused_targets(&s, mccoy), "other creature");
}

/// First Contact: "Mill four cards. You may put a permanent card from among
/// them into your hand. If this spell is the first spell you've cast this
/// game, you gain 2 life."
#[test]
fn first_contact_mills_four_and_may_take_a_permanent_and_gains_life_as_the_first_spell() {
    let s = green(Scenario::new(), 2)
        .hand(P0, &[FIRST_CONTACT])
        .library(P0, &[SHOCK, BEAR_CUB, FOREST, SHOCK, MOUNTAIN, MOUNTAIN])
        .build();
    let s = resolve_top(&cast(&s, P0, &FIRST_CONTACT, vec![], Payment::from_pool()));
    // Milled cards are new objects (rule 400.7).
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    assert_eq!(s.player(P0).library.len(), 2, "four milled");
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![shock]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only a permanent card"
    );
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).life, 22, "the first spell cast this game");
}

#[test]
fn first_contact_may_decline_the_card() {
    let s = green(Scenario::new(), 2)
        .hand(P0, &[FIRST_CONTACT])
        .library(P0, &[BEAR_CUB, FOREST, SHOCK, SHOCK, MOUNTAIN])
        .build();
    let s = resolve_top(&cast(&s, P0, &FIRST_CONTACT, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_none());
    assert_eq!(s.player(P0).graveyard.len(), 5, "four milled plus itself");
}

#[test]
fn first_contact_gains_no_life_when_not_the_first_spell() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[FIRST_CONTACT, SHOCK])
        .library(P0, &[SHOCK, SHOCK, SHOCK, SHOCK, MOUNTAIN])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(&s, P0, &FIRST_CONTACT, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 20, "not the first spell");
}

/// Genesis Device: "When Genesis Device enters, search your library for a
/// basic land card or Planet card, put it onto the battlefield tapped, then
/// shuffle."
#[test]
fn genesis_device_fetches_a_basic_land_or_planet_when_it_enters() {
    let s = green(Scenario::new(), 3)
        .hand(P0, &[GENESIS_DEVICE])
        .library(
            P0,
            &[
                FOREST,
                ADAGIA_WINDSWEPT_BASTION,
                BEAR_CUB,
                TEMPLE_OF_ABANDON,
            ],
        )
        .build();
    let planet = find_in_library(&s, P0, &ADAGIA_WINDSWEPT_BASTION).unwrap();
    let nonbasic = find_in_library(&s, P0, &TEMPLE_OF_ABANDON).unwrap();
    let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &GENESIS_DEVICE, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    for bad in [nonbasic, cub] {
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![bad]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "a basic land or a Planet only"
        );
    }
    let s = choose(&s, P0, vec![planet]);
    let planet = s
        .find_on_battlefield(P0, &ADAGIA_WINDSWEPT_BASTION)
        .unwrap();
    assert!(s.object(planet).unwrap().tapped);
}

#[test]
fn genesis_device_fetches_a_basic_land() {
    let s = green(Scenario::new(), 3)
        .hand(P0, &[GENESIS_DEVICE])
        .library(P0, &[FOREST, ADAGIA_WINDSWEPT_BASTION])
        .build();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = resolve_top(&cast(&s, P0, &GENESIS_DEVICE, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![forest]);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(forest).unwrap().tapped);
}

/// Genesis Device's second ability: sacrifice any number of lands, then
/// search for up to that many land cards; sorcery speed only.
#[test]
fn genesis_device_sacrifices_lands_for_that_many_lands() {
    let s = green(Scenario::new(), 5)
        .battlefield(P0, &[GENESIS_DEVICE, MOUNTAIN, MOUNTAIN, PLAINS])
        .library(P0, &[FOREST, SWAMP, ISLAND, BEAR_CUB])
        .build();
    let device = s.find_on_battlefield(P0, &GENESIS_DEVICE).unwrap();
    let index = ability_index(&s, device, "Sacrifice any number");
    let s = resolve_top(&activate(&s, P0, device, index, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &GENESIS_DEVICE).is_none(),
        "sacrificed as a cost"
    );
    let lands: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| {
            let o = s.object(*id).unwrap();
            o.controller == P0 && o.card.types.contains(&CardType::Land)
        })
        .collect();
    assert_eq!(lands.len(), 3);
    let two: Vec<ObjectId> = lands.iter().copied().take(2).collect();
    let s = choose(&s, P0, two);
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![cub]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "lands only"
    );
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![swamp, island, find_in_library(&s, P0, &FOREST).unwrap()]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "up to that many: two"
    );
    let s = choose(&s, P0, vec![swamp, island]);
    let tapped_new = [SWAMP, ISLAND].iter().all(|c| {
        let id = s.find_on_battlefield(P0, c).unwrap();
        s.object(id).unwrap().tapped
    });
    assert!(tapped_new, "put onto the battlefield tapped");
}

#[test]
fn genesis_device_ability_may_sacrifice_no_lands() {
    let s = green(Scenario::new(), 5)
        .battlefield(P0, &[GENESIS_DEVICE, MOUNTAIN])
        .library(P0, &[FOREST, SWAMP])
        .build();
    let device = s.find_on_battlefield(P0, &GENESIS_DEVICE).unwrap();
    let index = ability_index(&s, device, "Sacrifice any number");
    let s = resolve_top(&activate(&s, P0, device, index, vec![], Payment::from_pool()).unwrap());
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
}

#[test]
fn genesis_device_ability_is_sorcery_speed() {
    let s = green(Scenario::new(), 5)
        .active_player(P1)
        .battlefield(P0, &[GENESIS_DEVICE])
        .build();
    let s = act(&s, GameAction::pass(P1));
    let device = s.find_on_battlefield(P0, &GENESIS_DEVICE).unwrap();
    let index = ability_index(&s, device, "Sacrifice any number");
    assert!(activate(&s, P0, device, index, vec![], Payment::from_pool()).is_err());
}

/// Holo-Engineer: "When this creature enters, create a 3/3 colorless
/// Illusion artifact creature token. If one or more tokens would be created
/// under your control, that many 3/3 colorless Illusion artifact creature
/// tokens are created instead."
#[test]
fn holo_engineer_makes_a_three_three_illusion() {
    let s = green(Scenario::new(), 4).hand(P0, &[HOLO_ENGINEER]).build();
    let s = resolve_all(&enter(&s, &HOLO_ENGINEER));
    let illusion = *s
        .battlefield
        .iter()
        .find(|id| s.object(**id).unwrap().card.name == "Illusion Token")
        .expect("an Illusion");
    assert_eq!(
        (s.power(illusion), s.toughness(illusion)),
        (Some(3), Some(3))
    );
    let c = s.characteristics(illusion).unwrap();
    assert!(c.types.contains(&CardType::Artifact) && c.types.contains(&CardType::Creature));
}

#[test]
fn holo_engineer_replaces_other_tokens_you_would_create() {
    let s = green(Scenario::new(), 1)
        .battlefield(P0, &[HOLO_ENGINEER])
        .graveyard(P0, &[PHOTOSYNTHETIC_PHYSICIAN])
        .build();
    let card = s.find_in_graveyard(P0, &PHOTOSYNTHETIC_PHYSICIAN).unwrap();
    let index = ability_index(&s, card, "Officer");
    let s = resolve_all(&activate(&s, P0, card, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(count_named(&s, "Officer Token"), 0, "replaced");
    assert_eq!(count_named(&s, "Illusion Token"), 1);
}

#[test]
fn holo_engineer_leaves_an_opponents_tokens_alone() {
    let s = Scenario::new()
        .active_player(P1)
        .mana(P1, ManaType::Green, 1)
        .battlefield(P0, &[HOLO_ENGINEER])
        .graveyard(P1, &[PHOTOSYNTHETIC_PHYSICIAN])
        .build();
    let card = s.find_in_graveyard(P1, &PHOTOSYNTHETIC_PHYSICIAN).unwrap();
    let index = ability_index(&s, card, "Officer");
    let s = resolve_all(&activate(&s, P1, card, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(count_named(&s, "Officer Token"), 1);
    assert_eq!(count_named(&s, "Illusion Token"), 0);
}

/// Hologram Stalker: "When this creature enters, return target permanent
/// card from your graveyard to your hand. Whenever a card leaves your
/// graveyard, create a 3/3 colorless Illusion artifact creature token. This
/// ability triggers only once each turn."
#[test]
fn hologram_stalker_returns_a_card_and_makes_an_illusion() {
    let s = green(Scenario::new(), 6)
        .hand(P0, &[HOLOGRAM_STALKER])
        .graveyard(P0, &[BEAR_CUB, SHOCK])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .build();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let theirs = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let s = enter(&s, &HOLOGRAM_STALKER);
    assert!(refused_targets(&s, shock), "a permanent card");
    assert!(refused_targets(&s, theirs), "your graveyard");
    let s = target_and_resolve(&s, vec![obj(cub)]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(
        count_named(&s, "Illusion Token"),
        1,
        "a card left the graveyard"
    );
}

#[test]
fn hologram_stalker_triggers_only_once_each_turn() {
    let s = green(Scenario::new(), 8)
        .battlefield(P0, &[HOLOGRAM_STALKER])
        .graveyard(P0, &[PHOTOSYNTHETIC_PHYSICIAN, PHOTOSYNTHETIC_PHYSICIAN])
        .build();
    let mut s = s;
    for expected in [1, 1] {
        let card = *s
            .player(P0)
            .graveyard
            .iter()
            .find(|id| {
                s.object(**id).unwrap().card.oracle_id.as_ref() == Some(&PHOTOSYNTHETIC_PHYSICIAN)
            })
            .unwrap();
        let index = ability_index(&s, card, "Officer");
        s = resolve_all(&activate(&s, P0, card, index, vec![], Payment::from_pool()).unwrap());
        assert_eq!(count_named(&s, "Illusion Token"), expected);
    }
    assert_eq!(
        count_named(&s, "Officer Token"),
        2,
        "both abilities resolved"
    );
}

#[test]
fn hologram_stalker_ignores_cards_leaving_the_opponents_graveyard() {
    let s = Scenario::new()
        .active_player(P1)
        .mana(P1, ManaType::Green, 1)
        .battlefield(P0, &[HOLOGRAM_STALKER])
        .graveyard(P1, &[PHOTOSYNTHETIC_PHYSICIAN])
        .build();
    let card = s.find_in_graveyard(P1, &PHOTOSYNTHETIC_PHYSICIAN).unwrap();
    let index = ability_index(&s, card, "Officer");
    let s = resolve_all(&activate(&s, P1, card, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(count_named(&s, "Illusion Token"), 0);
}

/// I'm a Doctor, Not a . . .: "Put a +1/+1 counter on target creature you
/// control. Untap it. Until end of turn, it gets +1/+1 and becomes a
/// Doctor. (It loses all other creature types.)"
#[test]
fn im_a_doctor_counters_untaps_pumps_and_makes_it_a_doctor() {
    let s = green(Scenario::new(), 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .hand(P0, &[IM_A_DOCTOR_NOT_A])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(s.characteristics(bears).unwrap().has_subtype("Bear"));
    assert!(
        try_cast(
            &s,
            P0,
            &IM_A_DOCTOR_NOT_A,
            vec![obj(theirs)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature you control"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &IM_A_DOCTOR_NOT_A,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(plus(&s, bears), 1);
    assert!(!s.object(bears).unwrap().tapped, "untapped");
    assert_eq!(s.power(bears), Some(4), "2 + counter + 1");
    let c = s.characteristics(bears).unwrap();
    assert!(c.has_subtype("Doctor"));
    assert!(!c.has_subtype("Bear"), "loses its other creature types");
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    let c = s.characteristics(bears).unwrap();
    assert!(c.has_subtype("Bear") && !c.has_subtype("Doctor"));
    assert_eq!(s.power(bears), Some(3), "only the counter remains");
}

/// Jadzia Dax, Living Legacy: "At the beginning of your first main phase,
/// put a +1/+1 counter on Jadzia Dax, then add an amount of {G} equal to
/// the number of counters on her. Transfer Symbiont — {2}{G}, Discard this
/// card: Put two +1/+1 counters on target creature."
#[test]
fn jadzia_dax_grows_and_adds_green_equal_to_her_counters() {
    let s = Scenario::new()
        .turn(3)
        .step(Step::Draw)
        .battlefield(P0, &[JADZIA_DAX_LIVING_LEGACY])
        .counters(
            P0,
            &JADZIA_DAX_LIVING_LEGACY,
            CounterKind::PlusOnePlusOne,
            2,
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let jadzia = s
        .find_on_battlefield(P0, &JADZIA_DAX_LIVING_LEGACY)
        .unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let s = resolve_all(&s);
    assert_eq!(plus(&s, jadzia), 3);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 3);
}

#[test]
fn jadzia_dax_first_trigger_adds_one() {
    let s = Scenario::new()
        .turn(3)
        .step(Step::Draw)
        .battlefield(P0, &[JADZIA_DAX_LIVING_LEGACY])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
}

#[test]
fn jadzia_dax_transfers_the_symbiont_from_hand() {
    let s = green(Scenario::new(), 3)
        .hand(P0, &[JADZIA_DAX_LIVING_LEGACY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let jadzia = s.find_in_hand(P0, &JADZIA_DAX_LIVING_LEGACY).unwrap();
    let index = ability_index(&s, jadzia, "Transfer Symbiont");
    let s = resolve_all(
        &activate(
            &s,
            P0,
            jadzia,
            index,
            vec![obj(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(plus(&s, bears), 2);
    assert!(s.find_in_graveyard(P0, &JADZIA_DAX_LIVING_LEGACY).is_some());
}

#[test]
fn jadzia_dax_symbiont_ability_needs_the_card_in_hand() {
    let s = green(Scenario::new(), 3)
        .battlefield(P0, &[JADZIA_DAX_LIVING_LEGACY, GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let jadzia = s
        .find_on_battlefield(P0, &JADZIA_DAX_LIVING_LEGACY)
        .unwrap();
    let index = ability_index(&s, jadzia, "Transfer Symbiont");
    assert!(
        activate(
            &s,
            P0,
            jadzia,
            index,
            vec![obj(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Jake Sisko, War Correspondent: "Landfall — Whenever a land you control
/// enters, you gain 1 life. If this is the second time this ability has
/// resolved this turn, investigate."
#[test]
fn jake_sisko_gains_life_and_investigates_the_second_time() {
    let s = Scenario::new()
        .battlefield(P0, &[JAKE_SISKO_WAR_CORRESPONDENT, CAPTAIN_KATHRYN_JANEWAY])
        .hand(P0, &[FOREST, MOUNTAIN])
        .build();
    let s = resolve_all(&play_land(&s, P0, &FOREST));
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(count_named(&s, "Clue Token"), 0, "the first time");
    let s = resolve_all(&play_land(&s, P0, &MOUNTAIN));
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(count_named(&s, "Clue Token"), 1, "the second time");
}

/// Saurian Explorer: "Landfall — Whenever a land you control enters, this
/// creature gets +2/+2 until end of turn. {6}: Create a tapped Planet land
/// token named New Planet ... Activate only as a sorcery."
#[test]
fn saurian_explorer_grows_on_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[SAURIAN_EXPLORER])
        .hand(P0, &[FOREST])
        .build();
    let explorer = s.find_on_battlefield(P0, &SAURIAN_EXPLORER).unwrap();
    let s = resolve_all(&play_land(&s, P0, &FOREST));
    assert_eq!(
        (s.power(explorer), s.toughness(explorer)),
        (Some(6), Some(5))
    );
}

#[test]
fn saurian_explorer_makes_a_tapped_new_planet_for_six() {
    let s = green(Scenario::new(), 6)
        .battlefield(P0, &[SAURIAN_EXPLORER])
        .build();
    let explorer = s.find_on_battlefield(P0, &SAURIAN_EXPLORER).unwrap();
    let index = ability_index(&s, explorer, "New Planet");
    let s = resolve_all(&activate(&s, P0, explorer, index, vec![], Payment::from_pool()).unwrap());
    let planet = *s
        .battlefield
        .iter()
        .find(|id| s.object(**id).unwrap().card.name == "New Planet")
        .expect("New Planet");
    assert!(s.object(planet).unwrap().tapped);
    assert!(s.characteristics(planet).unwrap().has_subtype("Planet"));
    // The token is a land entering under your control: landfall.
    assert_eq!(s.power(explorer), Some(6));
}

#[test]
fn saurian_explorer_planet_ability_is_sorcery_speed() {
    let s = green(Scenario::new(), 6)
        .active_player(P1)
        .battlefield(P0, &[SAURIAN_EXPLORER])
        .build();
    let s = act(&s, GameAction::pass(P1));
    let explorer = s.find_on_battlefield(P0, &SAURIAN_EXPLORER).unwrap();
    let index = ability_index(&s, explorer, "New Planet");
    assert!(activate(&s, P0, explorer, index, vec![], Payment::from_pool()).is_err());
}

/// Species 8472: "Strange new worlds — When this creature enters, you gain
/// life equal to the number of differently named lands you control. This
/// creature can't be blocked by artifact creatures. This creature can't be
/// the target of abilities from artifact sources your opponents control."
#[test]
fn species_8472_gains_life_for_differently_named_lands() {
    let s = green(Scenario::new(), 6)
        .hand(P0, &[SPECIES_8472])
        .battlefield(P0, &[FOREST, FOREST, MOUNTAIN])
        .battlefield(P1, &[PLAINS, SWAMP])
        .build();
    let s = resolve_all(&enter(&s, &SPECIES_8472));
    assert_eq!(s.player(P0).life, 22, "Forest and Mountain");
}

#[test]
fn species_8472_cant_be_blocked_by_artifact_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SPECIES_8472])
        .battlefield(P1, &[VEXING_DRONE, BEAR_CUB])
        .build();
    let species = s.find_on_battlefield(P0, &SPECIES_8472).unwrap();
    let drone = s.find_on_battlefield(P1, &VEXING_DRONE).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[species], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(&s, block_action(drone, species), &ApplyFlags::NONE).is_err(),
        "an artifact creature can't block it"
    );
    assert!(
        apply(&s, block_action(cub, species), &ApplyFlags::NONE).is_ok(),
        "a nonartifact creature can"
    );
}

#[test]
fn species_8472_cant_be_targeted_by_an_opponents_artifact_abilities() {
    let s = Scenario::new()
        .active_player(P1)
        .mana(P1, ManaType::Red, 4)
        .battlefield(P0, &[SPECIES_8472])
        .battlefield(P1, &[ROD_OF_RUIN])
        .hand(P1, &[SHOCK])
        .build();
    let species = s.find_on_battlefield(P0, &SPECIES_8472).unwrap();
    let rod = s.find_on_battlefield(P1, &ROD_OF_RUIN).unwrap();
    let index = ability_index(&s, rod, "1 damage");
    assert!(
        activate(&s, P1, rod, index, vec![obj(species)], Payment::from_pool()).is_err(),
        "an artifact source your opponent controls"
    );
    assert!(
        activate(
            &s,
            P1,
            rod,
            index,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_ok(),
        "it can still target you"
    );
    // A spell isn't an ability: Shock may target it.
    assert!(
        try_cast(&s, P1, &SHOCK, vec![obj(species)], Payment::from_pool()).is_ok(),
        "spells may target it"
    );
}

#[test]
fn species_8472_can_be_targeted_by_your_own_artifacts() {
    let s = green(Scenario::new(), 4)
        .battlefield(P0, &[SPECIES_8472, ROD_OF_RUIN])
        .build();
    let species = s.find_on_battlefield(P0, &SPECIES_8472).unwrap();
    let rod = s.find_on_battlefield(P0, &ROD_OF_RUIN).unwrap();
    let index = ability_index(&s, rod, "1 damage");
    assert!(activate(&s, P0, rod, index, vec![obj(species)], Payment::from_pool()).is_ok());
}

/// Beam me up (rule 702.196a): the payment of a beam me up cast, returning
/// `returned` to its owner's hand.
fn pay_with(returned: ObjectId) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::BeamMeUp),
        additional: vec![AdditionalCost::Return(returned)],
        ..Payment::from_pool()
    }
}

fn is_exiled(s: &GameState, card: &OracleId) -> bool {
    s.exile
        .iter()
        .any(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(card))
}

/// Adversary by Algorithm: "Create a 3/3 colorless Illusion artifact
/// creature token. Beam me up {3}{G}"
#[test]
fn adversary_by_algorithm_makes_an_illusion_from_hand_or_beamed_up() {
    let position = |graveyard: bool| {
        let s = green(Scenario::new(), 4).battlefield(P0, &[BEAR_CUB]);
        let s = if graveyard {
            s.graveyard(P0, &[ADVERSARY_BY_ALGORITHM])
        } else {
            s.hand(P0, &[ADVERSARY_BY_ALGORITHM])
        };
        s.build()
    };
    let illusions = |s: &GameState| {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.is_token && o.card.name == "Illusion Token")
            .map(|o| o.id)
            .collect::<Vec<_>>()
    };
    let s = resolve_top(&cast(
        &position(false),
        P0,
        &ADVERSARY_BY_ALGORITHM,
        vec![],
        Payment::from_pool(),
    ));
    let i = illusions(&s);
    assert_eq!(i.len(), 1);
    assert_eq!((s.power(i[0]), s.toughness(i[0])), (Some(3), Some(3)));
    let s = position(true);
    let card = s.find_in_graveyard(P0, &ADVERSARY_BY_ALGORITHM).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err());
    let cast = cast_from(&s, P0, card, vec![], pay_with(bear)).unwrap();
    assert!(cast.player(P0).mana_pool.is_empty(), "{{3}}{{G}} paid");
    assert!(cast.find_in_hand(P0, &BEAR_CUB).is_some(), "returned");
    let s = resolve_top(&cast);
    assert_eq!(illusions(&s).len(), 1);
    assert!(s.find_in_graveyard(P0, &ADVERSARY_BY_ALGORITHM).is_none());
    assert!(is_exiled(&s, &ADVERSARY_BY_ALGORITHM));
}

/// Final Frontier: "Search your library for a basic land card or Planet
/// card, put it onto the battlefield tapped, then shuffle. Beam me up {1}{G}"
#[test]
fn final_frontier_fetches_a_tapped_basic_or_planet() {
    let position = |graveyard: bool| {
        let s = green(Scenario::new(), 3)
            .battlefield(P0, &[BEAR_CUB])
            .library(P0, &[COMMAND_TOWER, ISLAND, VULCAN]);
        let s = if graveyard {
            s.graveyard(P0, &[FINAL_FRONTIER])
        } else {
            s.hand(P0, &[FINAL_FRONTIER])
        };
        s.build()
    };
    let s = resolve_top(&cast(
        &position(false),
        P0,
        &FINAL_FRONTIER,
        vec![],
        Payment::from_pool(),
    ));
    let command = find_in_library(&s, P0, &COMMAND_TOWER).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![command]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a basic land or a Planet"
    );
    let planet = find_in_library(&s, P0, &VULCAN).unwrap();
    let got = choose(&s, P0, vec![planet]);
    let vulcan = got.find_on_battlefield(P0, &VULCAN).unwrap();
    assert!(got.object(vulcan).unwrap().tapped);
    // Beam me up {1}{G}.
    let s = position(true);
    let card = s.find_in_graveyard(P0, &FINAL_FRONTIER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err());
    let cast = cast_from(&s, P0, card, vec![], pay_with(bear)).unwrap();
    assert!(cast.find_in_hand(P0, &BEAR_CUB).is_some(), "returned");
    assert_eq!(
        cast.player(P0).mana_pool.total(),
        1,
        "{{1}}{{G}} of the three mana was paid"
    );
    let s = resolve_top(&cast);
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    assert!(s.object(island).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &FINAL_FRONTIER).is_none());
    assert!(is_exiled(&s, &FINAL_FRONTIER));
}

/// Warp Speed (ruling): a land simply put onto the battlefield tapped enters
/// untapped (a land with its own "enters tapped" ability lets you choose the
/// order instead).
#[test]
fn warp_speed_makes_a_land_put_onto_the_battlefield_tapped_enter_untapped() {
    let s = green(Scenario::new(), 3)
        .battlefield(P0, &[WARP_SPEED])
        .hand(P0, &[FINAL_FRONTIER])
        .library(P0, &[ISLAND])
        .build();
    let s = resolve_top(&cast(&s, P0, &FINAL_FRONTIER, vec![], Payment::from_pool()));
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    assert!(
        !s.object(island).unwrap().tapped,
        "put onto it tapped: untapped"
    );
    // Control: without Warp Speed the same land enters tapped.
    let s = green(Scenario::new(), 3)
        .hand(P0, &[FINAL_FRONTIER])
        .library(P0, &[ISLAND])
        .build();
    let s = resolve_top(&cast(&s, P0, &FINAL_FRONTIER, vec![], Payment::from_pool()));
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    assert!(s.object(island).unwrap().tapped);
}

#[test]
fn warp_speed_search_can_take_a_planet() {
    let s = green(Scenario::new(), 3)
        .hand(P0, &[WARP_SPEED])
        .library(P0, &[VULCAN, ISLAND])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &WARP_SPEED,
        vec![],
        Payment::from_pool(),
    )));
    let planet = find_in_library(&s, P0, &VULCAN).unwrap();
    let s = choose(&s, P0, vec![planet]);
    assert!(s.find_in_hand(P0, &VULCAN).is_some());
}

/// U.S.S. Discovery: "enters or attacks": the attack discovers too.
#[test]
fn uss_discovery_discovers_when_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[U_S_S_DISCOVERY_AT_BLACK_ALERT])
        .counters(P0, &U_S_S_DISCOVERY_AT_BLACK_ALERT, charge(), 6)
        .library(P0, &[FOREST, BEAR_CUB, PLAINS])
        .build();
    let ship = s
        .find_on_battlefield(P0, &U_S_S_DISCOVERY_AT_BLACK_ALERT)
        .unwrap();
    let s = resolve_top(&attack(&s, P0, &[ship], P1));
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::CastIfAble { .. },
                ..
            })
        ),
        "{:?}",
        s.pending
    );
    let bear = exiled(&s, &BEAR_CUB);
    let c = resolve_top(&cast_from(&s, P0, bear, vec![], free()).unwrap());
    assert!(c.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Test of Courage, Alter the Past: if the card is gone from the graveyard
/// when it resolves, the target is illegal and you gain no life.
#[test]
fn test_of_courage_gains_no_life_when_its_target_is_gone() {
    let s = green(Scenario::new(), 1)
        .hand(P0, &[TEST_OF_COURAGE])
        .battlefield(P0, &[TORMODS_CRYPT])
        .graveyard(P1, &[SERRA_ANGEL])
        .build();
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    let crypt = s.find_on_battlefield(P0, &TORMODS_CRYPT).unwrap();
    let c = try_mode(&s, &TEST_OF_COURAGE, vec![obj(angel)], 0).unwrap();
    let i = ability_index(&c, crypt, "Exile target player's graveyard");
    let c = activate(
        &c,
        P0,
        crypt,
        i,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let c = resolve_all(&c);
    exiled(&c, &SERRA_ANGEL);
    assert_eq!(c.player(P0).life, 20, "no life gained");
}

/// Sylvia Tilly: with nothing in your graveyard there is nothing to exile, so
/// no counter and no payment.
#[test]
fn sylvia_tilly_does_nothing_with_an_empty_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[SYLVIA_TILLY_JOY_OF_DISCOVERY, BEAR_CUB, FOREST])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.stack.is_empty());
    assert_eq!(plus(&s, bear), 0);
    assert!(!s.object(forest).unwrap().tapped, "nothing was paid");
}

/// Support Mission (ruling): if it left the battlefield before its trigger
/// resolves, it gets no counter and its last known quest counters decide
/// between one and two +1/+1 counters.
#[test]
fn support_mission_uses_its_last_known_counters_when_it_has_left() {
    for (counters, pluses) in [(4, 1), (5, 2)] {
        let s = green(Scenario::new(), 2)
            .hand(P0, &[BEAR_CUB, NATURALIZE])
            .battlefield(P0, &[SUPPORT_MISSION, FOREST, FOREST])
            .counters(P0, &SUPPORT_MISSION, quest(), counters)
            .build();
        let mission = s.find_on_battlefield(P0, &SUPPORT_MISSION).unwrap();
        let forests: Vec<ObjectId> = s
            .permanents()
            .filter(|o| o.card.oracle_id.as_ref() == Some(&FOREST))
            .map(|o| o.id)
            .collect();
        let c = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
        assert_eq!(c.stack.len(), 1, "the Mission's trigger");
        let c = cast(
            &c,
            P0,
            &NATURALIZE,
            vec![obj(mission)],
            Payment::tap(&forests),
        );
        let c = resolve_all(&c);
        assert!(c.find_on_battlefield(P0, &SUPPORT_MISSION).is_none());
        let bear = c.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        assert_eq!(plus(&c, bear), pluses, "{counters} counters when it left");
    }
}

/// First Contact: "if this spell is the first spell you've cast this game":
/// whatever was cast after it, before it resolves.
#[test]
fn first_contact_is_the_first_spell_with_another_cast_in_response() {
    let after = |first: &OracleId, second: &OracleId| {
        let s = plenty(Scenario::new(), P0)
            .hand(P0, &[FIRST_CONTACT, SHOCK])
            .library(P0, &[SHOCK; 6])
            .build();
        let target = |c: &OracleId| match *c == SHOCK {
            true => vec![Target::Player(P1)],
            false => vec![],
        };
        let s = cast(&s, P0, first, target(first), Payment::from_pool());
        let s = cast(&s, P0, second, target(second), Payment::from_pool());
        let mut s = s;
        while !s.stack.is_empty() || s.pending.is_some() {
            s = match s.pending {
                Some(_) => choose(&s, P0, vec![]),
                None => resolve_top(&s),
            };
        }
        s.player(P0).life
    };
    assert_eq!(after(&FIRST_CONTACT, &SHOCK), 22);
    assert_eq!(after(&SHOCK, &FIRST_CONTACT), 20);
}
