//! Behaviour tests for the white Zendikar Rising (ZNR) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Kabira Takedown: "Kabira Takedown deals damage equal to the number of
/// creatures you control to target creature or planeswalker."
#[test]
fn kabira_takedown_deals_damage_equal_to_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[KABIRA_TAKEDOWN_KABIRA_PLATEAU])
        .mana(P0, ManaType::White, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast(
        &s,
        P0,
        &KABIRA_TAKEDOWN_KABIRA_PLATEAU,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none(), "3 damage");
}

/// Kabira Plateau (rule 712.9): played by its land face, it enters tapped
/// with that face up; the front face, an instant, can't
/// be played as a land.
#[test]
fn kabira_plateau_is_played_by_its_land_face_and_enters_tapped() {
    let s = Scenario::new()
        .hand(P0, &[KABIRA_TAKEDOWN_KABIRA_PLATEAU])
        .build();
    let id = s.find_in_hand(P0, &KABIRA_TAKEDOWN_KABIRA_PLATEAU).unwrap();
    assert!(apply(&s, GameAction::play_land(P0, id).build(), &ApplyFlags::NONE).is_err());
    let s = act(&s, GameAction::play_land(P0, id).back_face(true).build());
    let land = s
        .find_on_battlefield(P0, &KABIRA_TAKEDOWN_KABIRA_PLATEAU)
        .unwrap();
    assert_eq!(face_name(&s, land), "Kabira Plateau");
    assert!(s.object(land).unwrap().tapped);
    assert_eq!(s.lands_played_this_turn(P0), 1);
}

// ---------------------------------------------------------------------------

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn cast_and_settle(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    settle(&cast(s, P0, card, targets, Payment::from_pool()))
}

fn count(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

fn play_land(s: &GameState, player: PlayerId, land: &OracleId) -> GameState {
    let id = s.find_in_hand(player, land).unwrap();
    settle(&act(s, GameAction::play_land(player, id).build()))
}

fn refused_target(s: &GameState, target: ObjectId) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(target)],
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

#[test]
fn angelheart_protector_gives_indestructible_to_your_creature() {
    let s = Scenario::new()
        .hand(P0, &[ANGELHEART_PROTECTOR])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANGELHEART_PROTECTOR,
        vec![],
        Payment::from_pool(),
    ));
    assert!(refused_target(&s, lions));
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
}

/// "Each player can't cast more than one spell each turn. Nonbasic lands
/// your opponents control enter tapped."
#[test]
fn archon_of_emeria_limits_spells_and_taps_opposing_nonbasic_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCHON_OF_EMERIA])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let build = |player: PlayerId, land: &OracleId| {
        let s = Scenario::new()
            .active_player(player)
            .battlefield(P0, &[ARCHON_OF_EMERIA])
            .hand(player, std::slice::from_ref(land))
            .build();
        let s = play_land(&s, player, land);
        let id = s.find_on_battlefield(player, land).unwrap();
        s.object(id).unwrap().tapped
    };
    assert!(build(P1, &TUNDRA), "the opponent's nonbasic land");
    assert!(!build(P1, &FOREST), "a basic land");
    assert!(!build(P0, &TUNDRA), "your own nonbasic land");
}

/// "Whenever you gain life for the first time each turn, create a 1/1 white
/// Cat creature token."
#[test]
fn attended_healer_makes_a_cat_on_the_first_life_gain_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[ATTENDED_HEALER, KOR_CELEBRANT])
        .hand(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = cast_and_settle(&s, &GRIZZLY_BEARS, vec![]);
    assert_eq!(count(&s, P0, "Cat Token"), 1);
    let s = cast_and_settle(&s, &SAVANNAH_LIONS, vec![]);
    assert_eq!(
        count(&s, P0, "Cat Token"),
        1,
        "only the first gain each turn"
    );
}

/// "{2}{W}: Another target Cleric gains lifelink until end of turn."
#[test]
fn attended_healer_gives_another_cleric_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[ATTENDED_HEALER, LUMINARCH_ASPIRANT, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .build();
    let healer = s.find_on_battlefield(P0, &ATTENDED_HEALER).unwrap();
    let aspirant = s.find_on_battlefield(P0, &LUMINARCH_ASPIRANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, healer, "Another target Cleric");
    for bad in [healer, bears] {
        assert!(
            activate(
                &s,
                P0,
                healer,
                index,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = settle(
        &activate(
            &s,
            P0,
            healer,
            index,
            vec![Target::Object(aspirant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(aspirant, Keyword::Lifelink));
}

#[test]
fn canyon_jerboa_pumps_the_team_on_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[CANYON_JERBOA, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[FOREST])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = play_land(&s, P0, &FOREST);
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.power(lions), Some(2));
}

#[test]
fn cliffhaven_sell_sword_is_a_three_one() {
    let s = Scenario::new()
        .battlefield(P0, &[CLIFFHAVEN_SELL_SWORD])
        .build();
    let id = s.find_on_battlefield(P0, &CLIFFHAVEN_SELL_SWORD).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(1)));
}

/// "Kicker {1}{W}. Creatures you control get +1/+1 until end of turn. If this
/// spell was kicked, those creatures get +2/+1 instead."
#[test]
fn dauntless_unity_pumps_more_when_kicked() {
    let build = || {
        Scenario::new()
            .hand(P0, &[DAUNTLESS_UNITY])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[SAVANNAH_LIONS])
            .mana(P0, ManaType::White, 4)
            .build()
    };
    let s = build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let plain = cast_and_settle(&s, &DAUNTLESS_UNITY, vec![]);
    assert_eq!(
        (plain.power(bears), plain.toughness(bears)),
        (Some(3), Some(3))
    );
    assert_eq!(plain.power(lions), Some(2));
    let kicked = settle(&cast(
        &s,
        P0,
        &DAUNTLESS_UNITY,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Kicker { times: 1 }],
            ..Payment::from_pool()
        },
    ));
    assert_eq!(
        (kicked.power(bears), kicked.toughness(bears)),
        (Some(4), Some(3))
    );
}

#[test]
fn expedition_healer_has_lifelink_with_another_cleric() {
    let alone = Scenario::new()
        .battlefield(P0, &[EXPEDITION_HEALER])
        .build();
    let healer = alone.find_on_battlefield(P0, &EXPEDITION_HEALER).unwrap();
    assert!(alone.has_keyword(healer, Keyword::Vigilance));
    assert!(!alone.has_keyword(healer, Keyword::Lifelink));
    let paired = Scenario::new()
        .battlefield(P0, &[EXPEDITION_HEALER, LUMINARCH_ASPIRANT])
        .build();
    let healer = paired.find_on_battlefield(P0, &EXPEDITION_HEALER).unwrap();
    assert!(paired.has_keyword(healer, Keyword::Lifelink));
}

#[test]
fn farsight_adept_draws_for_you_and_the_opponent() {
    let s = Scenario::new()
        .hand(P0, &[FARSIGHT_ADEPT])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &FARSIGHT_ADEPT, vec![], Payment::from_pool()));
    let s = settle(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).hand.len(), 1);
}

#[test]
fn fearless_fledgling_grows_and_flies_on_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[FEARLESS_FLEDGLING])
        .hand(P0, &[FOREST])
        .build();
    let fledgling = s.find_on_battlefield(P0, &FEARLESS_FLEDGLING).unwrap();
    let s = play_land(&s, P0, &FOREST);
    assert_eq!(counters(&s, fledgling), 1);
    assert!(s.has_keyword(fledgling, Keyword::Flying));
}

/// "Kicker {2}{W}. Flying. When this creature enters, if it was kicked, tap
/// up to two target creatures."
#[test]
fn kitesail_cleric_taps_two_creatures_only_when_kicked() {
    let build = || {
        Scenario::new()
            .hand(P0, &[KITESAIL_CLERIC])
            .battlefield(P1, &[SAVANNAH_LIONS, GRIZZLY_BEARS, HILL_GIANT])
            .mana(P0, ManaType::White, 4)
            .build()
    };
    let s = build();
    let s = cast_and_settle(&s, &KITESAIL_CLERIC, vec![]);
    assert!(s.pending.is_none(), "unkicked: no trigger");
    let s = build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KITESAIL_CLERIC,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Kicker { times: 1 }],
            ..Payment::from_pool()
        },
    ));
    let s = settle(&choose_targets(
        &s,
        P0,
        vec![Target::Object(lions), Target::Object(bears)],
    ));
    assert!(s.object(lions).unwrap().tapped);
    assert!(s.object(bears).unwrap().tapped);
    assert!(!s.object(giant).unwrap().tapped);
    let cleric = s.find_on_battlefield(P0, &KITESAIL_CLERIC).unwrap();
    assert!(s.has_keyword(cleric, Keyword::Flying));
}

/// "Double strike. Equipped Warriors you control have double strike."
#[test]
fn kor_blademaster_gives_equipped_warriors_double_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[KOR_BLADEMASTER, CLIFFHAVEN_SELL_SWORD, GRIZZLY_BEARS])
        .attached(P0, &MAUL_OF_THE_SKYCLAVES, P0, &CLIFFHAVEN_SELL_SWORD)
        .build();
    let blademaster = s.find_on_battlefield(P0, &KOR_BLADEMASTER).unwrap();
    let warrior = s.find_on_battlefield(P0, &CLIFFHAVEN_SELL_SWORD).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(blademaster, Keyword::DoubleStrike));
    assert!(s.has_keyword(warrior, Keyword::DoubleStrike));
    assert!(!s.has_keyword(bears, Keyword::DoubleStrike));
}

/// "Whenever this creature or another creature you control enters, you gain
/// 1 life."
#[test]
fn kor_celebrant_gains_life_for_each_creature_of_yours() {
    let s = Scenario::new()
        .hand(P0, &[KOR_CELEBRANT, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast_and_settle(&s, &KOR_CELEBRANT, vec![]);
    assert_eq!(s.player(P0).life, 21, "it sees itself");
    let s = cast_and_settle(&s, &GRIZZLY_BEARS, vec![]);
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn kor_celebrant_ignores_the_opponents_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[KOR_CELEBRANT])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = settle(&cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 20);
}

/// "You may reveal a card you own named Legion Angel from outside the game
/// and put it into your hand."
#[test]
fn legion_angel_fetches_another_from_the_sideboard() {
    let s = Scenario::new()
        .hand(P0, &[LEGION_ANGEL])
        .sideboard(P0, &[LEGION_ANGEL, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &LEGION_ANGEL, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = answer_outside(&s, true);
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &LEGION_ANGEL).is_some());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
}

fn answer_outside(s: &GameState, pick: bool) -> GameState {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::FromOutsideGame { candidates, .. },
            ..
        }) => option(s, P0, if pick { 0 } else { candidates.len() }),
        other => panic!("unexpected decision {other:?}"),
    }
}

#[test]
fn legion_angel_may_decline_to_fetch() {
    let s = Scenario::new()
        .hand(P0, &[LEGION_ANGEL])
        .sideboard(P0, &[LEGION_ANGEL])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &LEGION_ANGEL, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = settle(&answer_outside(&s, false));
    assert!(s.find_in_hand(P0, &LEGION_ANGEL).is_none());
}

#[test]
fn luminarch_aspirant_adds_a_counter_each_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[LUMINARCH_ASPIRANT, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && s.pending.is_some()
    });
    assert!(refused_target(&s, lions));
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(counters(&s, bears), 1);
}

#[test]
fn makindi_ox_taps_an_opposing_creature_on_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[MAKINDI_OX, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[FOREST])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let id = s.find_in_hand(P0, &FOREST).unwrap();
    let s = act(&s, GameAction::play_land(P0, id).build());
    assert!(refused_target(&s, bears));
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(lions)]));
    assert!(s.object(lions).unwrap().tapped);
}

/// "When this Equipment enters, attach it to target creature you control.
/// Equipped creature gets +2/+2 and has flying and first strike."
#[test]
fn maul_of_the_skyclaves_attaches_itself_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[MAUL_OF_THE_SKYCLAVES])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MAUL_OF_THE_SKYCLAVES,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
}

/// "During turns other than yours, this creature gets +0/+2."
#[test]
fn mesa_lynx_is_tougher_on_the_opponents_turn() {
    let mine = Scenario::new().battlefield(P0, &[MESA_LYNX]).build();
    let lynx = mine.find_on_battlefield(P0, &MESA_LYNX).unwrap();
    assert_eq!(mine.toughness(lynx), Some(1));
    let theirs = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MESA_LYNX])
        .build();
    let lynx = theirs.find_on_battlefield(P0, &MESA_LYNX).unwrap();
    assert_eq!(
        (theirs.power(lynx), theirs.toughness(lynx)),
        (Some(2), Some(3))
    );
}

/// "Enchanted permanent can't attack or block, and its activated abilities
/// can't be activated."
#[test]
fn nahiris_binding_shuts_down_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[NAHIRIS_BINDING])
        .battlefield(P1, &[BOG_NAUGHTY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .permanent(P1, cards::token(&cards::token_ids::FOOD).unwrap())
        .mana(P0, ManaType::White, 3)
        .build();
    let naughty = s.find_on_battlefield(P1, &BOG_NAUGHTY).unwrap();
    let index = ability_index(&s, naughty, "Sacrifice a Food");
    let food = s
        .permanents()
        .find(|o| o.card.name == "Food Token")
        .map(|o| o.id)
        .unwrap();
    let s = cast_and_settle(&s, &NAHIRIS_BINDING, vec![Target::Object(naughty)]);
    let mut pay = Payment::from_pool();
    pay.additional.push(AdditionalCost::Sacrifice(food));
    assert!(
        activate(&s, P1, naughty, index, vec![Target::Object(naughty)], pay).is_err(),
        "its activated ability is shut off"
    );
}

#[test]
fn nahiris_binding_stops_attacking() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &NAHIRIS_BINDING, P1, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(
                P1,
                vec![AttackDeclaration {
                    attacker: bears,
                    target: AttackTarget::Player(P0)
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

#[test]
fn paired_tactician_grows_only_when_attacking_with_another_warrior() {
    let attack_with = |others: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[PAIRED_TACTICIAN])
            .battlefield(P0, others)
            .build();
        let tactician = s.find_on_battlefield(P0, &PAIRED_TACTICIAN).unwrap();
        let mut attackers = vec![tactician];
        for o in others {
            attackers.push(s.find_on_battlefield(P0, o).unwrap());
        }
        let s = settle(&attack(&s, P0, &attackers, P1));
        counters(&s, tactician)
    };
    assert_eq!(attack_with(&[]), 0);
    assert_eq!(attack_with(&[GRIZZLY_BEARS]), 0);
    assert_eq!(attack_with(&[CLIFFHAVEN_SELL_SWORD]), 1);
}

#[test]
fn pressure_point_taps_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[PRESSURE_POINT])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::White, 2)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = cast_and_settle(&s, &PRESSURE_POINT, vec![Target::Object(lions)]);
    assert!(s.object(lions).unwrap().tapped);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn prowling_felidar_grows_on_each_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[PROWLING_FELIDAR])
        .hand(P0, &[FOREST])
        .build();
    let felidar = s.find_on_battlefield(P0, &PROWLING_FELIDAR).unwrap();
    assert!(s.has_keyword(felidar, Keyword::Vigilance));
    let s = play_land(&s, P0, &FOREST);
    assert_eq!(counters(&s, felidar), 1);
}

/// "Target creature gets +2/+2 until end of turn. If it's a Warrior, you may
/// attach an Equipment you control to it."
#[test]
fn resolute_strike_attaches_an_equipment_to_a_warrior() {
    let s = Scenario::new()
        .hand(P0, &[RESOLUTE_STRIKE])
        .battlefield(
            P0,
            &[CLIFFHAVEN_SELL_SWORD, GRIZZLY_BEARS, MAUL_OF_THE_SKYCLAVES],
        )
        .mana(P0, ManaType::White, 1)
        .build();
    let warrior = s.find_on_battlefield(P0, &CLIFFHAVEN_SELL_SWORD).unwrap();
    let maul = s.find_on_battlefield(P0, &MAUL_OF_THE_SKYCLAVES).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RESOLUTE_STRIKE,
        vec![Target::Object(warrior)],
        Payment::from_pool(),
    ));
    let s = settle(&s);
    let s = if s.pending.is_some() {
        settle(&choose(&s, P0, vec![maul]))
    } else {
        s
    };
    assert_eq!(s.power(warrior), Some(7), "3 + 2 + 2");
    assert!(s.has_keyword(warrior, Keyword::Flying));
}

#[test]
fn resolute_strike_on_a_non_warrior_only_pumps() {
    let s = Scenario::new()
        .hand(P0, &[RESOLUTE_STRIKE])
        .battlefield(P0, &[GRIZZLY_BEARS, MAUL_OF_THE_SKYCLAVES])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_and_settle(&s, &RESOLUTE_STRIKE, vec![Target::Object(bears)]);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.power(bears), Some(4));
    assert!(!s.has_keyword(bears, Keyword::Flying));
}

#[test]
fn sea_gate_banneret_pumps_the_team_for_five() {
    let s = Scenario::new()
        .battlefield(P0, &[SEA_GATE_BANNERET, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 5)
        .build();
    let banneret = s.find_on_battlefield(P0, &SEA_GATE_BANNERET).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, banneret, "Creatures you control get");
    let s = settle(&activate(&s, P0, banneret, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.power(banneret), Some(2));
}

/// "Exile up to one target nonland, nontoken permanent you don't control with
/// mana value 4 or less. When this creature leaves the battlefield, the
/// exiled card's owner creates an X/X blue Illusion token, X the exiled
/// card's mana value."
#[test]
fn skyclave_apparition_exiles_and_leaves_an_illusion_behind() {
    let s = Scenario::new()
        .hand(P0, &[SKYCLAVE_APPARITION, LIGHTNING_BOLT])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL, FOREST])
        .permanent(P1, cards::token(&cards::token_ids::FOOD).unwrap())
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let food = s
        .permanents()
        .find(|o| o.card.name == "Food Token")
        .map(|o| o.id)
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SKYCLAVE_APPARITION,
        vec![],
        Payment::from_pool(),
    ));
    for bad in [angel, forest, food] {
        assert!(refused_target(&s, bad));
    }
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let apparition = s.find_on_battlefield(P0, &SKYCLAVE_APPARITION).unwrap();
    let s = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(apparition)]);
    let illusion = s
        .permanents()
        .find(|o| o.controller == P1 && o.card.name == "Illusion Token")
        .map(|o| o.id)
        .unwrap();
    assert_eq!(
        (s.power(illusion), s.toughness(illusion)),
        (Some(2), Some(2))
    );
}

#[test]
fn skyclave_apparition_may_exile_nothing() {
    let s = Scenario::new()
        .hand(P0, &[SKYCLAVE_APPARITION])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SKYCLAVE_APPARITION,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&choose_targets(&s, P0, vec![Target::Unchosen]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn smite_the_monstrous_destroys_only_power_four_or_more() {
    let s = Scenario::new()
        .hand(P0, &[SMITE_THE_MONSTROUS])
        .battlefield(P1, &[SAVANNAH_LIONS, SERRA_ANGEL])
        .mana(P0, ManaType::White, 4)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SMITE_THE_MONSTROUS,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cast_and_settle(&s, &SMITE_THE_MONSTROUS, vec![Target::Object(angel)]);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

#[test]
fn tazeem_raptor_may_return_a_land() {
    let build = || {
        Scenario::new()
            .hand(P0, &[TAZEEM_RAPTOR])
            .battlefield(P0, &[FOREST])
            .mana(P0, ManaType::White, 3)
            .build()
    };
    let s = build();
    let s = resolve_top(&cast(&s, P0, &TAZEEM_RAPTOR, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let s = build();
    let s = resolve_top(&cast(&s, P0, &TAZEEM_RAPTOR, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = settle(&option(&s, P0, 0));
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    let raptor = s.find_on_battlefield(P0, &TAZEEM_RAPTOR).unwrap();
    assert!(s.has_keyword(raptor, Keyword::Flying));
}

/// A vanilla creature of these types, for building a party (rule 700.8).
fn member(name: &str, subtypes: &[&str]) -> CardDefinition {
    CardDefinition::creature(OracleId::new(name), name, "{1}", subtypes, 1, 1)
}

/// Archpriest of Iona: "Archpriest of Iona's power is equal to the number
/// of creatures in your party." (rule 700.8; it's a Cleric itself)
#[test]
fn archpriest_of_iona_power_is_the_party_size() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCHPRIEST_OF_IONA])
        .build();
    let priest = s.find_on_battlefield(P0, &ARCHPRIEST_OF_IONA).unwrap();
    assert_eq!(s.power(priest), Some(1));
    let s = Scenario::new()
        .battlefield(P0, &[ARCHPRIEST_OF_IONA])
        .permanent(P0, member("Test Cleric", &["Cleric"]))
        .permanent(P0, member("Test Rogue", &["Rogue"]))
        .permanent(P1, member("Test Wizard", &["Wizard"]))
        .build();
    let priest = s.find_on_battlefield(P0, &ARCHPRIEST_OF_IONA).unwrap();
    assert_eq!(s.power(priest), Some(2), "one Cleric slot, a Rogue");
    assert_eq!(s.toughness(priest), Some(2));
}

/// Archpriest of Iona: "At the beginning of combat on your turn, if you
/// have a full party, target creature gets +1/+1 and gains flying until
/// end of turn." (rule 700.8c)
#[test]
fn archpriest_of_iona_pumps_with_a_full_party() {
    let build = |full: bool| {
        let mut b = Scenario::new()
            .battlefield(P0, &[ARCHPRIEST_OF_IONA])
            .permanent(P0, member("Test Rogue", &["Rogue"]))
            .permanent(P0, member("Test Warrior", &["Warrior"]));
        if full {
            b = b.permanent(P0, member("Test Wizard", &["Wizard"]));
        }
        b.build()
    };
    let s = advance_until(&build(true), |s| {
        s.turn.step == Step::BeginningOfCombat && (!s.stack.is_empty() || s.pending.is_some())
    });
    let rogue = s.find_on_battlefield_named(P0, "Test Rogue").unwrap();
    let s = if s.stack.is_empty() {
        choose_targets(&s, P0, vec![Target::Object(rogue)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(s.power(rogue), Some(2));
    assert!(s.has_keyword(rogue, Keyword::Flying));
    // Three of four: no trigger.
    let s = advance_until(&build(false), |s| s.turn.step == Step::DeclareAttackers);
    assert!(s.stack.is_empty());
}

/// Angel of Destiny: "Whenever a creature you control deals combat damage
/// to a player, you and that player each gain that much life." and "At the
/// beginning of your end step, if you have at least 15 life more than your
/// starting life total, each player this creature attacked this turn
/// loses the game."
fn angel_attacks(life: i32, angel_attacks: bool) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[ANGEL_OF_DESTINY, BEAR_CUB])
        .life(P0, life)
        .build();
    let angel = s.find_on_battlefield(P0, &ANGEL_OF_DESTINY).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let attackers = if angel_attacks {
        vec![angel, bear]
    } else {
        vec![bear]
    };
    let s = attack(&s, P0, &attackers, P1);
    through_end_step(&s)
}

#[test]
fn angel_of_destiny_gains_both_players_life_and_wins_at_fifteen_more() {
    // Double strike 2 + 2, the Bear Cub's 2: each damage gains both.
    let s = angel_attacks(29, true);
    assert_eq!(s.player(P0).life, 35);
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.player(P1).status, PlayerStatus::Lost);
}

#[test]
fn angel_of_destiny_needs_fifteen_more_and_to_have_attacked() {
    let s = angel_attacks(28, true);
    assert_eq!(s.player(P0).life, 34);
    assert_ne!(s.player(P1).status, PlayerStatus::Lost);
    // At 15 more, but the Angel didn't attack.
    let s = angel_attacks(33, false);
    assert_eq!(s.player(P0).life, 35);
    assert_ne!(s.player(P1).status, PlayerStatus::Lost);
}

// ---------------------------------------------------------------------------
// Modal double-faced cards, white fronts (rule 712.9)

/// Plays `card`'s land face from hand and checks it: the front face can't be
/// played as a land, the face enters (tapped unless a paid-life choice is
/// answered "pay"), and it taps for `mana`.
fn land_face(card: &OracleId, name: &str, mana: ManaType, pays_life: bool) {
    let s = Scenario::new().hand(P0, std::slice::from_ref(card)).build();
    let id = s.find_in_hand(P0, card).unwrap();
    assert!(apply(&s, GameAction::play_land(P0, id).build(), &ApplyFlags::NONE).is_err());
    let played = act(&s, GameAction::play_land(P0, id).back_face(true).build());
    let (s, tapped) = if pays_life {
        // "You may pay 3 life. If you don't, it enters tapped."
        let paid = option(&played, P0, 1);
        assert_eq!(paid.player(P0).life, 17);
        let declined = option(&played, P0, 0);
        assert_eq!(declined.player(P0).life, 20);
        let land = declined.find_on_battlefield(P0, card).unwrap();
        assert!(declined.object(land).unwrap().tapped);
        (paid, false)
    } else {
        (played, true)
    };
    let land = s.find_on_battlefield(P0, card).unwrap();
    assert_eq!(face_name(&s, land), name);
    assert_eq!(s.object(land).unwrap().tapped, tapped);
    assert_eq!(s.lands_played_this_turn(P0), 1);
    let mut s = s;
    s.object_mut(land).unwrap().tapped = false;
    // The mana ability is the face's last ability.
    let last = s.abilities_of(land).len() - 1;
    let s = activate(&s, P0, land, last, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(mana), 1, "{name}");
}

#[test]
fn white_modal_lands_enter_tapped_and_tap_for_white() {
    land_face(
        &MAKINDI_STAMPEDE_MAKINDI_MESAS,
        "Makindi Mesas",
        ManaType::White,
        false,
    );
    land_face(
        &ONDU_INVERSION_ONDU_SKYRUINS,
        "Ondu Skyruins",
        ManaType::White,
        false,
    );
    land_face(
        &SEJIRI_SHELTER_SEJIRI_GLACIER,
        "Sejiri Glacier",
        ManaType::White,
        false,
    );
    land_face(
        &SKYCLAVE_CLERIC_SKYCLAVE_BASILICA,
        "Skyclave Basilica",
        ManaType::White,
        false,
    );
}

#[test]
fn emeria_shattered_skyclave_pays_life_or_enters_tapped() {
    land_face(
        &EMERIAS_CALL_EMERIA_SHATTERED_SKYCLAVE,
        "Emeria, Shattered Skyclave",
        ManaType::White,
        true,
    );
}

#[test]
fn emerias_call_makes_angels_and_protects_the_other_creatures_until_your_next_turn() {
    let s = Scenario::new()
        .hand(P0, &[EMERIAS_CALL_EMERIA_SHATTERED_SKYCLAVE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::White, 7)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EMERIAS_CALL_EMERIA_SHATTERED_SKYCLAVE,
        vec![],
        Payment::from_pool(),
    ));
    let angels: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Angel Warrior Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(angels.len(), 2);
    for a in &angels {
        assert_eq!((s.power(*a), s.toughness(*a)), (Some(4), Some(4)));
        assert!(s.has_keyword(*a, Keyword::Flying));
        assert!(
            !s.has_keyword(*a, Keyword::Indestructible),
            "Angels excluded"
        );
    }
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    assert!(!s.has_keyword(giant, Keyword::Indestructible));
    // Through the opponent's turn, gone as your next turn begins.
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    let s = advance_until(&s, |s| s.turn.number == 3);
    assert!(!s.has_keyword(bears, Keyword::Indestructible));
}

#[test]
fn makindi_stampede_pumps_only_your_creatures() {
    let s = Scenario::new()
        .hand(P0, &[MAKINDI_STAMPEDE_MAKINDI_MESAS])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MAKINDI_STAMPEDE_MAKINDI_MESAS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(4));
    assert_eq!(s.power(cub), Some(4));
    assert_eq!(s.power(giant), Some(3));
}

#[test]
fn ondu_inversion_destroys_every_nonland_permanent() {
    let s = Scenario::new()
        .hand(P0, &[ONDU_INVERSION_ONDU_SKYRUINS])
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[HILL_GIANT, MOUNTAIN])
        .mana(P0, ManaType::White, 8)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ONDU_INVERSION_ONDU_SKYRUINS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(s.find_on_battlefield(P1, &MOUNTAIN).is_some());
}

#[test]
fn sejiri_shelter_gives_protection_from_the_chosen_color() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[SEJIRI_SHELTER_SEJIRI_GLACIER, SHOCK])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEJIRI_SHELTER_SEJIRI_GLACIER,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    let red = Color::ALL.iter().position(|c| *c == Color::Red).unwrap();
    let s = option(&s, P0, red);
    assert!(
        try_cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn sejiri_shelter_targets_only_your_creatures() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SEJIRI_SHELTER_SEJIRI_GLACIER])
        .mana(P0, ManaType::White, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SEJIRI_SHELTER_SEJIRI_GLACIER,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn skyclave_cleric_gains_two_life() {
    let s = Scenario::new()
        .hand(P0, &[SKYCLAVE_CLERIC_SKYCLAVE_BASILICA])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SKYCLAVE_CLERIC_SKYCLAVE_BASILICA,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
    let cleric = s
        .find_on_battlefield(P0, &SKYCLAVE_CLERIC_SKYCLAVE_BASILICA)
        .unwrap();
    assert_eq!((s.power(cleric), s.toughness(cleric)), (Some(1), Some(3)));
}

// ----- Party cards -----------------------------------------------------------------------------

/// Allied Assault: up to two target creatures each get +X/+X, X the party size.
#[test]
fn allied_assault_pumps_up_to_two_creatures_by_the_party() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
            .permanent(P0, member("Test Cleric", &["Cleric"]))
            .permanent(P0, member("Test Rogue", &["Rogue"]))
            .hand(P0, &[ALLIED_ASSAULT])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let s = build();
    let bears = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let three = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS, GRIZZLY_BEARS])
        .hand(P0, &[ALLIED_ASSAULT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let all = three.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &three,
            P0,
            &ALLIED_ASSAULT,
            all.iter().map(|b| Target::Object(*b)).collect(),
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &ALLIED_ASSAULT,
        bears.iter().map(|b| Target::Object(*b)).collect(),
        Payment::from_pool(),
    ));
    for b in bears {
        assert_eq!(s.power(b), Some(4));
    }
}

/// Emeria Captain: enters with a +1/+1 counter for each creature in your party.
#[test]
fn emeria_captain_counts_the_party_including_itself() {
    let s = Scenario::new()
        .permanent(P0, member("Test Cleric", &["Cleric"]))
        .hand(P0, &[EMERIA_CAPTAIN])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = settle(&cast(&s, P0, &EMERIA_CAPTAIN, vec![], Payment::from_pool()));
    let c = s.find_on_battlefield(P0, &EMERIA_CAPTAIN).unwrap();
    // The Captain is a Warrior and the other a Cleric: two counters.
    assert_eq!(s.power(c), Some(3));
    assert!(s.has_keyword(c, Keyword::Flying));
    assert!(s.has_keyword(c, Keyword::Vigilance));
}

/// Journey to Oblivion: costs {1} less per party member; exiles an opposing nonland permanent
/// until it leaves.
#[test]
fn journey_to_oblivion_exiles_until_it_leaves() {
    let s = Scenario::new()
        .permanent(P0, member("Test Cleric", &["Cleric"]))
        .permanent(P0, member("Test Rogue", &["Rogue"]))
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[JOURNEY_TO_OBLIVION])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(&s, P0, &JOURNEY_TO_OBLIVION, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    for bad in [forest, mine] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = choose_targets(&s, P0, vec![Target::Object(theirs)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    // Destroy the enchantment: the Bears return.
    let journey = s.find_on_battlefield(P0, &JOURNEY_TO_OBLIVION).unwrap();
    let doom = CardDefinition::instant(OracleId::new("test-doom"), "Test Doom", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new().card_in_hand(P0, doom).add_to(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-doom"),
        vec![Target::Object(journey)],
        Payment::default(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}
/// Kabira Outrider: the target gets +1/+1 for each creature in your party.
#[test]
fn kabira_outrider_pumps_by_the_party() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(P0, member("Test Cleric", &["Cleric"]))
        .hand(P0, &[KABIRA_OUTRIDER])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(&s, P0, &KABIRA_OUTRIDER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    // The Outrider (Warrior) and the Cleric: +2/+2.
    assert_eq!(s.power(bears), Some(4));
    assert_eq!(s.toughness(bears), Some(4));
}

/// Practiced Tactics: twice the party size in damage to an attacking or blocking creature.
#[test]
fn practiced_tactics_hits_only_combat_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(P0, member("Test Cleric", &["Cleric"]))
        .hand(P0, &[PRACTICED_TACTICS])
        .build();
    let attacker = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let idle = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[attacker], P1);
    let s = Scenario::new().mana(P0, ManaType::White, 1).add_to(&s);
    assert!(
        try_cast(
            &s,
            P0,
            &PRACTICED_TACTICS,
            vec![Target::Object(idle)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &PRACTICED_TACTICS,
        vec![Target::Object(attacker)],
        Payment::from_pool(),
    ));
    // One party member (the Cleric): twice that is 2, enough for a 2/2.
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Shepherd of Heroes: flying; gains 2 life for each creature in your party.
#[test]
fn shepherd_of_heroes_gains_two_per_party_member() {
    let s = Scenario::new()
        .permanent(P0, member("Test Wizard", &["Wizard"]))
        .hand(P0, &[SHEPHERD_OF_HEROES])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &SHEPHERD_OF_HEROES,
        vec![],
        Payment::from_pool(),
    ));
    let sh = s.find_on_battlefield(P0, &SHEPHERD_OF_HEROES).unwrap();
    assert!(s.has_keyword(sh, Keyword::Flying));
    // The Shepherd (Cleric) and the Wizard: 4 life.
    assert_eq!(s.player(P0).life, 24);
}

/// Squad Commander: a Kor Warrior token for each creature in your party.
#[test]
fn squad_commander_makes_a_token_per_party_member() {
    let s = Scenario::new()
        .permanent(P0, member("Test Rogue", &["Rogue"]))
        .hand(P0, &[SQUAD_COMMANDER])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &SQUAD_COMMANDER,
        vec![],
        Payment::from_pool(),
    ));
    let tokens = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Kor Warrior Token")
        .count();
    assert_eq!(tokens, 2, "the Commander (Warrior) and the Rogue");
}

/// Squad Commander: with a full party, creatures get +1/+0 and indestructible at the start of combat.
#[test]
fn squad_commander_pumps_the_team_with_a_full_party() {
    for (full, expected) in [(true, 3), (false, 2)] {
        let mut b = Scenario::new()
            .battlefield(P0, &[SQUAD_COMMANDER, GRIZZLY_BEARS])
            .permanent(P0, member("Test Cleric", &["Cleric"]))
            .permanent(P0, member("Test Rogue", &["Rogue"]));
        if full {
            b = b.permanent(P0, member("Test Wizard", &["Wizard"]));
        }
        let s = b.build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
        let s = settle(&s);
        assert_eq!(s.power(bears), Some(expected), "full party: {full}");
        assert_eq!(s.has_keyword(bears, Keyword::Indestructible), full);
    }
}

/// Attended Healer: "Another target Cleric" is any Cleric permanent, a
/// noncreature changeling artifact too.
#[test]
fn attended_healer_can_target_a_noncreature_cleric() {
    let s = Scenario::new()
        .battlefield(P0, &[ATTENDED_HEALER, FIRDOCH_CORE])
        .mana(P0, ManaType::White, 3)
        .build();
    let healer = s.find_on_battlefield(P0, &ATTENDED_HEALER).unwrap();
    let core = s.find_on_battlefield(P0, &FIRDOCH_CORE).unwrap();
    let i = ability_index(&s, healer, "lifelink");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            healer,
            i,
            vec![Target::Object(core)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(core, Keyword::Lifelink));
}
