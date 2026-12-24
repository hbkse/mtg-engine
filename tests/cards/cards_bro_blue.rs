//! The Brothers' War (BRO): blue cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// The Temporal Anchor: the upkeep scry puts two cards on the bottom, so
/// the two bottom cards are exiled with it; they may be played during your
/// turn (normal timing and costs), not during an opponent's.
#[test]
fn the_temporal_anchor_exiles_what_was_scried_to_the_bottom() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[THE_TEMPORAL_ANCHOR])
        .library(P0, &[FOREST, ORNITHOPTER, SWAMP, ISLAND, MOUNTAIN])
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty() && s.turn.step == Step::Upkeep);
    let s = resolve_top(&s);
    let forest = s.player(P0).library[0];
    let thopter = s.player(P0).library[1];
    let s = choose(&s, P0, vec![forest, thopter]);
    assert_eq!(s.stack.len(), 1, "the bottom trigger");
    let s = resolve_top(&s);
    assert_eq!(s.exile.len(), 2, "that many: two");
    assert_eq!(s.player(P0).library.len(), 3);
    let forest = exiled(&s, &FOREST);
    let thopter = exiled(&s, &ORNITHOPTER);
    // Into the main phase (Swamp drawn): play the exiled land and cast the
    // exiled creature.
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && s.stack.is_empty()
    });
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    let s = resolve_top(&cast_from(&s, P0, thopter, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &ORNITHOPTER).is_some());
}

/// The Temporal Anchor: keeping every card on top exiles nothing, and an
/// exiled card can't be played during an opponent's turn.
#[test]
fn the_temporal_anchor_only_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_TEMPORAL_ANCHOR])
        .hand(P0, &[OPT])
        .library(P0, &[FOREST, SWAMP, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &OPT, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![]);
    assert!(s.stack.is_empty());
    assert!(s.exile.is_empty());
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[THE_TEMPORAL_ANCHOR])
        .hand(P0, &[OPT])
        .library(P0, &[LIGHTNING_BOLT, SWAMP, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(&s, P0, &OPT, vec![], Payment::from_pool()));
    let bolt = s.player(P0).library[0];
    let s = resolve_top(&choose(&s, P0, vec![bolt]));
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    assert!(cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).is_err());
}

/// Hurkyl: an instant and an artifact cast this turn: at the end step, one
/// instant and one artifact card from the top five go to hand (the
/// artifact creature fills the artifact type), the rest to the bottom.
#[test]
fn hurkyl_master_wizard_one_card_per_type_cast() {
    let s = Scenario::new()
        .battlefield(P0, &[HURKYL_MASTER_WIZARD])
        .hand(P0, &[LIGHTNING_BOLT, SOL_RING])
        .library(P0, &[SHOCK, OPT, ORNITHOPTER, DIVINATION, FOREST, SWAMP])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()));
    let s = advance_until(&s, |s| !s.stack.is_empty() && s.turn.step == Step::End);
    let s = resolve_top(&s);
    let top = |card: &OracleId| find_in_library(&s, P0, card).unwrap();
    let try_choose = |ids: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: ids,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(try_choose(vec![top(&SHOCK), top(&OPT)]).is_err());
    assert!(try_choose(vec![top(&DIVINATION)]).is_err());
    let s = try_choose(vec![top(&OPT), top(&ORNITHOPTER)]).unwrap();
    assert!(s.find_in_hand(P0, &OPT).is_some());
    assert!(s.find_in_hand(P0, &ORNITHOPTER).is_some());
    assert_eq!(
        s.player(P0).library[0],
        top(&SWAMP),
        "the sixth card on top"
    );
    assert_eq!(s.player(P0).library.len(), 4);
}

/// Hurkyl: with only a creature spell cast this turn, nothing triggers.
#[test]
fn hurkyl_master_wizard_needs_a_noncreature_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[HURKYL_MASTER_WIZARD])
        .hand(P0, &[ORNITHOPTER])
        .library(P0, &[SHOCK, OPT])
        .build();
    let s = resolve_top(&cast(&s, P0, &ORNITHOPTER, vec![], Payment::from_pool()));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).library.len(), 2);
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// The tokens with this name `player` controls.
fn tokens_named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.name == name && o.card.is_token && o.controller == player)
        .map(|o| o.id)
        .collect()
}

fn powerstones(s: &GameState, player: PlayerId) -> Vec<ObjectId> {
    tokens_named(s, player, "Powerstone Token")
}

// ----- Air Marshal --------------------------------------------------------------

/// "{3}: Target Soldier gains flying until end of turn": any Soldier, not
/// only itself; a non-Soldier is refused.
#[test]
fn air_marshal_gives_a_soldier_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[AIR_MARSHAL, RETRIEVAL_AGENT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let marshal = s.find_on_battlefield(P0, &AIR_MARSHAL).unwrap();
    let agent = s.find_on_battlefield(P0, &RETRIEVAL_AGENT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, marshal, "gains flying");
    assert!(
        activate(&s, P0, marshal, i, vec![obj(bears)], Payment::from_pool()).is_err(),
        "Grizzly Bears isn't a Soldier"
    );
    let s =
        resolve_top(&activate(&s, P0, marshal, i, vec![obj(agent)], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(agent, Keyword::Flying));
    assert!(!s.has_keyword(marshal, Keyword::Flying));
    let s = resolve_top(
        &activate(&s, P0, marshal, i, vec![obj(marshal)], Payment::from_pool()).unwrap(),
    );
    assert!(s.has_keyword(marshal, Keyword::Flying));
}

// ----- Retrieval Agent ----------------------------------------------------------

/// "{2}: This creature gets +1/-1 until end of turn."
#[test]
fn retrieval_agent_pumps_for_two() {
    let s = Scenario::new()
        .battlefield(P0, &[RETRIEVAL_AGENT])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let agent = s.find_on_battlefield(P0, &RETRIEVAL_AGENT).unwrap();
    let i = ability_index(&s, agent, "+1/-1");
    let s = resolve_top(&activate(&s, P0, agent, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(agent), s.toughness(agent)), (Some(3), Some(4)));
    let s = resolve_top(&activate(&s, P0, agent, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(agent), s.toughness(agent)), (Some(4), Some(3)));
}

// ----- Third Path Savant --------------------------------------------------------

/// "{7}: Draw two cards."
#[test]
fn third_path_savant_draws_two_for_seven() {
    let s = Scenario::new()
        .battlefield(P0, &[THIRD_PATH_SAVANT])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let savant = s.find_on_battlefield(P0, &THIRD_PATH_SAVANT).unwrap();
    let i = ability_index(&s, savant, "Draw two");
    let s = resolve_top(&activate(&s, P0, savant, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
}

// ----- Lat-Nam Adept and Thopter Mechanic -----------------------------------------

/// "Whenever you draw your second card each turn": two cards drawn at once
/// grow it once; one card doesn't; an opponent's draws don't.
#[test]
fn lat_nam_adept_grows_on_the_second_draw_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[LAT_NAM_ADEPT, THIRD_PATH_SAVANT])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let adept = s.find_on_battlefield(P0, &LAT_NAM_ADEPT).unwrap();
    let savant = s.find_on_battlefield(P0, &THIRD_PATH_SAVANT).unwrap();
    let i = ability_index(&s, savant, "Draw two");
    let s = settle(&activate(&s, P0, savant, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(plus_counters(&s, adept), 1);
}

#[test]
fn lat_nam_adept_ignores_a_single_draw_and_the_opponents_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[LAT_NAM_ADEPT, GEOLOGY_ENTHUSIAST])
        .battlefield(P1, &[THIRD_PATH_SAVANT])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let adept = s.find_on_battlefield(P0, &LAT_NAM_ADEPT).unwrap();
    let geology = s.find_on_battlefield(P0, &GEOLOGY_ENTHUSIAST).unwrap();
    let i = ability_index(&s, geology, "Draw a card");
    let s = settle(&activate(&s, P0, geology, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(plus_counters(&s, adept), 0);
}

#[test]
fn thopter_mechanic_grows_on_the_second_draw_and_leaves_a_thopter() {
    let s = Scenario::new()
        .battlefield(P0, &[THOPTER_MECHANIC, THIRD_PATH_SAVANT])
        .hand(P1, &[LIGHTNING_BOLT])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Colorless, 7)
        .mana(P1, ManaType::Red, 1)
        .build();
    let mechanic = s.find_on_battlefield(P0, &THOPTER_MECHANIC).unwrap();
    let savant = s.find_on_battlefield(P0, &THIRD_PATH_SAVANT).unwrap();
    let i = ability_index(&s, savant, "Draw two");
    let s = settle(&activate(&s, P0, savant, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus_counters(&s, mechanic), 1);
    // With the counter it's 3/2: Lightning Bolt kills it and it leaves a
    // 1/1 flying Thopter.
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(mechanic)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &THOPTER_MECHANIC).is_none());
    let thopters = tokens_named(&s, P0, "Thopter Token");
    assert_eq!(thopters.len(), 1);
    assert!(s.has_keyword(thopters[0], Keyword::Flying));
}

// ----- Wing Commando --------------------------------------------------------------

/// Flying and prowess.
#[test]
fn wing_commando_has_flying_and_prowess() {
    let s = Scenario::new()
        .battlefield(P0, &[WING_COMMANDO])
        .hand(P0, &[CURATE])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let commando = s.find_on_battlefield(P0, &WING_COMMANDO).unwrap();
    assert!(s.has_keyword(commando, Keyword::Flying));
    let s = cast(&s, P0, &CURATE, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(
        (s.power(commando), s.toughness(commando)),
        (Some(3), Some(3))
    );
}

// ----- Koilos Roc -----------------------------------------------------------------

/// Flash, flying; "When this creature enters, create a tapped Powerstone
/// token."
#[test]
fn koilos_roc_makes_a_tapped_powerstone() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[KOILOS_ROC])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast(&s, P0, &KOILOS_ROC, vec![], Payment::from_pool()));
    let roc = s.find_on_battlefield(P0, &KOILOS_ROC).unwrap();
    assert!(s.has_keyword(roc, Keyword::Flying));
    let stones = powerstones(&s, P0);
    assert_eq!(stones.len(), 1);
    assert!(s.object(stones[0]).unwrap().tapped);
}

// ----- Geology Enthusiast -----------------------------------------------------------

/// "At the beginning of your end step, create a tapped Powerstone token."
#[test]
fn geology_enthusiast_makes_a_powerstone_each_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[GEOLOGY_ENTHUSIAST])
        .unknown_library(P0, 5)
        .build();
    let s = through_end_step(&s);
    let stones = powerstones(&s, P0);
    assert_eq!(stones.len(), 1);
    assert!(s.object(stones[0]).unwrap().tapped);
}

#[test]
fn geology_enthusiast_makes_no_powerstone_on_the_opponents_end_step() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GEOLOGY_ENTHUSIAST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = through_end_step(&s);
    assert!(powerstones(&s, P0).is_empty());
}

/// "{6}: Draw a card and put a +1/+1 counter on this creature."
#[test]
fn geology_enthusiast_draws_and_grows_for_six() {
    let s = Scenario::new()
        .battlefield(P0, &[GEOLOGY_ENTHUSIAST])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let geology = s.find_on_battlefield(P0, &GEOLOGY_ENTHUSIAST).unwrap();
    let i = ability_index(&s, geology, "Draw a card");
    let s = resolve_top(&activate(&s, P0, geology, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(plus_counters(&s, geology), 1);
}

// ----- Zephyr Sentinel --------------------------------------------------------------

fn zephyr_cast(bounce: Option<&OracleId>) -> (GameState, Option<ObjectId>) {
    let s = Scenario::new()
        .hand(P0, &[ZEPHYR_SENTINEL])
        .battlefield(P0, &[AIR_MARSHAL, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let target = bounce.map(|c| s.find_on_battlefield(P0, c).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &ZEPHYR_SENTINEL,
        vec![],
        Payment::from_pool(),
    ));
    let s = match target {
        Some(t) => choose_targets(&s, P0, vec![obj(t)]),
        None => choose_targets(&s, P0, vec![]),
    };
    (settle(&s), target)
}

/// "return up to one other target creature you control to its owner's
/// hand. If it was a Soldier, put a +1/+1 counter on this creature."
#[test]
fn zephyr_sentinel_bouncing_a_soldier_grows() {
    let (s, _) = zephyr_cast(Some(&AIR_MARSHAL));
    let sentinel = s.find_on_battlefield(P0, &ZEPHYR_SENTINEL).unwrap();
    assert!(s.find_in_hand(P0, &AIR_MARSHAL).is_some());
    assert_eq!(plus_counters(&s, sentinel), 1);
}

#[test]
fn zephyr_sentinel_bouncing_a_non_soldier_does_not_grow() {
    let (s, _) = zephyr_cast(Some(&GRIZZLY_BEARS));
    let sentinel = s.find_on_battlefield(P0, &ZEPHYR_SENTINEL).unwrap();
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(plus_counters(&s, sentinel), 0);
}

#[test]
fn zephyr_sentinel_may_bounce_nothing() {
    let (s, _) = zephyr_cast(None);
    let sentinel = s.find_on_battlefield(P0, &ZEPHYR_SENTINEL).unwrap();
    assert_eq!(plus_counters(&s, sentinel), 0);
    assert!(s.find_on_battlefield(P0, &AIR_MARSHAL).is_some());
}

/// "Other" and "you control": itself and an opponent's creature are refused.
#[test]
fn zephyr_sentinel_cannot_target_itself_or_an_opponents_creature() {
    let s = Scenario::new()
        .hand(P0, &[ZEPHYR_SENTINEL])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ZEPHYR_SENTINEL,
        vec![],
        Payment::from_pool(),
    ));
    let sentinel = s.find_on_battlefield(P0, &ZEPHYR_SENTINEL).unwrap();
    for bad in [giant, sentinel] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![obj(bad)],
                },
                &ApplyFlags::NONE,
            )
            .is_err()
        );
    }
}

// ----- Skystrike Officer ------------------------------------------------------------

/// Flying; attacking makes a 1/1 colorless Soldier artifact creature token;
/// "Tap three untapped Soldiers you control: Draw a card."
#[test]
fn skystrike_officer_makes_a_soldier_when_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SKYSTRIKE_OFFICER])
        .unknown_library(P0, 3)
        .build();
    let officer = s.find_on_battlefield(P0, &SKYSTRIKE_OFFICER).unwrap();
    assert!(s.has_keyword(officer, Keyword::Flying));
    let s = settle(&attack(&s, P0, &[officer], P1));
    let soldiers = tokens_named(&s, P0, "Soldier Token");
    assert_eq!(soldiers.len(), 1);
    assert_eq!(
        (s.power(soldiers[0]), s.toughness(soldiers[0])),
        (Some(1), Some(1))
    );
}

#[test]
fn skystrike_officer_taps_three_soldiers_to_draw() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                SKYSTRIKE_OFFICER,
                AIR_MARSHAL,
                RETRIEVAL_AGENT,
                GRIZZLY_BEARS,
            ],
        )
        .unknown_library(P0, 3)
        .build();
    let officer = s.find_on_battlefield(P0, &SKYSTRIKE_OFFICER).unwrap();
    let marshal = s.find_on_battlefield(P0, &AIR_MARSHAL).unwrap();
    let agent = s.find_on_battlefield(P0, &RETRIEVAL_AGENT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, officer, "Draw a card");
    let pay_with = |ids: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::Tap(ids)],
        ..Payment::default()
    };
    assert!(
        activate(
            &s,
            P0,
            officer,
            i,
            vec![],
            pay_with(vec![officer, marshal, bears])
        )
        .is_err(),
        "Grizzly Bears isn't a Soldier"
    );
    assert!(
        activate(&s, P0, officer, i, vec![], pay_with(vec![officer, marshal])).is_err(),
        "only two"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            officer,
            i,
            vec![],
            pay_with(vec![officer, marshal, agent]),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.object(officer).unwrap().tapped);
    assert!(s.object(marshal).unwrap().tapped);
    assert!(s.object(agent).unwrap().tapped);
}

// ----- Curate -----------------------------------------------------------------------

/// "Surveil 2. Draw a card."
#[test]
fn curate_surveils_then_draws() {
    let s = Scenario::new()
        .hand(P0, &[CURATE])
        .library(P0, &[FOREST, ISLAND, MOUNTAIN])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let forest = s.player(P0).library[0];
    let s = resolve_top(&cast(&s, P0, &CURATE, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(
        s.find_in_hand(P0, &ISLAND).is_some(),
        "the next card is drawn"
    );
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Defabricate ------------------------------------------------------------------

fn defabricate_position() -> GameState {
    Scenario::new()
        .hand(P0, &[SOL_RING, GRIZZLY_BEARS])
        .hand(P1, &[DEFABRICATE])
        .battlefield(P0, &[AIR_MARSHAL])
        .mana(P0, ManaType::Colorless, 5)
        .mana(P0, ManaType::Green, 1)
        .mana(P1, ManaType::Blue, 2)
        .build()
}

/// Mode 1: counter an artifact spell; it's exiled instead of going to the
/// graveyard.
#[test]
fn defabricate_counters_an_artifact_spell_and_exiles_it() {
    let s = defabricate_position();
    let s = cast(&s, P0, &SOL_RING, vec![], Payment::from_pool());
    let ring = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast_mode(
        &s,
        P1,
        &DEFABRICATE,
        vec![obj(ring)],
        Payment::from_pool(),
        Some(0),
    );
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_none());
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_none());
    assert!(
        s.exile
            .iter()
            .any(|&o| s.object(o).unwrap().card.name == "Sol Ring")
    );
}

/// A creature spell that's neither artifact nor enchantment is refused.
#[test]
fn defabricate_cannot_counter_a_plain_creature_spell() {
    let s = defabricate_position();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let card = s.find_in_hand(P1, &DEFABRICATE).unwrap();
    assert!(cast_from(&s, P1, card, vec![obj(bears)], Payment::from_pool()).is_err());
}

/// Mode 2: counter an activated ability.
#[test]
fn defabricate_counters_an_activated_ability() {
    let s = defabricate_position();
    let marshal = s.find_on_battlefield(P0, &AIR_MARSHAL).unwrap();
    let i = ability_index(&s, marshal, "gains flying");
    let s = activate(&s, P0, marshal, i, vec![obj(marshal)], Payment::from_pool()).unwrap();
    let ability = s.stack[0].ability_id.unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = cast_mode(
        &s,
        P1,
        &DEFABRICATE,
        vec![obj(ability)],
        Payment::from_pool(),
        Some(1),
    );
    let s = settle(&s);
    assert!(s.stack.is_empty());
    assert!(!s.has_keyword(marshal, Keyword::Flying));
}

// ----- Desynchronize ----------------------------------------------------------------

/// The permanent's owner puts it on the top or bottom of their library of
/// their choice, then you scry 2. Lands are refused.
#[test]
fn desynchronize_owner_chooses_top_or_bottom_and_you_scry() {
    let build = || {
        Scenario::new()
            .hand(P0, &[DESYNCHRONIZE])
            .battlefield(P1, &[HILL_GIANT, FOREST])
            .library(P0, &[ISLAND, MOUNTAIN, SWAMP])
            .library(P1, &[FOREST, FOREST])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 4)
            .build()
    };
    let s = build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DESYNCHRONIZE,
            vec![obj(forest)],
            Payment::from_pool()
        )
        .is_err(),
        "a land"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &DESYNCHRONIZE,
        vec![obj(giant)],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let top = option(&s, P1, 0);
    assert!(top.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let first = top.player(P1).library[0];
    assert_eq!(top.object(first).unwrap().card.name, "Hill Giant");
    let bottom = option(&s, P1, 1);
    let last = *bottom.player(P1).library.last().unwrap();
    assert_eq!(bottom.object(last).unwrap().card.name, "Hill Giant");
    // Then its controller scries 2.
    assert!(matches!(
        bottom.pending,
        Some(Decision::EffectChoice { .. })
    ));
    let done = keep_all(&bottom);
    assert!(done.pending.is_none());
}

// ----- Flow of Knowledge ------------------------------------------------------------

/// "Draw a card for each Island you control, then discard two cards."
#[test]
fn flow_of_knowledge_draws_per_island_then_discards_two() {
    let s = Scenario::new()
        .hand(P0, &[FLOW_OF_KNOWLEDGE])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[ISLAND])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FLOW_OF_KNOWLEDGE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.player(P0).hand.len(),
        3,
        "three Islands, the opponent's doesn't count"
    );
    let two = s.player(P0).hand[..2].to_vec();
    let s = choose(&s, P0, two);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(
        s.player(P0).graveyard.len(),
        3,
        "two discarded plus the spell"
    );
}

// ----- Forging the Anchor -----------------------------------------------------------

#[test]
fn forging_the_anchor_takes_artifacts_and_bottoms_the_rest() {
    let s = Scenario::new()
        .hand(P0, &[FORGING_THE_ANCHOR])
        .library(
            P0,
            &[
                SOL_RING,
                GRIZZLY_BEARS,
                ORNITHOPTER,
                FOREST,
                ISLAND,
                MOUNTAIN,
            ],
        )
        .mana(P0, ManaType::Blue, 3)
        .build();
    let ring = s.player(P0).library[0];
    let ornithopter = s.player(P0).library[2];
    let bears = s.player(P0).library[1];
    let s = resolve_top(&cast(
        &s,
        P0,
        &FORGING_THE_ANCHOR,
        vec![],
        Payment::from_pool(),
    ));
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
        "only artifact cards"
    );
    let s = choose(&s, P0, vec![ring, ornithopter]);
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
    assert!(s.find_in_hand(P0, &ORNITHOPTER).is_some());
    assert_eq!(s.player(P0).library.len(), 4);
    let top = s.player(P0).library[0];
    assert_eq!(
        s.object(top).unwrap().card.name,
        "Mountain",
        "below the five looked at"
    );
}

#[test]
fn forging_the_anchor_may_take_nothing() {
    let s = Scenario::new()
        .hand(P0, &[FORGING_THE_ANCHOR])
        .library(P0, &[SOL_RING, FOREST, ISLAND, MOUNTAIN, SWAMP, FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FORGING_THE_ANCHOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![]);
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).library.len(), 6);
    let top = s.player(P0).library[0];
    assert_eq!(
        s.object(top).unwrap().card.name,
        "Forest",
        "the sixth card is now on top"
    );
}

// ----- Hurkyl's Final Meditation ----------------------------------------------------

/// Bounces every nonland permanent and ends the turn.
#[test]
fn hurkyls_final_meditation_bounces_nonlands_and_ends_the_turn() {
    let s = Scenario::new()
        .hand(P0, &[HURKYLS_FINAL_MEDITATION])
        .battlefield(P0, &[GRIZZLY_BEARS, ISLAND])
        .battlefield(P1, &[HILL_GIANT, SOL_RING])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &HURKYLS_FINAL_MEDITATION,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_hand(P1, &SOL_RING).is_some());
    assert!(s.find_on_battlefield(P0, &ISLAND).is_some(), "lands stay");
    assert_ne!(s.turn.step, Step::PrecombatMain, "the turn ended");
}

/// "During turns other than yours, this spell costs {3} more to cast."
#[test]
fn hurkyls_final_meditation_costs_three_more_on_the_opponents_turn() {
    let build = |colorless: u32| {
        Scenario::new()
            .active_player(P1)
            .hand(P0, &[HURKYLS_FINAL_MEDITATION])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .mana(P0, ManaType::Blue, 3)
            .mana(P0, ManaType::Colorless, colorless)
            .build()
    };
    let s = act(&build(4), GameAction::pass(P1));
    assert!(
        try_cast(
            &s,
            P0,
            &HURKYLS_FINAL_MEDITATION,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = act(&build(7), GameAction::pass(P1));
    assert!(
        try_cast(
            &s,
            P0,
            &HURKYLS_FINAL_MEDITATION,
            vec![],
            Payment::from_pool()
        )
        .is_ok()
    );
}

// ----- Involuntary Cooldown ---------------------------------------------------------

#[test]
fn involuntary_cooldown_taps_and_stuns_up_to_two() {
    let s = Scenario::new()
        .hand(P0, &[INVOLUNTARY_COOLDOWN])
        .battlefield(P1, &[HILL_GIANT, SOL_RING, GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    for bad in [vec![obj(giant), obj(ring), obj(bears)], vec![obj(forest)]] {
        assert!(try_cast(&s, P0, &INVOLUNTARY_COOLDOWN, bad, Payment::from_pool()).is_err());
    }
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVOLUNTARY_COOLDOWN,
        vec![obj(giant), obj(ring)],
        Payment::from_pool(),
    ));
    let stun = CounterKind::Named("stun".to_string());
    for id in [giant, ring] {
        assert!(s.object(id).unwrap().tapped);
        assert_eq!(s.object(id).unwrap().counter(&stun), 2);
    }
    assert!(!s.object(bears).unwrap().tapped);
}

#[test]
fn involuntary_cooldown_may_target_just_one() {
    let s = Scenario::new()
        .hand(P0, &[INVOLUNTARY_COOLDOWN])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVOLUNTARY_COOLDOWN,
        vec![obj(giant)],
        Payment::from_pool(),
    ));
    assert!(s.object(giant).unwrap().tapped);
}

// ----- Keeper of the Cadence --------------------------------------------------------

#[test]
fn keeper_of_the_cadence_bottoms_artifacts_instants_and_sorceries() {
    let s = Scenario::new()
        .battlefield(P0, &[KEEPER_OF_THE_CADENCE])
        .graveyard(P0, &[SOL_RING, GRIZZLY_BEARS])
        .graveyard(P1, &[LIGHTNING_BOLT])
        .unknown_library(P0, 2)
        .unknown_library(P1, 2)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let keeper = s.find_on_battlefield(P0, &KEEPER_OF_THE_CADENCE).unwrap();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let bolt = s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    let i = ability_index(&s, keeper, "bottom of its owner's library");
    assert!(
        activate(&s, P0, keeper, i, vec![obj(bears)], Payment::from_pool()).is_err(),
        "a creature card"
    );
    let s =
        resolve_top(&activate(&s, P0, keeper, i, vec![obj(ring)], Payment::from_pool()).unwrap());
    let last = *s.player(P0).library.last().unwrap();
    assert_eq!(s.object(last).unwrap().card.name, "Sol Ring");
    // An opponent's graveyard works too, and the card goes to its owner's library.
    let s =
        resolve_top(&activate(&s, P0, keeper, i, vec![obj(bolt)], Payment::from_pool()).unwrap());
    let last = *s.player(P1).library.last().unwrap();
    assert_eq!(s.object(last).unwrap().card.name, "Lightning Bolt");
}

// ----- Machine Over Matter ----------------------------------------------------------

#[test]
fn machine_over_matter_costs_one_less_with_an_artifact_creature() {
    let build = |bf: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[MACHINE_OVER_MATTER])
            .battlefield(P0, bf)
            .battlefield(P1, &[HILL_GIANT])
            .mana(P0, ManaType::Blue, 1)
            .build()
    };
    let s = build(&[ORNITHOPTER]);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MACHINE_OVER_MATTER,
        vec![obj(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    // A noncreature artifact or a nonartifact creature doesn't reduce it.
    for bf in [&[SOL_RING][..], &[GRIZZLY_BEARS][..]] {
        let s = build(bf);
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        assert!(
            try_cast(
                &s,
                P0,
                &MACHINE_OVER_MATTER,
                vec![obj(giant)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
}

#[test]
fn machine_over_matter_cannot_target_a_land() {
    let s = Scenario::new()
        .hand(P0, &[MACHINE_OVER_MATTER])
        .battlefield(P1, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &MACHINE_OVER_MATTER,
            vec![obj(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Scatter Ray ------------------------------------------------------------------

fn scatter_ray_vs(card: OracleId) -> GameState {
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(&card))
        .hand(P1, &[SCATTER_RAY])
        .mana(P0, ManaType::Colorless, 8)
        .mana(P0, ManaType::Green, 1)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &card, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    cast(&s, P1, &SCATTER_RAY, vec![obj(spell)], Payment::from_pool())
}

/// "Counter target artifact or creature spell unless its controller pays {4}."
#[test]
fn scatter_ray_counters_an_artifact_spell_unless_paid() {
    let s = scatter_ray_vs(SOL_RING);
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_some());
}

#[test]
fn scatter_ray_lets_a_creature_spell_through_when_paid() {
    let s = scatter_ray_vs(GRIZZLY_BEARS);
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn scatter_ray_cannot_target_an_instant() {
    let s = Scenario::new()
        .hand(P0, &[CURATE])
        .hand(P1, &[SCATTER_RAY])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Blue, 2)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &CURATE, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    assert!(try_cast(&s, P1, &SCATTER_RAY, vec![obj(spell)], Payment::from_pool()).is_err());
}

// ----- Stern Lesson -----------------------------------------------------------------

#[test]
fn stern_lesson_loots_two_and_makes_a_tapped_powerstone() {
    let s = Scenario::new()
        .hand(P0, &[STERN_LESSON])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &STERN_LESSON, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 2);
    let one = s.player(P0).hand[0];
    let s = choose(&s, P0, vec![one]);
    assert_eq!(s.player(P0).hand.len(), 1);
    let stones = powerstones(&s, P0);
    assert_eq!(stones.len(), 1);
    assert!(s.object(stones[0]).unwrap().tapped);
}

// ----- Splitting the Powerstone -----------------------------------------------------

fn splitting(sacrifice: OracleId) -> Result<GameState, InvalidAction> {
    let s = Scenario::new()
        .hand(P0, &[SPLITTING_THE_POWERSTONE])
        .battlefield(P0, &[sacrifice.clone(), GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let victim = s.find_on_battlefield(P0, &sacrifice).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(victim)],
        ..Payment::from_pool()
    };
    try_cast(&s, P0, &SPLITTING_THE_POWERSTONE, vec![], payment).map(|s| settle(&s))
}

#[test]
fn splitting_the_powerstone_makes_two_tapped_stones() {
    let s = splitting(SOL_RING).unwrap();
    let stones = powerstones(&s, P0);
    assert_eq!(stones.len(), 2);
    assert!(stones.iter().all(|&id| s.object(id).unwrap().tapped));
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_none());
    assert!(s.player(P0).hand.is_empty(), "not legendary: no card");
}

#[test]
fn splitting_the_powerstone_draws_if_the_artifact_was_legendary() {
    let s = splitting(THE_BELLIGERENT).unwrap();
    assert_eq!(powerstones(&s, P0).len(), 2);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn splitting_the_powerstone_must_sacrifice_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[SPLITTING_THE_POWERSTONE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::from_pool()
    };
    assert!(try_cast(&s, P0, &SPLITTING_THE_POWERSTONE, vec![], payment).is_err());
}

// ----- Urza's Command ---------------------------------------------------------------

fn command(modes: Vec<usize>, targets: Vec<Target>) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[URZAS_COMMAND])
        .battlefield(P0, &[GRIZZLY_BEARS, SOL_RING])
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &URZAS_COMMAND).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .targets(targets)
            .payment(Payment::from_pool())
            .modes(modes)
            .build(),
    );
    settle(&s)
}

#[test]
fn urzas_command_shrinks_opposing_creatures_and_makes_a_powerstone() {
    let s = command(vec![0, 1], vec![]);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(giant), Some(1));
    assert_eq!(
        s.power(bears),
        Some(2),
        "creatures you control aren't affected"
    );
    let stones = powerstones(&s, P0);
    assert_eq!(stones.len(), 1);
    assert!(s.object(stones[0]).unwrap().tapped);
}

#[test]
fn urzas_command_makes_a_construct_and_scries_then_draws() {
    let s = command(vec![2, 3], vec![]);
    let s = keep_all(&s);
    let constructs = tokens_named(&s, P0, "Construct Token");
    assert_eq!(constructs.len(), 1);
    assert!(s.object(constructs[0]).unwrap().tapped);
    // Itself and the Sol Ring: two artifacts, a 0/0 that gets +1/+1 for each.
    assert_eq!(s.power(constructs[0]), Some(2));
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Urza's Rebuff ----------------------------------------------------------------

#[test]
fn urzas_rebuff_counters_a_spell() {
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[URZAS_REBUFF])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Green, 1)
        .mana(P1, ManaType::Blue, 3)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast_mode(
        &s,
        P1,
        &URZAS_REBUFF,
        vec![obj(spell)],
        Payment::from_pool(),
        Some(0),
    );
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn urzas_rebuff_taps_up_to_two_creatures() {
    let s = Scenario::new()
        .hand(P0, &[URZAS_REBUFF])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &URZAS_REBUFF,
            vec![obj(giant), obj(bears), obj(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast_mode(
        &s,
        P0,
        &URZAS_REBUFF,
        vec![obj(giant), obj(bears)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s.object(giant).unwrap().tapped);
    assert!(s.object(bears).unwrap().tapped);
    assert!(!s.object(angel).unwrap().tapped);
}

// ----- Fallaji Archaeologist ----------------------------------------------------------

fn fallaji_entered(library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[FALLAJI_ARCHAEOLOGIST])
        .library(P0, library)
        .mana(P0, ManaType::Blue, 2)
        .build();
    settle(&cast(
        &s,
        P0,
        &FALLAJI_ARCHAEOLOGIST,
        vec![],
        Payment::from_pool(),
    ))
}

/// Taking a milled noncreature, nonland card: no counter.
#[test]
fn fallaji_archaeologist_takes_a_noncreature_nonland_card() {
    let s = fallaji_entered(&[SOL_RING, GRIZZLY_BEARS, FOREST, ISLAND]);
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    for bad in [GRIZZLY_BEARS, FOREST] {
        let id = s.find_in_graveyard(P0, &bad).unwrap();
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![id]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "creatures and lands can't be taken"
        );
    }
    let s = choose(&s, P0, vec![ring]);
    let archaeologist = s.find_on_battlefield(P0, &FALLAJI_ARCHAEOLOGIST).unwrap();
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
    assert_eq!(plus_counters(&s, archaeologist), 0);
}

/// Declining it, or having none, grows it.
#[test]
fn fallaji_archaeologist_gets_a_counter_when_declining_or_with_none() {
    let s = fallaji_entered(&[SOL_RING, GRIZZLY_BEARS, FOREST, ISLAND]);
    let s = choose(&s, P0, vec![]);
    let archaeologist = s.find_on_battlefield(P0, &FALLAJI_ARCHAEOLOGIST).unwrap();
    assert_eq!(plus_counters(&s, archaeologist), 1);
    let s = fallaji_entered(&[GRIZZLY_BEARS, FOREST, HILL_GIANT, SOL_RING]);
    let archaeologist = s.find_on_battlefield(P0, &FALLAJI_ARCHAEOLOGIST).unwrap();
    assert_eq!(plus_counters(&s, archaeologist), 1);
    assert!(
        s.find_in_hand(P0, &SOL_RING).is_none(),
        "the fourth card isn't milled"
    );
}

// ----- Drafna, Founder of Lat-Nam ---------------------------------------------------------

#[test]
fn drafna_returns_an_artifact_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[DRAFNA_FOUNDER_OF_LAT_NAM, SOL_RING])
        .battlefield(P1, &[ORNITHOPTER])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let drafna = s
        .find_on_battlefield(P0, &DRAFNA_FOUNDER_OF_LAT_NAM)
        .unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let theirs = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let i = ability_index(&s, drafna, "Return target artifact");
    assert!(
        activate(&s, P0, drafna, i, vec![obj(theirs)], Payment::from_pool()).is_err(),
        "you control"
    );
    assert!(
        activate(&s, P0, drafna, i, vec![obj(drafna)], Payment::from_pool()).is_err(),
        "not an artifact"
    );
    let s =
        resolve_top(&activate(&s, P0, drafna, i, vec![obj(ring)], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
}

/// Drafna's copy says nothing about new targets (rule 707.10): a copy of
/// an artifact Aura spell enchants the same creature, with no choice.
#[test]
fn drafna_copy_keeps_the_originals_target() {
    let mut aura = CardDefinition::aura(
        OracleId::new("test-artifact-aura"),
        "Test Artifact Aura",
        "{0}",
        ObjectFilter::creature(),
    );
    aura.types.insert(0, CardType::Artifact);
    let s = Scenario::new()
        .card_in_hand(P0, aura)
        .battlefield(P0, &[DRAFNA_FOUNDER_OF_LAT_NAM, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let drafna = s
        .find_on_battlefield(P0, &DRAFNA_FOUNDER_OF_LAT_NAM)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand_named(P0, "Test Artifact Aura").unwrap();
    let s = cast_from(&s, P0, card, vec![obj(bears)], Payment::from_pool()).unwrap();
    let spell = spell_at(&s, 0);
    let i = ability_index(&s, drafna, "Copy target artifact spell");
    let s =
        resolve_top(&activate(&s, P0, drafna, i, vec![obj(spell)], Payment::from_pool()).unwrap());
    assert!(s.pending.is_none(), "no new targets are offered");
    assert_eq!(s.stack.len(), 2);
    assert_eq!(s.stack[1].targets, vec![obj(bears)]);
}

#[test]
fn drafna_copies_an_artifact_spell() {
    let s = Scenario::new()
        .hand(P0, &[SOL_RING, GRIZZLY_BEARS])
        .battlefield(P0, &[DRAFNA_FOUNDER_OF_LAT_NAM])
        .mana(P0, ManaType::Colorless, 4)
        .mana(P0, ManaType::Green, 1)
        .build();
    let drafna = s
        .find_on_battlefield(P0, &DRAFNA_FOUNDER_OF_LAT_NAM)
        .unwrap();
    let i = ability_index(&s, drafna, "Copy target artifact spell");
    // A creature spell isn't a legal target.
    let with_bears = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = spell_at(&with_bears, 0);
    assert!(
        activate(
            &with_bears,
            P0,
            drafna,
            i,
            vec![obj(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cast(&s, P0, &SOL_RING, vec![], Payment::from_pool());
    let ring = spell_at(&s, 0);
    let s = activate(&s, P0, drafna, i, vec![obj(ring)], Payment::from_pool()).unwrap();
    assert!(s.object(drafna).unwrap().tapped);
    let s = settle(&s);
    let rings: Vec<_> = s
        .permanents()
        .filter(|o| o.card.name == "Sol Ring" && o.controller == P0)
        .collect();
    assert_eq!(rings.len(), 2);
    assert_eq!(
        rings.iter().filter(|o| o.card.is_token).count(),
        1,
        "the copy is a token"
    );
}

// ----- Mightstone's Animation ---------------------------------------------------------------

#[test]
fn mightstones_animation_draws_and_makes_the_artifact_a_4_4_creature() {
    let s = Scenario::new()
        .hand(P0, &[MIGHTSTONES_ANIMATION])
        .battlefield(P0, &[SOL_RING, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &MIGHTSTONES_ANIMATION,
            vec![obj(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "enchant artifact"
    );
    let s = settle(&cast(
        &s,
        P0,
        &MIGHTSTONES_ANIMATION,
        vec![obj(ring)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 1);
    let types = s.characteristics(ring).unwrap().types.clone();
    assert!(types.contains(&CardType::Creature) && types.contains(&CardType::Artifact));
    assert_eq!((s.power(ring), s.toughness(ring)), (Some(4), Some(4)));
}

// ----- Take Flight ------------------------------------------------------------------------------

#[test]
fn take_flight_gives_plus_one_flying_and_a_draw_on_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &TAKE_FLIGHT, P0, &GRIZZLY_BEARS)
        .unknown_library(P0, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(2)));
    assert!(s.has_keyword(bears, Keyword::Flying));
    let s = settle(&attack(&s, P0, &[bears], P1));
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn take_flight_enchants_only_creatures() {
    let s = Scenario::new()
        .hand(P0, &[TAKE_FLIGHT])
        .battlefield(P0, &[SOL_RING])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    assert!(try_cast(&s, P0, &TAKE_FLIGHT, vec![obj(ring)], Payment::from_pool()).is_err());
}

// ----- Weakstone's Subjugation --------------------------------------------------------------------

fn subjugation_cast(pay_three: bool) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[WEAKSTONES_SUBJUGATION])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WEAKSTONES_SUBJUGATION,
        vec![obj(giant)],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_none() && !s.stack.is_empty() {
        resolve_top(&s)
    } else {
        s
    };
    if pay_three {
        pay(&s, P0, Some(Payment::from_pool()))
    } else {
        pay(&s, P0, None)
    }
}

#[test]
fn weakstones_subjugation_taps_when_you_pay_three() {
    let s = subjugation_cast(true);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(s.object(giant).unwrap().tapped);
}

#[test]
fn weakstones_subjugation_does_not_tap_when_you_decline() {
    let s = subjugation_cast(false);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(!s.object(giant).unwrap().tapped);
}

/// "Enchanted permanent doesn't untap during its controller's untap step."
#[test]
fn weakstones_subjugation_keeps_the_permanent_tapped() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .attached(P1, &WEAKSTONES_SUBJUGATION, P0, &HILL_GIANT)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert!(s.object(giant).unwrap().tapped);
    assert!(!s.object(bears).unwrap().tapped);
}

// ----- Teferi, Temporal Pilgrim -----------------------------------------------------------------------

fn loyalty(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::Loyalty)
}

/// "0: Draw a card." and the draw adds a loyalty counter.
#[test]
fn teferi_draws_for_zero_and_gains_loyalty_from_it() {
    let s = Scenario::new()
        .battlefield(P0, &[TEFERI_TEMPORAL_PILGRIM])
        .unknown_library(P0, 5)
        .build();
    let teferi = s.find_on_battlefield(P0, &TEFERI_TEMPORAL_PILGRIM).unwrap();
    let i = ability_index(&s, teferi, "0: Draw");
    let s = settle(&activate(&s, P0, teferi, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(loyalty(&s, teferi), 5);
}

#[test]
fn teferi_ignores_the_opponents_draws() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[TEFERI_TEMPORAL_PILGRIM])
        .battlefield(P1, &[GEOLOGY_ENTHUSIAST])
        .unknown_library(P1, 5)
        .mana(P1, ManaType::Colorless, 6)
        .build();
    let teferi = s.find_on_battlefield(P0, &TEFERI_TEMPORAL_PILGRIM).unwrap();
    let geology = s.find_on_battlefield(P1, &GEOLOGY_ENTHUSIAST).unwrap();
    let i = ability_index(&s, geology, "Draw a card");
    let s = settle(&activate(&s, P1, geology, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(loyalty(&s, teferi), 4);
}

/// "-2: Create a 2/2 blue Spirit creature token with vigilance and 'Whenever
/// you draw a card, put a +1/+1 counter on this token.'"
#[test]
fn teferi_makes_a_spirit_that_grows_when_you_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[TEFERI_TEMPORAL_PILGRIM, GEOLOGY_ENTHUSIAST])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let teferi = s.find_on_battlefield(P0, &TEFERI_TEMPORAL_PILGRIM).unwrap();
    let geology = s.find_on_battlefield(P0, &GEOLOGY_ENTHUSIAST).unwrap();
    let i = ability_index(&s, teferi, "−2: Create");
    let s = resolve_top(&activate(&s, P0, teferi, i, vec![], Payment::default()).unwrap());
    assert_eq!(loyalty(&s, teferi), 2);
    let spirits = tokens_named(&s, P0, "Spirit Token");
    assert_eq!(spirits.len(), 1);
    assert_eq!(
        (s.power(spirits[0]), s.toughness(spirits[0])),
        (Some(2), Some(2))
    );
    assert!(s.has_keyword(spirits[0], Keyword::Vigilance));
    let j = ability_index(&s, geology, "Draw a card");
    let s = settle(&activate(&s, P0, geology, j, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus_counters(&s, spirits[0]), 1);
    assert_eq!(
        loyalty(&s, teferi),
        3,
        "Teferi also gets a counter for the draw"
    );
}

/// "-12: Target opponent chooses a permanent they control and returns it to
/// its owner's hand. Then they shuffle each nonland permanent they control
/// into its owner's library."
#[test]
fn teferi_ultimate_bounces_their_choice_then_shuffles_the_nonlands() {
    let s = Scenario::new()
        .battlefield(P0, &[TEFERI_TEMPORAL_PILGRIM, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SOL_RING, FOREST])
        .counters(P0, &TEFERI_TEMPORAL_PILGRIM, CounterKind::Loyalty, 8)
        .unknown_library(P1, 3)
        .build();
    let teferi = s.find_on_battlefield(P0, &TEFERI_TEMPORAL_PILGRIM).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, teferi, "−12: Target");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            teferi,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = choose(&s, P1, vec![giant]);
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(find_in_library(&s, P1, &SOL_RING).is_some());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some(), "lands stay");
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "only theirs"
    );
}

// ----- Urza, Powerstone Prodigy -----------------------------------------------------------------------

/// "Whenever you discard one or more artifact cards, create a tapped
/// Powerstone token. This ability triggers only once each turn."
#[test]
fn urza_makes_a_powerstone_when_you_discard_an_artifact_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[URZA_POWERSTONE_PRODIGY])
        .hand(P0, &[SOL_RING, ORNITHOPTER, FLOW_OF_KNOWLEDGE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let urza = s.find_on_battlefield(P0, &URZA_POWERSTONE_PRODIGY).unwrap();
    assert!(s.has_keyword(urza, Keyword::Vigilance));
    let ring = s.find_in_hand(P0, &SOL_RING).unwrap();
    let i = ability_index(&s, urza, "Draw a card, then discard");
    let s = resolve_top(&activate(&s, P0, urza, i, vec![], Payment::from_pool()).unwrap());
    let s = choose(&s, P0, vec![ring]);
    let s = settle(&s);
    assert_eq!(powerstones(&s, P0).len(), 1);
    // A second artifact discard the same turn doesn't trigger again.
    let s = resolve_top(&cast(
        &s,
        P0,
        &FLOW_OF_KNOWLEDGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &ORNITHOPTER).is_some() || s.pending.is_some());
    assert_eq!(powerstones(&s, P0).len(), 1);
}

#[test]
fn urza_ignores_discarding_a_nonartifact_card() {
    let s = Scenario::new()
        .battlefield(P0, &[URZA_POWERSTONE_PRODIGY])
        .hand(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let urza = s.find_on_battlefield(P0, &URZA_POWERSTONE_PRODIGY).unwrap();
    let i = ability_index(&s, urza, "Draw a card, then discard");
    let s = resolve_top(&activate(&s, P0, urza, i, vec![], Payment::from_pool()).unwrap());
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&choose(&s, P0, vec![bears]));
    assert!(powerstones(&s, P0).is_empty());
}

/// One with the Multiverse: a spell on top of the library cast the usual
/// way is cast by the ordinary permission and doesn't spend the
/// once-each-turn free one (rules 601.3, 118.9); the free one then works
/// from the top of the library, once.
#[test]
fn one_with_the_multiverse_ordinary_and_free_permissions() {
    let bolt_p1 = || vec![Target::Player(P1)];
    let s = Scenario::new()
        .battlefield(P0, &[ONE_WITH_THE_MULTIVERSE])
        .library(
            P0,
            &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT, FOREST],
        )
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let top = |s: &GameState| s.player(P0).library[0];
    // Paid for: by the ordinary permission.
    let s = resolve_top(&cast_from(&s, P0, top(&s), bolt_p1(), Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, 17);
    // The free one is still there: from the top of the library.
    let s = resolve_top(&cast_from(&s, P0, top(&s), bolt_p1(), free()).unwrap());
    assert_eq!(s.player(P1).life, 14);
    // Once each turn: neither the top card nor the one in hand is free now.
    assert!(cast_from(&s, P0, top(&s), bolt_p1(), free()).is_err());
    assert!(try_cast(&s, P0, &LIGHTNING_BOLT, bolt_p1(), free()).is_err());
}

/// One with the Multiverse: the free spell may come from the hand; lands
/// are played from the top of the library; not during an opponent's turn.
#[test]
fn one_with_the_multiverse_free_from_hand_and_lands_from_top() {
    let s = Scenario::new()
        .battlefield(P0, &[ONE_WITH_THE_MULTIVERSE])
        .library(P0, &[FOREST, LIGHTNING_BOLT])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        free(),
    ));
    assert_eq!(s.player(P1).life, 17);
    let forest = s.player(P0).library[0];
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());

    // During the opponent's turn: no free spell.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ONE_WITH_THE_MULTIVERSE])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let s = act(&s, GameAction::PassPriority { player: P1 });
    assert!(try_cast(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)], free()).is_err());
}
