//! The frontends drive `apply` over JSON: states, including ones parked on
//! decisions, must round-trip through serde unchanged, and games must be
//! deterministic.

use crate::cards;

use crate::common::*;

use crate::cards::ids::*;

use mtg_engine::*;

/// A creature whose attacked planeswalker or battle was removed from combat
/// (rule 506.4c), saved before which of the two it was mattered (702.19e).
#[test]
fn a_creature_attacking_nothing_from_an_older_save_loads() {
    let target: AttackTarget =
        serde_json::from_str(r#"{"Nothing":{"defending":1}}"#).expect("old loads");
    let nothing = AttackTarget::Nothing {
        defending: P1,
        was_planeswalker: false,
    };
    assert_eq!(target, nothing);
}

#[test]
fn state_round_trips_through_json_and_is_deterministic() {
    let mut g = Game::forests(20);
    g.advance_to(2, Step::PrecombatMain);
    let json = serde_json::to_string(&g.s).unwrap();
    let back: GameState = serde_json::from_str(&json).unwrap();
    assert_eq!(back, g.s);

    let a = GameState::new(GameConfig::two_player(
        cards::deck(&[FOREST; 20]).unwrap(),
        cards::deck(&[BEAR_CUB; 20]).unwrap(),
    ))
    .unwrap();
    let b = GameState::new(GameConfig::two_player(
        cards::deck(&[FOREST; 20]).unwrap(),
        cards::deck(&[BEAR_CUB; 20]).unwrap(),
    ))
    .unwrap();
    assert_eq!(a, b, "same seed, same shuffle");
}

/// The frontend drives `apply` over JSON: every state, including ones parked
/// on the new decisions and ones with a spell copy on the stack, must
/// round-trip.
#[test]
fn states_with_new_decisions_round_trip_through_json() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 3])
        .hand(P0, &[ADAPTIVE_AUTOMATON])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ADAPTIVE_AUTOMATON,
        vec![],
        Payment::tap(&forests),
    ));
    assert!(matches!(s.pending, Some(Decision::EnterChoice { .. })));
    let json = serde_json::to_string(&s).unwrap();
    let back: GameState = serde_json::from_str(&json).unwrap();
    assert_eq!(back, s);
    // Answering the deserialized state works the same.
    let s = name(&back, P0, "Bear");
    assert_eq!(
        s.characteristics(s.find_on_battlefield(P0, &ADAPTIVE_AUTOMATON).unwrap())
            .unwrap()
            .subtypes,
        vec!["Construct".to_string(), "Bear".to_string()]
    );

    let s = Scenario::new()
        .battlefield(P0, &[PYROMANCERS_GOGGLES])
        .hand(P0, &[BURST_LIGHTNING])
        .build();
    let goggles = s.find_on_battlefield(P0, &PYROMANCERS_GOGGLES).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BURST_LIGHTNING,
        vec![Target::Player(P1)],
        Payment::tap(&[goggles]),
    ));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::NewTargets { .. },
            ..
        })
    ));
    let json = serde_json::to_string(&s).unwrap();
    let back: GameState = serde_json::from_str(&json).unwrap();
    assert_eq!(back, s);
    let action = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Player(P1)],
    };
    let action_json = serde_json::to_string(&action).unwrap();
    let action: GameAction = serde_json::from_str(&action_json).unwrap();
    let s = apply(&back, action, &ApplyFlags::NONE).unwrap();
    assert_eq!(s.stack.len(), 2);
}

#[test]
fn a_spell_waiting_to_enter_as_a_vampire_round_trips_through_json() {
    // The Tomb of Aclazotz's permission (kept on a command-zone object with
    // `StaticAbility::PlayedThisWayIs`), then a creature cast with it: the
    // spell is a Vampire, and so is the permanent it becomes.
    let s = Scenario::new()
        .battlefield_transformed(P0, &[TARRIANS_JOURNAL_THE_TOMB_OF_ACLAZOTZ])
        .graveyard(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let tomb = s
        .find_on_battlefield_named(P0, "The Tomb of Aclazotz")
        .unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, tomb, "You may cast");
    let s = resolve_top(&activate(&s, P0, tomb, i, vec![], Payment::default()).unwrap());
    let json = serde_json::to_string(&s).unwrap();
    assert_eq!(serde_json::from_str::<GameState>(&json).unwrap(), s);
    let s = cast_from(&s, P0, cub, vec![], Payment::from_pool()).unwrap();
    let spell = s.stack.last().unwrap().source_object();
    assert!(s.characteristics(spell).unwrap().has_subtype("Vampire"));
    let json = serde_json::to_string(&s).unwrap();
    let back: GameState = serde_json::from_str(&json).unwrap();
    assert_eq!(back, s);
    let s = resolve_top(&back);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.characteristics(cub).unwrap().has_subtype("Vampire"));
}

#[test]
fn unknown_cards_survive_a_json_round_trip() {
    let s = Scenario::new().unknown_library(P1, 2).build();
    let json = serde_json::to_string(&s).unwrap();
    let back: GameState = serde_json::from_str(&json).unwrap();
    assert_eq!(back, s);
    assert!(
        back.player(P1)
            .library
            .iter()
            .all(|id| back.object(*id).unwrap().card.unknown)
    );
}

#[test]
fn a_state_saved_before_after_skip_became_a_list_still_loads() {
    // Saved states hold `"after_skip": null` (it was an `Option` then);
    // null reads as no pending effects.
    let s = Scenario::new().build();
    let mut json: serde_json::Value = serde_json::to_value(&s).unwrap();
    json["turn"]["after_skip"] = serde_json::Value::Null;
    let loaded: GameState = serde_json::from_value(json).expect("null after_skip loads");
    assert!(loaded.turn.after_skip.is_empty());
}

/// A state saved in combat before it recorded that something had attacked
/// (rule 508.8) still loads, and its attackers still reach combat damage.
#[test]
fn a_state_saved_before_had_attackers_still_loads() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let mut json: serde_json::Value = serde_json::to_value(&s).unwrap();
    json["turn"]
        .as_object_mut()
        .unwrap()
        .remove("had_attackers");
    let loaded: GameState = serde_json::from_value(json).expect("an older save loads");
    let after = advance_until(&loaded, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(after.players[1].life, 18);
}

/// A stack entry saved before it recorded which "for as long as" durations
/// had begun (rule 611.2b) still loads, with none begun.
#[test]
fn a_stack_entry_saved_before_durations_begun_still_loads() {
    let pinger = CardDefinition::artifact(OracleId::new("test-pinger"), "Test Pinger", "{0}")
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(1),
            },
        ));
    let s = Scenario::new().permanent(P0, pinger).build();
    let pinger = s.find_on_battlefield_named(P0, "Test Pinger").unwrap();
    let s = apply(
        &s,
        GameAction::activate(P0, pinger, 0).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(s.stack.len(), 1);
    let mut json: serde_json::Value = serde_json::to_value(&s).unwrap();
    json["stack"][0]
        .as_object_mut()
        .unwrap()
        .remove("durations_begun");
    let loaded: GameState = serde_json::from_value(json).expect("old save loads");
    assert!(loaded.stack[0].durations_begun.is_empty());
    assert_eq!(loaded, s);
}

/// A state saved while a player recorded the permanent types played from
/// the graveyard (now on the permission's source) still loads, and a
/// `CastSpell` saved before it named a permanent type names none.
#[test]
fn a_state_saved_with_graveyard_types_played_on_the_player_still_loads() {
    let s = Scenario::new().build();
    let mut json: serde_json::Value = serde_json::to_value(&s).unwrap();
    json["players"][0]["graveyard_types_played_this_turn"] = serde_json::json!(["Creature"]);
    let loaded: GameState = serde_json::from_value(json).expect("old save loads");
    assert_eq!(loaded, s);
    let cast = GameAction::cast(P0, ObjectId(1)).build();
    let json = serde_json::to_value(&cast).unwrap();
    assert!(!json.to_string().contains("permanent_type"));
    assert_eq!(serde_json::from_value::<GameAction>(json).unwrap(), cast);
}

/// A saved `CreateSizedTokens` from before it named the creating player
/// still loads: the controller creates them.
#[test]
fn a_saved_sized_token_effect_without_a_player_still_loads() {
    let spirit = CardDefinition::creature_token("Spirit", &[Color::White], &["Spirit"], 0, 0);
    let effect = Effect::sized_tokens(spirit, Amount::Fixed(1), Amount::X);
    let mut json = serde_json::to_value(&effect).unwrap();
    json["CreateSizedTokens"]
        .as_object_mut()
        .unwrap()
        .remove("player")
        .expect("saved with a player");
    let loaded: Effect = serde_json::from_value(json).expect("old save loads");
    assert_eq!(loaded, effect);
}

/// A saved `CreateSizedTokens` from before it could make tapped tokens
/// (no `tapped` field) still loads, untapped; a tapped one keeps it.
#[test]
fn a_saved_sized_token_effect_without_tapped_still_loads() {
    let spirit = CardDefinition::creature_token("Spirit", &[Color::White], &["Spirit"], 0, 0);
    let effect = Effect::sized_tokens(spirit, Amount::Fixed(1), Amount::X);
    let json = serde_json::to_value(&effect).unwrap();
    assert!(json["CreateSizedTokens"].get("tapped").is_none());
    let loaded: Effect = serde_json::from_value(json).expect("old save loads");
    assert_eq!(loaded, effect);
    let tapped = effect.tapped();
    let json = serde_json::to_value(&tapped).unwrap();
    assert_eq!(serde_json::from_value::<Effect>(json).unwrap(), tapped);
}

/// A saved `PhaseOut` from when "can't phase in" was the
/// `cant_phase_in_until_end_of_your_next_turn` flag still loads (`true` as
/// `UntilEndOfYourNextTurn`), and so does a phased-out permanent's
/// `cant_phase_in_until_end_of_turn_of` pair `[player, turn]`.
#[test]
fn a_phase_out_saved_before_cant_phase_in_was_a_duration_still_loads() {
    let old = serde_json::json!({
        "PhaseOut": { "what": "This", "cant_phase_in_until_end_of_your_next_turn": true }
    });
    let loaded: Effect = serde_json::from_value(old).expect("old save loads");
    assert_eq!(
        loaded,
        Effect::PhaseOut {
            what: Objects::This,
            cant_phase_in: Some(CantPhaseIn::UntilEndOfYourNextTurn),
        }
    );
    let old = serde_json::json!({
        "PhaseOut": { "what": "This", "cant_phase_in_until_end_of_your_next_turn": false }
    });
    assert_eq!(
        serde_json::from_value::<Effect>(old).unwrap(),
        Effect::phase_out(Objects::This)
    );
    let new = Effect::PhaseOut {
        what: Objects::This,
        cant_phase_in: Some(CantPhaseIn::ForAsLongAs(ForAsLongAs::YouControlSource)),
    };
    let json = serde_json::to_value(&new).unwrap();
    assert_eq!(serde_json::from_value::<Effect>(json).unwrap(), new);

    let old = serde_json::json!({
        "controller": 1,
        "cant_phase_in_until_end_of_turn_of": [0, 3]
    });
    let loaded: mtg_engine::object::PhasedOut =
        serde_json::from_value(old).expect("old save loads");
    assert_eq!(
        loaded.cant_phase_in,
        Some(mtg_engine::state::Duration::UntilEndOfYourNextTurn {
            player: P0,
            turn: 3
        })
    );
    let json = serde_json::to_value(&loaded).unwrap();
    assert_eq!(
        serde_json::from_value::<mtg_engine::object::PhasedOut>(json).unwrap(),
        loaded
    );
}

/// A saved `PutOntoBattlefield` from when `counters` was one optional pair
/// (`null`, or `[kind, amount]`) still loads, as no counters or that one
/// kind.
#[test]
fn a_saved_single_entry_counter_pair_still_loads() {
    let put = |counters: Vec<(CounterKind, Amount)>| Effect::PutOntoBattlefield {
        what: Objects::Target(0),
        owner_controls: false,
        tapped: false,
        counters,
        under: None,
        attached_to: None,
    };
    let one = put(vec![(CounterKind::finality(), Amount::Fixed(1))]);
    let mut json = serde_json::to_value(&one).unwrap();
    let pair = json["PutOntoBattlefield"]["counters"][0].clone();
    json["PutOntoBattlefield"]["counters"] = pair;
    let loaded: Effect = serde_json::from_value(json).expect("a single pair loads");
    assert_eq!(loaded, one);

    let none = put(vec![]);
    let mut json = serde_json::to_value(&none).unwrap();
    json["PutOntoBattlefield"]["counters"] = serde_json::Value::Null;
    let loaded: Effect = serde_json::from_value(json).expect("null loads");
    assert_eq!(loaded, none);

    let two = put(vec![
        (CounterKind::Named("hexproof".into()), Amount::Fixed(1)),
        (
            CounterKind::Named("indestructible".into()),
            Amount::Fixed(1),
        ),
    ]);
    let back: Effect = serde_json::from_value(serde_json::to_value(&two).unwrap()).unwrap();
    assert_eq!(back, two);
}

/// A saved `Search` from when it had a `different_names` flag instead of
/// `together` still loads: `true` as `[DifferentNames]`, `false` as none.
#[test]
fn a_saved_search_with_a_different_names_flag_still_loads() {
    let search = |together: Vec<Together>| Effect::Search {
        shuffle: true,
        filter: ObjectFilter::card_in_library(),
        max: Amount::Fixed(2),
        together,
        destination: mtg_engine::effect::CardDestination::Hand,
    };
    for (flag, together) in [(true, vec![Together::DifferentNames]), (false, vec![])] {
        let mut json = serde_json::to_value(search(vec![])).unwrap();
        json["Search"]["different_names"] = serde_json::Value::Bool(flag);
        let loaded: Effect = serde_json::from_value(json).expect("old save loads");
        assert_eq!(loaded, search(together));
    }
    let several = search(vec![Together::DifferentNames]);
    let back: Effect = serde_json::from_value(serde_json::to_value(&several).unwrap()).unwrap();
    assert_eq!(back, several);
}

/// A saved `Aggregate::DistinctSubtypes` from before it named a card type
/// still loads, as planeswalker types (its one use); the new shape
/// round-trips.
#[test]
fn a_saved_distinct_subtypes_without_a_card_type_still_loads() {
    let old = serde_json::json!({
        "Aggregate": { "over": "This", "what": "DistinctSubtypes" }
    });
    let loaded: Amount = serde_json::from_value(old).expect("old save loads");
    let new = Amount::Aggregate {
        over: Objects::This,
        what: Aggregate::DistinctSubtypes(CardType::Planeswalker),
    };
    assert_eq!(loaded, new);
    let json = serde_json::to_value(&new).unwrap();
    assert_eq!(serde_json::from_value::<Amount>(json).unwrap(), new);
    let count = Amount::Aggregate {
        over: Objects::This,
        what: Aggregate::Count,
    };
    let json = serde_json::to_value(&count).unwrap();
    assert_eq!(serde_json::from_value::<Amount>(json).unwrap(), count);
}

/// A saved `Search` from before it had a `shuffle` flag still loads as a
/// search that shuffles; a search without the shuffle round-trips.
#[test]
fn a_saved_search_without_a_shuffle_flag_still_loads() {
    let search = Effect::search_library(
        ObjectFilter::card_in_library(),
        1,
        mtg_engine::effect::CardDestination::Hand,
    );
    let json = serde_json::to_value(&search).unwrap();
    assert!(json["Search"].get("shuffle").is_none(), "{json}");
    let loaded: Effect = serde_json::from_value(json).expect("old save loads");
    assert!(matches!(loaded, Effect::Search { shuffle: true, .. }));
    let once = search.without_shuffle();
    let back: Effect = serde_json::from_value(serde_json::to_value(&once).unwrap()).unwrap();
    assert_eq!(back, once);
}

/// Saves from before `Cost::SacrificeAnyNumber` had `together`,
/// `PlayPermission` had `granted_by` and `TurnState` had
/// `lone_step_phase` still load, with nothing required, no granter and no
/// lone step.
#[test]
fn saves_before_sacrifice_requirements_granters_and_lone_steps_still_load() {
    let cost = Cost::sacrifice_any_number(ObjectFilter::permanent(), 1);
    let json = serde_json::to_value(&cost).unwrap();
    assert!(
        json["SacrificeAnyNumber"].get("together").is_none(),
        "{json}"
    );
    let loaded: Cost = serde_json::from_value(json.clone()).expect("old cost loads");
    assert_eq!(loaded, cost);
    // Its minimum was a plain number.
    let mut plain = json;
    plain["SacrificeAnyNumber"]["min"] = serde_json::json!(1);
    let loaded: Cost = serde_json::from_value(plain).expect("a plain minimum loads");
    assert_eq!(loaded, cost);

    let mut s = Scenario::new().exile(P0, &[BEAR_CUB]).build();
    let bears = s.exile[0];
    s.play_permissions.push(mtg_engine::state::PlayPermission {
        extra_mana: None,
        player: P0,
        card: bears,
        until: mtg_engine::effect::PlayUntil::EndOfTurn,
        granted_on_turn: 1,
        granted_by: None,
        free: false,
        cast_only: false,
        any_mana: false,
        any_color: false,
        colorless_as_any_color: false,
        extra_generic: 0,
        extra_generic_unless_targets: None,
        lands_enter_tapped: false,
        permanents_enter_tapped: false,
        exiled_instead_of_graveyard: false,
        life_for_mana_value: false,
        waterbend_for_mana_value: false,
        condition: None,
        group: None,
        group_plays: 1,
        spell_max_mana_value: None,
        library_bottom_instead_of_graveyard: false,
        spells: None,
        source: None,
        generic_reduction: 0,
        one_of_each_type: vec![],
        while_resolving: false,
    });
    let json = serde_json::to_value(&s).unwrap();
    assert!(json["play_permissions"][0].get("granted_by").is_none());
    assert!(json["turn"].get("lone_step_phase").is_none());
    let loaded: GameState = serde_json::from_value(json).expect("old state loads");
    assert_eq!(loaded, s);
}

/// A saved divided `TargetSpec` from when the total was a number, or the
/// announced X a flag of its own, still loads: as a `Fixed` total, or X.
#[test]
fn a_saved_divided_target_spec_still_loads() {
    let mut json = serde_json::to_value(TargetSpec::creature().divided(3)).unwrap();
    json["divide_total"] = serde_json::json!(3);
    let loaded: TargetSpec = serde_json::from_value(json).expect("a number loads");
    assert_eq!(loaded.divided_total(), Some(Amount::Fixed(3)));

    let mut json = serde_json::to_value(TargetSpec::creature().divided_x()).unwrap();
    json["divide_total"] = serde_json::Value::Null;
    json["divide_x"] = serde_json::Value::Bool(true);
    let loaded: TargetSpec = serde_json::from_value(json).expect("the flag loads");
    assert_eq!(loaded.divided_total(), Some(Amount::X));
    assert!(loaded.is_divided());
}

/// Filters saved when "with warp", "with disguise" and "with flashback"
/// were predicates of their own (`"WithWarp"`, ...) still load, as
/// `WithKeywordAbility` of that keyword, also inside `Not` and `AnyOf`.
#[test]
fn filters_saved_with_a_predicate_per_keyword_ability_still_load() {
    let json = serde_json::json!({
        "zone": "Exile",
        "all": [
            "WithWarp",
            { "Not": "WithFlashback" },
            { "AnyOf": [{ "zone": "Exile", "all": ["WithDisguise"] }] }
        ]
    });
    let loaded: ObjectFilter = serde_json::from_value(json).expect("old save loads");
    let expected = ObjectFilter::card_in_exile()
        .with_keyword_ability(KeywordAbility::Warp, true)
        .with_keyword_ability(KeywordAbility::Flashback, false)
        .with(Predicate::AnyOf(vec![
            ObjectFilter::card_in_exile().with_keyword_ability(KeywordAbility::Disguise, true),
        ]));
    assert_eq!(loaded, expected);
    // And the current form round-trips.
    let again: ObjectFilter =
        serde_json::from_value(serde_json::to_value(&expected).unwrap()).unwrap();
    assert_eq!(again, expected);
}

/// A saved `Predicate::EventsThisTurn` from before it had a window still
/// loads, looking at this turn.
#[test]
fn a_saved_events_predicate_without_a_window_still_loads() {
    let predicate = Predicate::EventsThisTurn {
        event: Box::new(EventFilter::new(EventKind::Tapped)),
        role: EventRole::Object,
        min: 1,
        max: Some(1),
        window: Window::ThisTurn,
    };
    let json = serde_json::to_value(&predicate).unwrap();
    assert!(json["EventsThisTurn"].get("window").is_none());
    let loaded: Predicate = serde_json::from_value(json).expect("old save loads");
    assert_eq!(loaded, predicate);
}

/// Rule 700.14: a `SpellCast` event saved before it recorded the mana
/// spent loads as having spent none; the fields added with it (a spell's
/// pawprint budget and its modes' pawprints, `NthSpellThisTurn`'s `among`,
/// `CostReductionMana`'s `per`) are left out when unused, so older saves
/// of them are the same JSON.
#[test]
fn a_spell_cast_saved_before_mana_spent_still_loads() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    let mut json = serde_json::to_value(&s).unwrap();
    let events = json["history"]["this_turn"].as_array_mut().unwrap();
    let cast = events
        .iter_mut()
        .find_map(|e| e.get_mut("SpellCast"))
        .expect("the cast is recorded");
    assert_eq!(cast["mana_spent"], 1);
    cast.as_object_mut().unwrap().remove("mana_spent");
    let loaded: GameState = serde_json::from_value(json).expect("old save loads");
    let spent: Vec<i32> = loaded
        .history
        .this_turn
        .iter()
        .filter(|e| e.kind() == EventKind::SpellCast)
        .map(|e| e.amount())
        .collect();
    assert_eq!(spent, vec![0]);

    let filter = ObjectFilter::spell().nth_spell_this_turn(2);
    let saved = serde_json::to_string(&filter).unwrap();
    assert!(!saved.contains("among"));
    let reduction = StaticAbility::cost_reduction_mana(ObjectFilter::spell(), "{U}");
    assert!(!serde_json::to_string(&reduction).unwrap().contains("per"));
    let card = cards::card(&LIGHTNING_BOLT).unwrap();
    let saved = serde_json::to_string(&card).unwrap();
    assert!(!saved.contains("pawprint"));
}

/// Zone changes saved before every move recorded the object as it was
/// (only those from the battlefield did) and records saved before they kept
/// the owner still load; such an event is then judged by the object as it
/// is now or last existed, as before.
#[test]
fn zone_changes_saved_without_a_record_or_owner_still_load() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    let mut json = serde_json::to_value(&s).unwrap();
    let events = json["history"]["this_turn"].as_array_mut().unwrap();
    let moved = events
        .iter_mut()
        .find_map(|e| e.get_mut("ZoneChange"))
        .expect("the move is recorded");
    assert_eq!(moved["last_known"]["owner"], 0);
    moved.as_object_mut().unwrap().remove("last_known").unwrap();
    let cast = events
        .iter_mut()
        .find_map(|e| e.get_mut("SpellCast"))
        .unwrap();
    assert_eq!(cast["cast"]["owner"], 0);
    cast["cast"].as_object_mut().unwrap().remove("owner");
    let loaded: GameState = serde_json::from_value(json).expect("old save loads");
    assert!(loaded.history.this_turn.iter().any(|e| matches!(
        e,
        GameEvent::ZoneChange {
            last_known: None,
            ..
        }
    )));
}

/// Last known information saved before it kept the copiable values apart
/// (`copiable_as_it_left`) still loads; the copiable values are then its
/// card, as before.
#[test]
fn last_known_information_saved_before_copiable_values_still_loads() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            s.find_in_hand(P0, &MURDER).unwrap(),
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let mut json = serde_json::to_value(&s).unwrap();
    let last_known = json["last_known"].as_object_mut().unwrap();
    assert!(!last_known.is_empty());
    let mut removed = 0;
    for (_, o) in last_known.iter_mut() {
        if o.as_object_mut()
            .unwrap()
            .remove("copiable_as_it_left")
            .is_some()
        {
            removed += 1;
        }
    }
    assert!(removed > 0);
    let loaded: GameState = serde_json::from_value(json).expect("old save loads");
    let o = loaded.last_known.get(&bears).unwrap();
    assert_eq!(o.copiable_values().name, "Grizzly Bears");
}

/// The JSON of `id`'s card in the saved form of `s`.
fn saved_card(s: &GameState, id: ObjectId) -> serde_json::Value {
    serde_json::to_value(s).unwrap()["objects"][id.0.to_string()]["card"].clone()
}

/// A saved state doesn't freeze its cards: a card's definition saved inline
/// (as every state was saved before printed cards were saved by oracle id,
/// or by an engine whose card had a bug fixed since) is replaced by the
/// card's current definition as the state loads, and that's what plays.
#[test]
fn a_saved_outdated_definition_of_a_registered_card_plays_the_current_one() {
    let s = Scenario::new()
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let card = s.players[0].hand[0];
    let mut outdated = cards::card(&BEAR_CUB).unwrap();
    outdated.power = Some(7);
    outdated.toughness = Some(7);
    let mut json = serde_json::to_value(&s).unwrap();
    json["objects"][card.0.to_string()]["card"] = serde_json::to_value(&outdated).unwrap();
    let loaded: GameState = serde_json::from_value(json).unwrap();
    assert_eq!(
        *loaded.object(card).unwrap().card,
        cards::card(&BEAR_CUB).unwrap()
    );
    let s = resolve_top(&act(&loaded, GameAction::cast(P0, card).build()));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(2), Some(2)));
}

/// The same for a token and for a prepare spell, which are saved whole: an
/// outdated definition (a trigger's object as target number 0, which it was
/// before `Objects::Triggering`) loads as the current one, and one the game
/// changed (another power) as it was saved.
#[test]
fn a_saved_outdated_token_or_prepare_spell_is_the_current_one() {
    let treasure = cards::token(&cards::token_ids::TREASURE).unwrap();
    let s = Scenario::new()
        .battlefield(P0, &[EMERGENCY_PHYTOMEDIC_SEED_SUTURE])
        .prepared(P0, &EMERGENCY_PHYTOMEDIC_SEED_SUTURE)
        .permanent(P0, treasure)
        .build();
    let copy = s.exile[0];
    let token = s.find_on_battlefield_named(P0, "Treasure Token").unwrap();
    for (id, marked) in [(copy, true), (token, false)] {
        let current = s.object(id).unwrap().card.clone();
        let load = |card: &CardDefinition| {
            let mut json = serde_json::to_value(&s).unwrap();
            let mut saved = serde_json::to_value(card).unwrap();
            if marked {
                saved["inline"] = true.into();
            }
            json["objects"][id.0.to_string()]["card"] = saved;
            let loaded: GameState = serde_json::from_value(json).unwrap();
            loaded.object(id).unwrap().card.clone()
        };
        let old_words = Effect::ReturnToHand(Objects::Target(0));
        let mut outdated = (*current).clone();
        outdated.abilities = vec![match &current.abilities[0] {
            Ability::Spell(spell) => {
                let mut spell = spell.clone();
                spell.effect = old_words;
                Ability::Spell(spell)
            }
            _ => Ability::activated(vec![Cost::Tap], vec![], old_words),
        }]
        .into();
        assert_ne!(outdated, *current);
        assert_eq!(load(&outdated), current);
        let mut changed = outdated.clone();
        changed.power = Some(7);
        assert_eq!(*load(&changed), changed);
    }
}

/// A printed card is saved as a reference to its oracle id (with the face
/// that's up and the printing shown), and loads as the registry's card.
#[test]
fn printed_cards_are_saved_by_oracle_id() {
    let s = Scenario::new()
        .printings_from("lea")
        .battlefield(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .battlefield_transformed(P0, &[BRUCE_BANNER_THE_INCREDIBLE_HULK])
        .sideboard(P0, &[FOREST])
        .build();
    let bolt = s.find_on_battlefield(P0, &LIGHTNING_BOLT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let hulk = s
        .find_on_battlefield(P0, &BRUCE_BANNER_THE_INCREDIBLE_HULK)
        .unwrap();
    let printing = s.object(bolt).unwrap().card.printing.clone().unwrap();
    assert_eq!(
        saved_card(&s, bolt),
        serde_json::json!({ "oracle_id": LIGHTNING_BOLT.as_str(), "printing": printing })
    );
    assert_eq!(
        saved_card(&s, bear),
        serde_json::json!({ "oracle_id": BEAR_CUB.as_str() })
    );
    assert_eq!(
        saved_card(&s, hulk),
        serde_json::json!({ "oracle_id": BRUCE_BANNER_THE_INCREDIBLE_HULK.as_str(), "back": true })
    );
    let json = serde_json::to_value(&s).unwrap();
    let forest = &json["players"][0]["sideboard"][0];
    assert_eq!(forest["oracle_id"], FOREST.as_str());
    assert!(forest.get("name").is_none());
    let back: GameState = serde_json::from_value(json).unwrap();
    assert_eq!(back, s);
    assert!(back.object(hulk).unwrap().card.is_back_face());
}

/// What isn't a printed card stays inline: a token's definition, and a
/// card's definition that something changed (rule 614.12: Primal Clay
/// became a 1/6 Wall as it entered), which is marked so that loading keeps
/// it as it is.
#[test]
fn tokens_and_changed_definitions_are_saved_inline() {
    let treasure = cards::token(&cards::token_ids::TREASURE).unwrap();
    let s = Scenario::new()
        .hand(P0, &[PRIMAL_CLAY])
        .mana(P0, ManaType::Colorless, 4)
        .permanent(P0, treasure.clone())
        .build();
    let clay = s.find_in_hand(P0, &PRIMAL_CLAY).unwrap();
    let s = resolve_top(&act(&s, GameAction::cast(P0, clay).build()));
    let s = option(&s, P0, 2);
    let clay = s.find_on_battlefield(P0, &PRIMAL_CLAY).unwrap();
    let token = s.find_on_battlefield_named(P0, "Treasure Token").unwrap();

    let saved = saved_card(&s, token);
    assert_eq!(saved["name"], "Treasure Token");
    assert!(saved.get("inline").is_none());
    let saved = saved_card(&s, clay);
    assert_eq!(saved["inline"], true);
    assert_eq!(
        (saved["power"].clone(), saved["toughness"].clone()),
        (1.into(), 6.into())
    );

    let back: GameState = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!(back, s);
    assert_eq!((back.power(clay), back.toughness(clay)), (Some(1), Some(6)));
}

/// The form a client reads (`saved_cards::with_definitions_inline`, what
/// the wasm build returns): every card's whole definition, printed cards
/// unmarked; it loads back as the same state.
#[test]
fn a_state_with_every_definition_inline_loads_back_the_same() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield_transformed(P0, &[BRUCE_BANNER_THE_INCREDIBLE_HULK])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let json = saved_cards::with_definitions_inline(|| serde_json::to_value(&s).unwrap());
    let card = &json["objects"][bear.0.to_string()]["card"];
    assert_eq!(card["name"], "Bear Cub");
    assert!(card.get("inline").is_none());
    let back: GameState = serde_json::from_value(json).unwrap();
    assert_eq!(back, s);
}

/// A reference to a card the registry doesn't have (blocked or removed
/// since the state was saved) fails to load, naming it; an inline
/// definition of such a card loads as it was saved.
#[test]
fn a_saved_card_the_registry_no_longer_has() {
    let s = Scenario::new().battlefield(P0, &[BEAR_CUB]).build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let gone = "00000000-0000-4000-8000-00000000dead";
    let mut json = serde_json::to_value(&s).unwrap();
    json["objects"][bear.0.to_string()]["card"] = serde_json::json!({ "oracle_id": gone });
    let e = serde_json::from_value::<GameState>(json).unwrap_err();
    assert!(e.to_string().contains(gone), "{e}");

    let mut unregistered = cards::card(&BEAR_CUB).unwrap();
    unregistered.oracle_id = Some(OracleId::new(gone));
    let mut json = serde_json::to_value(&s).unwrap();
    json["objects"][bear.0.to_string()]["card"] = serde_json::to_value(&unregistered).unwrap();
    let loaded: GameState = serde_json::from_value(json).unwrap();
    assert_eq!(*loaded.object(bear).unwrap().card, unregistered);
}

#[test]
fn a_state_saved_before_speed_existed_still_loads() {
    // States saved before speed (rule 702.179) have no `speed` on their
    // players: they load with no speed (702.179b), and a player with speed
    // round-trips.
    let s = Scenario::new().speed(PlayerId(1), 3).build();
    let mut json: serde_json::Value = serde_json::to_value(&s).unwrap();
    assert_eq!(json["players"][1]["speed"], 3);
    json["players"][1].as_object_mut().unwrap().remove("speed");
    assert!(
        json["players"][0].get("speed").is_none(),
        "no speed isn't written"
    );
    let loaded: GameState = serde_json::from_value(json).expect("a player without speed loads");
    assert_eq!(loaded.player(PlayerId(1)).speed, None);
    let back: GameState = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!(back, s);
}

#[test]
fn a_state_saved_before_the_citys_blessing_existed_still_loads() {
    // States saved before ascend (rule 702.131) have no `citys_blessing` on
    // their players: they load without it, and a player with the blessing
    // round-trips.
    let mut s = Scenario::new().build();
    s.player_mut(PlayerId(1)).citys_blessing = true;
    let mut json: serde_json::Value = serde_json::to_value(&s).unwrap();
    assert_eq!(json["players"][1]["citys_blessing"], true);
    assert!(
        json["players"][0].get("citys_blessing").is_none(),
        "no blessing isn't written"
    );
    json["players"][1]
        .as_object_mut()
        .unwrap()
        .remove("citys_blessing");
    let loaded: GameState = serde_json::from_value(json).expect("a player without the field loads");
    assert!(!loaded.player(PlayerId(1)).citys_blessing);
    let back: GameState = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!(back, s);
}

/// Rules 716.2 / 721.2: a card's inset spell was saved as `adventure`, and
/// a spell cast as one marked `is_adventure`, before omen cards shared
/// them (`inset_spell`, `is_inset_spell`); such saves still load.
#[test]
fn a_state_saved_with_adventure_fields_still_loads() {
    let id = OracleId::new("test-saved-adventurer");
    let adventurer = CardDefinition::creature(id.clone(), "Saved Adventurer", "{1}{G}", &[], 2, 2)
        .with_adventure(
            CardDefinition::instant(id, "Saved Outing", "{G}")
                .with_subtypes(&["Adventure"])
                .spell(vec![], Effect::gain_life(1)),
        );
    let s = Scenario::new()
        .card_in_hand(P0, adventurer.clone())
        .card_in_hand(P0, adventurer)
        .mana(P0, ManaType::Green, 1)
        .build();
    let card = s.find_in_hand_named(P0, "Saved Adventurer").unwrap();
    let s = cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    let spell = spell_at(&s, 0);
    let in_hand = s.players[0].hand[0];
    let mut json = serde_json::to_value(&s).unwrap();
    let rename = |card: &mut serde_json::Value, from: &str, to: &str| {
        let map = card.as_object_mut().unwrap();
        let value = map.remove(from).unwrap_or_else(|| panic!("no {from}"));
        map.insert(to.into(), value);
    };
    let objects = &mut json["objects"];
    rename(
        &mut objects[in_hand.0.to_string()]["card"],
        "inset_spell",
        "adventure",
    );
    rename(
        &mut objects[spell.0.to_string()]["card"],
        "is_inset_spell",
        "is_adventure",
    );
    let loaded: GameState = serde_json::from_value(json).expect("old field names load");
    assert_eq!(loaded, s);
    assert!(loaded.object(spell).unwrap().card.is_adventure());
}

/// `StaticAbility::PowerUpCostsLess { filter, amount }` became
/// `KeywordAbilitiesCostLess { keyword, filter, amount }` with exhaust
/// (702.177a); a save written before loads as power-up's.
#[test]
fn a_power_up_cost_reduction_saved_before_exhaust_still_loads() {
    let filter = ObjectFilter::creature().you_control().other();
    let now = StaticAbility::KeywordAbilitiesCostLess {
        keyword: ActivatedKeyword::PowerUp,
        filter: filter.clone(),
        amount: 3,
        for_each: None,
    };
    let old = serde_json::json!({
        "PowerUpCostsLess": { "filter": serde_json::to_value(&filter).unwrap(), "amount": 3 }
    });
    let loaded: StaticAbility = serde_json::from_value(old).expect("the old variant loads");
    assert_eq!(loaded, now);
}

/// `StaticAbility::EnteringDoesntTrigger` gained `sources` (rule 603.6a:
/// "abilities of permanents your opponents control"); a save without it
/// loads as keeping every ability from triggering.
#[test]
fn an_entering_doesnt_trigger_saved_before_sources_still_loads() {
    let filter = ObjectFilter::creature();
    let old = serde_json::json!({
        "EnteringDoesntTrigger": { "filter": serde_json::to_value(&filter).unwrap() }
    });
    let loaded: StaticAbility = serde_json::from_value(old).expect("the old shape loads");
    assert_eq!(loaded, StaticAbility::entering_doesnt_trigger(filter));
}

/// `ManaProduce::ChosenColor::count` became an `Amount` ("three for each
/// artifact sacrificed this way"); a save with the plain number loads.
#[test]
fn a_chosen_color_count_saved_as_a_number_still_loads() {
    let old = serde_json::json!({ "ChosenColor": { "count": 2 } });
    let loaded: ManaProduce = serde_json::from_value(old).expect("the old count loads");
    assert_eq!(loaded, ManaProduce::ChosenColor { count: 2.into() });
}

/// `StaticAbility::MaximumHandSize` became an `Amount` (rule 402.2: "seven
/// minus the number of those card types"); a save with the plain number
/// loads as that fixed number.
#[test]
fn a_maximum_hand_size_saved_as_a_number_still_loads() {
    let old = serde_json::json!({ "MaximumHandSize": 10 });
    let loaded: StaticAbility = serde_json::from_value(old).expect("the old number loads");
    assert_eq!(loaded, StaticAbility::MaximumHandSize(Amount::Fixed(10)));
}

/// `Effect::CastCopiesUpTo` saved before it could pay the copies' costs
/// (rule 707.12) loads as casting them without paying their mana costs.
#[test]
fn casting_copies_saved_before_paying_costs_still_loads() {
    let old = serde_json::json!({ "CastCopiesUpTo": { "what": "LastMoved", "max": 3 } });
    let loaded: Effect = serde_json::from_value(old).expect("old save loads");
    assert_eq!(loaded, Effect::cast_copies_free(Objects::LastMoved, 3));
}

/// `GameEvent::Entered` saved before it recorded `face_down` (rule 708.3)
/// or the controller it entered under (110.2), who put it there (608.2c) or
/// the permanent as it entered (603.10), and `TurnedFaceUp` before it
/// recorded who turned it (708.8), still load.
#[test]
fn face_down_events_saved_before_their_new_fields_still_load() {
    let entered = serde_json::json!({ "Entered": { "object": 3 } });
    let loaded: GameEvent = serde_json::from_value(entered).expect("old save loads");
    assert_eq!(
        loaded,
        GameEvent::Entered {
            object: ObjectId(3),
            from: None,
            put_by: None,
            face_down: false,
            controller: None,
            as_entered: None,
        }
    );
    let turned = serde_json::json!({ "TurnedFaceUp": { "object": 3 } });
    let loaded: GameEvent = serde_json::from_value(turned).expect("old save loads");
    assert_eq!(
        loaded,
        GameEvent::TurnedFaceUp {
            object: ObjectId(3),
            player: None,
        }
    );
}

/// `GameEvent::CountersRemoved` saved before it recorded who removed the
/// counters (rule 122.1) still loads, removed by no one.
#[test]
fn counters_removed_saved_before_its_player_still_loads() {
    let old = serde_json::json!({ "CountersRemoved": {
        "object": 3, "counter": "Loyalty", "count": 1, "remaining": 2
    } });
    let loaded: GameEvent = serde_json::from_value(old).expect("old save loads");
    assert_eq!(
        loaded,
        GameEvent::CountersRemoved {
            object: ObjectId(3),
            counter: CounterKind::Loyalty,
            count: 1,
            remaining: 2,
            by: None,
        }
    );
}

/// An object saved with the former `untapped_at_turn_start` flag (now
/// the turn's `UntappedAsTurnBegan` events, rules 500.1 / 502.3) still
/// loads.
#[test]
fn an_object_saved_with_the_untapped_at_turn_start_flag_still_loads() {
    let s = Scenario::new().battlefield(P0, &[BEAR_CUB]).build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let mut json = serde_json::to_value(&s).unwrap();
    json["objects"][bear.0.to_string()]["untapped_at_turn_start"] = serde_json::json!(true);
    let loaded: GameState = serde_json::from_value(json).expect("old save loads");
    assert_eq!(loaded, s);
}

/// Rule 702.171b: a state saved before saddle (no `saddled`,
/// `saddled_by` on its objects) loads with nothing saddled; a saddled
/// permanent round-trips.
#[test]
fn a_state_saved_before_saddle_existed_still_loads() {
    let s = Scenario::new().battlefield(P0, &[BEAR_CUB]).build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let json = serde_json::to_value(&s).unwrap();
    let saved = &json["objects"][bear.0.to_string()];
    assert!(saved.get("saddled").is_none() && saved.get("saddled_by").is_none());
    let loaded: GameState = serde_json::from_value(json).unwrap();
    assert!(!loaded.object(bear).unwrap().saddled);

    let mut saddled = s.clone();
    let obj = saddled.object_mut(bear).unwrap();
    obj.saddled = true;
    obj.saddled_by = vec![bear];
    let back: GameState = serde_json::from_str(&serde_json::to_string(&saddled).unwrap()).unwrap();
    assert_eq!(back, saddled);
}

/// Rule 702.154a: a `DeclareAttackers` action written before enlist (no
/// `enlist`) still reads, enlisting nothing; one that enlists round-trips,
/// and a state with an enlist event in its history does too.
#[test]
fn a_declaration_of_attackers_from_before_enlist_still_loads() {
    let json = serde_json::json!({ "DeclareAttackers": {
        "player": 0,
        "attackers": [{ "attacker": 3, "target": { "Player": 1 } }],
    }});
    let loaded: GameAction = serde_json::from_value(json).expect("old action loads");
    let attackers = vec![AttackDeclaration {
        attacker: ObjectId(3),
        target: AttackTarget::Player(P1),
    }];
    assert_eq!(
        loaded,
        GameAction::declare_attackers(P0, attackers.clone()).build()
    );
    let enlisting = GameAction::declare_attackers(P0, attackers)
        .enlist(ObjectId(3), ObjectId(4))
        .build();
    let back: GameAction =
        serde_json::from_str(&serde_json::to_string(&enlisting).unwrap()).unwrap();
    assert_eq!(back, enlisting);
    let event = GameEvent::Enlisted {
        player: P0,
        attacker: ObjectId(3),
        enlisted: ObjectId(4),
    };
    let back: GameEvent = serde_json::from_str(&serde_json::to_string(&event).unwrap()).unwrap();
    assert_eq!(back, event);
}

/// `StaticAbility::StationsUsingToughness { filter }`, saved before it
/// became `CountsForTapCosts` (rule 702.184c), loads as "stations using
/// toughness".
#[test]
fn a_saved_stations_using_toughness_still_loads() {
    let filter = ObjectFilter::creature().you_control();
    let json = serde_json::json!({ "StationsUsingToughness": { "filter": filter } });
    let loaded: StaticAbility = serde_json::from_value(json).expect("old save loads");
    assert_eq!(loaded, StaticAbility::stations_using_toughness(filter));
}

/// A `GameEvent::Tapped` saved with `"for_teamwork": true` (before it
/// recorded crew and saddle) loads as tapped to pay a teamwork cost.
#[test]
fn a_saved_teamwork_tap_still_loads() {
    let json = serde_json::json!({ "Tapped": { "object": 7, "for_teamwork": true } });
    let loaded: GameEvent = serde_json::from_value(json).expect("old save loads");
    assert_eq!(
        loaded,
        GameEvent::Tapped {
            object: ObjectId(7),
            paid_for: Some(TapCost::Teamwork),
            cost_of: None,
            cause: None,
            attacking: false,
            as_tapped: None,
        }
    );
    let plain = serde_json::json!({ "Tapped": { "object": 7, "for_teamwork": false } });
    let loaded: GameEvent = serde_json::from_value(plain).unwrap();
    assert!(matches!(loaded, GameEvent::Tapped { paid_for: None, .. }));
}

/// Saved before Roles (rule 303.7): a `CreateTokens` without
/// `attached_to` and a target spec without `optional_cost` (702.166d)
/// still load, as tokens entering unattached and a target always chosen.
#[test]
fn a_saved_token_creation_and_target_spec_from_before_roles_still_load() {
    let effect = Effect::create_tokens(
        CardDefinition::creature_token("Rat", &[Color::Black], &["Rat"], 1, 1),
        1,
    );
    let mut json = serde_json::to_value(&effect).unwrap();
    assert!(json["CreateTokens"].get("attached_to").is_none());
    json["CreateTokens"]
        .as_object_mut()
        .unwrap()
        .remove("attached_to");
    let loaded: Effect = serde_json::from_value(json).expect("old save loads");
    assert_eq!(loaded, effect);

    let spec = TargetSpec::creature();
    let json = serde_json::to_value(&spec).unwrap();
    assert!(json.get("optional_cost").is_none());
    let loaded: TargetSpec = serde_json::from_value(json).expect("old save loads");
    assert_eq!(loaded.optional_cost, None);
}

/// A `GameEvent::Tapped` saved before it recorded who tapped the permanent
/// (rule 701.26a) loads with no `cause`.
#[test]
fn a_saved_tap_without_who_tapped_it_still_loads() {
    let json = serde_json::json!({ "Tapped": { "object": 7 } });
    let loaded: GameEvent = serde_json::from_value(json).expect("old save loads");
    assert!(matches!(loaded, GameEvent::Tapped { cause: None, .. }));
}

/// Saved before Rooms (rule 709.5): a mana restriction without
/// `special_actions`, a cast without `half` and an object without
/// `unlocked` still load, as no special action, no half and no door.
#[test]
fn a_state_saved_before_rooms_still_loads() {
    let restriction: mtg_engine::mana::ManaRestriction = serde_json::from_value(
        serde_json::json!({ "spells": null, "abilities_of": null, "other_costs": true }),
    )
    .unwrap();
    assert!(restriction.special_actions.is_empty() && restriction.other_costs);
    let cast = GameAction::cast(P0, ObjectId(3)).build();
    let json = serde_json::to_value(&cast).unwrap();
    assert!(
        json["CastSpell"].get("half").is_none(),
        "not written when absent"
    );
    let loaded: GameAction = serde_json::from_value(json).unwrap();
    assert!(matches!(loaded, GameAction::CastSpell { half: None, .. }));
    let s = Scenario::new().battlefield(P0, &[BEAR_CUB]).build();
    let json = serde_json::to_string(&s).unwrap();
    assert!(!json.contains("\"unlocked\""));
    let loaded: GameState = serde_json::from_str(&json).unwrap();
    assert_eq!(loaded, s);
}

/// A Room on the battlefield with a door unlocked and a Room spell cast as
/// one half (rules 709.3b, 709.5c) round-trip through JSON.
#[test]
fn rooms_round_trip() {
    let s = Scenario::new()
        .battlefield(P0, &[SURGICAL_SUITE_HOSPITAL_ROOM])
        .unlocked(P0, &SURGICAL_SUITE_HOSPITAL_ROOM, &[SplitHalf::Right])
        .hand(P0, &[SMOKY_LOUNGE_MISTY_SALON])
        .mana(P0, ManaType::Red, 3)
        .build();
    let card = s.find_in_hand(P0, &SMOKY_LOUNGE_MISTY_SALON).unwrap();
    let s = act(&s, GameAction::cast(P0, card).half(SplitHalf::Left).build());
    let json = serde_json::to_string(&s).unwrap();
    let loaded: GameState = serde_json::from_str(&json).unwrap();
    assert_eq!(loaded, s);
}

/// An inline definition of a printed card saved with vocabulary that has
/// changed shape since (Agent Maria Hill's "TappedForTeamwork", now
/// `TappedToPay`) loads as the registry's card.
#[test]
fn an_inline_card_with_outdated_vocabulary_loads_as_the_printed_card() {
    let s = Scenario::new().battlefield(P0, &[AGENT_MARIA_HILL]).build();
    let hill = s.find_on_battlefield(P0, &AGENT_MARIA_HILL).unwrap();
    let json = saved_cards::with_definitions_inline(|| serde_json::to_string(&s).unwrap());
    let new_form = r#"{"TappedToPay":["Teamwork"]}"#;
    assert!(json.contains(new_form));
    let old = json.replace(new_form, r#""TappedForTeamwork""#);
    let loaded: GameState = serde_json::from_str(&old).expect("old save loads");
    assert_eq!(loaded, s);
    assert_eq!(
        *loaded.object(hill).unwrap().card,
        cards::card(&AGENT_MARIA_HILL).unwrap()
    );
}

/// A history saved before it recorded where its current group of events
/// begins (rule 603.10a) loads with the group starting at the turn's
/// first event.
#[test]
fn a_history_saved_without_its_group_start_still_loads() {
    let s = Scenario::new().battlefield(P0, &[BEAR_CUB]).build();
    let mut json = serde_json::to_value(&s).unwrap();
    json["history"]
        .as_object_mut()
        .unwrap()
        .remove("group_start");
    let loaded: GameState = serde_json::from_value(json).expect("old save loads");
    assert_eq!(loaded.history.group_start, 0);
}

/// A counter replacement saved before it could name players (rule 122.6), or
/// be about an effect's counters only (614.16), loads as one about
/// permanents only, whatever puts the counters.
#[test]
fn a_counter_replacement_saved_without_players_still_loads() {
    let json = serde_json::json!({ "CountersPut": { "on": { "zone": "Battlefield" }, "counter": null, "by": "You" } });
    let loaded: ProposedEvent = serde_json::from_value(json).expect("old save loads");
    assert!(matches!(
        loaded,
        ProposedEvent::CountersPut {
            on_players: None,
            by_effect: false,
            ..
        }
    ));
}

/// A "cast it if able" effect saved before it could limit the spell's mana
/// value (601.2b-c) loads with no limit, and one saved before it could make
/// the spell cost less (601.2f) with no reduction.
#[test]
fn a_cast_if_able_saved_without_a_mana_value_limit_still_loads() {
    let effect = serde_json::json!({ "CastIfAble": {
        "what": "LastMoved",
        "player": "Controller",
        "free": true,
        "optional": true,
    } });
    let loaded: Effect = serde_json::from_value(effect).expect("old save loads");
    assert!(matches!(
        loaded,
        Effect::CastIfAble {
            spell_max_mana_value: None,
            spells: None,
            less: 0,
            ..
        }
    ));
}

/// "Copy it. You may cast the copy", saved before the copy could have a cost
/// of its own (118.9), loads with none.
#[test]
fn a_cast_copy_saved_without_a_cost_still_loads() {
    let effect = serde_json::json!({ "CastCopyOf": { "what": "LastMoved", "free": true } });
    let loaded: Effect = serde_json::from_value(effect).expect("old save loads");
    assert!(matches!(
        loaded,
        Effect::CastCopyOf {
            less: 0,
            cost: None,
            ..
        }
    ));
}

/// A miracle trigger or decision saved when its cost was a plain mana cost
/// (before `OfferedCost`) loads as a miracle offer of that mana (rule
/// 702.94a).
#[test]
fn a_miracle_cost_saved_as_mana_still_loads() {
    let mana = serde_json::to_value(ManaCost::parse("{2}").unwrap()).unwrap();
    let effect = serde_json::json!({ "CastIfAble": {
        "what": "This",
        "player": "Controller",
        "free": false,
        "optional": true,
        "cost": mana,
    } });
    let loaded: Effect = serde_json::from_value(effect).expect("old save loads");
    let Effect::CastIfAble {
        cost: Some(cost), ..
    } = loaded
    else {
        panic!("not a CastIfAble with a cost: {loaded:?}");
    };
    assert_eq!(cost.alternative, AlternativeCost::Miracle);
    assert_eq!(cost.mana, ManaCost::parse("{2}").unwrap());
    assert!(cost.other.is_empty());
    let choice = serde_json::json!({ "CastIfAble": {
        "card": 7,
        "free": false,
        "optional": true,
        "cost": mana,
    } });
    let loaded: EffectChoice = serde_json::from_value(choice).expect("old save loads");
    assert!(matches!(
        loaded,
        EffectChoice::CastIfAble {
            cost: Some(mtg_engine::effect::OfferedCost {
                alternative: AlternativeCost::Miracle,
                ..
            }),
            ..
        }
    ));
}

/// A spell saved before it recorded which offspring costs were paid
/// (rule 702.175b) loads with none paid.
#[test]
fn costs_paid_saved_without_offspring_still_load() {
    let loaded: mtg_engine::object::CostsPaid =
        serde_json::from_value(serde_json::json!({ "optional_additional": true }))
            .expect("old save loads");
    assert_eq!(loaded.offspring, 0);
    assert!(loaded.optional_additional);
}

/// An activation cost reduction saved before it could name the targets it
/// applies to (rule 601.2f) loads as one for every activation.
#[test]
fn an_activation_cost_reduction_saved_without_targeting_still_loads() {
    let json = serde_json::json!({ "ActivationCostReduction": {
        "sources": { "zone": "Battlefield" },
        "amount": { "Fixed": 1 },
    } });
    let loaded: StaticAbility = serde_json::from_value(json).expect("old save loads");
    assert!(matches!(
        loaded,
        StaticAbility::ActivationCostReduction {
            targeting: None,
            ..
        }
    ));
}

/// A spell saved before it recorded how many Phyrexian symbols were paid
/// with life (rules 107.4f, 702.150a) loads with none.
#[test]
fn costs_paid_saved_without_phyrexian_life_still_load() {
    let loaded: mtg_engine::object::CostsPaid =
        serde_json::from_value(serde_json::json!({ "teamwork": true })).expect("old save loads");
    assert_eq!(loaded.phyrexian_life, 0);
    assert!(loaded.teamwork);
}

/// A new-targets choice saved before it said whether its entry is a fresh
/// copy (rule 707.10c) loads as a change of targets (115.7).
#[test]
fn a_new_targets_choice_saved_without_copy_still_loads() {
    let json = serde_json::json!({ "NewTargets": { "entry": 0, "specs": [] } });
    let loaded: EffectChoice = serde_json::from_value(json).expect("old save loads");
    assert!(matches!(
        loaded,
        EffectChoice::NewTargets {
            copy: false,
            must_change: false,
            ..
        }
    ));
}

/// A state saved before it kept the stack entries of spells that left the
/// stack (rules 608.2h / 707.10) loads with none.
#[test]
fn a_state_saved_without_left_stack_still_loads() {
    let s = Scenario::new().battlefield(P0, &[BEAR_CUB]).build();
    let mut json = serde_json::to_value(&s).unwrap();
    json.as_object_mut().unwrap().remove("left_stack");
    let loaded: GameState = serde_json::from_value(json).expect("old save loads");
    assert!(loaded.left_stack.is_empty());
}

/// A state saved before it kept the ability that's resolving (rule 608.2n)
/// loads with none.
#[test]
fn a_state_saved_without_a_resolving_ability_still_loads() {
    let s = Scenario::new().battlefield(P0, &[BEAR_CUB]).build();
    let json = serde_json::to_value(&s).unwrap();
    assert!(json.get("resolving_ability").is_none());
    let loaded: GameState = serde_json::from_value(json).expect("old save loads");
    assert!(loaded.resolving_ability.is_none());
}

/// A state saved before instructions put creatures onto the battlefield
/// attacking as one event (rule 508.4) loads with none in progress.
#[test]
fn a_state_saved_without_entering_attacking_still_loads() {
    let s = Scenario::new().battlefield(P0, &[BEAR_CUB]).build();
    let mut json = serde_json::to_value(&s).unwrap();
    json.as_object_mut().unwrap().remove("entering_attacking");
    let loaded: GameState = serde_json::from_value(json).expect("old save loads");
    assert!(loaded.entering_attacking.is_none());
}

/// A damage event saved before it recorded lifelink's gainer (rule
/// 702.15b) or the life lost to it (120.3a) loads without either.
#[test]
fn a_damage_event_saved_without_lifelink_still_loads() {
    let json = serde_json::json!({ "DamageDealt": { "source": 3, "player": 1, "amount": 2, "combat": true } });
    let loaded: GameEvent = serde_json::from_value(json).expect("old save loads");
    assert!(matches!(
        loaded,
        GameEvent::DamageDealt {
            lifelink: None,
            amount: 2,
            life_lost: 0,
            ..
        }
    ));
}

/// Saves from before battles (rule 310): objects and cards without a
/// protector or defense, attack events without their targets, damage
/// events without their sources, and decisions, effects and replacement
/// events without the new fields load with none.
#[test]
fn saves_from_before_battles_still_load() {
    let s = Scenario::new().battlefield(P0, &[GRIZZLY_BEARS]).build();
    let json = serde_json::to_string(&s).unwrap();
    assert!(!json.contains("protector") && !json.contains("defense"));
    let loaded: GameState = serde_json::from_str(&json).expect("old save loads");
    let bears = loaded.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(loaded.object(bears).unwrap().protector, None);
    assert_eq!(loaded, s);

    let old = serde_json::json!({ "Attacked": { "player": 0, "attackers": [4] } });
    let loaded: GameEvent = serde_json::from_value(old).expect("old event loads");
    assert!(matches!(loaded, GameEvent::Attacked { targets, .. } if targets.is_empty()));
    let old =
        serde_json::json!({ "RecipientDealtDamage": { "player": 1, "amount": 2, "combat": true } });
    let loaded: GameEvent = serde_json::from_value(old).expect("old event loads");
    assert!(
        matches!(loaded, GameEvent::RecipientDealtDamage { sources, .. } if sources.is_empty())
    );

    let old = serde_json::json!({ "ChoosePlayer": {
        "player": 0, "candidates": [1, 2], "object": 9, "resume_priority": 0, "chosen_player": true
    } });
    let loaded: Decision = serde_json::from_value(old).expect("old decision loads");
    assert!(matches!(
        loaded,
        Decision::ChoosePlayer {
            protector: false,
            chosen_player: true,
            ..
        }
    ));
    let old = serde_json::json!({ "CastIfAble": { "card": 5, "free": true, "optional": true } });
    let loaded: EffectChoice = serde_json::from_value(old).expect("old choice loads");
    assert!(matches!(
        loaded,
        EffectChoice::CastIfAble {
            transformed: false,
            face_down: false,
            ..
        }
    ));
    let old = serde_json::json!({ "CastIfAble": {
        "what": "This", "player": "Controller", "free": true, "optional": true
    } });
    let loaded: Effect = serde_json::from_value(old).expect("old effect loads");
    assert!(matches!(
        loaded,
        Effect::CastIfAble {
            transformed: false,
            face_down: false,
            spell_max_mana_value: None,
            spells: None,
            ..
        }
    ));
    let event = ProposedEvent::damage_dealt(ObjectFilter::in_zone(FilterZone::Any), None, None);
    let mut old = serde_json::to_value(&event).unwrap();
    assert!(old["DamageDealt"].get("to_player").is_none());
    old["DamageDealt"]
        .as_object_mut()
        .unwrap()
        .remove("to_player");
    let loaded: ProposedEvent = serde_json::from_value(old).expect("old event loads");
    assert_eq!(loaded, event);
}

/// Objects saved before `put_onto_battlefield_with` (rule 122.6a) have no
/// such field: they load with none, and an empty one isn't written.
#[test]
fn an_object_saved_before_entering_counters_still_loads() {
    let s = Scenario::new().battlefield(P0, &[GRIZZLY_BEARS]).build();
    let json = serde_json::to_string(&s).unwrap();
    assert!(!json.contains("put_onto_battlefield_with"));
    let loaded: GameState = serde_json::from_str(&json).expect("old save loads");
    let bears = loaded.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        loaded
            .object(bears)
            .unwrap()
            .put_onto_battlefield_with
            .is_empty()
    );
    assert_eq!(loaded, s);
}

/// Abilities, characteristic changes and spell-cast events saved before
/// "triggers only once" (603.2), "isn't a [type]" (613.1d) and the
/// permanent allowing an alternative cost (118.9) were recorded load with
/// none of them.
#[test]
fn saves_without_once_ever_lose_types_or_allowed_by_still_load() {
    let mut triggered = serde_json::to_value(Ability::triggered(
        Trigger::this_enters(),
        vec![],
        Effect::gain_life(1),
    ))
    .unwrap();
    assert!(triggered["Triggered"].get("once_ever").is_none());
    triggered["Triggered"]
        .as_object_mut()
        .unwrap()
        .remove("once_ever");
    let loaded: Ability = serde_json::from_value(triggered).expect("old save loads");
    let Ability::Triggered(t) = loaded else {
        panic!("not a triggered ability");
    };
    assert!(!t.once_ever);

    let changes = serde_json::to_value(CharacteristicChanges::default()).unwrap();
    assert!(
        changes.get("lose_types").is_none(),
        "not written when empty"
    );
    let loaded: CharacteristicChanges = serde_json::from_value(changes).expect("loads");
    assert!(loaded.lose_types.is_empty());

    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let mut json = serde_json::to_value(&s).unwrap();
    let mut found = false;
    for e in json["history"]["this_turn"].as_array_mut().unwrap() {
        if let Some(cast) = e.get_mut("SpellCast") {
            found = true;
            assert!(cast.get("allowed_by").is_none());
            cast.as_object_mut().unwrap().remove("allowed_by");
        }
    }
    assert!(found);
    let loaded: GameState = serde_json::from_value(json).expect("old save loads");
    assert_eq!(loaded, s);
}

/// Saved before plot as an effect (702.170c): an `ExileAsItResolves`
/// without `plotted` loads as not plotting, and a `Plot` action without
/// `ability` or `x` as the first plot ability with X = 0.
#[test]
fn plot_shapes_saved_before_plotting_effects_still_load() {
    let effect = Effect::ExileAsItResolves {
        spells: Objects::Target(0),
        counters: vec![],
        optional: false,
        plotted: false,
        if_you_do: None,
    };
    let json = serde_json::to_value(&effect).unwrap();
    assert!(json["ExileAsItResolves"].get("plotted").is_none());
    let loaded: Effect = serde_json::from_value(json).expect("old save loads");
    assert_eq!(loaded, effect);
    let old = serde_json::json!({
        "Plot": { "player": 0, "card": 7, "payment": serde_json::to_value(Payment::default()).unwrap() }
    });
    let loaded: GameAction = serde_json::from_value(old).expect("old action loads");
    assert_eq!(loaded, GameAction::plot(P0, ObjectId(7)).build());
}

/// A state saved before day and night (rule 732.1) loads as neither, and a
/// state at night keeps it.
#[test]
fn a_state_without_day_or_night_loads_as_neither() {
    let s = Scenario::new().build();
    let json = serde_json::to_value(&s).unwrap();
    assert!(json.get("day_night").is_none());
    let loaded: GameState = serde_json::from_value(json).unwrap();
    assert_eq!(loaded.day_night, None);
    let night = Scenario::new().day_night(DayNight::Night).build();
    let json = serde_json::to_value(&night).unwrap();
    let loaded: GameState = serde_json::from_value(json).unwrap();
    assert_eq!(loaded.day_night, Some(DayNight::Night));
}

/// A `PlayLand` saved before it had a face choice (rule 712.9) loads as
/// playing the front face, and a front-face play saves as it did.
#[test]
fn an_old_play_land_without_a_face_loads_as_the_front_face() {
    let old = serde_json::json!({ "PlayLand": { "player": 0, "card": 7 } });
    let loaded: GameAction = serde_json::from_value(old.clone()).expect("old action loads");
    assert_eq!(loaded, GameAction::play_land(P0, ObjectId(7)).build());
    assert_eq!(serde_json::to_value(&loaded).unwrap(), old);
    let back = GameAction::play_land(P0, ObjectId(7))
        .back_face(true)
        .build();
    let json = serde_json::to_value(&back).unwrap();
    assert_eq!(json["PlayLand"]["back_face"], true);
    assert_eq!(serde_json::from_value::<GameAction>(json).unwrap(), back);
}

/// A card saved inline when plot's cost was a bare mana cost (before
/// "its mana cost" plot, 613.1f) loads as the printed card.
#[test]
fn an_inline_card_with_the_old_plot_cost_loads_as_the_printed_card() {
    let s = Scenario::new().hand(P0, &[SLICKSHOT_SHOW_OFF]).build();
    let card = s.player(P0).hand[0];
    let json = saved_cards::with_definitions_inline(|| serde_json::to_string(&s).unwrap());
    assert!(json.contains(r#"{"Plot":{"Mana":"#));
    // Rewrite the plot ability's value from {"Mana": cost} to cost.
    let mut v: serde_json::Value = serde_json::from_str(&json).unwrap();
    let abilities = v["objects"][card.0.to_string()]["card"]["abilities"]
        .as_array_mut()
        .unwrap();
    for a in abilities {
        if let Some(plot) = a.get_mut("Plot") {
            *plot = plot["Mana"].clone();
        }
    }
    let loaded: GameState = serde_json::from_value(v).expect("old save loads");
    assert_eq!(
        *loaded.object(card).unwrap().card,
        cards::card(&SLICKSHOT_SHOW_OFF).unwrap()
    );
}

/// Cost shapes saved before collect evidence (701.59): an activation cost
/// reduction without `min_mana`, an allowed alternative cost without
/// `other`, and a pay-cost decision without `collect_evidence` / `exile`.
#[test]
fn cost_shapes_saved_before_collect_evidence_still_load() {
    let reduction =
        StaticAbility::activation_cost_reduction(ObjectFilter::permanent(), Amount::Fixed(1));
    let json = serde_json::to_value(&reduction).unwrap();
    assert!(json["ActivationCostReduction"].get("min_mana").is_none());
    assert_eq!(
        serde_json::from_value::<StaticAbility>(json).unwrap(),
        reduction
    );
    let alternative = StaticAbility::SpellAlternativeCost {
        spells: ObjectFilter::spell(),
        cost: ManaCost::parse("{0}").unwrap(),
        once_each_turn: true,
        casters: mtg_engine::ability::Who::You,
        x_is: None,
        other: vec![],
        as_though_flash: false,
    };
    let json = serde_json::to_value(&alternative).unwrap();
    assert!(json["SpellAlternativeCost"].get("other").is_none());
    assert_eq!(
        serde_json::from_value::<StaticAbility>(json).unwrap(),
        alternative
    );
    let choice = EffectChoice::PayCost {
        mana: ManaCost::parse("{2}").unwrap(),
        life: 0,
        then: None,
        otherwise: None,
        waterbend: false,
        exile_from_graveyard: 0,
        collect_evidence: None,
        exile: vec![],
        sacrifice: vec![],
        sacrifice_count: 1,
        wanted: None,
        perform: vec![],
        discard: 0,
        x_color: None,
        any_number_of_times: false,
    };
    let json = serde_json::to_value(&choice).unwrap();
    // Saves from before the "and discard" part load with nothing to
    // discard.
    assert!(json["PayCost"].get("discard").is_none());
    assert!(json["PayCost"].get("collect_evidence").is_none());
    // Saves from before "any amount of {R}" load with an X any mana pays.
    assert!(json["PayCost"].get("x_color").is_none());
    assert!(json["PayCost"].get("exile").is_none());
    // Saves from before the "and sacrifice" part load with nothing to
    // sacrifice.
    assert!(json["PayCost"].get("sacrifice").is_none());
    assert!(json["PayCost"].get("sacrifice_count").is_none());
    assert!(json["PayCost"].get("perform").is_none());
    assert_eq!(
        serde_json::from_value::<EffectChoice>(json).unwrap(),
        choice
    );
}

/// Saves from before tokens entering with counters (122.6a), backup
/// abilities (702.165a), the creatures that convoked a spell (702.51c) and
/// the controller of a permanent counters were put on (122.6) load without
/// them.
#[test]
fn saves_before_entering_counters_backup_convoked_and_counter_controllers_still_load() {
    let json = serde_json::json!({ "CreateTokens": {
        "player": "Controller",
        "token": serde_json::to_value(CardDefinition::creature_token("Cat", &[], &["Cat"], 1, 1)).unwrap(),
        "count": { "Fixed": 1 },
        "tapped": false
    } });
    let loaded: Effect = serde_json::from_value(json).expect("old save loads");
    assert!(matches!(loaded, Effect::CreateTokens { counters, .. } if counters.is_empty()));

    let json = serde_json::json!({ "Targeted": { "object": 3, "by": 4, "player": 0 } });
    let loaded: GameEvent = serde_json::from_value(json).expect("old save loads");
    assert!(matches!(
        loaded,
        GameEvent::Targeted {
            by_backup: false,
            by_activated: false,
            creature_of: None,
            ..
        }
    ));

    let json = serde_json::json!({ "CountersPut": {
        "object": 3, "counter": "PlusOnePlusOne", "count": 1, "by": 0, "total": 1
    } });
    let loaded: GameEvent = serde_json::from_value(json).expect("old save loads");
    assert!(matches!(
        loaded,
        GameEvent::CountersPut {
            controller: None,
            ..
        }
    ));

    let loaded: mtg_engine::object::CostsPaid =
        serde_json::from_value(serde_json::json!({ "teamwork": true })).expect("old save loads");
    assert!(loaded.convoked.is_empty());

    // A triggered ability that isn't backup writes no flag, so an old one
    // reads the same.
    let ability = Ability::when_enters(Effect::draw(1));
    let json = serde_json::to_string(&ability).unwrap();
    assert!(!json.contains("backup"));
    let loaded: Ability = serde_json::from_str(&json).unwrap();
    assert_eq!(loaded, ability);
}

/// A play permission saved before discover's "if the resulting spell's mana
/// value is N or less" (`spell_max_mana_value`) still loads, with no limit;
/// one with the limit round-trips.
#[test]
fn a_play_permission_saved_before_the_spell_mana_value_limit_still_loads() {
    let mut s = Scenario::new().exile(P0, &[BEAR_CUB]).build();
    let cub = s.exile[0];
    s.play_permissions.push(mtg_engine::state::PlayPermission {
        extra_mana: None,
        player: P0,
        card: cub,
        until: mtg_engine::effect::PlayUntil::EndOfTurn,
        granted_on_turn: 1,
        granted_by: None,
        free: true,
        cast_only: true,
        any_mana: false,
        any_color: false,
        colorless_as_any_color: false,
        extra_generic: 0,
        extra_generic_unless_targets: None,
        lands_enter_tapped: false,
        permanents_enter_tapped: false,
        exiled_instead_of_graveyard: false,
        life_for_mana_value: false,
        waterbend_for_mana_value: false,
        condition: None,
        group: None,
        group_plays: 1,
        spell_max_mana_value: Some(3),
        library_bottom_instead_of_graveyard: false,
        spells: None,
        source: None,
        generic_reduction: 0,
        one_of_each_type: vec![],
        while_resolving: false,
    });
    let mut json = serde_json::to_value(&s).unwrap();
    assert_eq!(json["play_permissions"][0]["spell_max_mana_value"], 3);
    let loaded: GameState = serde_json::from_value(json.clone()).expect("new state loads");
    assert_eq!(loaded, s);
    json["play_permissions"][0]
        .as_object_mut()
        .unwrap()
        .remove("spell_max_mana_value");
    let loaded: GameState = serde_json::from_value(json).expect("old state loads");
    assert_eq!(loaded.play_permissions[0].spell_max_mana_value, None);
}

/// `Effect::PoisonCounters::count` became an `Amount` ("a number of poison
/// counters equal to the difference"); a save with the plain number loads
/// as that fixed number.
#[test]
fn a_poison_counter_count_saved_as_a_number_still_loads() {
    let old = serde_json::json!({ "PoisonCounters": { "player": "EachOpponent", "count": 2 } });
    let loaded: Effect = serde_json::from_value(old).expect("the old count loads");
    assert_eq!(loaded, Effect::poison_counters(PlayerRef::EachOpponent, 2));
}

/// Saves from before craft (702.167), the attack's defending players, gained
/// abilities "once each turn" and granted triggers' granter still load: the
/// new fields default to none.
#[test]
fn saves_before_craft_defenders_and_granted_triggers_still_load() {
    let attacked = serde_json::json!({ "Attacked": {
        "player": 0, "attackers": [5], "targets": [{ "Player": 1 }]
    } });
    let loaded: GameEvent = serde_json::from_value(attacked).expect("an old attack loads");
    assert!(matches!(loaded, GameEvent::Attacked { ref defenders, .. } if defenders.is_empty()));
    let moved = serde_json::json!({ "ZoneChange": {
        "object": 7, "from": "Battlefield", "to": "Exile", "player": 0
    } });
    let loaded: GameEvent = serde_json::from_value(moved).expect("an old zone change loads");
    assert!(matches!(
        loaded,
        GameEvent::ZoneChange { crafting: None, .. }
    ));
    let has = StaticAbility::has_abilities_of(ObjectFilter::card_in_graveyard(), true);
    let mut json = serde_json::to_value(&has).unwrap();
    assert!(json["HasAbilitiesOf"].get("once_each_turn").is_none());
    json["HasAbilitiesOf"]["triggered"] = serde_json::json!(false);
    let loaded: StaticAbility = serde_json::from_value(json).expect("an old static loads");
    assert_eq!(
        loaded,
        StaticAbility::has_abilities_of(ObjectFilter::card_in_graveyard(), false)
    );
    // An object saved without `crafted_with` loads with none.
    let s = Scenario::new().battlefield(P0, &[BEAR_CUB]).build();
    let mut json = serde_json::to_value(&s).unwrap();
    let loaded: GameState = serde_json::from_value(json.clone()).expect("the state loads");
    assert_eq!(loaded, s);
    for (_, o) in json["objects"].as_object_mut().unwrap().iter_mut() {
        if let Some(o) = o.as_object_mut() {
            o.remove("crafted_with");
        }
    }
    let loaded: GameState = serde_json::from_value(json).expect("an old state loads");
    assert!(loaded.objects.values().all(|o| o.crafted_with.is_empty()));
}

/// A permanent saved before the solved designation (rule 720.3b) existed
/// loads unsolved; a solved one round-trips.
#[test]
fn an_object_saved_before_the_solved_designation_still_loads() {
    let s = Scenario::new().battlefield(P0, &[GRIZZLY_BEARS]).build();
    let json = serde_json::to_string(&s).unwrap();
    assert!(!json.contains("\"solved\""));
    let loaded: GameState = serde_json::from_str(&json).expect("old save loads");
    let bears = loaded.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!loaded.object(bears).unwrap().solved);
    assert_eq!(loaded, s);

    let mut solved = s.clone();
    solved.object_mut(bears).unwrap().solved = true;
    let json = serde_json::to_string(&solved).unwrap();
    let loaded: GameState = serde_json::from_str(&json).expect("new save loads");
    assert_eq!(loaded, solved);
}

/// An object saved before secret choices (rules 607.2d / 608.2d) loads with
/// its choices public; a secret one round-trips.
#[test]
fn an_object_saved_before_secret_choices_still_loads() {
    let s = Scenario::new().battlefield(P0, &[GRIZZLY_BEARS]).build();
    let json = serde_json::to_string(&s).unwrap();
    assert!(!json.contains("chosen_secretly_by"));
    let loaded: GameState = serde_json::from_str(&json).expect("old save loads");
    let bears = loaded.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(loaded.object(bears).unwrap().chosen_secretly_by, None);

    let mut secret = s.clone();
    let o = secret.object_mut(bears).unwrap();
    o.chosen_creature_type = Some("Goblin".into());
    o.chosen_secretly_by = Some(P0);
    let json = serde_json::to_string(&secret).unwrap();
    let loaded: GameState = serde_json::from_str(&json).expect("new save loads");
    assert_eq!(loaded, secret);
}

/// A damage event saved before it recorded its source's controller (rules
/// 108.4 / 110.2) loads without one.
#[test]
fn a_damage_event_saved_without_its_source_controller_still_loads() {
    let json = serde_json::json!({ "DamageDealt": { "source": 3, "object": 5, "amount": 1, "combat": false } });
    let loaded: GameEvent = serde_json::from_value(json).expect("old save loads");
    assert!(matches!(
        loaded,
        GameEvent::DamageDealt {
            source_controller: None,
            amount: 1,
            ..
        }
    ));
}

/// A damage event saved before it recorded the damaged permanent's
/// controller (rule 110.2) loads without one.
#[test]
fn a_damage_event_saved_without_the_damaged_permanents_controller_still_loads() {
    let json = serde_json::json!({ "DamageDealt": { "source": 3, "object": 5, "amount": 4, "combat": false, "excess": true } });
    let loaded: GameEvent = serde_json::from_value(json).expect("old save loads");
    assert!(matches!(
        loaded,
        GameEvent::DamageDealt {
            object_controller: None,
            excess: true,
            ..
        }
    ));
}

/// "Spend mana as though it were mana of any color" saved before it could
/// be limited to some spells (rule 609.4b) loads applying to every cost.
#[test]
fn spend_mana_as_though_saved_without_spells_still_loads() {
    let old = serde_json::json!({ "SpendManaAsThough": { "mana": "White", "as_color": "Red" } });
    let loaded: StaticAbility = serde_json::from_value(old).expect("old save loads");
    assert_eq!(
        loaded,
        StaticAbility::spend_mana_as_though(Some(Color::White), Some(Color::Red))
    );
    let any: StaticAbility =
        serde_json::from_value(serde_json::json!({ "SpendManaAsThough": {} })).unwrap();
    assert_eq!(any, StaticAbility::spend_mana_as_though(None, None));
}

/// `ManaProduce::AnyCombination` gained `colors_of` ("of its colors"): a
/// save without it is any of its options.
#[test]
fn a_mana_combination_saved_without_colors_of_still_loads() {
    let old = serde_json::json!({ "AnyCombination": { "count": { "Fixed": 2 } } });
    let loaded: ManaProduce = serde_json::from_value(old).expect("the old combination loads");
    assert_eq!(loaded, ManaProduce::any_combination(Amount::Fixed(2)));
}

/// `Effect::SearchLibraryAndOutsideGame` gained `library` and `graveyard`,
/// `EffectChoice::SearchWithOutsideGame` `graveyard` and `shuffle`: saves
/// without them search (and shuffle) the library and no graveyard.
#[test]
fn a_search_with_outside_the_game_saved_before_graveyards_still_loads() {
    let old = serde_json::json!({ "SearchLibraryAndOutsideGame": {
        "filter": serde_json::to_value(ObjectFilter::card_in_library()).unwrap(),
        "count": 4, "different_names": true, "chooser": "EachOpponent", "to_hand": 2
    } });
    let loaded: Effect = serde_json::from_value(old).expect("the old search loads");
    assert_eq!(
        loaded,
        Effect::search_library_and_outside_game(
            ObjectFilter::card_in_library(),
            4,
            true,
            PlayerRef::EachOpponent,
            2
        )
    );
    let old = serde_json::json!({ "SearchWithOutsideGame": {
        "player": 0, "library": [], "outside": [1], "found": [], "count": 1,
        "different_names": false, "chooser": 0, "to_hand": 1
    } });
    let loaded: EffectChoice = serde_json::from_value(old).expect("the old choice loads");
    let EffectChoice::SearchWithOutsideGame {
        graveyard, shuffle, ..
    } = loaded
    else {
        panic!("{loaded:?}")
    };
    assert!(graveyard.is_empty());
    assert!(shuffle);
}

/// `PlayTerms` (and `PlayPermission`) gained
/// `library_bottom_instead_of_graveyard` and `spells`, `StaticAbility::MayPlay`
/// `exiled_instead_of_graveyard`: saves without them have no such rider.
#[test]
fn play_permissions_saved_before_their_new_riders_still_load() {
    let old = serde_json::json!({
        "player": null, "any_mana": false, "extra_generic": 0, "lands_enter_tapped": false
    });
    let loaded: PlayTerms = serde_json::from_value(old).expect("old terms load");
    assert_eq!(loaded, PlayTerms::default());
    let st = StaticAbility::MayPlay {
        filter: ObjectFilter::card_in_graveyard(),
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
        exiled_instead_of_graveyard: false,
    };
    let json = serde_json::to_value(&st).unwrap();
    assert!(json["MayPlay"].get("exiled_instead_of_graveyard").is_none());
    let loaded: StaticAbility = serde_json::from_value(json).expect("old static loads");
    assert_eq!(loaded, st);
}

/// `StaticAbility::SpendAsThoughAnyColor::mana` became optional (`None`:
/// any mana): a save with a color loads as that color.
#[test]
fn spend_as_though_any_color_saved_with_a_color_still_loads() {
    let old = serde_json::json!({ "SpendAsThoughAnyColor": {
        "mana": "Blue",
        "abilities_of": serde_json::to_value(ObjectFilter::attached_self()).unwrap()
    } });
    let loaded: StaticAbility = serde_json::from_value(old).expect("the old static loads");
    assert_eq!(
        loaded,
        StaticAbility::SpendAsThoughAnyColor {
            mana: Some(Color::Blue),
            abilities_of: ObjectFilter::attached_self(),
            any_type: false,
        }
    );
}

/// `History` gained `since_turn_of` ("since your last turn"): a state saved
/// without it loads, and reads the previous turn and this one.
#[test]
fn a_history_saved_without_since_turn_of_still_loads() {
    let s = Scenario::new().build();
    let mut json = serde_json::to_value(&s).unwrap();
    json["history"]
        .as_object_mut()
        .unwrap()
        .remove("since_turn_of");
    let loaded: GameState = serde_json::from_value(json).expect("old state loads");
    assert!(loaded.history.since_turn_of.is_empty());
}

/// A damage event saved before it recorded its source as it dealt the
/// damage (rules 700.1, 603.10) loads without it, and is judged by the
/// source now.
#[test]
fn a_damage_event_saved_without_its_source_as_dealt_still_loads() {
    let json = serde_json::json!({ "DamageDealt": { "source": 3, "player": 1, "amount": 2, "combat": false, "source_controller": 0 } });
    let loaded: GameEvent = serde_json::from_value(json).expect("old save loads");
    assert!(matches!(
        loaded,
        GameEvent::DamageDealt {
            source_as_dealt: None,
            amount: 2,
            ..
        }
    ));
}

/// `CopyExceptions` gained `enters_tapped` ("enter tapped as a copy", rules
/// 614.1c, 707.9e): a save without it enters untapped.
#[test]
fn copy_exceptions_saved_without_enters_tapped_still_load() {
    let old = serde_json::json!({ "name": null, "power_toughness": null, "add_types": [], "add_subtypes": ["Cave"] });
    let loaded: CopyExceptions = serde_json::from_value(old).expect("old save loads");
    assert!(!loaded.enters_tapped);
    assert_eq!(loaded.add_subtypes, vec!["Cave".to_string()]);
}

/// `Effect::PutOntoBattlefieldTransformedUnder` gained `tapped` ("return it
/// tapped and transformed", rule 110.5b): a save without it enters
/// untapped.
#[test]
fn a_transformed_return_saved_without_tapped_still_loads() {
    let old = serde_json::json!({ "PutOntoBattlefieldTransformedUnder": { "what": "This", "under": "OwnerOfThis" } });
    let loaded: Effect = serde_json::from_value(old).expect("old save loads");
    assert_eq!(
        loaded,
        Effect::put_onto_battlefield_transformed(Objects::This, PlayerRef::OwnerOfThis, None)
    );
}

/// `StaticAbility::HasAbilitiesOf` gained `to` (abilities given to other
/// objects): a save without it loads as the object's own.
#[test]
fn has_abilities_of_saved_without_a_recipient_still_loads() {
    let from = ObjectFilter::card_in_graveyard();
    let old = serde_json::json!({ "HasAbilitiesOf": {
        "from": serde_json::to_value(&from).unwrap(),
        "triggered": false
    } });
    let loaded: StaticAbility = serde_json::from_value(old).expect("the old static loads");
    assert_eq!(loaded, StaticAbility::has_abilities_of(from, false));
}

/// `TurnFaceUp` gained `x` (rule 702.168e: X in a disguise cost): an action
/// saved without it loads with X = 0, and X = 0 isn't written.
#[test]
fn a_turn_face_up_saved_before_x_still_loads() {
    let action = GameAction::turn_face_up(P0, ObjectId(7)).build();
    let json = serde_json::to_value(&action).unwrap();
    assert!(json["TurnFaceUp"].get("x").is_none(), "not written when 0");
    let loaded: GameAction = serde_json::from_value(json).expect("the old action loads");
    assert!(matches!(loaded, GameAction::TurnFaceUp { x: 0, .. }));
}

/// `PutOntoBattlefieldFaceDown` gained `under` ("under its owner's
/// control", rule 110.2a): an effect saved without it loads as the effect's
/// controller's, and `None` isn't written.
#[test]
fn a_face_down_put_saved_before_under_still_loads() {
    let effect = Effect::cloak(Objects::This);
    let json = serde_json::to_value(&effect).unwrap();
    assert!(
        json["PutOntoBattlefieldFaceDown"].get("under").is_none(),
        "not written when absent"
    );
    let loaded: Effect = serde_json::from_value(json).expect("the old effect loads");
    assert!(matches!(
        loaded,
        Effect::PutOntoBattlefieldFaceDown { under: None, .. }
    ));
}

/// A resolution paused for a choice, saved before the context recorded
/// the targets as chosen (`ResolutionContext::chosen_targets`, rule
/// 115.1), still loads, with none recorded.
#[test]
fn a_paused_resolution_saved_before_chosen_targets_still_loads() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 1)
        .hand(P0, &[MIND_ROT])
        .hand(P1, &[ISLAND, FOREST, MOUNTAIN])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MIND_ROT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.paused_resolution.is_some(), "paused for the discard");
    let mut json = serde_json::to_value(&s).unwrap();
    let ctx = &mut json["paused_resolution"]["ctx"];
    assert!(ctx["chosen_targets"].is_array());
    ctx.as_object_mut().unwrap().remove("chosen_targets");
    let loaded: GameState = serde_json::from_value(json.clone()).expect("old save loads");
    assert!(
        loaded
            .paused_resolution
            .as_ref()
            .unwrap()
            .ctx
            .chosen_targets
            .is_empty()
    );
    assert_eq!(serde_json::to_value(&loaded).unwrap(), json);
}

/// An activated ability saved before `modes_once` ("choose one that hasn't
/// been chosen", rule 700.2) loads as an ordinary modal ability.
#[test]
fn an_activated_ability_saved_before_modes_once_still_loads() {
    let ability = Ability::Activated(ActivatedAbility {
        modes: vec![SpellMode::new(vec![], Effect::seq(vec![]))],
        ..ActivatedAbility::new(vec![], vec![], Effect::seq(vec![]))
    });
    let once = serde_json::to_value(ability.clone().modes_once()).unwrap();
    assert_eq!(once["Activated"]["modes_once"], true);
    let mut old = once.clone();
    old["Activated"]
        .as_object_mut()
        .unwrap()
        .remove("modes_once");
    let loaded: Ability = serde_json::from_value(old).expect("old save loads");
    assert_eq!(loaded, ability);
}

/// An "each player sacrifices" resolution paused for a choice, saved before
/// the choices were gathered to be sacrificed together
/// (`ResolutionContext::simultaneous`, rule 101.4), still loads and
/// finishes, each player sacrificing as they choose.
#[test]
fn a_paused_sacrifice_saved_before_sacrifice_batch_still_loads() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[ABYSSAL_GORESTALKER])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &ABYSSAL_GORESTALKER,
        vec![],
        Payment::from_pool(),
    )));
    let mut json = serde_json::to_value(&s).unwrap();
    let ctx = &mut json["paused_resolution"]["ctx"];
    assert!(ctx["simultaneous"].is_object());
    ctx.as_object_mut().unwrap().remove("simultaneous");
    let loaded: GameState = serde_json::from_value(json).expect("old save loads");
    let bears = loaded.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = loaded.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let done = choose(&loaded, P0, vec![bears, lions]);
    assert!(done.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(done.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// An "each player sacrifices" resolution paused for a choice, saved while
/// the gathered choices were `sacrifice_batch` (with no action, rule
/// 101.4), loads as a batch of sacrifices and finishes them together.
#[test]
fn a_paused_sacrifice_batch_saved_before_discards_were_gathered_still_loads() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[ABYSSAL_GORESTALKER])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &ABYSSAL_GORESTALKER,
        vec![],
        Payment::from_pool(),
    )));
    let mut json = serde_json::to_value(&s).unwrap();
    let ctx = json["paused_resolution"]["ctx"].as_object_mut().unwrap();
    let mut batch = ctx.remove("simultaneous").unwrap();
    assert_eq!(batch["action"], "Sacrifice");
    batch.as_object_mut().unwrap().remove("action");
    ctx.insert("sacrifice_batch".into(), batch);
    let loaded: GameState = serde_json::from_value(json).expect("old save loads");
    assert_eq!(loaded, s);
    let bears = loaded.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = loaded.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let done = choose(&loaded, P0, vec![bears, lions]);
    assert!(done.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

/// States saved before library cards could be known (`GameObject::known_to`)
/// have no `known_to`: they load with nobody knowing anything, and a known
/// card round-trips.
#[test]
fn a_state_saved_before_known_library_cards_still_loads() {
    let scry = CardDefinition::sorcery(OracleId::new("test-scry-save"), "Test Scry", "{0}")
        .spell(vec![], Effect::scry(2));
    let s = Scenario::new()
        .card_in_hand(PlayerId(0), scry)
        .library(PlayerId(0), &[MOUNTAIN, ISLAND, FOREST])
        .build();
    let card = s.find_in_hand_named(PlayerId(0), "Test Scry").unwrap();
    let s = resolve_top(&cast_from(&s, PlayerId(0), card, vec![], Payment::default()).unwrap());
    let s = keep_all(&s);
    let top = s.player(PlayerId(0)).library[0];
    assert!(s.knows(top, PlayerId(0)));
    let mut json: serde_json::Value = serde_json::to_value(&s).unwrap();
    let key = top.0.to_string();
    let object = json["objects"][&key].as_object_mut().unwrap();
    assert!(object.remove("known_to").is_some(), "written when known");
    let loaded: GameState = serde_json::from_value(json).expect("an old save loads");
    assert!(!loaded.knows(top, PlayerId(0)));
    let back: GameState = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!(back, s);
}

/// A resolution paused for a choice, saved before the context kept the
/// resolving ability's text (`ResolutionContext::text`), still loads,
/// with no text.
#[test]
fn a_paused_resolution_saved_before_its_text_still_loads() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 1)
        .hand(P0, &[FOUNTAINPORT_BELL])
        .library(P0, &[ISLAND])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &FOUNTAINPORT_BELL,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.paused_resolution.is_some(), "paused for \"you may\"");
    let mut json = serde_json::to_value(&s).unwrap();
    let ctx = json["paused_resolution"]["ctx"].as_object_mut().unwrap();
    assert!(ctx.remove("text").is_some());
    let loaded: GameState = serde_json::from_value(json.clone()).expect("old save loads");
    assert_eq!(loaded.paused_resolution.as_ref().unwrap().ctx.text, None);
    assert_eq!(serde_json::to_value(&loaded).unwrap(), json);
}

/// A paused resolution saved before it recorded where a mode's targets
/// start (`target_window_start`, for `Objects::TargetAsChosen`, rule
/// 608.2b) loads with them starting at the first; a non-zero start round
/// trips.
#[test]
fn a_paused_resolution_saved_before_its_target_window_start_still_loads() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 1)
        .hand(P0, &[FOUNTAINPORT_BELL])
        .library(P0, &[ISLAND])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &FOUNTAINPORT_BELL,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.paused_resolution.is_some(), "paused for \"you may\"");
    let json = serde_json::to_value(&s).unwrap();
    let ctx = json["paused_resolution"]["ctx"].as_object().unwrap();
    assert!(!ctx.contains_key("target_window_start"), "not written at 0");
    let loaded: GameState = serde_json::from_value(json).expect("old save loads");
    assert_eq!(
        loaded
            .paused_resolution
            .as_ref()
            .unwrap()
            .ctx
            .target_window_start,
        0
    );
    let mut s = loaded;
    s.paused_resolution
        .as_mut()
        .unwrap()
        .ctx
        .target_window_start = 2;
    let back: GameState = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!(back, s);
}

/// A new-targets choice saved before it carried the current targets loads
/// with none.
#[test]
fn a_new_targets_choice_saved_without_current_targets_still_loads() {
    let choice = serde_json::json!({ "NewTargets": { "entry": 0, "specs": [], "copy": true } });
    let loaded: EffectChoice = serde_json::from_value(choice).expect("old save loads");
    assert!(matches!(
        loaded,
        EffectChoice::NewTargets { current, copy: true, .. } if current.is_empty()
    ));
}

/// A state saved while the decision's words were kept in it (a
/// `pending_description` in English) still loads: the words are now the
/// query's (`queries::pending_description`), the saved ones are ignored.
/// So do a "you may" saved with its words (`description`, now the
/// ability's `text`) and an optional replacement saved with its words
/// (`description`, `options`, now read from the ability).
#[test]
fn a_state_saved_with_decision_words_still_loads() {
    let s = Scenario::new().battlefield(P0, &[BEAR_CUB]).build();
    let s = advance_until(&s, |s| s.pending.is_some());
    let mut json = serde_json::to_value(&s).unwrap();
    assert!(json.get("pending_description").is_none());
    json.as_object_mut().unwrap().insert(
        "pending_description".into(),
        serde_json::json!({ "source": "Bear Cub", "text": "Declare attackers" }),
    );
    let loaded: GameState = serde_json::from_value(json).expect("old save loads");
    assert_eq!(loaded, s);
    assert_eq!(
        queries::pending_description(&loaded),
        queries::pending_description(&s)
    );
    let optional = serde_json::json!({ "Optional": {
        "description": "Draw a card",
        "effect": serde_json::to_value(Effect::draw(1)).unwrap(),
    } });
    let loaded: EffectChoice = serde_json::from_value(optional).expect("old save loads");
    assert!(matches!(loaded, EffectChoice::Optional { text: None, .. }));
    let replacement = serde_json::json!({ "ApplyReplacement": {
        "source": 3,
        "ability": 1,
        "description": "Jinnie Fay: create other tokens instead",
        "options": ["create that many 2/2 Cat tokens instead"],
    } });
    let loaded: EffectChoice = serde_json::from_value(replacement).expect("old save loads");
    assert!(matches!(
        loaded,
        EffectChoice::ApplyReplacement { ability: 1, .. }
    ));
}

/// A prototyped permanent (rule 719.3b) round-trips: saved compactly its
/// changed definition is inline and marked, and in the form a client reads
/// (every definition inline, unmarked) it loads back prototyped, not as
/// the printed card.
#[test]
fn a_prototyped_permanent_round_trips_through_json() {
    let s = Scenario::new()
        .hand(P0, &[AUTONOMOUS_ASSEMBLER])
        .mana(P0, ManaType::White, 2)
        .build();
    let card = s.find_in_hand(P0, &AUTONOMOUS_ASSEMBLER).unwrap();
    let s = resolve_top(&act(&s, GameAction::cast(P0, card).prototyped().build()));
    let assembler = s.find_on_battlefield(P0, &AUTONOMOUS_ASSEMBLER).unwrap();
    assert_eq!(saved_card(&s, assembler)["inline"], true);
    let back: GameState = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!(back, s);
    let json = saved_cards::with_definitions_inline(|| serde_json::to_value(&s).unwrap());
    let back: GameState = serde_json::from_value(json).unwrap();
    assert_eq!(back, s);
    assert_eq!(
        (back.power(assembler), back.toughness(assembler)),
        (Some(2), Some(2))
    );
}

/// Saves from before prototype (a cast with no `prototyped`, cards and copy
/// exceptions with no prototype fields) still load: the fields default to
/// a normal cast and no prototype, and aren't written when they're that.
#[test]
fn a_state_saved_before_prototype_still_loads() {
    let s = Scenario::new()
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let card = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let action = GameAction::cast(P0, card).build();
    let json = serde_json::to_value(&action).unwrap();
    assert!(json["CastSpell"].get("prototyped").is_none());
    let loaded: GameAction = serde_json::from_value(json).unwrap();
    assert_eq!(loaded, action);
    let s = act(&s, action);
    let text = serde_json::to_string(&saved_cards::with_definitions_inline(|| {
        serde_json::to_value(&s).unwrap()
    }))
    .unwrap();
    for field in ["prototype", "is_prototyped", "own_power_toughness"] {
        assert!(!text.contains(&format!("\"{field}\"")), "{field} written");
    }
    let loaded: GameState = serde_json::from_str(&text).unwrap();
    assert_eq!(loaded, s);
}

/// `Effect::CastIfAble::spell_max_mana_value` became an `Amount` ("with
/// mana value less than or equal to the damage dealt"); a save with the
/// plain number loads as that fixed number.
#[test]
fn a_cast_if_able_mana_value_limit_saved_as_a_number_still_loads() {
    let old = serde_json::json!({ "CastIfAble": {
        "what": "LastMoved",
        "player": "Controller",
        "free": true,
        "optional": true,
        "spell_max_mana_value": 4
    } });
    let loaded: Effect = serde_json::from_value(old).expect("the old limit loads");
    let Effect::CastIfAble {
        spell_max_mana_value,
        ..
    } = &loaded
    else {
        panic!("{loaded:?}")
    };
    assert_eq!(*spell_max_mana_value, Some(Amount::Fixed(4)));
    let back: Effect = serde_json::from_value(serde_json::to_value(&loaded).unwrap()).unwrap();
    assert_eq!(back, loaded);
}

/// `Cost::RemoveCountersFrom::count` became an `Amount` ("remove X
/// loyalty counters from among planeswalkers you control"); a save with
/// the plain number loads as that fixed number.
#[test]
fn a_remove_counters_from_count_saved_as_a_number_still_loads() {
    let old = serde_json::json!({ "RemoveCountersFrom": {
        "from": serde_json::to_value(ObjectFilter::attached_self()).unwrap(),
        "count": 2
    } });
    let loaded: Cost = serde_json::from_value(old).expect("the old count loads");
    let Cost::RemoveCountersFrom { count, .. } = &loaded else {
        panic!("{loaded:?}")
    };
    assert_eq!(*count, Amount::Fixed(2));
    let back: Cost = serde_json::from_value(serde_json::to_value(&loaded).unwrap()).unwrap();
    assert_eq!(back, loaded);
}

/// Blitz (702.152a) adds `AlternativeCost::Blitz` and `Ability::Blitz`; a
/// blitzed permanent round-trips.
#[test]
fn a_blitzed_permanent_round_trips_through_json() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP; 4])
        .hand(P0, &[NIGHT_CLUBBER])
        .build();
    let card = s.find_in_hand(P0, &NIGHT_CLUBBER).unwrap();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let payment = Payment {
        alternative: Some(AlternativeCost::Blitz),
        ..Payment::tap(&swamps[..3])
    };
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card).payment(payment).build(),
    ));
    let clubber = s.find_on_battlefield(P0, &NIGHT_CLUBBER).unwrap();
    let json = serde_json::to_value(&s).unwrap();
    let back: GameState = serde_json::from_value(json).unwrap();
    assert_eq!(back, s);
    assert_eq!(
        back.object(clubber).unwrap().alternative_cost_paid,
        Some(AlternativeCost::Blitz)
    );
    let ability = Ability::Blitz {
        cost: mtg_engine::ability::KeywordCost::Mana(ManaCost::parse("{2}{B}{B}").unwrap()),
        additional: vec![Cost::PayLife(2)],
    };
    let mut saved = serde_json::to_value(&ability).unwrap();
    assert_eq!(
        serde_json::from_value::<Ability>(saved.clone()).unwrap(),
        ability
    );
    // Saved before the cost could be the card's own mana cost.
    saved["Blitz"]["cost"] = serde_json::to_value(ManaCost::parse("{2}{B}{B}").unwrap()).unwrap();
    assert_eq!(serde_json::from_value::<Ability>(saved).unwrap(), ability);
}

/// `Effect::CastAnyNumber` gained `play_lands` and `EffectChoice::CastAnyOf`
/// gained `lands` (rule 305.1: "play lands and cast spells from among
/// them"): saves without them load with no lands to play, and the empty
/// values aren't written.
#[test]
fn cast_any_number_saved_before_lands_still_loads() {
    let old = serde_json::json!({ "CastAnyNumber": { "what": "LastMoved", "free": true } });
    let loaded: Effect = serde_json::from_value(old.clone()).expect("old effect loads");
    assert!(matches!(
        loaded,
        Effect::CastAnyNumber {
            play_lands: false,
            spells: None,
            max_total_mana_value: None,
            exiled_instead_of_graveyard: false,
            ..
        }
    ));
    assert_eq!(serde_json::to_value(&loaded).unwrap(), old);
    let old = serde_json::json!({ "CastAnyOf": { "cards": [3], "free": false } });
    let loaded: EffectChoice = serde_json::from_value(old.clone()).expect("old choice loads");
    assert!(matches!(loaded, EffectChoice::CastAnyOf { ref lands, .. } if lands.is_empty()));
    assert_eq!(serde_json::to_value(&loaded).unwrap(), old);
}

/// A state saved before meld (rules 701.42, 713.1) has no `meld` on its
/// card definitions, no `melded` on its objects and no `melded_card` on its
/// zone changes: none is written when it's unused, so such a save reads as
/// a state written now does, and loads.
#[test]
fn a_state_saved_before_meld_still_loads() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(
        s.history
            .this_turn
            .iter()
            .any(|e| matches!(e, GameEvent::ZoneChange { .. }))
    );
    let json =
        mtg_engine::saved_cards::with_definitions_inline(|| serde_json::to_string(&s)).unwrap();
    for key in ["\"meld\"", "\"melded\"", "\"melded_card\""] {
        assert!(!json.contains(key), "{key} isn't written when unused");
    }
    let loaded: GameState = serde_json::from_str(&json).expect("an old save loads");
    assert_eq!(loaded, s);
}

/// `Effect::Scry` took a plain number before "scry X" (608.2h): an old
/// save's number loads as a fixed amount.
#[test]
fn a_scry_saved_as_a_number_still_loads() {
    let old = serde_json::json!({ "Scry": 2 });
    let loaded: Effect = serde_json::from_value(old).expect("the old number loads");
    assert_eq!(loaded, Effect::scry(2));
}

/// `Effect::GrantPlayerAbilities` gained `player` ("that player", 113.1b):
/// a save without it grants to the controller; `CopySpell` gained
/// `copy_targets` (115.7b): a save without it chooses new targets as before.
#[test]
fn player_abilities_and_copies_saved_before_their_new_fields_still_load() {
    let grant = serde_json::json!({ "GrantPlayerAbilities": { "abilities": [] } });
    let loaded: Effect = serde_json::from_value(grant).expect("old save loads");
    assert_eq!(loaded, Effect::grant_player_abilities(vec![]));
    let copy = serde_json::json!({ "CopySpell": { "target": 0, "count": { "Fixed": 1 } } });
    let loaded: Effect = serde_json::from_value(copy).expect("old save loads");
    assert_eq!(loaded, Effect::copy_spell(0));
}

/// `Effect::Sacrifice` was a bare `Objects` and now names who sacrifices
/// (701.21a): a save with the old form loads as "you sacrifice them".
#[test]
fn sacrifice_saved_as_bare_objects_still_loads() {
    let old = serde_json::json!({ "Sacrifice": "This" });
    let loaded: Effect = serde_json::from_value(old).expect("old save loads");
    assert_eq!(loaded, Effect::sacrifice(Objects::This));
    let old = serde_json::json!({ "Sacrifice": { "Target": 0 } });
    let loaded: Effect = serde_json::from_value(old).expect("old save loads");
    assert_eq!(loaded, Effect::sacrifice(Objects::Target(0)));
    for e in [
        Effect::sacrifice(Objects::This),
        Effect::sacrifice_by(Objects::LastChosen, PlayerRef::Target(0)),
        Effect::its_controller_sacrifices(Objects::This),
    ] {
        let json = serde_json::to_value(&e).unwrap();
        assert_eq!(serde_json::from_value::<Effect>(json).unwrap(), e);
    }
}

/// `CopySpell::copy_targets` was an optional `Objects` ("the copy targets
/// [object]") and is now `CopyTargets` (707.10, 707.10c, 707.10e): a save
/// with the old form still loads, as the same meaning.
#[test]
fn copy_targets_saved_as_an_optional_object_still_load() {
    let named = serde_json::json!({ "CopySpell": {
        "target": 0, "count": { "Fixed": 1 }, "copy_targets": "This" } });
    let loaded: Effect = serde_json::from_value(named).expect("old save loads");
    assert_eq!(loaded, Effect::copy_spell_targeting(0, Objects::This));
    let none = serde_json::json!({ "CopySpell": {
        "target": 0, "count": { "Fixed": 1 }, "copy_targets": null } });
    let loaded: Effect = serde_json::from_value(none).expect("old save loads");
    assert_eq!(loaded, Effect::copy_spell(0));
    // Today's forms round-trip.
    for e in [
        Effect::copy_spell(0),
        Effect::copy_spell_same_targets(0),
        Effect::copy_spell_targeting(0, Objects::This),
    ] {
        let json = serde_json::to_value(&e).unwrap();
        assert_eq!(serde_json::from_value::<Effect>(json).unwrap(), e);
    }
}

/// `StaticAbility::ActivationCostIncrease` gained `life` and `abilities`
/// (rules 119.4, 605.1a): a save without them adds no life and covers mana
/// abilities too, as before.
#[test]
fn an_activation_cost_increase_saved_before_life_and_scope_still_loads() {
    let from = ObjectFilter::attached();
    let old = serde_json::json!({ "ActivationCostIncrease": {
        "sources": serde_json::to_value(&from).unwrap(),
        "mana": serde_json::to_value(ManaCost::parse("{3}").unwrap()).unwrap()
    } });
    let loaded: StaticAbility = serde_json::from_value(old).expect("old save loads");
    assert_eq!(loaded, StaticAbility::activation_cost_increase(from, "{3}"));
}

/// `CopyExceptions::counters_if` was keyed by a card type alone (rule
/// 707.9f); a save with one reads it as `CopyCountersIf::CopyIs`, and one
/// without `starting_loyalty` has none. `Ability::AlternativeCost` saved
/// before `spend_only_mana_from` takes any mana.
#[test]
fn copy_counters_and_alternative_costs_saved_before_their_new_shapes_still_load() {
    let old = serde_json::json!({
        "name": null,
        "power_toughness": null,
        "add_types": [],
        "add_subtypes": [],
        "counters_if": [["Creature", "PlusOnePlusOne", 1]],
    });
    let loaded: CopyExceptions = serde_json::from_value(old).expect("old save loads");
    assert_eq!(
        loaded.counters_if,
        vec![(
            CopyCountersIf::CopyIs(CardType::Creature),
            CounterKind::PlusOnePlusOne,
            1
        )]
    );
    assert_eq!(loaded.starting_loyalty, None);
    // The new shape round-trips.
    let again: CopyExceptions =
        serde_json::from_value(serde_json::to_value(&loaded).unwrap()).unwrap();
    assert_eq!(again, loaded);

    let alt = serde_json::json!({ "AlternativeCost": {
        "cost": serde_json::to_value(ManaCost::parse("{R}{G}").unwrap()).unwrap(),
        "condition": null
    } });
    let loaded: Ability = serde_json::from_value(alt).expect("old save loads");
    assert_eq!(
        loaded,
        Ability::alternative_cost(ManaCost::parse("{R}{G}").unwrap())
    );
}

/// A state saved before activated abilities on the stack recorded where
/// their mana came from (rules 602.2b / 106.3) loads with none.
#[test]
fn a_stack_entry_saved_before_mana_spent_sources_still_loads() {
    let s = Scenario::new()
        .battlefield(P0, &[JETMIRS_FIXER, MOUNTAIN, FOREST])
        .build();
    let fixer = s.find_on_battlefield(P0, &JETMIRS_FIXER).unwrap();
    let lands: Vec<ObjectId> = [MOUNTAIN, FOREST]
        .iter()
        .flat_map(|c| s.find_all_on_battlefield(P0, c))
        .collect();
    let ability = ability_index(&s, fixer, "Treasure");
    let s = activate(&s, P0, fixer, ability, vec![], Payment::tap(&lands)).unwrap();
    let mut json = serde_json::to_value(&s).unwrap();
    let entry = &mut json["stack"][0];
    entry.as_object_mut().unwrap().remove("mana_spent_sources");
    let loaded: GameState = serde_json::from_value(json).expect("old save loads");
    assert!(loaded.stack[0].mana_spent_sources.is_empty());
    assert_eq!(resolve_top(&loaded).power(fixer), Some(3));
}

/// An activation saved before ninjutsu and power-up were recorded on it
/// marked an exhaust ability `"exhaust": true`: it loads as the exhaust
/// keyword's activation, and one without the flag as none.
#[test]
fn an_activation_saved_with_its_exhaust_flag_still_loads() {
    let old = serde_json::json!({ "AbilityActivated": {
        "player": 0, "source": 7, "loyalty": false, "loyalty_removed": 0,
        "equip": false, "exhaust": true
    } });
    let loaded: GameEvent = serde_json::from_value(old).expect("old save loads");
    assert!(matches!(
        loaded,
        GameEvent::AbilityActivated {
            keyword: Some(ActivatedKeyword::Exhaust),
            ..
        }
    ));
    let old = serde_json::json!({ "AbilityActivated": {
        "player": 0, "source": 7, "loyalty": false, "loyalty_removed": 0, "equip": false
    } });
    let loaded: GameEvent = serde_json::from_value(old).expect("old save loads");
    assert!(matches!(
        loaded,
        GameEvent::AbilityActivated { keyword: None, .. }
    ));
}

/// Play terms saved before "up to N" said `"only_one": true` for "a card
/// exiled with [this]": they load as up to one; a permission saved then
/// (with a group but no count of plays left) has one play left.
#[test]
fn play_terms_saved_with_only_one_still_load() {
    let loaded: mtg_engine::effect::PlayTerms = serde_json::from_value(serde_json::json!({
        "player": null, "any_mana": false, "extra_generic": 0,
        "lands_enter_tapped": false, "only_one": true
    }))
    .expect("old save loads");
    assert_eq!(loaded.up_to, Some(1));
    let s = Scenario::new().exile(P0, &[OPT]).build();
    let opt = exiled(&s, &OPT);
    let mut json = serde_json::to_value(&s).unwrap();
    json["play_permissions"] = serde_json::json!([{
        "player": 0, "card": opt.0, "until": "EndOfTurn", "granted_on_turn": 1,
        "free": false, "cast_only": false, "group": 5
    }]);
    let loaded: GameState = serde_json::from_value(json).expect("old save loads");
    assert_eq!(loaded.play_permissions[0].group_plays, 1);
}

/// Saves from before "has each protection ability of" (`HasAbilitiesOf`
/// without `activated` / `protection`), leaves-the-battlefield delayed
/// triggers for any zone (`elsewhere`) and "another counter or remove one"
/// (`or_remove`) load as they meant then.
#[test]
fn saves_from_before_protection_abilities_of_and_any_zone_delayed_triggers_load() {
    let old = serde_json::json!({
        "HasAbilitiesOf": { "from": ObjectFilter::creature(), "triggered": true }
    });
    let StaticAbility::HasAbilitiesOf {
        activated,
        triggered,
        protection,
        ..
    } = serde_json::from_value::<StaticAbility>(old).expect("old ability loads")
    else {
        panic!("HasAbilitiesOf");
    };
    assert!(activated && triggered && !protection);
    let at: mtg_engine::state::DelayedAt = serde_json::from_value(serde_json::json!({
        "LeavesBattlefield": { "target": 0, "to_graveyard": true, "to_exile": false }
    }))
    .expect("old delayed trigger loads");
    assert_eq!(
        at,
        mtg_engine::state::DelayedAt::LeavesBattlefield {
            target: Objects::Target(0),
            to_graveyard: true,
            to_exile: false,
            elsewhere: false,
        }
    );
    let effect: Effect = serde_json::from_value(serde_json::json!({
        "AnotherCounterOfEachKind": { "target": 0 }
    }))
    .expect("old effect loads");
    assert_eq!(
        effect,
        Effect::AnotherCounterOfEachKind {
            target: 0,
            or_remove: false,
        }
    );
}

/// `Effect::CastIfAble` gained `spells` and `Effect::CastAnyNumber` gained
/// `spells` and `max_total_mana_value` (rules 601.2b-c: judged on the spell
/// as cast): saves without them load with no restriction, and the empty
/// values aren't written.
#[test]
fn cast_effects_saved_before_spell_restrictions_still_load() {
    let old = serde_json::json!({ "CastAnyNumber": { "what": "LastMoved", "free": true } });
    let loaded: Effect = serde_json::from_value(old.clone()).expect("old effect loads");
    assert_eq!(loaded, Effect::cast_any_number(Objects::LastMoved, true));
    assert_eq!(serde_json::to_value(&loaded).unwrap(), old);
    let old = serde_json::json!({ "CastIfAble": {
        "what": "LastMoved",
        "player": "Controller",
        "free": true,
        "optional": true,
        "exiled_instead_of_graveyard": false
    } });
    let loaded: Effect = serde_json::from_value(old).expect("old effect loads");
    assert_eq!(loaded, Effect::may_cast(Objects::LastMoved, true));
}

/// The outside-the-game effect and its choice saved before they had a
/// destination (`FromOutsideGameToHand`, a choice without `to`) load as
/// putting the card into the hand (rule 400.11b).
#[test]
fn outside_the_game_saved_before_destinations_still_load() {
    let old = serde_json::json!({ "FromOutsideGameToHand": {
        "filter": { "zone": "Any", "all": [] }
    } });
    let loaded: Effect = serde_json::from_value(old).expect("old effect loads");
    assert_eq!(
        loaded,
        Effect::from_outside_game_to_hand(ObjectFilter::in_zone(FilterZone::Any))
    );
    let old = serde_json::json!({ "FromOutsideGame": { "player": 0, "candidates": [1] } });
    let loaded: EffectChoice = serde_json::from_value(old).expect("old choice loads");
    assert_eq!(
        loaded,
        EffectChoice::FromOutsideGame {
            player: P0,
            candidates: vec![1],
            to: mtg_engine::effect::CardDestination::Hand,
            objects: vec![],
            remaining: 1,
            wanted: None,
        }
    );
}

/// Saves from before effects, delayed triggers and emblems kept where they
/// came from (`EffectOrigin`) still load, without it.
#[test]
fn saves_from_before_effect_origins_load() {
    let s = Scenario::new()
        .battlefield(P0, &[SCREAMING_NEMESIS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let nemesis = s.find_on_battlefield(P0, &SCREAMING_NEMESIS).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(nemesis)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert!(s.continuous_effects.iter().any(|e| e.origin.is_some()));
    fn strip(v: &mut serde_json::Value) {
        match v {
            serde_json::Value::Object(m) => {
                m.remove("origin");
                m.values_mut().for_each(strip);
            }
            serde_json::Value::Array(a) => a.iter_mut().for_each(strip),
            _ => {}
        }
    }
    let mut json = serde_json::to_value(&s).unwrap();
    strip(&mut json);
    let old: GameState = serde_json::from_value(json).unwrap();
    assert!(old.continuous_effects.iter().all(|e| e.origin.is_none()));
    assert!(old.cant_gain_life(P1));
    let effects = mtg_engine::queries::effects_view(&old, None);
    assert_eq!(effects.len(), 1);
    assert_eq!(effects[0].source_name, None);
}

/// A state saved when the log and the replacement-order choices were
/// plain text still loads: each line shows as it was written.
#[test]
fn a_state_saved_with_a_text_log_still_loads() {
    let s = Scenario::new().build();
    let mut json: serde_json::Value = serde_json::to_value(&s).unwrap();
    json["log"] = serde_json::json!(["Turn 1 (Player 1): precombat main phase", "the game begins"]);
    json["replacement_choices"] = serde_json::json!([{
        "index": 0,
        "player": 1,
        "affected": { "Player": 1 },
        "event": "2 damage from Burst Lightning to Serra Angel",
        "effects": [{ "source": 3, "ability": 0, "description": "Twinflame Tyrant" }],
        "order": [0],
    }]);
    let old: GameState = serde_json::from_value(json).expect("a text log loads");
    assert_eq!(
        mtg_engine::queries::log_text(&old),
        vec!["Turn 1 (Player 1): precombat main phase", "the game begins"]
    );
    let choices = mtg_engine::queries::replacement_choice_text(&old);
    let [choice] = choices.as_slice() else {
        panic!("one choice expected: {choices:?}")
    };
    assert_eq!(choice.event, "2 damage from Burst Lightning to Serra Angel");
    assert_eq!(choice.effects, vec!["Twinflame Tyrant"]);
    // Saved again, it round-trips.
    let back: GameState = serde_json::from_str(&serde_json::to_string(&old).unwrap()).unwrap();
    assert_eq!(back, old);
}

/// A state saved when the log held the whole game (before each `apply`
/// call started it empty) still loads with that long log, and the next
/// `apply` returns only its own entries: saved puzzles keep loading, and
/// their old entries don't come back in the client's next call.
#[test]
fn a_state_saved_with_the_whole_games_log_loads_and_the_next_apply_logs_only_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    // A game played a while: each call's entries, gathered as the log used
    // to keep them, as messages and as plain text (older saves).
    let mut whole: Vec<serde_json::Value> = (0..200)
        .map(|i| serde_json::json!(format!("an old entry {i}")))
        .collect();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let cast = |s: &GameState| {
        apply(
            s,
            GameAction::cast(P0, bolt)
                .targets(vec![Target::Object(bears)])
                .payment(Payment::tap(&[s
                    .find_on_battlefield(P0, &MOUNTAIN)
                    .unwrap()]))
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap()
    };
    let cast_now = cast(&s);
    let earlier = serde_json::to_value(&cast_now.log).unwrap();
    whole.extend(earlier.as_array().unwrap().iter().cloned());
    assert!(whole.len() > 200, "the cast logged: {:?}", cast_now.log);
    let mut json = serde_json::to_value(&cast_now).unwrap();
    json["log"] = serde_json::Value::Array(whole.clone());
    let old: GameState = serde_json::from_value(json).expect("a long log loads");
    let shown = mtg_engine::queries::log_text(&old);
    assert_eq!(shown.len(), whole.len());
    assert_eq!(shown[0], "an old entry 0");
    assert_eq!(shown[199], "an old entry 199");
    // The next call logs only what it did, its automatic passes included
    // (the Bolt resolving): the same as from the state saved now.
    let pass = GameAction::PassPriority { player: P0 };
    let flags = ApplyFlags::auto_pass(&[P1]);
    let next = apply(&old, pass.clone(), &flags).unwrap();
    let fresh = apply(&cast_now, pass, &flags).unwrap();
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(next.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(next.log, fresh.log);
    assert_eq!(next, fresh);
    let text = mtg_engine::queries::log_text(&next);
    assert!(
        text.iter().any(|l| l.contains("Lightning Bolt resolves")),
        "{text:?}"
    );
    assert!(
        text.iter()
            .all(|l| !l.contains("an old entry") && !l.contains("casts")),
        "{text:?}"
    );
}

/// A refusal saved when its reason was plain text (before reasons were
/// catalog messages) still loads, and shows that text as it was; a refusal
/// saved now round-trips.
#[test]
fn refusals_saved_with_text_reasons_still_load() {
    let old = r##"[
        {"CannotPayCost": {"reason": "need {2}{U}"}},
        {"IllegalAttacker": {"object": 7, "reason": "summoning sickness"}},
        {"IllegalBlocker": {"object": 8, "reason": "the attacker has flying"}},
        {"InvalidChoice": {"reason": "choose a mode"}},
        {"InvalidReplacementOrder": {"choice": 0, "reason": "the choice is given an order twice"}},
        "GameOver"
    ]"##;
    let refusals: Vec<InvalidAction> = serde_json::from_str(old).expect("old refusals load");
    let shown: Vec<String> = refusals.iter().map(|e| e.to_string()).collect();
    assert_eq!(
        shown,
        [
            "cannot pay the cost: need {2}{U}",
            "#7 can't attack: summoning sickness",
            "#8 can't block: the attacker has flying",
            "invalid choice: choose a mode",
            "invalid replacement order for choice 0: the choice is given an order twice",
            "the game is over",
        ]
    );
    for e in &refusals {
        let json = serde_json::to_string(e).unwrap();
        let back: InvalidAction = serde_json::from_str(&json).unwrap();
        assert_eq!(&back, e);
    }
}

/// Rule 700.4: `GameState::held_triggers` (abilities a death caused, held
/// until their group of events ends) came later; states saved before it
/// have no such field and load with none held.
#[test]
fn a_state_saved_before_held_triggers_still_loads() {
    let s = Scenario::new()
        .battlefield(PlayerId(0), &[cards::ids::BEAR_CUB])
        .build();
    let json: serde_json::Value = serde_json::to_value(&s).unwrap();
    assert!(
        json.get("held_triggers").is_none(),
        "none held isn't written"
    );
    let loaded: GameState = serde_json::from_value(json).expect("loads");
    assert!(loaded.held_triggers.is_empty());
    assert_eq!(loaded, s);
}

/// A held ability saved when only "creatures dying don't cause abilities to
/// trigger" held one loads with no permanent it needs.
#[test]
fn a_held_trigger_saved_before_its_permanent_still_loads() {
    let ability = Ability::triggered(
        Trigger::dies(ObjectFilter::creature()),
        vec![],
        Effect::draw(1),
    );
    let Ability::Triggered(ability) = ability else {
        unreachable!()
    };
    let old = serde_json::json!({
        "unless": [7],
        "event": { "StepBegan": { "step": "Upkeep", "player": 0 } },
        "held": { "Ability": {
            "source": 5,
            "source_name": "Watcher",
            "controller": 0,
            "ability": ability,
            "index": 0,
            "triggering": null,
            "triggering_player": null,
            "event_amount": 0,
        } },
    });
    let loaded: mtg_engine::state::HeldTrigger =
        serde_json::from_value(old.clone()).expect("old save loads");
    assert_eq!((loaded.permanent, loaded.place), (None, 0));
    assert_eq!(serde_json::to_value(&loaded).unwrap(), old);
}

/// Rule 601.2i: `Player::spells_cast_this_game` came later; a player saved
/// without it loads with 0, and a count round-trips.
#[test]
fn a_player_saved_before_spells_cast_this_game_still_loads() {
    let mut s = Scenario::new().build();
    s.player_mut(PlayerId(0)).spells_cast_this_game = 2;
    let mut json: serde_json::Value = serde_json::to_value(&s).unwrap();
    assert_eq!(json["players"][0]["spells_cast_this_game"], 2);
    assert!(json["players"][1].get("spells_cast_this_game").is_none());
    json["players"][0]
        .as_object_mut()
        .unwrap()
        .remove("spells_cast_this_game");
    let loaded: GameState = serde_json::from_value(json).expect("loads");
    assert_eq!(loaded.player(PlayerId(0)).spells_cast_this_game, 0);
    let back: GameState = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!(back, s);
}

/// Rule 400.7d: `GameObject::spell_it_was` came later; an object saved
/// without it loads with none.
#[test]
fn an_object_saved_before_spell_it_was_still_loads() {
    let s = Scenario::new()
        .battlefield(PlayerId(0), &[cards::ids::BEAR_CUB])
        .build();
    let json = serde_json::to_string(&s).unwrap();
    assert!(!json.contains("spell_it_was"), "none isn't written");
    let loaded: GameState = serde_json::from_str(&json).expect("loads");
    assert_eq!(loaded, s);
}

/// Rule 120.10: a damage event saved before it recorded how much was
/// excess (`excess_amount`) loads with 0.
#[test]
fn a_damage_event_saved_without_its_excess_amount_still_loads() {
    let json = serde_json::json!({ "DamageDealt": { "source": 3, "object": 5, "amount": 4, "combat": false, "excess": true } });
    let loaded: GameEvent = serde_json::from_value(json).expect("old save loads");
    assert!(matches!(
        loaded,
        GameEvent::DamageDealt {
            excess_amount: 0,
            ..
        }
    ));
}

/// Rule 602.2b: `Cost::ReturnMatching` was the filter alone before it had a
/// count; that form loads as one permanent, and the new form round-trips.
#[test]
fn a_return_cost_saved_as_a_filter_still_loads() {
    let filter = ObjectFilter::creature().you_control();
    let old = serde_json::json!({ "ReturnMatching": serde_json::to_value(&filter).unwrap() });
    let loaded: Cost = serde_json::from_value(old).expect("old save loads");
    assert_eq!(loaded, Cost::return_permanent(filter.clone()));
    let three = Cost::return_permanents(filter, 3);
    let back: Cost = serde_json::from_str(&serde_json::to_string(&three).unwrap()).unwrap();
    assert_eq!(back, three);
}

/// Rule 702.143a: `Ability::Foretell` held a mana cost before it could be
/// a derived `KeywordCost`; that form loads as `KeywordCost::Mana`.
#[test]
fn a_foretell_saved_as_a_mana_cost_still_loads() {
    let cost = mtg_engine::mana::ManaCost::parse("{1}{R}").unwrap();
    let old = serde_json::json!({ "Foretell": serde_json::to_value(&cost).unwrap() });
    let loaded: Ability = serde_json::from_value(old).expect("old save loads");
    assert_eq!(loaded, Ability::foretell("{1}{R}"));
    let back: Ability =
        serde_json::from_str(&serde_json::to_string(&Ability::foretell("{1}{R}")).unwrap())
            .unwrap();
    assert_eq!(back, Ability::foretell("{1}{R}"));
}

/// Rule 707.10d: `Effect::CopySpellForEachOtherTarget` was only the
/// target index before it had `among` and `copier`; that form loads as the
/// spell's controller copying for every other target.
#[test]
fn a_copy_for_each_other_target_saved_with_only_its_target_still_loads() {
    let old = serde_json::json!({ "CopySpellForEachOtherTarget": { "target": 0 } });
    let loaded: Effect = serde_json::from_value(old).expect("old save loads");
    assert_eq!(loaded, Effect::copy_spell_for_each_other_target(0));
}

/// Rule 702.35a: `Ability::Madness` held a mana cost before it could be a
/// derived `KeywordCost` ("its madness cost is equal to its mana cost");
/// that form loads as `KeywordCost::Mana`.
#[test]
fn a_madness_saved_as_a_mana_cost_still_loads() {
    let cost = mtg_engine::mana::ManaCost::parse("{1}{R}").unwrap();
    let old = serde_json::json!({ "Madness": serde_json::to_value(&cost).unwrap() });
    let loaded: Ability = serde_json::from_value(old).expect("old save loads");
    assert_eq!(loaded, Ability::madness("{1}{R}"));
    let granted = Ability::madness_equal_to_mana_cost();
    let back: Ability = serde_json::from_str(&serde_json::to_string(&granted).unwrap()).unwrap();
    assert_eq!(back, granted);
}

/// Rule 702.119a: emerge held a mana cost before it could be a derived
/// `KeywordCost`; that form loads as `KeywordCost::Mana`.
#[test]
fn an_emerge_saved_with_a_mana_cost_still_loads() {
    let cost = mtg_engine::mana::ManaCost::parse("{4}{U}").unwrap();
    let old = serde_json::json!({ "Emerge": {
        "cost": serde_json::to_value(&cost).unwrap(),
        "sacrifice": serde_json::to_value(ObjectFilter::creature()).unwrap(),
    } });
    let loaded: Ability = serde_json::from_value(old).expect("old save loads");
    assert_eq!(loaded, Ability::emerge("{4}{U}"));
    let granted = Ability::emerge_its_mana_cost();
    let back: Ability = serde_json::from_str(&serde_json::to_string(&granted).unwrap()).unwrap();
    assert_eq!(back, granted);
}

/// Rule 107.4h: a unit of mana saved before it recorded whether a snow
/// source produced it loads as nonsnow; a pool with snow mana round-trips.
#[test]
fn mana_saved_before_snow_still_loads() {
    let old = serde_json::json!({ "kind": "Green", "restriction": null, "rider": null, "persistent": false, "source": null });
    let unit: mtg_engine::mana::ManaUnit = serde_json::from_value(old).expect("old save loads");
    assert!(!unit.snow);
    let mut s = Scenario::new().build();
    let mut snow = mtg_engine::mana::ManaUnit::plain(ManaType::Green);
    snow.snow = true;
    s.player_mut(PlayerId(0)).mana_pool.add_unit(snow);
    let back: GameState = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!(back, s);
}

/// Rule 122.1: a choice of counters to remove, saved when it could only
/// name a permanent (`object`, a bare id), loads as that object.
#[test]
fn a_counter_removal_saved_for_an_object_still_loads() {
    let old = serde_json::json!({ "RemoveCounters": { "object": 7, "options": [[]] } });
    let loaded: EffectChoice = serde_json::from_value(old).expect("old save loads");
    let EffectChoice::RemoveCounters { from, .. } = &loaded else {
        panic!("{loaded:?}");
    };
    assert_eq!(*from, Target::Object(ObjectId(7)));
    let back: EffectChoice =
        serde_json::from_str(&serde_json::to_string(&loaded).unwrap()).unwrap();
    assert_eq!(back, loaded);
}

/// Rule 707.10: a spell copy saved when it could only name a target
/// (`target`, its index) loads as `Objects::Target` of that index.
#[test]
fn a_spell_copy_saved_with_a_target_index_still_loads() {
    let old = serde_json::json!({
        "CopySpell": { "target": 1, "count": { "Fixed": 2 } }
    });
    let loaded: Effect = serde_json::from_value(old).expect("old save loads");
    assert_eq!(loaded, Effect::copy_spell(1).times(2));
    let back: Effect = serde_json::from_str(&serde_json::to_string(&loaded).unwrap()).unwrap();
    assert_eq!(back, loaded);
}

/// `StaticAbility::ActivationCostReduction` gained `abilities` (rules
/// 605.1a / 606.3) and `activators` (602.2); a save without them loads as
/// reducing every activated ability, whoever activates it.
#[test]
fn an_activation_cost_reduction_saved_before_its_kinds_still_loads() {
    let filter = ObjectFilter::creature();
    let old = serde_json::json!({
        "ActivationCostReduction": {
            "sources": serde_json::to_value(&filter).unwrap(),
            "amount": serde_json::to_value(Amount::Fixed(1)).unwrap()
        }
    });
    let loaded: StaticAbility = serde_json::from_value(old).expect("the old shape loads");
    assert_eq!(
        loaded,
        StaticAbility::activation_cost_reduction(filter, Amount::Fixed(1))
    );
}

/// `Effect::CounterAll` gained `unless_pays` (rule 118.12); a save without
/// it loads as countering with no payment asked.
#[test]
fn a_counter_all_saved_before_unless_pays_still_loads() {
    let old = serde_json::json!({
        "CounterAll": { "abilities": "Opponent" }
    });
    let loaded: Effect = serde_json::from_value(old).expect("the old shape loads");
    assert_eq!(loaded, Effect::counter_all(None, Some(Who::Opponent)));
}

/// `ManaRestriction` gained `not_generic` (rule 106.6) and `GameConfig`
/// `minimum_deck_size` (rule 100.2a); saves and configs without them load
/// as before (mana that may pay generic costs, a 60-card minimum).
#[test]
fn a_mana_restriction_and_a_config_saved_before_still_load() {
    let old = serde_json::json!({ "spells": null, "abilities_of": null, "other_costs": true });
    let loaded: mtg_engine::mana::ManaRestriction =
        serde_json::from_value(old).expect("the old shape loads");
    assert!(!loaded.not_generic);
    let config = GameConfig::two_player(vec![], vec![]);
    let mut value = serde_json::to_value(&config).unwrap();
    value.as_object_mut().unwrap().remove("minimum_deck_size");
    let loaded: GameConfig = serde_json::from_value(value).expect("the old config loads");
    assert_eq!(loaded.minimum_deck_size, 60);
}

/// `Player` gained `companion` (rule 702.139a) and `cycled_this_game` (rule
/// 702.29a); a saved state without them loads with none.
#[test]
fn a_player_saved_before_companions_still_loads() {
    let s = Scenario::new().build();
    let mut value = serde_json::to_value(&s).unwrap();
    for p in value["players"].as_array_mut().unwrap() {
        let p = p.as_object_mut().unwrap();
        p.remove("companion");
        p.remove("cycled_this_game");
    }
    let loaded: GameState = serde_json::from_value(value).expect("the old state loads");
    assert_eq!(loaded.player(P0).companion, None);
    assert!(loaded.player(P0).cycled_this_game.is_empty());
}

/// Saves from before attackers were recorded as declared (rules 508.1 /
/// 603.10) still load: no record, so they're judged as they are now.
#[test]
fn an_attack_saved_without_its_attackers_as_declared_still_loads() {
    let attacked = serde_json::json!({ "Attacked": {
        "player": 0, "attackers": [5], "targets": [{ "Player": 1 }], "defenders": [1]
    } });
    let loaded: GameEvent = serde_json::from_value(attacked).expect("an old attack loads");
    assert!(
        matches!(loaded, GameEvent::Attacked { ref as_declared, .. } if as_declared.is_empty())
    );
}

/// A state saved with an additional combat phase to come, from before those
/// phases had an identity (rules 500.8 / 603.7a), still loads and plays
/// it: the phase has none.
#[test]
fn an_additional_combat_phase_saved_without_an_identity_still_loads() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .build();
    let mut json: serde_json::Value = serde_json::to_value(&s).unwrap();
    json["turn"]["extra_combat_phases"] = serde_json::json!(1);
    let loaded: GameState = serde_json::from_value(json).expect("an old extra combat loads");
    assert!(loaded.turn.extra_combat_ids.is_empty());
    let combats = std::cell::Cell::new(0);
    advance_until(&loaded, |s| {
        if s.turn.step == Step::BeginningOfCombat && s.priority.is_some() {
            combats.set(combats.get() + 1);
        }
        s.turn.step == Step::End
    });
    assert!(combats.get() >= 1, "the additional combat is played");
}

/// Rules 309.4 / 309.7: states saved before dungeons (no venture marker, no
/// completed dungeons) load with none; a game with a dungeon round-trips.
#[test]
fn states_saved_before_dungeons_still_load() {
    let s = Scenario::new().build();
    let mut json = serde_json::to_value(&s).unwrap();
    for p in json["players"].as_array_mut().unwrap() {
        p.as_object_mut().unwrap().remove("completed_dungeons");
    }
    let loaded: GameState = serde_json::from_value(json).expect("old save loads");
    assert!(loaded.player(PlayerId(0)).completed_dungeons.is_empty());
    let venture = CardDefinition::sorcery(OracleId::new("test-venture"), "Test Venture", "{0}")
        .spell(vec![], Effect::venture());
    let s = Scenario::new()
        .card_in_hand(PlayerId(0), venture)
        .library(PlayerId(0), &[ISLAND])
        .build();
    let card = s.find_in_hand_named(PlayerId(0), "Test Venture").unwrap();
    let s = resolve_top(&cast_from(&s, PlayerId(0), card, vec![], Payment::from_pool()).unwrap());
    let back: GameState = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!(back, s);
}

/// `StaticAbility::MayLookAt` was `MayLookAtFaceDown` before it covered
/// library cards: one saved with the old name still loads.
#[test]
fn a_saved_may_look_at_face_down_still_loads() {
    let ability =
        StaticAbility::MayLookAt(ObjectFilter::creature().face_down(true).opponent_controls());
    let mut json = serde_json::to_value(&ability).unwrap();
    let old = serde_json::json!({ "MayLookAtFaceDown": json["MayLookAt"].take() });
    let loaded: StaticAbility = serde_json::from_value(old).expect("old save loads");
    assert_eq!(loaded, ability);
}

/// A state saved before the shielded players' 615.7 divisions were kept
/// loads with none; a state saved with one keeps it.
#[test]
fn a_state_saved_without_shield_divisions_still_loads() {
    let s = Scenario::new().battlefield(P0, &[BEAR_CUB]).build();
    let mut json = serde_json::to_value(&s).unwrap();
    json.as_object_mut().unwrap().remove("shield_divisions");
    let loaded: GameState = serde_json::from_value(json).expect("old save loads");
    assert!(loaded.shield_divisions.is_empty());
    let mut s = s;
    let cub = s.find_on_battlefield_named(P0, "Bear Cub").unwrap();
    s.shield_divisions.push(mtg_engine::state::ShieldDivision {
        shield: 3,
        recipient: Target::Player(P1),
        prevented: vec![(cub, 2)],
        share: None,
    });
    let back: GameState = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!(back, s);
}

/// Rule 615.7: a shield division saved before a recipient's share was kept
/// loads with none; one with a share keeps it.
#[test]
fn a_shield_division_saved_without_a_share_still_loads() {
    let old = serde_json::json!({
        "shield": 3,
        "recipient": { "Player": 1 },
        "prevented": [],
    });
    let loaded: mtg_engine::state::ShieldDivision =
        serde_json::from_value(old).expect("old save loads");
    assert_eq!(loaded.share, None);
    let with_share = mtg_engine::state::ShieldDivision {
        share: Some(2),
        ..loaded
    };
    let back: mtg_engine::state::ShieldDivision =
        serde_json::from_str(&serde_json::to_string(&with_share).unwrap()).unwrap();
    assert_eq!(back, with_share);
}

/// Rules 602.2b / 601.2f: an activation cost increase saved before it could
/// name its activators and its abilities' targets loads as one for anyone's
/// abilities whatever they target; a narrowed one keeps both.
#[test]
fn an_activation_cost_increase_saved_without_activators_or_targeting_still_loads() {
    let wide = StaticAbility::activation_cost_increase(ObjectFilter::creature(), "{1}");
    let mut old = serde_json::to_value(&wide).unwrap();
    let fields = old
        .get_mut("ActivationCostIncrease")
        .and_then(|v| v.as_object_mut())
        .expect("an ActivationCostIncrease object");
    assert!(!fields.contains_key("targeting") && !fields.contains_key("activators"));
    fields.remove("targeting");
    fields.remove("activators");
    let loaded: StaticAbility = serde_json::from_value(old).expect("old save loads");
    assert_eq!(loaded, wide);
    let narrow = StaticAbility::activation_cost_increase(ObjectFilter::creature(), "{2}")
        .activated_by(Who::Opponent)
        .that_target(ObjectFilter::creature());
    let back: StaticAbility =
        serde_json::from_str(&serde_json::to_string(&narrow).unwrap()).unwrap();
    assert_eq!(back, narrow);
}

/// Rule 113.6: a triggered ability saved with the flag `from_graveyard`
/// (before it could function in exile) loads as functioning in the
/// graveyard (`true`) or on the battlefield (`false`); the new form
/// round-trips.
#[test]
fn a_triggered_ability_saved_with_from_graveyard_still_loads() {
    let Ability::Triggered(t) = Ability::triggered(Trigger::this_enters(), vec![], Effect::draw(1))
    else {
        unreachable!()
    };
    for (flag, zone) in [
        (true, mtg_engine::ability::FunctionsIn::Graveyard),
        (false, mtg_engine::ability::FunctionsIn::Battlefield),
    ] {
        let mut old = serde_json::to_value(&t).unwrap();
        let fields = old.as_object_mut().unwrap();
        fields.remove("functions_in");
        fields.insert("from_graveyard".into(), serde_json::Value::Bool(flag));
        let loaded: mtg_engine::ability::TriggeredAbility =
            serde_json::from_value(old).expect("old save loads");
        assert_eq!(loaded.functions_in, zone);
    }
    let exile = mtg_engine::ability::TriggeredAbility {
        functions_in: mtg_engine::ability::FunctionsIn::Exile,
        ..t
    };
    let back: mtg_engine::ability::TriggeredAbility =
        serde_json::from_str(&serde_json::to_string(&exile).unwrap()).unwrap();
    assert_eq!(back, exile);
}

/// Rule 106.7: `ManaProduce::CouldProduce` gained `count`; a save without
/// it loads as one mana.
#[test]
fn could_produce_saved_without_a_count_still_loads() {
    let filter = ObjectFilter::permanent().you_control();
    let old = serde_json::json!({
        "CouldProduce": {
            "filter": serde_json::to_value(&filter).unwrap(),
            "colors_only": true
        }
    });
    let loaded: ManaProduce = serde_json::from_value(old).expect("the old shape loads");
    assert_eq!(loaded, ManaProduce::could_produce(filter, true));
}

/// Rule 106.12b: `ProposedEvent::TappedForMana` gained `at_least`; a
/// save without it applies to any amount.
#[test]
fn tapped_for_mana_saved_without_an_amount_still_loads() {
    let filter = ObjectFilter::permanent().you_control();
    let old = serde_json::json!({
        "TappedForMana": { "what": serde_json::to_value(&filter).unwrap() }
    });
    let loaded: ProposedEvent = serde_json::from_value(old).expect("the old shape loads");
    assert_eq!(loaded, ProposedEvent::tapped_for_mana(filter));
}

/// Rules 613.1f / 701.46a: `CharacteristicChanges::keep_mana_abilities`
/// and `GameObject::adapts_as_though_no_counters` came later; neither is
/// written when false, and a state without them loads.
#[test]
fn a_state_saved_before_keep_mana_abilities_and_adapt_flags_still_loads() {
    let s = Scenario::new()
        .battlefield(PlayerId(0), &[cards::ids::BEAR_CUB])
        .build();
    let json = serde_json::to_string(&s).unwrap();
    assert!(!json.contains("adapts_as_though_no_counters"));
    assert!(!json.contains("keep_mana_abilities"));
    let loaded: GameState = serde_json::from_str(&json).expect("loads");
    assert_eq!(loaded, s);
    let mut old = serde_json::to_value(CharacteristicChanges {
        lose_all_abilities: true,
        ..Default::default()
    })
    .unwrap();
    old.as_object_mut().unwrap().remove("keep_mana_abilities");
    let changes: CharacteristicChanges = serde_json::from_value(old).expect("the old shape loads");
    assert!(changes.lose_all_abilities && !changes.keep_mana_abilities);
}

/// States and values saved before the game-long event history (rule
/// 500.7), extra-turn marks, copied counters (707.9e) and the as-enters
/// attack choice (508.4) existed still load: each new field defaults, and
/// none is written while it's at its default.
#[test]
fn a_state_saved_before_the_game_history_and_copied_counters_still_loads() {
    let s = Scenario::new()
        .battlefield(PlayerId(0), &[cards::ids::BEAR_CUB])
        .build();
    let json = serde_json::to_string(&s).unwrap();
    assert!(!json.contains("earlier_turns"));
    let loaded: GameState = serde_json::from_str(&json).expect("loads");
    assert_eq!(loaded, s);
    let old = serde_json::json!({ "TurnBegan": { "player": 0 } });
    let event: mtg_engine::event::GameEvent = serde_json::from_value(old).expect("loads");
    assert_eq!(
        event,
        mtg_engine::event::GameEvent::TurnBegan {
            player: PlayerId(0),
            extra: false
        }
    );
    let mut old = serde_json::to_value(CopyExceptions {
        not_legendary: true,
        ..Default::default()
    })
    .unwrap();
    old.as_object_mut().unwrap().remove("copied_counters");
    let except: CopyExceptions = serde_json::from_value(old).expect("the old shape loads");
    assert!(except.not_legendary && !except.copied_counters);
}

/// Rule 400.11b: a `CastSpell` or `PlayLand` names its card as before, by
/// its object id (a number, as saved before cards outside the game could
/// be played), or a card outside the game as `{"outside": n}`.
#[test]
fn a_played_card_is_an_object_id_or_a_sideboard_index() {
    let old = serde_json::json!({ "PlayLand": { "player": 0, "card": 7 } });
    let loaded: GameAction = serde_json::from_value(old.clone()).unwrap();
    assert_eq!(loaded, GameAction::play_land(P0, ObjectId(7)).build());
    assert_eq!(serde_json::to_value(&loaded).unwrap(), old);
    let cast = GameAction::cast(P0, CardToPlay::outside(2)).build();
    let json = serde_json::to_value(&cast).unwrap();
    assert_eq!(
        json["CastSpell"]["card"],
        serde_json::json!({ "outside": 2 })
    );
    assert_eq!(serde_json::from_value::<GameAction>(json).unwrap(), cast);
}

/// Rules 122.1 / 107.14: a player's counters became a map by kind (poison,
/// energy, ...). A state saved when poison was the only kind kept
/// (`"poison": 3`) loads with three poison counters, an `Amount` saved as
/// `PoisonCounters` naming the player alone loads as poison counters, and
/// the new shapes round-trip.
#[test]
fn a_state_saved_with_poison_on_the_player_still_loads() {
    let mut s = Scenario::new().build();
    let mut json: serde_json::Value = serde_json::to_value(&s).unwrap();
    json["players"][1]
        .as_object_mut()
        .unwrap()
        .remove("counters");
    json["players"][1]["poison"] = serde_json::json!(3);
    json["players"][0]["poison"] = serde_json::json!(0);
    let loaded: GameState = serde_json::from_value(json).expect("old save loads");
    assert_eq!(loaded.player(P1).poison(), 3);
    assert_eq!(loaded.player(P0).poison(), 0);
    s.player_mut(P1).set_poison(3);
    assert_eq!(loaded, s);
    s.player_mut(P0).set_energy(4);
    let json = serde_json::to_value(&s).unwrap();
    assert_eq!(json["players"][0]["counters"]["energy"], 4);
    assert_eq!(serde_json::from_value::<GameState>(json).unwrap(), s);

    let old = serde_json::json!({ "PoisonCounters": "EachOpponent" });
    let loaded: Amount = serde_json::from_value(old).expect("old amount loads");
    assert_eq!(loaded, Amount::poison_counters(PlayerRef::EachOpponent));
    let energy = Amount::energy(PlayerRef::Controller);
    let json = serde_json::to_value(&energy).unwrap();
    assert_eq!(serde_json::from_value::<Amount>(json).unwrap(), energy);
}

/// Rule 701.43d: a `DeclareAttackers` action written before exerting as it
/// attacks (no `exert`) still reads, exerting nothing; one that exerts
/// round-trips, and so does an exert event (without `as_it_attacks`, a
/// cost's exert).
#[test]
fn a_declaration_of_attackers_from_before_exert_still_loads() {
    let json = serde_json::json!({ "DeclareAttackers": {
        "player": 0,
        "attackers": [{ "attacker": 3, "target": { "Player": 1 } }],
        "enlist": [{ "attacker": 3, "creature": 4 }],
    }});
    let loaded: GameAction = serde_json::from_value(json).expect("old action loads");
    let attackers = vec![AttackDeclaration {
        attacker: ObjectId(3),
        target: AttackTarget::Player(P1),
    }];
    assert_eq!(
        loaded,
        GameAction::declare_attackers(P0, attackers.clone())
            .enlist(ObjectId(3), ObjectId(4))
            .build()
    );
    let exerting = GameAction::declare_attackers(P0, attackers)
        .exert(ObjectId(3))
        .build();
    let back: GameAction =
        serde_json::from_str(&serde_json::to_string(&exerting).unwrap()).unwrap();
    assert_eq!(back, exerting);
    let json = serde_json::json!({ "Exerted": { "player": 0, "permanent": 3 } });
    let event: GameEvent = serde_json::from_value(json).expect("an exert loads");
    assert_eq!(
        event,
        GameEvent::Exerted {
            player: P0,
            permanent: ObjectId(3),
            as_it_attacks: false,
        }
    );
}

/// Rules 707.9b / 702.128b: copy exceptions saved before conditional
/// exceptions (`except_if`) and objects saved before the embalmed
/// designation still load, with neither.
#[test]
fn copy_exceptions_and_objects_from_before_embalmed_still_load() {
    let old = CopyExceptions {
        no_mana_cost: true,
        ..Default::default()
    };
    let json = serde_json::to_string(&old).unwrap();
    assert!(!json.contains("except_if"), "not written when empty");
    let loaded: CopyExceptions = serde_json::from_str(&json).expect("old exceptions load");
    assert_eq!(loaded, old);
    let s = Scenario::new().battlefield(P0, &[BEAR_CUB]).build();
    let json = serde_json::to_string(&s).unwrap();
    assert!(!json.contains("embalmed"), "not written when false");
    let back: GameState = serde_json::from_str(&json).expect("old state loads");
    assert_eq!(back, s);
}

/// Rule 118.9: an equip alternative cost saved as `EquipAlternativeCost`
/// (before it covered cycling) loads as `AlternativeActivationCost` for
/// equip.
#[test]
fn an_equip_alternative_cost_from_before_cycling_still_loads() {
    let cost = serde_json::to_value(ManaCost::parse("{0}").unwrap()).unwrap();
    let json = serde_json::json!({ "EquipAlternativeCost": {
        "cost": cost,
        "first_each_turn": true,
    }});
    let loaded: StaticAbility = serde_json::from_value(json).expect("old static loads");
    assert_eq!(
        loaded,
        StaticAbility::alternative_activation_cost(KeywordAbility::Equip, "{0}").first_each_turn()
    );
}

/// `ManaRestriction` gained `costs_with_colorless_symbol` (rule 107.4c)
/// and "as this enters, choose" gained a `count` (rule 614.12a), its
/// decision too: saves without them load as before (no {C} costs, one
/// object).
#[test]
fn restrictions_and_as_enters_choices_saved_before_their_new_fields_still_load() {
    let old = serde_json::json!({ "spells": null, "abilities_of": null });
    let loaded: mtg_engine::mana::ManaRestriction =
        serde_json::from_value(old).expect("the old shape loads");
    assert!(!loaded.costs_with_colorless_symbol);
    let filter = ObjectFilter::permanent().you_control();
    let old = serde_json::json!({
        "AsEntersChooseObject": { "filter": serde_json::to_value(&filter).unwrap(), "optional": true }
    });
    let loaded: StaticAbility = serde_json::from_value(old).expect("the old shape loads");
    assert!(matches!(
        loaded,
        StaticAbility::AsEntersChooseObject { count: 1, .. }
    ));
    let old = serde_json::json!({
        "EnterChooseObject": {
            "player": 0, "object": 5, "candidates": [6], "resume_priority": 0
        }
    });
    let loaded: Decision = serde_json::from_value(old).expect("the old shape loads");
    assert!(matches!(
        loaded,
        Decision::EnterChooseObject { count: 1, .. }
    ));
}

/// Saves from before morph reveal costs, exactly-N as-enters exile,
/// keyword abilities of objects and the cards a permanent delved still
/// load: the new fields default to nothing.
#[test]
fn saves_from_before_morph_reveal_exactly_n_exile_and_keyword_abilities_of_load() {
    let morph: Ability = serde_json::from_value(serde_json::json!({
        "Morph": { "cost": ManaCost::parse("{2}{G}").unwrap(), "mega": false }
    }))
    .expect("old morph loads");
    assert!(matches!(morph, Ability::Morph { reveal: None, .. }));
    let exile: StaticAbility = serde_json::from_value(serde_json::json!({
        "AsEntersExile": { "filter": ObjectFilter::creature() }
    }))
    .expect("old as-enters exile loads");
    assert!(matches!(
        exile,
        StaticAbility::AsEntersExile { min: None, .. }
    ));
    let of: StaticAbility = serde_json::from_value(serde_json::json!({
        "HasAbilitiesOf": { "from": ObjectFilter::creature(), "protection": true }
    }))
    .expect("old abilities-of loads");
    let StaticAbility::HasAbilitiesOf { keywords, .. } = of else {
        panic!("HasAbilitiesOf");
    };
    assert!(keywords.is_empty());
    let decision: Decision = serde_json::from_value(serde_json::json!({
        "EnterExiling": {
            "player": 0, "object": 7, "candidates": [3, 4], "resume_priority": 0
        }
    }))
    .expect("old exile decision loads");
    assert!(matches!(decision, Decision::EnterExiling { min: 0, .. }));
}

/// A mana-symbol cost reduction saved before "reduces only colored mana"
/// (rule 118.7c's exception) loads reducing generic mana as before; a
/// damage shield saved before shields on a source's damage to anything
/// (615.8) loads with its listed recipients only.
#[test]
fn cost_reductions_and_shields_from_before_their_new_flags_still_load() {
    let reduction = StaticAbility::cost_reduction_mana(ObjectFilter::spell(), "{B}{R}");
    let mut json = serde_json::to_value(&reduction).unwrap();
    json["CostReductionMana"]
        .as_object_mut()
        .unwrap()
        .remove("colored_only");
    let loaded: StaticAbility = serde_json::from_value(json).expect("the old shape loads");
    assert_eq!(loaded, reduction);
    let shield = DamageShield::to(DamageTo::Target(0)).next_time();
    let json = serde_json::to_value(&shield).unwrap();
    assert!(json.get("any_recipient").is_none());
    let loaded: DamageShield = serde_json::from_value(json).expect("the old shape loads");
    assert_eq!(loaded, shield);
}

/// Removes `keys` from every object in `v`, however deep.
fn without_keys(v: &mut serde_json::Value, keys: &[&str]) {
    match v {
        serde_json::Value::Object(map) => {
            for k in keys {
                map.remove(*k);
            }
            map.values_mut().for_each(|v| without_keys(v, keys));
        }
        serde_json::Value::Array(items) => items.iter_mut().for_each(|v| without_keys(v, keys)),
        _ => {}
    }
}

/// Saves from before fuse (702.102), cipher (702.99), random targets
/// (115.7), the second chosen color and target-player conditions still
/// load: the new fields default to nothing.
#[test]
fn saves_from_before_fuse_cipher_random_targets_and_a_second_color_load() {
    let keys = ["fused", "encoded", "at_random", "second_chosen_color"];
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[LLANOWAR_ELVES])
        .build();
    let mut old = serde_json::to_value(&s).unwrap();
    without_keys(&mut old, &keys);
    let loaded: GameState = serde_json::from_value(old).expect("the old shape loads");
    assert_eq!(loaded, s);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let action = GameAction::cast(P0, bears).build();
    let mut old = serde_json::to_value(&action).unwrap();
    without_keys(&mut old, &keys);
    let loaded: GameAction = serde_json::from_value(old).expect("the old shape loads");
    assert_eq!(loaded, action);
    let spec = TargetSpec::creature();
    let mut old = serde_json::to_value(&spec).unwrap();
    without_keys(&mut old, &keys);
    let loaded: TargetSpec = serde_json::from_value(old).expect("the old shape loads");
    assert!(!loaded.at_random);
}

/// Saves from before soulbond pairs (702.95b), tokens remembering their
/// creator (111.1) and an optional pairing still load: the new fields
/// default to nothing.
#[test]
fn saves_from_before_pairs_token_creators_and_optional_pairing_load() {
    let mut s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let o = s.object_mut(bears).unwrap();
    o.paired = Some(mtg_engine::object::Pairing {
        with: cub,
        controller: P0,
    });
    o.created_by = Some(cub);
    let mut old = serde_json::to_value(&s).unwrap();
    assert!(old.to_string().contains("\"paired\""));
    without_keys(&mut old, &["paired", "created_by"]);
    let loaded: GameState = serde_json::from_value(old).expect("the old shape loads");
    assert!(loaded.battlefield.iter().all(|id| {
        let o = loaded.object(*id).unwrap();
        o.paired.is_none() && o.created_by.is_none()
    }));
    let pair: Effect = serde_json::from_value(serde_json::json!({
        "Pair": { "first": "This", "second": "LastChosen" }
    }))
    .expect("a pairing without `optional` loads");
    assert!(matches!(
        pair,
        Effect::Pair {
            optional: false,
            ..
        }
    ));
}

/// Rules 612.1 / 611.2a: `Effect::ChangeTextWords::words` became optional
/// (`None`: either kind of word) and gained `until_end_of_turn`; an effect
/// saved with a plain kind still loads as that kind, indefinitely.
#[test]
fn a_text_change_saved_with_one_kind_of_word_still_loads() {
    use mtg_engine::effect::TextWordKind;
    let old = r#"{"ChangeTextWords":{"what":{"Target":0},"words":"Color"}}"#;
    let loaded: Effect = serde_json::from_str(old).expect("the old form loads");
    assert_eq!(
        loaded,
        Effect::change_text_words(Objects::Target(0), Some(TextWordKind::Color))
    );
    let new = Effect::change_text_until_end_of_turn(Objects::Target(0), None);
    let back: Effect = serde_json::from_str(&serde_json::to_string(&new).unwrap()).unwrap();
    assert_eq!(back, new);
}

/// A cost to attack saved before it could scale by an amount ("{X} for
/// each, where X is ...", rule 107.3c) still loads, with no X.
#[test]
fn a_cost_to_attack_from_before_x_is_loads() {
    let mut old = serde_json::to_value(
        StaticAbility::cost_to_attack(
            ObjectFilter::creature(),
            Who::You,
            ManaCost::parse("{2}").unwrap(),
        )
        .with_x_is(Amount::Fixed(1)),
    )
    .unwrap();
    old["CostToAttack"].as_object_mut().unwrap().remove("x_is");
    let loaded: StaticAbility = serde_json::from_value(old).expect("the old shape loads");
    assert!(matches!(
        loaded,
        StaticAbility::CostToAttack { x_is: None, .. }
    ));
}

/// A pile decision saved before piles could number more than two (rule
/// 700.3): two piles, no `piles`, `made`, `at_random` or `add_to_chosen`.
#[test]
fn pile_decisions_from_before_three_piles_load() {
    use mtg_engine::effect::{CardDestination, CardSource};
    let choose: EffectChoice = serde_json::from_value(serde_json::json!({
        "ChoosePile": { "piles": [[], []], "chosen": "Hand", "other": "Graveyard" }
    }))
    .expect("two piles as an array load");
    assert!(matches!(
        choose,
        EffectChoice::ChoosePile { ref piles, add_to_chosen: false, .. } if piles.len() == 2
    ));
    let separate: EffectChoice = serde_json::from_value(serde_json::json!({
        "SeparatePiles": { "cards": [], "chooser": 1, "chosen": "Stay", "other": "Stay" }
    }))
    .expect("a separation without its new fields loads");
    assert!(matches!(
        separate,
        EffectChoice::SeparatePiles {
            piles: 2,
            at_random: false,
            add_to_chosen: false,
            ref made,
            ..
        } if made.is_empty()
    ));
    let effect: Effect = serde_json::from_value(serde_json::json!({
        "SeparatePiles": {
            "from": { "TopOfLibrary": 3 },
            "chooser": "Controller",
            "chosen": "Hand",
            "other": "Graveyard"
        }
    }))
    .expect("the effect without its new fields loads");
    assert_eq!(
        effect,
        Effect::separate_piles(
            CardSource::TopOfLibrary(3),
            PlayerRef::Controller,
            CardDestination::Hand,
            CardDestination::Graveyard,
        )
    );
}

/// A blockers decision saved before another player could declare them
/// (rule 509.1) loads as the player declaring their own.
#[test]
fn blocker_decisions_from_before_another_declarer_load() {
    let d: Decision = serde_json::from_value(serde_json::json!({
        "DeclareBlockers": { "player": 1 }
    }))
    .expect("a blockers decision without its new fields loads");
    assert_eq!(d, Decision::declare_blockers(P1));
    assert_eq!(
        serde_json::to_value(&d).unwrap(),
        serde_json::json!({ "DeclareBlockers": { "player": 1 } })
    );
}

/// Rule 601.2a: an object saved before it recorded who cast it
/// (`GameObject::cast_by`) loads as cast by no one recorded; and
/// `NthSpellThisTurn`'s `by_anyone` (601.2i) is left out when false, so
/// filters saved before it are the same JSON.
#[test]
fn objects_saved_before_cast_by_still_load() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    let spell = spell_at(&s, 0);
    assert_eq!(s.object(spell).unwrap().cast_by, Some(P0));
    let mut json = serde_json::to_value(&s).unwrap();
    let text = json.to_string();
    assert!(text.contains("cast_by"));
    fn strip(v: &mut serde_json::Value) {
        match v {
            serde_json::Value::Object(m) => {
                m.remove("cast_by");
                m.values_mut().for_each(strip);
            }
            serde_json::Value::Array(a) => a.iter_mut().for_each(strip),
            _ => {}
        }
    }
    strip(&mut json);
    let loaded: GameState = serde_json::from_value(json).expect("old save loads");
    assert_eq!(loaded.object(spell).unwrap().cast_by, None);

    let filter = ObjectFilter::spell().nth_spell_this_turn(2);
    let saved = serde_json::to_string(&filter).unwrap();
    assert!(!saved.contains("by_anyone"));
    let back: ObjectFilter = serde_json::from_str(&saved).unwrap();
    assert_eq!(back, filter);
}

/// Definitions saved before the opening-hand actions had terms still load:
/// the unit `"MayBeginGameOnBattlefield"` (rule 103.6a) and
/// `MayRevealFromOpeningHand`'s `at_first_upkeep` (103.6b), which reads as
/// the effect at the first upkeep.
#[test]
fn opening_hand_abilities_saved_before_their_terms_load() {
    let old: Ability = serde_json::from_str(r#"{"Static":"MayBeginGameOnBattlefield"}"#).unwrap();
    assert_eq!(
        old,
        Ability::Static(StaticAbility::may_begin_game_on_battlefield())
    );
    let effect = serde_json::to_string(&Effect::scry(3)).unwrap();
    let old: Ability = serde_json::from_str(&format!(
        r#"{{"Static":{{"MayRevealFromOpeningHand":{{"at_first_upkeep":{effect}}}}}}}"#
    ))
    .unwrap();
    assert_eq!(
        old,
        Ability::Static(StaticAbility::may_reveal_from_opening_hand(Effect::scry(3)))
    );
    // And a state with a decision saved before `exiling_for`.
    let d: Decision =
        serde_json::from_str(r#"{"OpeningHand":{"player":0,"candidates":[3]}}"#).unwrap();
    assert!(matches!(d, Decision::OpeningHand { exiling_for, .. } if exiling_for.is_empty()));
}

/// Special actions and delayed triggers saved before a special action
/// could stop a delayed trigger (rule 116.2c) still load: no `stops`, no
/// `key`.
#[test]
fn special_actions_saved_before_stopping_delayed_triggers_load() {
    let grant = mtg_engine::state::SpecialActionGrant {
        controller: P0,
        source: ObjectId(1),
        source_name: "Source".into(),
        cost: ManaCost::parse("{1}").unwrap(),
        effect: Effect::Sequence(vec![]),
        targets: vec![],
        stops: None,
        costs: vec![],
        ends: None,
    };
    let json = serde_json::to_string(&grant).unwrap();
    assert!(!json.contains("stops"));
    let back: mtg_engine::state::SpecialActionGrant = serde_json::from_str(&json).unwrap();
    assert_eq!(back, grant);
}

/// `Effect::MoveCounters::counter` became an `Option` (None: a counter of a
/// chosen kind, rule 122.5): a kind saved before still reads as `Some`, and
/// a counter-kind choice saved before it gained `onto`/`moving` still loads.
#[test]
fn old_move_counters_and_counter_kind_choices_still_load() {
    let old = r#"{"MoveCounters":{"from":"This","to":{"Target":0},"counter":"PlusOnePlusOne"}}"#;
    let effect: Effect = serde_json::from_str(old).expect("old effect loads");
    let Effect::MoveCounters { counter, .. } = &effect else {
        panic!("{effect:?}");
    };
    assert_eq!(*counter, Some(CounterKind::PlusOnePlusOne));
    let again: Effect = serde_json::from_str(&serde_json::to_string(&effect).unwrap()).unwrap();
    assert_eq!(again, effect);
    let choice = r#"{"CounterKind":{"object":3,"options":["PlusOnePlusOne"]}}"#;
    let choice: EffectChoice = serde_json::from_str(choice).expect("old choice loads");
    assert!(matches!(
        choice,
        EffectChoice::CounterKind {
            onto: None,
            moving: None,
            ..
        }
    ));
}

/// `Restriction::BlockAdditional` took a fixed number before it took an
/// `Amount` (rule 509.1a): a number saved then reads as a fixed amount.
#[test]
fn block_additional_saved_as_a_number_still_loads() {
    let old: Restriction = serde_json::from_str(r#"{"BlockAdditional":2}"#).expect("old loads");
    assert_eq!(old, Restriction::block_additional(2));
    let again: Restriction = serde_json::from_str(&serde_json::to_string(&old).unwrap()).unwrap();
    assert_eq!(again, old);
}

/// A permanent waiting for an "as this enters" choice, saved before an
/// entry record could be a turning face up (rule 708.11), still loads as an
/// entry.
#[test]
fn an_entering_choice_saved_before_turning_face_up_records_still_loads() {
    let pt = |p: i32| mtg_engine::effect::CharacteristicChanges {
        set_base_pt: Some((p, p)),
        ..Default::default()
    };
    let shifter = CardDefinition::creature(
        OracleId::new("test-sizer"),
        "Test Sizer",
        "{0}",
        &["Shapeshifter"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::AsEntersBecomes {
        options: vec![pt(1), pt(2)],
        by_coin_flip: false,
    }));
    let s = Scenario::new().card_in_hand(P0, shifter).build();
    let card = s.find_in_hand_named(P0, "Test Sizer").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_eq!(s.entering.len(), 1);
    let json: serde_json::Value = serde_json::to_value(&s).unwrap();
    let entry = json["entering"][0].as_object().unwrap();
    assert!(!entry.contains_key("turning_face_up") && !entry.contains_key("becomes_chosen"));
    let loaded: GameState = serde_json::from_value(json).unwrap();
    assert_eq!(loaded.entering[0].turning_face_up, None);
    assert_eq!(loaded, s);
}

/// States saved before haunt, devour's memory, the resolved zone change,
/// clash's top-or-bottom and the level up mark still load: each new field
/// reads as its default (`haunting`, `devoured`, `resolved`, `clash`,
/// `level_up`).
#[test]
fn states_saved_before_haunting_and_devoured_load() {
    let thrull = CardDefinition::creature(
        OracleId::new("test-thrull"),
        "Thrull",
        "{0}",
        &["Thrull"],
        1,
        1,
    )
    .with_ability(Ability::haunt())
    .with_ability(Ability::level_up("{1}"));
    let kill = CardDefinition::instant(OracleId::new("test-kill"), "Kill", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .permanent(P0, thrull)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(P0, kill)
        .build();
    let thrull = s.find_on_battlefield_named(P0, "Thrull").unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let k = s.find_in_hand_named(P0, "Kill").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, k, vec![Target::Object(thrull)], Payment::default()).unwrap(),
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let card = s.exile[0];
    assert_eq!(s.object(card).unwrap().haunting, Some(bears));
    let mut json = serde_json::to_value(&s).unwrap();
    assert!(json.to_string().contains("haunting"));
    fn strip(v: &mut serde_json::Value) {
        match v {
            serde_json::Value::Object(m) => {
                for key in ["haunting", "devoured", "resolved", "clash", "level_up"] {
                    m.remove(key);
                }
                m.values_mut().for_each(strip);
            }
            serde_json::Value::Array(a) => a.iter_mut().for_each(strip),
            _ => {}
        }
    }
    strip(&mut json);
    let loaded: GameState = serde_json::from_value(json).expect("old save loads");
    assert_eq!(loaded.object(card).unwrap().haunting, None);
    assert!(loaded.object(bears).unwrap().devoured.is_empty());
}

/// States saved before buyback, multikicker counts, `TargetSpec::if_cast`
/// and mana abilities for a chosen player load: a spell on the stack with
/// no `buyback` / `times_kicked` recorded paid neither.
#[test]
fn states_saved_before_buyback_and_times_kicked_load() {
    let spell = CardDefinition::sorcery(OracleId::new("test-again"), "Again", "{0}")
        .spell(vec![], Effect::draw(1))
        .with_ability(Ability::buyback("{0}"));
    let s = Scenario::new().card_in_hand(P0, spell).build();
    let card = s.find_in_hand_named(P0, "Again").unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Buyback],
        ..Payment::default()
    };
    let s = cast_from(&s, P0, card, vec![], payment).unwrap();
    let mtg_engine::stack::StackSource::Spell(on_stack) = s.stack[0].source else {
        panic!("a spell");
    };
    assert!(s.object(on_stack).unwrap().costs_paid.buyback);
    let mut json = serde_json::to_value(&s).unwrap();
    fn strip(v: &mut serde_json::Value) {
        match v {
            serde_json::Value::Object(m) => {
                for key in ["buyback", "times_kicked", "if_cast", "mana_player"] {
                    m.remove(key);
                }
                m.values_mut().for_each(strip);
            }
            serde_json::Value::Array(a) => a.iter_mut().for_each(strip),
            _ => {}
        }
    }
    strip(&mut json);
    let loaded: GameState = serde_json::from_value(json).expect("old save loads");
    let paid = &loaded.object(on_stack).unwrap().costs_paid;
    assert!(!paid.buyback);
    assert_eq!(paid.times_kicked, 0);
}

/// Saves from before coin flips recorded their result (rule 705.2) and
/// before "damage dealt to you as though its source had infect" named its
/// recipient (702.90b) still load: no result, any recipient.
#[test]
fn flips_and_infect_statics_saved_before_their_new_fields_load() {
    let flip: GameEvent =
        serde_json::from_str(r#"{"CoinsFlipped":{"player":0,"count":2}}"#).expect("old loads");
    assert_eq!(
        flip,
        GameEvent::CoinsFlipped {
            player: P0,
            count: 2,
            won: None
        }
    );
    let infect: StaticAbility = serde_json::from_str(
        r#"{"DamageDealtAsThoughSourceHad":{"keyword":"Infect","from":null}}"#,
    )
    .expect("old loads");
    assert_eq!(
        infect,
        StaticAbility::DamageDealtAsThoughSourceHad {
            keyword: Keyword::Infect,
            from: None,
            to: None
        }
    );
}

/// Saves from before "remove that counter or put another" and targets of
/// an opponent's choice still load: neither.
#[test]
fn counter_choice_and_target_specs_saved_before_their_new_fields_load() {
    let old: Effect =
        serde_json::from_str(r#"{"AnotherCounterOfChosenKind":{"target":0}}"#).expect("old loads");
    assert_eq!(old, Effect::another_counter_of_chosen_kind(0));
    let spec = serde_json::to_value(TargetSpec::creature()).unwrap();
    assert!(spec.get("chosen_by_opponent").is_none());
    let back: TargetSpec = serde_json::from_value(spec).unwrap();
    assert!(!back.chosen_by_opponent);
}

/// Costs and effects saved before they took amounts or gained fields:
/// `Cost::RevealCards::count` and `Effect::RemoveUpToCounters::max` were
/// numbers (now amounts: "reveal X cards", "up to X", rule 107.3a);
/// `Cost::PutIntoGraveyard` had no `to`, `Cost::TapMatching` no
/// `together`, `Ability::Cycling` no `other`/`text`,
/// `StaticAbility::AsEntersChooseObject` and `Decision::EnterChooseObject`
/// no `any_number`: each still loads.
#[test]
fn costs_and_effects_saved_before_amounts_and_new_fields_load() {
    let reveal = Cost::reveal_cards(ObjectFilter::card_in_hand(), 2, vec![]);
    let json = serde_json::to_string(&reveal).unwrap();
    assert!(json.contains(r#""count":{"Fixed":2}"#), "{json}");
    let old = json.replace(r#""count":{"Fixed":2}"#, r#""count":2"#);
    assert_eq!(
        serde_json::from_str::<Cost>(&old).expect("old loads"),
        reveal
    );

    let remove = Effect::remove_up_to_counters(Objects::Target(0), 3);
    let json = serde_json::to_string(&remove).unwrap();
    assert!(json.contains(r#""max":{"Fixed":3}"#), "{json}");
    let old = json.replace(r#""max":{"Fixed":3}"#, r#""max":3"#);
    assert_eq!(
        serde_json::from_str::<Effect>(&old).expect("old loads"),
        remove
    );

    // Defaults aren't written, so what's written now is what was saved.
    for (value, field) in [
        (
            serde_json::to_string(&Cost::PutIntoGraveyard {
                filter: ObjectFilter::card_in_hand(),
                count: 1,
                to: mtg_engine::effect::CardDestination::Graveyard,
            })
            .unwrap(),
            "\"to\"",
        ),
        (
            serde_json::to_string(&Cost::tap_matching(ObjectFilter::creature(), 2)).unwrap(),
            "together",
        ),
        (
            serde_json::to_string(&Ability::cycling("{2}")).unwrap(),
            "other",
        ),
        (
            serde_json::to_string(&Ability::as_enters_may_choose_objects(
                ObjectFilter::creature(),
                2,
                Effect::draw(1),
            ))
            .unwrap(),
            "any_number",
        ),
    ] {
        assert!(!value.contains(field), "{value}");
    }
    let cost: Cost = serde_json::from_str(
        &serde_json::to_string(&Cost::tap_matching(ObjectFilter::creature(), 2)).unwrap(),
    )
    .unwrap();
    assert_eq!(cost, Cost::tap_matching(ObjectFilter::creature(), 2));
    let cycling: Ability =
        serde_json::from_str(&serde_json::to_string(&Ability::cycling("{2}")).unwrap()).unwrap();
    assert_eq!(cycling, Ability::cycling("{2}"));
    let decision: Decision = serde_json::from_str(
        r#"{"EnterChooseObject":{"player":0,"object":4,"candidates":[5],"resume_priority":0}}"#,
    )
    .expect("old loads");
    assert!(matches!(
        decision,
        Decision::EnterChooseObject {
            any_number: false,
            ..
        }
    ));
}

/// Rules 614.1a / 616.1: a state asking a question in the middle of an
/// action (`Decision::OptionalReplacement`, with `GameState::under_way`)
/// saves and loads unchanged.
#[test]
fn a_state_asking_in_the_middle_of_an_action_round_trips_through_json() {
    let sliver = CardDefinition::creature(
        OracleId::new("test-saved-sliver"),
        "Saved Sliver",
        "{0}",
        &["Sliver"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: ObjectFilter::attached_self(),
        },
        instead: Instead::Optional(Box::new(Instead::PutOnTopOfLibrary)),
    }));
    let slay = CardDefinition::sorcery(OracleId::new("test-saved-slay"), "Saved Slay", "{0}")
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature())],
            Effect::Destroy(Objects::Target(0)),
        );
    let s = Scenario::new()
        .permanent(P1, sliver)
        .card_in_hand(P0, slay)
        .build();
    let target = s.find_on_battlefield_named(P1, "Saved Sliver").unwrap();
    let card = s.find_in_hand_named(P0, "Saved Slay").unwrap();
    let cast = cast_from(
        &s,
        P0,
        card,
        vec![Target::Object(target)],
        Payment::default(),
    );
    let asked = resolve_top(&cast.unwrap());
    assert!(matches!(
        asked.pending,
        Some(Decision::OptionalReplacement { .. })
    ));
    let text = serde_json::to_string(&asked).unwrap();
    let back: GameState = serde_json::from_str(&text).unwrap();
    assert_eq!(back, asked);
    let yes = act(
        &back,
        GameAction::ChooseOption {
            player: P1,
            option: 1,
        },
    );
    assert!(yes.find_in_graveyard_named(P1, "Saved Sliver").is_none());
}

/// Saves from before "gained by its controller's own spell or ability"
/// (Rain of Gore), activated-only stack-ability targets (Reroute), a land
/// filter on "can't play lands" (Conjurer's Ban), "abilities of" in a
/// characteristic change (Concerted Effort) and the cause of a
/// destruction (Cobra Trap) still load: none of them set.
#[test]
fn replacement_and_control_shapes_saved_before_their_new_fields_load() {
    fn old_form_loads<T>(value: T, new_field: &str)
    where
        T: serde::Serialize + serde::de::DeserializeOwned + PartialEq + std::fmt::Debug,
    {
        let json = serde_json::to_string(&value).unwrap();
        assert!(!json.contains(new_field), "{json}");
        let loaded: T = serde_json::from_str(&json).expect("old save loads");
        assert_eq!(loaded, value);
    }
    old_form_loads(
        mtg_engine::ability::ProposedEvent::life_gained(Who::You),
        "own_spell_or_ability",
    );
    old_form_loads(
        TargetFilter::stack_ability(ControllerFilter::Any),
        "activated_only",
    );
    old_form_loads(StaticAbility::cant_play_lands(Who::You), "\"lands\"");
    old_form_loads(CharacteristicChanges::default(), "add_abilities_of");

    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let destroyed = s
        .history
        .this_turn
        .iter()
        .find(|e| matches!(e, GameEvent::Destroyed { .. }))
        .unwrap()
        .clone();
    let mut json = serde_json::to_value(&destroyed).unwrap();
    json["Destroyed"]
        .as_object_mut()
        .unwrap()
        .remove("cause")
        .expect("recorded now");
    let loaded: GameEvent = serde_json::from_value(json).expect("old save loads");
    assert!(matches!(loaded, GameEvent::Destroyed { cause: None, .. }));
}

/// A state saved before static preventions recorded their controllers'
/// choices (rules 615.7, 616.1: `static_preventions`) still loads, with
/// none made, and a prevention amount saved before the optional and
/// per-source amounts still reads as it did.
#[test]
fn a_state_saved_before_static_prevention_choices_still_loads() {
    let s = Scenario::new().build();
    let mut json: serde_json::Value = serde_json::to_value(&s).unwrap();
    json.as_object_mut().unwrap().remove("static_preventions");
    let loaded: GameState = serde_json::from_value(json).expect("loads without the field");
    assert!(loaded.static_preventions.is_empty());
    let amount: PreventionAmount =
        serde_json::from_value(serde_json::json!({"N": {"Fixed": 2}})).unwrap();
    assert_eq!(amount, PreventionAmount::N(Amount::Fixed(2)));
}

/// An additional step saved before it named the player who gets it (the
/// bare step) still reads as the controller's (rule 500.10a).
#[test]
fn an_additional_step_saved_before_it_named_a_player_loads() {
    let loaded: Effect = serde_json::from_value(serde_json::json!({"AdditionalStep": "Upkeep"}))
        .expect("old save loads");
    assert_eq!(loaded, Effect::additional_step(Step::Upkeep));
}

/// Rules 614.1a / 608.2d: a state asking a replacement effect's choice
/// (`Decision::ReplacementEffectChoice`) round-trips through JSON, and the
/// loaded state answers the same.
#[test]
fn a_state_asking_a_replacement_effects_choice_round_trips_through_json() {
    let lich = CardDefinition::creature(OracleId::new("test-lich"), "Test Lich", "{0}", &[], 3, 3)
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::DamageDealt {
                source: ObjectFilter::in_zone(FilterZone::Any),
                opponents_only: false,
                combat: None,
                to: Some(ObjectFilter::attached_self()),
                to_player: None,
            },
            instead: Instead::Effect(Box::new(Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: ObjectFilter::permanent(),
                count: Amount::EventAmount,
            })),
        }));
    let s = Scenario::new()
        .permanent(P1, lich)
        .battlefield(P1, &[FOREST, FOREST, FOREST])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let target = s.find_on_battlefield_named(P1, "Test Lich").unwrap();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            bolt,
            vec![Target::Object(target)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(matches!(
        s.pending,
        Some(Decision::ReplacementEffectChoice { .. })
    ));
    let json = serde_json::to_string(&s).unwrap();
    let back: GameState = serde_json::from_str(&json).unwrap();
    assert_eq!(back, s);
    let forests = back.find_all_on_battlefield(P1, &FOREST);
    let s = choose(&back, P1, forests);
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield_named(P1, "Test Lich").is_some());
}

/// A spell saved before it recorded the mana paid for counters (rules
/// 118.8, 601.2b: `StaticAbility::OptionalManaForCounters`) loads with
/// none paid.
#[test]
fn costs_paid_saved_without_mana_for_counters_still_load() {
    let loaded: mtg_engine::object::CostsPaid =
        serde_json::from_value(serde_json::json!({ "buyback": true })).expect("old save loads");
    assert!(loaded.mana_for_counters.is_empty());
    assert!(loaded.buyback);
}

/// A damage instruction saved before it could carry other sources' damage
/// (`Effect::DealDamageAtOnce::also`, rules 120.3, 120.4a) loads with none.
#[test]
fn deal_damage_at_once_saved_without_other_sources_still_loads() {
    let loaded: Effect = serde_json::from_value(serde_json::json!({ "DealDamageAtOnce": {
        "from": "This",
        "parts": [[{ "Target": 0 }, { "Fixed": 2 }]],
    } }))
    .expect("old save loads");
    assert_eq!(
        loaded,
        Effect::damage_at_once(Objects::This, vec![(DamageTo::Target(0), Amount::Fixed(2))])
    );
}

/// A permanent waiting on its "as this enters" choices saved before devour
/// choices were held (`EnteringChoice::devouring`, rule 702.82a) loads
/// holding none.
#[test]
fn an_entering_choice_saved_before_held_devour_choices_loads() {
    let loaded: mtg_engine::state::EnteringChoice = serde_json::from_value(serde_json::json!({
        "object": 7,
        "looked_at": null,
        "devoured": 1,
    }))
    .expect("old save loads");
    assert!(loaded.devouring.is_empty());
    assert_eq!(loaded.devoured, Some(1));
}

/// The cards of the saved puzzle `saved/puzzle_1.json` (a state
/// saved before games carried their card tables), named here so
/// the fixture cards keep them: Slickshot Show-Off, Mountain, Monastery
/// Swiftspear, Lightning Bolt, Violent Urge, Mutagenic Growth and the
/// rest of its position.
const PUZZLE_1_CARDS: [&str; 10] = [
    "0ef80a38-f464-4d1f-9e81-d4087d6ecc9b",
    "17039058-822d-409f-938c-b727a366ba63",
    "4457ed35-7c10-48c8-9776-456485fdf070",
    "74c7a029-59aa-4511-8e4c-f8f167cda4e2",
    "a3fb7228-e76b-4e96-a40e-20b5fed75685",
    "ac641490-ca14-48d7-8cc4-b69ce984befa",
    "c17b9e5b-58b6-4ccf-8283-945ba77429e7",
    "c5acf2a5-40f4-433d-a74d-1cb56c521464",
    "dafd2713-d1bc-474b-b390-d2ff20b5375e",
    "ed206651-3d9b-4546-8d45-0682817192fd",
];

/// A state saved before games carried their card tables (a puzzle,
/// its printed cards by reference) loads with its
/// table built from its cards and what they reference, and plays: its
/// solution wins.
#[test]
fn a_state_saved_before_card_tables_loads_with_one_and_plays() {
    let saved: serde_json::Value =
        serde_json::from_str(include_str!("saved/puzzle_1.json")).unwrap();
    assert!(saved["state"].get("card_table").is_none());
    let mut s: GameState = serde_json::from_value(saved["state"].clone()).expect("loads");
    for id in PUZZLE_1_CARDS {
        let id = OracleId::new(id);
        let in_game = s
            .objects
            .values()
            .any(|o| o.card.oracle_id.as_ref() == Some(&id));
        assert_eq!(s.card_table.contains(&id), in_game, "{id}");
    }
    let solution: Vec<GameAction> = serde_json::from_value(saved["solution"].clone()).unwrap();
    let flags = ApplyFlags {
        auto_pass: vec![P1],
    };
    for action in solution {
        // The opponent declares no blockers (the puzzle's solution leaves
        // that to the client).
        if let Some(Decision::DeclareBlockers { player: P1, .. }) = s.pending {
            s = apply(&s, GameAction::declare_blockers(P1, vec![]).build(), &flags).unwrap();
        }
        s = apply(&s, action, &flags).unwrap_or_else(|e| panic!("{e}"));
    }
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P0) });
}

/// The card table is saved like the game's cards: each printed card or
/// registered token by reference (in the client's form, with every
/// object's definition inline, too), a card no registry has whole; both
/// forms load as the same state. A state saved without a table loads with
/// the same one, built from its cards; a saved entry that no longer loads
/// is left out, and the table completed, rather than failing the load.
#[test]
fn the_card_table_saves_by_reference_and_old_saves_load_with_it() {
    let s = Scenario::new()
        .hand(
            P0,
            &[VANILLE_CHEERFUL_LCIE, TARMOGOYF_NEST, THRABEN_INSPECTOR],
        )
        .card_in_hand(
            P0,
            CardDefinition::sorcery(OracleId::new("test-venture"), "Test Venture", "{0}")
                .spell(vec![], Effect::venture()),
        )
        .build();
    assert!(s.card_table.contains(&RAGNAROK_DIVINE_DELIVERANCE));
    let compact = serde_json::to_value(&s).unwrap();
    let inline = saved_cards::with_definitions_inline(|| serde_json::to_value(&s).unwrap());
    for json in [&compact, &inline] {
        let table = json["card_table"].as_object().unwrap();
        assert_eq!(table.len(), s.card_table.len());
        let by_reference = |id: &OracleId| table[id.as_str()].get("name").is_none();
        assert!(by_reference(&RAGNAROK_DIVINE_DELIVERANCE));
        assert!(by_reference(&cards::token_ids::CLUE));
        assert_eq!(table[cards::token_ids::CLUE.as_str()]["token"], true);
        assert!(!by_reference(&OracleId::new("test-venture")));
        let back: GameState = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(back, s);
    }

    let mut old = compact.clone();
    old.as_object_mut().unwrap().remove("card_table");
    let back: GameState = serde_json::from_value(old).unwrap();
    assert_eq!(back.card_table, s.card_table);

    let mut stale = compact;
    stale["card_table"].as_object_mut().unwrap().insert(
        "not-a-card".into(),
        serde_json::json!({ "oracle_id": "not-a-card" }),
    );
    let back: GameState = serde_json::from_value(stale).expect("loads");
    assert_eq!(back.card_table, s.card_table);
}

/// A token saved before the number its characteristic-defining ability
/// reads was bound to the object that created it (`SourceRelation::Named`,
/// rule 201.5a) still finds that object through `GameObject::created_by`;
/// one created since saves the object in its ability.
#[test]
fn a_token_named_its_creator_before_the_name_was_bound() {
    let fade = Amount::Quantity {
        of: Objects::Matching(ObjectFilter::permanent().created_this_token()),
        what: Quantity::Counters(CounterKind::fade()),
    };
    let token = CardDefinition::creature_token("Saproling", &[], &["Saproling"], 0, 0)
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: fade.clone(),
                toughness: fade,
            },
        ));
    let maker =
        CardDefinition::enchantment(OracleId::new("test-burst"), "Test Burst", "{0}").with_ability(
            Ability::activated(vec![], vec![], Effect::create_tokens(token.clone(), 1)),
        );
    let mut s = Scenario::new()
        .permanent(P0, maker)
        .counters(P0, &OracleId::new("test-burst"), CounterKind::fade(), 4)
        .permanent(P0, token)
        .build();
    let maker = s.find_on_battlefield_named(P0, "Test Burst").unwrap();
    let old = s.find_on_battlefield_named(P0, "Saproling Token").unwrap();
    // As the token was saved then: only `created_by` says what made it.
    s.object_mut(old).unwrap().created_by = Some(maker);
    let s = resolve_top(&activate(&s, P0, maker, 0, vec![], Payment::default()).unwrap());
    let new = *s.battlefield.last().unwrap();
    let json = serde_json::to_value(&s).unwrap();
    assert!(
        json["objects"][old.0.to_string()]
            .to_string()
            .contains("CreatedIt")
    );
    assert!(
        json["objects"][new.0.to_string()]
            .to_string()
            .contains("Named")
    );
    let back: GameState = serde_json::from_value(json).unwrap();
    assert_eq!(back, s);
    assert_eq!((back.power(old), back.power(new)), (Some(4), Some(4)));
}

/// A permanent saved before who put it there (608.2c) was recorded, and a
/// change of characteristics saved before it could remove quoted abilities
/// (113.10b), still load.
#[test]
fn states_saved_before_put_by_and_lost_abilities_load() {
    let s = Scenario::new().battlefield(P0, &[BEAR_CUB]).build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let mut object = serde_json::to_value(s.object(bear).unwrap()).unwrap();
    object.as_object_mut().unwrap().remove("put_by");
    let loaded: GameObject = serde_json::from_value(object).expect("old save loads");
    assert_eq!(loaded.put_by, None);
    let mut changes = serde_json::to_value(CharacteristicChanges::default()).unwrap();
    changes.as_object_mut().unwrap().remove("lose_abilities");
    let loaded: CharacteristicChanges = serde_json::from_value(changes).expect("old save loads");
    assert!(loaded.lose_abilities.is_empty());
}

/// Rule 613.1b: control changes were saved as who gets the permanent back,
/// a stealing Aura's too, with no default controller on the object.
#[test]
fn control_changes_saved_as_the_previous_controller_still_load() {
    let s = Scenario::new()
        .battlefield(P0, &[CONFISCATE])
        .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let aura = s.find_on_battlefield(P0, &CONFISCATE).unwrap();
    let held = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let borrowed = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let mut old = serde_json::to_value(&s).unwrap();
    old["objects"][aura.0.to_string()]["attached_to"] = serde_json::json!(held.0);
    for id in [held, borrowed] {
        old["objects"][id.0.to_string()]["controller"] = serde_json::json!(0);
    }
    old["continuous_effects"] = serde_json::json!([
        { "kind": { "ControlChange": { "previous": 1 } }, "affected": [held.0],
          "duration": { "WhileAttached": aura.0 }, "timestamp": 90 },
        { "kind": { "ControlChange": { "previous": 1 } }, "affected": [borrowed.0],
          "duration": "UntilEndOfTurn", "timestamp": 91 },
    ]);
    old["next_timestamp"] = serde_json::json!(92);
    let s: GameState = serde_json::from_value(old).expect("old save loads");
    assert_eq!(s.object(held).unwrap().controller, P0);
    assert_eq!(s.object(borrowed).unwrap().controller, P0);
    let again: GameState =
        serde_json::from_str(&serde_json::to_string(&s).unwrap()).expect("round trip");
    assert_eq!(again, s);
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(s.object(held).unwrap().controller, P0, "still enchanted");
    assert_eq!(
        s.object(borrowed).unwrap().controller,
        P1,
        "the loan is over"
    );
}

/// `Effect::SkipNextCombatPhase` saved before it could be limited to the
/// turn was the player alone.
#[test]
fn a_skipped_combat_phase_saved_as_its_player_loads() {
    for player in [PlayerRef::Controller, PlayerRef::Target(0)] {
        let loaded: Effect =
            serde_json::from_value(serde_json::json!({"SkipNextCombatPhase": player})).unwrap();
        assert_eq!(loaded, Effect::skip_next_combat_phase(player));
        for effect in [loaded, Effect::skip_next_combat_phase_this_turn(player)] {
            let json = serde_json::to_value(&effect).unwrap();
            assert_eq!(serde_json::from_value::<Effect>(json).unwrap(), effect);
        }
    }
}

/// Costs to block saved before they could have an X or costs beyond mana
/// (rules 107.3c, 509.1d), cost increases to activate from before they could
/// add other costs (118.8), and activated abilities from before "activate
/// only as an instant" (602.5e) still load.
#[test]
fn combat_and_activation_costs_saved_before_their_new_fields_load() {
    let block: StaticAbility = serde_json::from_value(serde_json::json!({
        "CostToBlock": {
            "blockers": serde_json::to_value(ObjectFilter::creature()).unwrap(),
            "cost": serde_json::to_value(ManaCost::parse("{1}").unwrap()).unwrap(),
        }
    }))
    .expect("the old shape loads");
    assert_eq!(
        block,
        StaticAbility::cost_to_block(ObjectFilter::creature(), ManaCost::parse("{1}").unwrap())
    );
    let without = |value: serde_json::Value, outer: &str, field: &str| {
        let mut value = value;
        value[outer].as_object_mut().unwrap().remove(field);
        value
    };
    let more = StaticAbility::activation_cost_increase(ObjectFilter::creature(), "{1}");
    let saved = serde_json::to_value(more.clone().plus_costs(vec![Cost::DiscardHand])).unwrap();
    let old = without(saved, "ActivationCostIncrease", "costs");
    assert_eq!(serde_json::from_value::<StaticAbility>(old).unwrap(), more);
    let saved = serde_json::to_value(more.clone().for_each_symbol(Color::Black)).unwrap();
    let old = without(saved, "ActivationCostIncrease", "per_symbol");
    assert_eq!(serde_json::from_value::<StaticAbility>(old).unwrap(), more);
    let ability = Ability::mana_ability(vec![Cost::Tap], Effect::add_mana(ManaType::Green));
    let saved = serde_json::to_value(ability.clone().activate_only_as_instant()).unwrap();
    let old = without(saved, "Activated", "only_as_instant");
    assert_eq!(serde_json::from_value::<Ability>(old).unwrap(), ability);
}

/// Delayed and waiting triggered abilities saved before they kept what
/// "this" was as they were created (rules 400.7, 603.7c) load, and find
/// their source.
#[test]
fn delayed_triggers_saved_before_source_found_load() {
    let back = CardDefinition::creature(OracleId::new("homing"), "Homing", "{0}", &["Bird"], 1, 1)
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::delayed(
                mtg_engine::state::DelayedAt::NextEndStep,
                Effect::ReturnToHand(Objects::This),
            ),
        ));
    let s = Scenario::new().permanent(P0, back).build();
    let bird = s.find_on_battlefield_named(P0, "Homing").unwrap();
    let s = resolve_top(&activate(&s, P0, bird, 0, vec![], Payment::default()).unwrap());
    let mut json = serde_json::to_value(&s).unwrap();
    json["delayed_triggers"][0]
        .as_object_mut()
        .unwrap()
        .remove("source_found")
        .expect("kept");
    let s: GameState = serde_json::from_value(json).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_stack(&s);
    assert!(s.find_in_hand_named(P0, "Homing").is_some());
}

/// Choices of a number, coin streaks and piles from before they could be
/// secret, limited (rule 705.2) or chosen later (101.4) load as they were.
#[test]
fn number_streak_and_pile_effects_saved_before_their_new_fields_load() {
    let number: EffectChoice =
        serde_json::from_value(serde_json::json!({ "Number": { "min": 0, "max": null } })).unwrap();
    assert_eq!(
        number,
        EffectChoice::Number {
            min: 0,
            max: None,
            secretly: false
        }
    );
    let streak: Effect = serde_json::from_value(serde_json::json!({
        "FlipCoinsUntilLost": { "player": "Controller" }
    }))
    .unwrap();
    assert_eq!(streak, Effect::flip_coins_until_lost(PlayerRef::Controller));
    let pile: Effect = serde_json::from_value(serde_json::json!({
        "ChoosePile": {
            "piles": ["LastMoved", "Tracked"],
            "chooser": "EachOpponent",
            "chosen": "Hand",
            "other": "Graveyard"
        }
    }))
    .unwrap();
    assert!(matches!(
        pile,
        Effect::ChoosePile {
            add_to_chosen: false,
            ..
        }
    ));
}

/// "Spend only black mana on X" saved as one color loads as `XMana`.
#[test]
fn a_color_x_is_paid_in_saved_alone_still_loads() {
    let old = serde_json::json!({ "SpendOnlyColorOnX": "Black" });
    let loaded: Ability = serde_json::from_value(old).expect("old save loads");
    let now = Ability::SpendOnlyColorOnX(Color::Black.into());
    assert_eq!(loaded, now);
    let json = serde_json::to_value(&now).unwrap();
    assert_eq!(serde_json::from_value::<Ability>(json).unwrap(), now);
}

/// A prevention shield's event saved before it recorded the damage's source
/// still loads.
#[test]
fn a_shield_prevented_event_without_its_source_loads() {
    let e: GameEvent =
        serde_json::from_str(r#"{"ShieldPrevented":{"origin":1,"amount":2}}"#).unwrap();
    assert_eq!(e.amount(), 2);
    assert!(e.objects().is_empty());
}

/// "Is the chosen type" was `set_chosen_land_type` in older saves.
#[test]
fn an_older_chosen_land_type_change_still_reads() {
    let mut value = serde_json::to_value(CharacteristicChanges::default()).unwrap();
    value["set_chosen_land_type"] = true.into();
    let read: CharacteristicChanges = serde_json::from_value(value).unwrap();
    assert!(read.set_chosen_type && !read.set_second_chosen_type);
}

/// A regeneration shield and a triggered ability saved before shields could
/// do more, and before an ability's X could be stated, still load.
#[test]
fn saved_shields_and_triggered_abilities_still_load() {
    let shield: ContinuousEffectKind = serde_json::from_str(r#""RegenerationShield""#).unwrap();
    assert_eq!(shield, ContinuousEffectKind::RegenerationShield);
    let ability = Ability::triggered(Trigger::this_dies(), vec![], Effect::draw(1));
    let json = serde_json::to_value(&ability).unwrap();
    let saved = &json["Triggered"];
    assert!(saved.get("bushido").is_none() && saved.get("x_is").is_none());
    assert_eq!(serde_json::from_value::<Ability>(json).unwrap(), ability);
}

/// Rule 707.10: `CopySpellBy` named a target's index before it could copy
/// any spell ("copy this spell"); a save from then still loads.
#[test]
fn a_copy_of_a_target_spell_saved_by_its_index_loads() {
    let saved = r#"{ "CopySpellBy": { "target": 1, "copier": "Controller" } }"#;
    let effect: Effect = serde_json::from_str(saved).unwrap();
    assert_eq!(
        effect,
        Effect::CopySpellBy {
            spell: Objects::Target(1),
            copier: PlayerRef::Controller,
        }
    );
}

/// Saves from before an activation recorded whether {T} was in its cost,
/// before `SpellAlternativeCost` said whose spells it's for, and before a
/// payment named the colors spent on X.
#[test]
fn costs_saved_without_their_newer_parts_load() {
    let event: GameEvent = serde_json::from_value(serde_json::json!({
        "AbilityActivated": {
            "player": 0, "source": 5, "loyalty": false, "loyalty_removed": 0
        }
    }))
    .unwrap();
    assert!(matches!(
        event,
        GameEvent::AbilityActivated {
            tap_cost: false,
            from: None,
            x_in_cost: false,
            ..
        }
    ));
    let now = StaticAbility::SpellAlternativeCost {
        spells: ObjectFilter::spell(),
        cost: ManaCost::parse("{1}").unwrap(),
        once_each_turn: false,
        casters: Who::You,
        x_is: None,
        other: vec![],
        as_though_flash: false,
    };
    let saved = serde_json::to_value(&now).unwrap();
    let fields = saved["SpellAlternativeCost"].as_object().unwrap();
    assert!(!fields.contains_key("casters") && !fields.contains_key("x_is"));
    assert_eq!(serde_json::from_value::<StaticAbility>(saved).unwrap(), now);
    let saved = serde_json::to_value(Payment::default()).unwrap();
    assert!(saved.get("x_colors").is_none());
    assert_eq!(
        serde_json::from_value::<Payment>(saved).unwrap(),
        Payment::default()
    );
}

/// Rule 404.3: a state asking for the order of cards put into a graveyard
/// (`Decision::OrderGraveyardCards`) saves and loads unchanged.
#[test]
fn a_state_asking_for_the_order_of_graveyard_cards_round_trips_through_json() {
    let wrath = CardDefinition::sorcery(OracleId::new("wrath"), "Wrath", "{0}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
    );
    let reader = CardDefinition::sorcery(OracleId::new("reader"), "Reader", "{0}").spell(
        vec![],
        Effect::exile(Objects::Matching(
            ObjectFilter::top_creature_card_of_your_graveyard(),
        )),
    );
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .card_in_hand(P0, wrath)
        .card_in_hand(P0, reader)
        .build();
    let card = s.find_in_hand_named(P0, "Wrath").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let Some(Decision::OrderGraveyardCards { cards, .. }) = &s.pending else {
        panic!("expected the order, got {:?}", s.pending);
    };
    let back: GameState = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!(back, s);
    let answer = |s: &GameState| choose(s, P0, cards.clone());
    assert_eq!(answer(&back), answer(&s));
}

/// Rules 603.7b / 608.2d: `DelayedAt::TapsForManaThisTurn` was
/// `YouTapForManaThisTurn`, about its controller only; `Effect::BidLife`'s
/// opening bid was a number; mana restrictions had no cumulative upkeep.
#[test]
fn delayed_taps_for_mana_and_bids_saved_before_still_load() {
    use mtg_engine::state::{DelayedAt, TapsForMana};
    let what = ObjectFilter::permanent().subtype("Mountain");
    let old = serde_json::json!({
        "YouTapForManaThisTurn": serde_json::to_value(&what).unwrap()
    });
    let loaded: DelayedAt = serde_json::from_value(old).expect("the old shape loads");
    let now = DelayedAt::TapsForManaThisTurn(TapsForMana {
        who: Who::You,
        what,
    });
    assert_eq!(loaded, now);
    let back: DelayedAt = serde_json::from_value(serde_json::to_value(&now).unwrap()).unwrap();
    assert_eq!(back, now);

    let bid = Effect::BidLife {
        players: vec![PlayerRef::EachPlayer],
        opening: Amount::Fixed(1),
        then: Box::new(Effect::draw(1)),
    };
    let mut old = serde_json::to_value(&bid).unwrap();
    old["BidLife"]["opening"] = serde_json::json!(1);
    assert_eq!(serde_json::from_value::<Effect>(old).unwrap(), bid);

    let restriction: mtg_engine::mana::ManaRestriction = serde_json::from_value(
        serde_json::json!({ "spells": null, "abilities_of": null, "other_costs": true }),
    )
    .unwrap();
    assert!(!restriction.cumulative_upkeep);
}

/// Rule 602.2b: a mana source says what its own costs need only when they
/// need something: its shape is otherwise as older clients and saves have it.
#[test]
fn a_mana_source_without_costs_of_its_own_reads_and_writes_as_before() {
    let plain = ManaSource::new(ObjectId(3), 1, Some(ManaType::Red));
    let old = serde_json::json!({ "source": 3, "ability": 1, "mana_choice": "Red" });
    assert_eq!(serde_json::to_value(&plain).unwrap(), old);
    assert_eq!(serde_json::from_value::<ManaSource>(old).unwrap(), plain);
    let paying = plain.paying(vec![AdditionalCost::Sacrifice(ObjectId(4))]);
    let json = serde_json::to_value(&paying).unwrap();
    assert_eq!(json["costs"], serde_json::json!([{ "Sacrifice": 4 }]));
    assert_eq!(serde_json::from_value::<ManaSource>(json).unwrap(), paying);
}

/// Instructions saved when the spell, ability or creature they're about was
/// the number of a target (before `Objects::Triggering` named a trigger's)
/// still load, as that target; and a delayed trigger waiting for a target
/// to leave the battlefield still triggers.
#[test]
fn instructions_saved_with_a_target_number_still_load() {
    let same = |json: serde_json::Value, effect: Effect| {
        let loaded: Effect = serde_json::from_value(json).expect("old save loads");
        assert_eq!(loaded, effect);
    };
    let mut json = serde_json::to_value(Effect::counter(0)).unwrap();
    json["Counter"]["target"] = 0.into();
    same(json, Effect::counter(0));
    let copy = Effect::CopyAbility {
        target: Objects::Target(1),
    };
    let mut json = serde_json::to_value(&copy).unwrap();
    json["CopyAbility"]["target"] = 1.into();
    same(json, copy);
    let loaded: Objects = serde_json::from_value(serde_json::json!({ "TargetsOf": 0 })).unwrap();
    assert_eq!(loaded, Objects::TargetsOf(Box::new(Objects::Target(0))));
    let loaded: Predicate = serde_json::from_value(serde_json::json!({ "TargetedBy": 0 })).unwrap();
    assert_eq!(loaded, Predicate::TargetedBy(Objects::Target(0)));

    let bend = CardDefinition::instant(OracleId::new("test-bend"), "Bend", "{0}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::earthbend(0, 1),
    );
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .card_in_hand(P0, bend)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let on_forest = vec![Target::Object(forest)];
    let bend = OracleId::new("test-bend");
    let s = resolve_top(&cast(&s, P0, &bend, on_forest.clone(), Payment::default()));
    let mut json = serde_json::to_value(&s).unwrap();
    json["delayed_triggers"][0]["at"]["LeavesBattlefield"]["target"] = 0.into();
    let s: GameState = serde_json::from_value(json).expect("old save loads");
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        on_forest,
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some(), "it returned");
}

/// Rule 111.4: tokens saved when the engine named them by their subtypes
/// alone ("Treasure", "Goblin", each face of an Incubator) load with their
/// names; one that says its own ("Butterfly") keeps it.
#[test]
fn tokens_saved_without_the_word_token_load_with_their_names() {
    let butterfly = CardDefinition::creature_token("Butterfly", &[Color::Green], &["Insect"], 1, 1);
    let goblin = CardDefinition::creature_token("Goblin", &[Color::Red], &["Goblin"], 1, 1);
    let s = Scenario::new()
        .permanent(P0, cards::token(&cards::token_ids::TREASURE).unwrap())
        .permanent(
            P0,
            cards::token(&cards::token_ids::INCUBATOR_PHYREXIAN).unwrap(),
        )
        .permanent(P0, goblin)
        .permanent(P0, butterfly)
        .build();
    let now = serde_json::to_string(&s).unwrap();
    let old = now.replace(" Token\"", "\"");
    assert_ne!(now, old);
    let old: GameState = serde_json::from_str(&old).unwrap();
    assert_eq!(old, s);
    let names: Vec<&str> = old.permanents().map(|o| o.card.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "Treasure Token",
            "Incubator Token",
            "Goblin Token",
            "Butterfly"
        ]
    );
}

/// `apply` is deterministic: the same state gives the same result whatever
/// was asked of it before, a copy of it loaded from JSON included. Exiling
/// a card from a graveyard remembers what a copy of it would copy only
/// where an effect had changed the card (rules 608.2h, 707.2), however its
/// characteristics were come by.
#[test]
fn a_card_leaving_a_graveyard_is_remembered_the_same_whatever_was_asked_before() {
    let exile = CardDefinition::sorcery(OracleId::new("Exhume Nothing"), "Exhume Nothing", "{0}")
        .spell(
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::exile(Objects::Target(0)),
        );
    let s = Scenario::new()
        .card_in_hand(P0, exile)
        .graveyard(P1, &[GRIZZLY_BEARS])
        .build();
    let spell = s.players[0].hand[0];
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let cast = GameAction::cast(P0, spell)
        .targets(vec![Target::Object(bears)])
        .build();
    let s = apply(&s, cast, &ApplyFlags::default()).unwrap();
    let resolved = |s: &GameState| {
        let s = apply(
            s,
            GameAction::PassPriority { player: P0 },
            &ApplyFlags::default(),
        )
        .unwrap();
        apply(
            &s,
            GameAction::PassPriority { player: P1 },
            &ApplyFlags::default(),
        )
        .unwrap()
    };
    let loaded =
        || -> GameState { serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap() };
    let results: Vec<GameState> = std::iter::once(resolved(&s))
        .chain((0..3).map(|_| {
            let (asked, copy) = (loaded(), loaded());
            asked.characteristics(bears);
            resolved(&copy)
        }))
        .collect();
    for r in &results {
        assert_eq!(r.last_known.unnoted()[&bears].copiable_as_it_left, None);
        assert_eq!(
            serde_json::to_string(r).unwrap(),
            serde_json::to_string(&results[0]).unwrap()
        );
    }
}

/// Rule 101.2: "can't be cast from [zones]" saved before it said by whom is
/// about every player.
#[test]
fn a_ban_on_casting_from_a_zone_saved_without_casters_covers_everyone() {
    let ban = StaticAbility::cant_cast_from(ObjectFilter::card_in_graveyard());
    let json = serde_json::to_value(&ban).unwrap();
    assert!(json["CantCastFrom"].get("casters").is_none());
    let read: StaticAbility = serde_json::from_value(json).unwrap();
    assert_eq!(read, ban);
    assert!(matches!(
        read,
        StaticAbility::CantCastFrom {
            casters: Who::Any,
            ..
        }
    ));
}

/// Values saved before the engine knew that an ability is a cycling ability,
/// that an opponent makes an as-enters choice, "with each", and damage
/// divided among the defending player's side are written as they were then,
/// and read back unchanged.
#[test]
fn abilities_and_damage_choices_saved_before_their_new_fields_load() {
    let same_as_before = |json: serde_json::Value, field: &str| {
        assert!(!json.to_string().contains(field), "{field} in {json}");
    };
    let ability = Ability::activated(vec![Cost::Tap], vec![], Effect::draw(1));
    let saved = serde_json::to_value(&ability).unwrap();
    same_as_before(saved.clone(), "cycling");
    assert_eq!(serde_json::from_value::<Ability>(saved).unwrap(), ability);

    let chooses = Ability::as_enters_choose(EnterChoiceKind::Color);
    let saved = serde_json::to_value(&chooses).unwrap();
    same_as_before(saved.clone(), "by_opponent");
    assert_eq!(serde_json::from_value::<Ability>(saved).unwrap(), chooses);

    let shares =
        ObjectFilter::creature().shares(SharedQuality::Color, ObjectFilter::attached_self());
    let saved = serde_json::to_value(&shares).unwrap();
    same_as_before(saved.clone(), "with_each");
    assert_eq!(
        serde_json::from_value::<ObjectFilter>(saved).unwrap(),
        shares
    );

    let decision: Decision = serde_json::from_value(serde_json::json!({
        "AssignCombatDamage": {
            "player": 0, "attacker": 7, "amount": 2, "blockers": [], "trample_to": null
        }
    }))
    .unwrap();
    assert!(matches!(
        &decision,
        Decision::AssignCombatDamage { divided_among, .. } if divided_among.is_empty()
    ));
    same_as_before(serde_json::to_value(&decision).unwrap(), "divided_among");
}

/// Entering abilities saved with a number of cards or counters, before it
/// could be X, and "can't be enchanted" from before it could leave the Auras
/// already there, still load.
#[test]
fn entering_and_enchanting_abilities_saved_before_their_new_fields_load() {
    let filter = serde_json::to_value(ObjectFilter::permanent()).unwrap();
    let load = |json: serde_json::Value| serde_json::from_value::<StaticAbility>(json).unwrap();
    assert!(matches!(
        load(serde_json::json!({
            "EntersOnlyIf": { "action": "Sacrifice", "filter": filter, "count": 2 }
        })),
        StaticAbility::EntersOnlyIf {
            count: Amount::Fixed(2),
            optional: false,
            ..
        }
    ));
    assert!(matches!(
        load(serde_json::json!({
            "EntersWithCounterChoice": { "options": ["PlusOnePlusOne"], "count": 1 }
        })),
        StaticAbility::EntersWithCounterChoice {
            count: Amount::Fixed(1),
            repeats: false,
            ..
        }
    ));
    assert!(matches!(
        load(serde_json::json!({ "CantBeEnchanted": { "filter": filter, "by": filter } })),
        StaticAbility::CantBeEnchanted {
            keeps_attached: false,
            ..
        }
    ));
}

/// Rule 707.10: a card in exile that remembers the spell it was, and that
/// spell put back onto the stack, save and load unchanged.
#[test]
fn a_remembered_spell_round_trips_through_json() {
    let meddle = |back: bool| {
        let mut effects = vec![Effect::ExileRememberingSpell(Objects::Target(0)).named("exiled")];
        if back {
            effects.push(Effect::PutOnStackAsRememberedSpell {
                card: Objects::named("exiled"),
                player: PlayerRef::Controller,
            });
        }
        CardDefinition::instant(OracleId::new("meddle"), "Meddle", "{0}")
            .spell(vec![TargetSpec::spell()], Effect::seq(effects))
    };
    for back in [false, true] {
        let s = Scenario::new()
            .hand(P0, &[GRIZZLY_BEARS])
            .card_in_hand(P0, meddle(back))
            .mana(P0, ManaType::Green, 2)
            .build();
        let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
        let bears = Target::Object(s.stack[0].source_object());
        let card = s.find_in_hand_named(P0, "Meddle").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![bears], Payment::default()).unwrap());
        assert_eq!(
            (s.exile.len(), s.stack.len()),
            if back { (0, 1) } else { (1, 0) }
        );
        let loaded: GameState = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(loaded, s);
    }
}

/// Objects and replacement effects saved before the engine kept damage by its
/// source, a second chosen name and "mana of a color" are written as they were
/// then, and read back unchanged.
#[test]
fn objects_saved_before_damage_by_source_and_a_second_name_load() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .build();
    let saved = serde_json::to_value(&s).unwrap();
    for field in ["damage_by_source", "second_chosen_name"] {
        assert!(!saved.to_string().contains(field), "{field}");
    }
    assert_eq!(serde_json::from_value::<GameState>(saved).unwrap(), s);

    let event = ProposedEvent::tapped_for_mana(ObjectFilter::permanent().with_type(CardType::Land));
    let saved = serde_json::to_value(&event).unwrap();
    assert!(!saved.to_string().contains("colored_only"));
    assert_eq!(
        serde_json::from_value::<ProposedEvent>(saved).unwrap(),
        event
    );
}

/// Changes and objects saved before a creature could lose protection from a
/// color and before an object kept whom its ability last targeted are
/// written as they were then, and read back unchanged.
#[test]
fn changes_and_objects_saved_before_their_new_fields_load() {
    let changes = CharacteristicChanges {
        lose_all_abilities: true,
        ..Default::default()
    };
    let saved = serde_json::to_value(&changes).unwrap();
    assert!(saved.get("lose_protection_from").is_none());
    assert_eq!(
        serde_json::from_value::<CharacteristicChanges>(saved).unwrap(),
        changes
    );

    let s = Scenario::new().battlefield(P0, &[GRIZZLY_BEARS]).build();
    let bears = s.object(s.permanents_controlled_by(P0)[0]).unwrap();
    let saved = serde_json::to_value(bears).unwrap();
    assert!(saved.get("last_targeted").is_none());
    let read: GameObject = serde_json::from_value(saved).unwrap();
    assert_eq!(read.last_targeted, None);
}

/// A choice to cast a card if able saved before cards could be played this
/// way, and a turn saved before "after that turn, an extra turn".
#[test]
fn a_cast_if_able_saved_before_playing_and_controlled_turns_still_load() {
    let choice: EffectChoice =
        serde_json::from_str(r#"{ "CastIfAble": { "card": 3, "free": true, "optional": false } }"#)
            .unwrap();
    assert!(matches!(
        choice,
        EffectChoice::CastIfAble {
            land: false,
            mana_from: None,
            ..
        }
    ));
    let mut saved = serde_json::to_value(Scenario::new().build()).unwrap();
    let turn = saved["turn"].as_object_mut().unwrap();
    turn.remove("extra_turns_after_next");
    let loaded: GameState = serde_json::from_value(saved).unwrap();
    assert!(loaded.turn.extra_turns_after_next.is_empty());
}

/// States, changes and granted abilities saved before the hand each turn
/// began with, creature types taken from a card, and landwalk taken with the
/// rest are written as they were then, and read back unchanged.
#[test]
fn hands_and_borrowed_types_saved_before_their_fields_load() {
    let s = Scenario::new().hand(P0, &[GRIZZLY_BEARS]).build();
    let mut saved = serde_json::to_value(&s).unwrap();
    for player in saved["players"].as_array_mut().unwrap() {
        player.as_object_mut().unwrap().remove("hand_as_turn_began");
    }
    let read: GameState = serde_json::from_value(saved).unwrap();
    assert_eq!(read.player(P0).hand_as_turn_began, 0);
    assert_eq!(read.player(P0).hand, s.player(P0).hand);

    let changes = CharacteristicChanges {
        lose_all_abilities: true,
        ..Default::default()
    };
    let saved = serde_json::to_value(&changes).unwrap();
    assert!(saved.get("add_creature_types_of").is_none());
    assert_eq!(
        serde_json::from_value::<CharacteristicChanges>(saved).unwrap(),
        changes
    );
}

/// States and abilities saved before attackers could be chosen by an
/// opponent, abilities of spells on the stack, cards exiled by your
/// abilities, snow mana spent on an ability and casts while a library is
/// searched are written as they were then, and read back unchanged.
#[test]
fn states_saved_before_chosen_attackers_and_stack_abilities_load() {
    let ability = Ability::activated(vec![Cost::Tap], vec![], Effect::draw(1));
    let source = CardDefinition::artifact(OracleId::new("test-source"), "Source", "{0}")
        .with_ability(ability);
    let s = Scenario::new()
        .permanent(P0, source)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let id = s.find_on_battlefield_named(P0, "Source").unwrap();
    let s = activate(&s, P0, id, 0, vec![], Payment::default()).unwrap();
    let saved = serde_json::to_value(&s).unwrap();
    let text = saved.to_string();
    for field in [
        "attackers_chosen",
        "from_stack",
        "any_color_mana",
        "exiled_by_ability_of",
        "emblem_from",
        "mana_spent_snow",
        "cast_before_searching",
    ] {
        assert!(!text.contains(field), "{field}");
    }
    assert_eq!(serde_json::from_value::<GameState>(saved).unwrap(), s);

    let may_cast = Effect::may_cast(Objects::Target(0), true);
    let saved = serde_json::to_value(&may_cast).unwrap();
    assert!(!saved.to_string().contains("face_down"));
    assert_eq!(serde_json::from_value::<Effect>(saved).unwrap(), may_cast);
}

/// A log line naming a card only some players know keeps who they are; one
/// saved before it did names it to everyone.
#[test]
fn a_log_that_hides_a_card_from_a_player_round_trips() {
    let s = Scenario::new()
        .turn(3)
        .step(Step::Upkeep)
        .library(P0, &[LIGHTNING_BOLT, FOREST])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Draw);
    let json = serde_json::to_string(&s).unwrap();
    let loaded: GameState = serde_json::from_str(&json).unwrap();
    assert_eq!(loaded.log, s.log);
    assert!(log_names(&loaded, P0, "Lightning Bolt"));
    assert!(!log_names(&loaded, P1, "Lightning Bolt"));

    let mut old = serde_json::to_value(&s).unwrap();
    for line in old["log"].as_array_mut().unwrap() {
        for arg in line["args"].as_object_mut().unwrap().values_mut() {
            if let Some(hidden) = arg.get("HiddenName") {
                *arg = serde_json::json!({ "Name": hidden["name"] });
            }
        }
    }
    let old: GameState = serde_json::from_value(old).unwrap();
    assert!(log_names(&old, P1, "Lightning Bolt"));
}

/// States and copy effects saved before mutate: an object that isn't merged
/// and a spell that isn't mutating are written as they were then.
#[test]
fn states_saved_before_mutate_load() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let saved = serde_json::to_value(&s).unwrap();
    let text = saved.to_string();
    for field in ["\"merged\"", "\"mutating\"", "\"components\""] {
        assert!(!text.contains(field), "{field}");
    }
    assert_eq!(serde_json::from_value::<GameState>(saved).unwrap(), s);
}

/// `Ability::Evoke` held a mana cost alone; one saved then still loads.
#[test]
fn an_evoke_cost_saved_as_mana_still_loads() {
    let card = CardDefinition::creature(OracleId::new("test"), "Test", "{3}", &[], 1, 1);
    let evoke = card.evoke("{W}").abilities.remove(0);
    let mut json = serde_json::to_value(&evoke).unwrap();
    assert!(json["Evoke"].get("additional").is_none(), "{json}");
    json["Evoke"] = json["Evoke"]["cost"].clone();
    let loaded: Ability = serde_json::from_value(json).expect("old save loads");
    assert_eq!(loaded, evoke);
}

/// `ReselectTargetAtRandom` saved before it said how many targets and which
/// it leaves out reselects the single target, of anything; and a state holds
/// the names chosen for an object (rule 707.13) only where there are some.
#[test]
fn random_targets_and_chosen_names_saved_before_they_said_more_load() {
    let plain = Effect::reselect_target_at_random(Objects::Target(0));
    let saved = serde_json::to_value(&plain).unwrap();
    assert_eq!(
        saved["ReselectTargetAtRandom"].as_object().unwrap().len(),
        1,
        "{saved}"
    );
    assert_eq!(serde_json::from_value::<Effect>(saved).unwrap(), plain);
    let s = Scenario::new().battlefield(P0, &[GRIZZLY_BEARS]).build();
    let saved = serde_json::to_value(&s).unwrap();
    assert!(!saved.to_string().contains("chosen_cards"));
    assert_eq!(serde_json::from_value::<GameState>(saved).unwrap(), s);
}

/// "Flip N coins" from when N was a number and nobody could call them (rule
/// 705.2) still loads.
#[test]
fn flips_of_a_plain_number_of_coins_load() {
    let flip: Effect = serde_json::from_str(r#"{"FlipCoins":{"count":5}}"#).expect("old loads");
    assert_eq!(flip, Effect::flip_coins(5));
}

/// Saves from before a token could enter attached to a player: what
/// `Effect::CreateTokens` attaches it to was the object itself.
#[test]
fn a_token_attached_to_an_object_loads_from_older_saves() {
    let effect = Effect::create_tokens(CardDefinition::artifact_token("Test Token", &[]), 1)
        .attached_to(Objects::Target(0));
    let mut saved = serde_json::to_value(&effect).unwrap();
    let attached_to = &mut saved["CreateTokens"]["attached_to"];
    *attached_to = attached_to["Object"].take();
    assert_eq!(serde_json::from_value::<Effect>(saved).unwrap(), effect);
}

/// Saves from before a life loss recorded what caused it (119.3), damage
/// dealt at once what each recipient was dealt (120.4d), and a cost to
/// attack that it's for planeswalkers alone (508.1h) still load.
#[test]
fn life_losses_damage_and_attack_costs_saved_before_their_new_fields_load() {
    let lost: GameEvent =
        serde_json::from_str(r#"{"LifeLost":{"player":0,"amount":2}}"#).expect("old loads");
    assert_eq!(
        lost,
        GameEvent::LifeLost {
            player: P0,
            amount: 2,
            paid: false,
            cause: None,
        }
    );
    let dealt: GameEvent =
        serde_json::from_str(r#"{"SourceDealtDamage":{"source":4,"amount":2,"combat":false}}"#)
            .expect("old loads");
    assert!(matches!(dealt, GameEvent::SourceDealtDamage { to, .. } if to.is_empty()));
    let cost = StaticAbility::cost_to_attack(
        ObjectFilter::creature(),
        Who::You,
        ManaCost::parse("{2}").unwrap(),
    );
    let old = serde_json::to_value(&cost).unwrap();
    assert!(old["CostToAttack"].get("only_planeswalkers").is_none());
    assert_eq!(serde_json::from_value::<StaticAbility>(old).unwrap(), cost);
}

/// A state saved before a player's starting deck size (103.2a) and a card's
/// circled colors (207.5) were kept loads, with neither; one that has them,
/// and exchanged rules text (612.5), comes back the same.
#[test]
fn starting_deck_sizes_circled_colors_and_exchanged_text_are_saved() {
    let exchange = CardDefinition::sorcery(OracleId::new("test-words"), "Words", "{0}").spell(
        vec![TargetSpec::creature(), TargetSpec::creature()],
        Effect::ExchangeTextBoxes {
            a: Objects::Target(0),
            b: Objects::Target(1),
        },
    );
    let land = CardDefinition::land(OracleId::new("test-circled"), "Circled")
        .with_circled_colors(&[Color::White, Color::Blue]);
    let s = Scenario::new()
        .starting_deck(P0, 60)
        .card_in_hand(P0, exchange)
        .permanent(P0, land)
        .battlefield(P0, &[SERRA_ANGEL, BEAR_CUB])
        .build();
    let targets = [SERRA_ANGEL, BEAR_CUB].map(|c| Target::Object(bf(&s, P0, &c)));
    let card = s.find_in_hand_named(P0, "Words").unwrap();
    let cast = cast_from(&s, P0, card, targets.to_vec(), Payment::default());
    let s = resolve_top(&cast.unwrap());
    assert!(s.has_keyword(bf(&s, P0, &BEAR_CUB), Keyword::Flying));
    let mut json = serde_json::to_value(&s).unwrap();
    assert_eq!(
        serde_json::from_value::<GameState>(json.clone()).unwrap(),
        s
    );
    for p in json["players"].as_array_mut().unwrap() {
        p.as_object_mut().unwrap().remove("starting_deck_size");
    }
    let land = s.find_on_battlefield_named(P0, "Circled").unwrap();
    let saved = &mut json["objects"][land.0.to_string()]["card"];
    assert!(
        saved
            .as_object_mut()
            .unwrap()
            .remove("circled_colors")
            .is_some()
    );
    let old: GameState = serde_json::from_value(json).unwrap();
    assert_eq!(old.player(P0).starting_deck_size, 0);
    assert!(old.object(land).unwrap().card.circled_colors.is_empty());
}

/// A saved `Ability::Bestow` from when it was the mana cost alone still
/// loads; the new shape round-trips.
#[test]
fn a_saved_bestow_of_a_mana_cost_alone_still_loads() {
    let bestow = |additional: Vec<Cost>| Ability::Bestow {
        cost: ManaCost::parse("{2}{W}").unwrap(),
        additional,
    };
    let mana = serde_json::to_value(ManaCost::parse("{2}{W}").unwrap()).unwrap();
    let old = serde_json::json!({ "Bestow": mana });
    let loaded: Ability = serde_json::from_value(old).expect("old save loads");
    assert_eq!(loaded, bestow(vec![]));
    for new in [bestow(vec![]), bestow(vec![Cost::PayLife(2)])] {
        let json = serde_json::to_value(&new).unwrap();
        assert_eq!(serde_json::from_value::<Ability>(json).unwrap(), new);
    }
}

/// `GameEvent::Scried` counts the cards looked at (rule 701.22a) where it
/// counted the ones put on the bottom, now `GameEvent::ScriedToBottom`: an
/// event saved with that count, or with none, loads with 0, and 0 isn't
/// written.
#[test]
fn a_scry_event_saved_before_it_counted_the_cards_looked_at_still_loads() {
    let earlier = serde_json::json!({ "Scried": { "player": 0, "bottom": 2 } });
    let earlier: GameEvent = serde_json::from_value(earlier).expect("old save loads");
    let old = serde_json::json!({ "Scried": { "player": 0 } });
    let loaded: GameEvent = serde_json::from_value(old.clone()).expect("old save loads");
    assert_eq!(earlier, loaded);
    assert_eq!(
        loaded,
        GameEvent::Scried {
            player: P0,
            looked: 0
        }
    );
    assert_eq!(serde_json::to_value(&loaded).unwrap(), old);
}

/// Rule 702.119a: `Ability::Emerge` held a mana cost before it could be a
/// derived `KeywordCost` ("the emerge cost is equal to its mana cost").
#[test]
fn an_emerge_saved_as_a_mana_cost_still_loads() {
    let cost = mtg_engine::mana::ManaCost::parse("{5}{U}").unwrap();
    let old = serde_json::json!({ "Emerge": {
        "cost": serde_json::to_value(&cost).unwrap(),
        "sacrifice": serde_json::to_value(ObjectFilter::creature()).unwrap(),
    } });
    let loaded: Ability = serde_json::from_value(old).expect("old save loads");
    assert_eq!(loaded, Ability::emerge("{5}{U}"));
}

/// Saves from before the creatures of a block were recorded as they were
/// (rules 509.1g-h / 603.10), and before damage dealt at once recorded how
/// much of it was excess (120.10), still load.
#[test]
fn blocks_and_damage_saved_with_less_recorded_still_load() {
    let blocks = serde_json::json!({ "Blocks": {
        "blocks": [[5, 6]], "declared": true, "newly_blocked": [6]
    } });
    let loaded: GameEvent = serde_json::from_value(blocks).expect("an old block loads");
    assert!(matches!(loaded, GameEvent::Blocks { ref as_it_was, .. } if as_it_was.is_empty()));
    let damage = serde_json::json!({ "RecipientDealtDamage": {
        "object": 5, "amount": 3, "combat": false
    } });
    let loaded: GameEvent = serde_json::from_value(damage).expect("old damage loads");
    assert!(matches!(
        loaded,
        GameEvent::RecipientDealtDamage {
            excess_amount: 0,
            ..
        }
    ));
}

/// `EnteringChoice::zone_was` was `graveyard_was`, for a graveyard only, in
/// older saves.
#[test]
fn an_entering_choice_saved_with_its_graveyard_loads() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P0, &[FOREST])
        .card_in_graveyard(
            P0,
            CardDefinition::creature(OracleId::new("test-mimic"), "Mimic", "{0}", &[], 0, 0)
                .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
                    of: ObjectFilter::creature(),
                    except: CopyExceptions::default(),
                    then: None,
                })),
        )
        .card_in_hand(
            P0,
            CardDefinition::instant(OracleId::new("test-return"), "Test Return", "{0}").spell(
                vec![],
                Effect::put_onto_battlefield(Objects::Matching(
                    ObjectFilter::card_in_graveyard().named("Mimic"),
                )),
            ),
        )
        .build();
    let card = s.find_in_hand_named(P0, "Test Return").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let mut saved = serde_json::to_value(&s.entering[0]).unwrap();
    let was = saved.as_object_mut().unwrap().remove("zone_was").unwrap();
    saved["graveyard_was"] = was;
    let loaded: mtg_engine_core::state::EnteringChoice = serde_json::from_value(saved).unwrap();
    assert_eq!(loaded.zone_was.len(), 2);
    assert_eq!(loaded.zone_was, s.entering[0].zone_was);
}

/// `EnterChoiceKind::Number`'s `max` became optional ("choose a number" has
/// none): a saved bound still loads.
#[test]
fn a_saved_bound_on_a_chosen_number_still_loads() {
    let saved = serde_json::json!({ "Number": { "min": 1, "max": 3 } });
    let kind: EnterChoiceKind = serde_json::from_value(saved).unwrap();
    assert_eq!(
        kind,
        EnterChoiceKind::Number {
            min: 1,
            max: Some(3)
        }
    );
}

/// `CharacteristicChanges` saved before `all_nonlegendary_creature_names`
/// adds no names.
#[test]
fn saved_characteristic_changes_without_all_creature_names_still_load() {
    let mut saved = serde_json::to_value(CharacteristicChanges::default()).unwrap();
    assert!(
        saved
            .as_object_mut()
            .unwrap()
            .remove("all_nonlegendary_creature_names")
            .is_none(),
        "left out when unset"
    );
    let changes: CharacteristicChanges = serde_json::from_value(saved).unwrap();
    assert!(!changes.all_nonlegendary_creature_names);
}

/// A history saved before the last combat of each player was kept apart
/// (rule 506.1, `Window::YourLastCombat`), an object before a player could be
/// chosen secretly (607.2d) and a creature type changed before the effect
/// could name the new one (612.1) load as they were, and nothing new is
/// written for them.
#[test]
fn a_state_saved_before_last_combats_and_secret_players_still_loads() {
    let s = Scenario::new().battlefield(P0, &[GRIZZLY_BEARS]).build();
    let json = serde_json::to_string(&s).unwrap();
    assert!(!json.contains("last_combat_of") && !json.contains("player_chosen_secretly_by"));
    let loaded: GameState = serde_json::from_str(&json).expect("old save loads");
    assert_eq!(loaded, s);
    let json = serde_json::json!({
        "ChangeCreatureTypeText": { "what": { "Target": 0 }, "not_to": ["Wall"] }
    });
    let loaded: Effect = serde_json::from_value(json.clone()).expect("old effect loads");
    assert!(matches!(
        loaded,
        Effect::ChangeCreatureTypeText { to: None, .. }
    ));
    assert_eq!(serde_json::to_value(&loaded).unwrap(), json);
}

/// A station and crew ability saved before "as though its power were
/// tripled" counts the power once.
#[test]
fn counting_for_tap_costs_saved_before_its_multiple_still_loads() {
    let once = StaticAbility::stations_and_crews_as_though_power_multiplied(
        ObjectFilter::attached_self(),
        1,
    );
    let old = serde_json::to_value(&once).unwrap();
    assert!(old["CountsForTapCosts"].get("power_times").is_none());
    assert_eq!(serde_json::from_value::<StaticAbility>(old).unwrap(), once);
}

/// Definitions saved before an effect removed an exact number of counters
/// from among objects, and before "must attack with at least one creature"
/// counted battles.
#[test]
fn counters_from_among_and_must_attack_saved_without_their_newer_parts_load() {
    let any_number = Effect::remove_counters_from_among(Objects::This, CounterKind::PlusOnePlusOne);
    let old = serde_json::json!({ "RemoveCountersFromAmong": {
        "from": "This", "counter": "PlusOnePlusOne"
    } });
    assert_eq!(serde_json::to_value(&any_number).unwrap(), old);
    assert_eq!(serde_json::from_value::<Effect>(old).unwrap(), any_number);
    let old = serde_json::json!({ "AttackWithAtLeastOneIfAble": {
        "players": "Opponent", "defenders": "You", "planeswalkers": true
    } });
    assert_eq!(
        serde_json::from_value::<StaticAbility>(old).unwrap(),
        StaticAbility::must_attack_with_at_least_one(Who::Opponent, Who::You)
    );
}

/// `CopyExceptions` gained `of_card` ("a copy of that card"): one saved
/// without it copies the object, and it isn't written when it does.
#[test]
fn copy_exceptions_saved_before_copies_of_a_card_still_load() {
    let old = serde_json::to_value(CopyExceptions::default()).unwrap();
    assert!(old.get("of_card").is_none());
    let loaded: CopyExceptions = serde_json::from_value(old).expect("old save loads");
    assert!(!loaded.of_card);
    let card = CopyExceptions {
        of_card: true,
        ..Default::default()
    };
    let json = serde_json::to_value(&card).unwrap();
    assert_eq!(
        serde_json::from_value::<CopyExceptions>(json).unwrap(),
        card
    );
}

/// A paused "remove any number of [kind] counters from among [objects]"
/// saved without `after` (the kind last asked about) still loads.
#[test]
fn a_paused_removal_of_counters_of_one_kind_still_loads() {
    let old = serde_json::json!({ "RemoveCountersFromAmongNext": {
        "remaining": [7],
        "counter": "PlusOnePlusOne",
        "removed": 1,
        "asked": true
    } });
    let loaded: Effect = serde_json::from_value(old.clone()).expect("the old effect loads");
    assert_eq!(serde_json::to_value(&loaded).unwrap(), old);
}

/// A division saved before one could leave some of its total out, and "can
/// attack as though it had haste" saved before it could name the players
/// attacked, load as they were.
#[test]
fn divisions_and_hasty_attacks_saved_before_their_limits_load() {
    let spec = TargetSpec::creature().divided(3);
    let saved = serde_json::to_value(&spec).unwrap();
    assert!(saved.get("divide_up_to").is_none());
    assert_eq!(serde_json::from_value::<TargetSpec>(saved).unwrap(), spec);
    let hasty = StaticAbility::AttackAsThoughHaste {
        filter: ObjectFilter::attached(),
        defending: None,
    };
    let saved = serde_json::to_value(&hasty).unwrap();
    let fields = saved["AttackAsThoughHaste"].as_object().unwrap();
    assert!(!fields.contains_key("defending"));
    assert_eq!(
        serde_json::from_value::<StaticAbility>(saved).unwrap(),
        hasty
    );
}

/// A choice of what a creature attacks, an instruction putting creatures
/// into combat and a protection saved before each could be limited (to a
/// player, rule 508.4; by the Aura granting it, 702.16p) still load, and an
/// ordinary object says nothing of what was already attached to it.
#[test]
fn an_unlimited_attack_choice_loads_as_saved_before_it_could_be_limited() {
    let choice = EffectChoice::AttackTarget {
        creatures: vec![ObjectId(3)],
        options: vec![AttackTarget::Player(P1)],
        of: None,
    };
    let saved = serde_json::json!({
        "AttackTarget": { "creatures": [3], "options": [{ "Player": 1 }] }
    });
    assert_eq!(serde_json::to_value(&choice).unwrap(), saved);
    assert_eq!(
        serde_json::from_value::<EffectChoice>(saved).unwrap(),
        choice
    );

    let s = Scenario::new().battlefield(P0, &[GRIZZLY_BEARS]).build();
    let text = serde_json::to_string(&s).unwrap();
    assert!(!text.contains("already_attached"));
}

/// What an ability "only once each turn" had done was saved by the
/// ability's index among the object's abilities; such a state loads, and
/// the ability at that index is spent.
#[test]
fn abilities_spent_saved_by_index_still_load() {
    let once = |effect| {
        Ability::activated(vec![zero_cost()], vec![], effect).activate_only_once_each_turn()
    };
    let twice = CardDefinition::creature(OracleId::new("test-two"), "Two", "{0}", &[], 1, 1)
        .with_ability(once(Effect::gain_life(1)))
        .with_ability(once(Effect::gain_life(2)));
    let s = Scenario::new().permanent(P0, twice).build();
    let two = s.find_on_battlefield_named(P0, "Two").unwrap();
    let mut json = serde_json::to_value(&s).unwrap();
    let objects = json["objects"].as_object_mut().unwrap();
    let object = objects
        .values_mut()
        .find(|o| o["id"] == serde_json::json!(two))
        .unwrap()
        .as_object_mut()
        .unwrap();
    for field in [
        "abilities_activated_this_turn",
        "triggers_fired_this_turn",
        "triggers_fired_ever",
        "abilities_activated_ever",
    ] {
        object.insert(field.into(), serde_json::json!([1]));
    }
    object.insert(
        "ability_resolutions_this_turn".into(),
        serde_json::json!({ "1": 2 }),
    );
    let s: GameState = serde_json::from_value(json).expect("old save loads");
    assert_eq!(
        s.object(two).unwrap().ability_resolutions_this_turn,
        vec![(AbilityIdentity::Index(1), 2)]
    );
    let can = |i| activate(&s, P0, two, i, vec![], Payment::default());
    assert!(can(1).is_err(), "activated already");
    let t = can(0).unwrap();
    let saved = serde_json::to_value(&t).unwrap();
    assert_eq!(serde_json::from_value::<GameState>(saved).unwrap(), t);
}

fn zero_cost() -> Cost {
    Cost::Mana(ManaCost::parse("{0}").unwrap())
}

/// `PutOntoBattlefieldFaceDown` gained `tapped` and `FaceDown::Stated` the
/// `subtypes` an effect lists (rule 708.2): saved without them, it enters
/// untapped and has none.
#[test]
fn a_face_down_put_saved_before_tapped_and_subtypes_still_loads() {
    let old = serde_json::json!({ "PutOntoBattlefieldFaceDown": {
        "what": "This",
        "face_down": { "Stated": { "power": 5, "toughness": 5, "artifact": true } },
    } });
    let loaded: Effect = serde_json::from_value(old.clone()).expect("the old effect loads");
    assert_eq!(
        loaded,
        Effect::PutOntoBattlefieldFaceDown {
            what: Objects::This,
            face_down: mechanics::face_down::FaceDown::stated_artifact(5, 5, None),
            under: None,
            tapped: false,
        }
    );
    assert_eq!(serde_json::to_value(&loaded).unwrap(), old, "written alike");
}

/// A paused resolution that made no token copies is written as it was before
/// it recorded what each is a copy of (`ResolutionContext::copied`); one that
/// did round trips.
#[test]
fn a_paused_resolution_saved_before_its_token_copies_still_loads() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 1)
        .hand(P0, &[FOUNTAINPORT_BELL])
        .library(P0, &[ISLAND])
        .build();
    let mut s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &FOUNTAINPORT_BELL,
        vec![],
        Payment::from_pool(),
    )));
    let json = serde_json::to_value(&s).unwrap();
    assert!(json["paused_resolution"]["ctx"].get("copied").is_none());
    assert_eq!(serde_json::from_value::<GameState>(json).unwrap(), s);
    s.paused_resolution.as_mut().unwrap().ctx.copied = vec![(ObjectId(7), ObjectId(3))];
    let json = serde_json::to_value(&s).unwrap();
    assert_eq!(serde_json::from_value::<GameState>(json).unwrap(), s);
}

/// An activated ability saved before "this ability costs {N} more to
/// activate" still loads: no increase.
#[test]
fn an_activated_ability_saved_before_costs_more_loads() {
    let ability = ActivatedAbility::new(vec![Cost::Tap], vec![], Effect::draw(1));
    let saved = serde_json::to_value(&ability).unwrap();
    assert!(saved.get("costs_more").is_none());
    let back: ActivatedAbility = serde_json::from_value(saved).unwrap();
    assert_eq!(back, ability);
    assert!(back.costs_more.is_none());
}

/// Saves from before a choice of a counter could be declined, and before a
/// secretly chosen number could be guessed or be one not chosen before,
/// still load: neither.
#[test]
fn counter_and_number_choices_saved_before_their_new_fields_load() {
    let choice: EffectChoice =
        serde_json::from_str(r#"{"CounterKind":{"object":3,"options":["PlusOnePlusOne"]}}"#)
            .expect("old loads");
    assert_eq!(
        choice,
        EffectChoice::CounterKind {
            object: ObjectId(3),
            options: vec![CounterKind::PlusOnePlusOne],
            onto: None,
            moving: None,
            optional: false,
        }
    );
    let numbers: Effect = serde_json::from_str(
        r#"{"SecretlyChooseNumbers":{"players":"EachPlayer","min":1,"max":null}}"#,
    )
    .expect("old loads");
    assert_eq!(
        numbers,
        Effect::secretly_choose_numbers(PlayerRef::EachPlayer, 1)
    );
}

/// "Spells and abilities your opponents control can't cause you to ..."
/// saved before what else causes it was a choice, and the fields a saved
/// cost paid, event or spell ability had no need of, which are still left
/// out when they say nothing.
#[test]
fn saves_before_causes_and_permissions_used_still_load() {
    let old = serde_json::json!({
        "OpponentsCantCauseYouTo": { "discard": true, "sacrifice": false }
    });
    assert_eq!(
        serde_json::from_value::<StaticAbility>(old).unwrap(),
        StaticAbility::opponents_cant_cause_you_to(true, false)
    );

    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = play_land(&s, P0, &FOREST);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let saved = serde_json::to_value(&s).unwrap();
    let text = saved.to_string();
    for field in ["permitted_by", "choose_x", "min_x", "\"sacrificed\""] {
        assert!(!text.contains(field), "{field}");
    }
    assert_eq!(serde_json::from_value::<GameState>(saved).unwrap(), s);
}

/// Fields added to abilities, costs and copies are left out when they say
/// nothing, so what was saved before they existed loads the same.
#[test]
fn abilities_saved_before_their_newer_fields_load() {
    let blade = CardDefinition::creature(
        OracleId::new("test-saved-blade"),
        "Saved Blade",
        "{1}",
        &["Equipment", "Lizard"],
        1,
        1,
    )
    .with_reconfigure("{2}")
    .with_ability(Ability::activated(
        vec![Cost::Tap],
        vec![TargetSpec::creature()],
        Effect::BecomeCopy {
            what: Objects::This,
            of: Objects::Target(0),
            except: CopyExceptions::default(),
            keep_this_ability: true,
            until_end_of_turn: false,
        },
    ))
    .with_ability(Ability::activated(
        vec![Cost::Tap],
        vec![],
        Effect::ExileAsItResolves {
            spells: Objects::This,
            plotted: false,
            if_you_do: None,
            counters: vec![],
            optional: false,
        },
    ));
    let saved = serde_json::to_value(&blade).unwrap();
    let text = saved.to_string();
    for field in ["other", "power_toughness_amounts", "only_chosen_color"] {
        assert!(!text.contains(&format!("\"{field}\"")), "{field}");
    }
    assert!(
        text.contains(r#"{"ExileAsItResolves":{"spells":"This"}}"#),
        "{text}"
    );
    let loaded: CardDefinition = serde_json::from_value(saved).unwrap();
    assert_eq!(loaded.abilities, blade.abilities);
}

/// Rules 607.2d / 701.24a: a chosen direction and what caused a shuffle are
/// written only when there is one, so states saved before them read back
/// unchanged; with them, a state round-trips.
#[test]
fn directions_and_shuffles_saved_before_their_fields_load() {
    let s = Scenario::new().battlefield(P0, &[GRIZZLY_BEARS]).build();
    let saved = serde_json::to_value(&s).unwrap();
    assert!(!saved.to_string().contains("chosen_direction"));
    assert_eq!(serde_json::from_value::<GameState>(saved).unwrap(), s);

    let mut with = s.clone();
    let bear = with.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    with.object_mut(bear).unwrap().chosen_direction = Some(Direction::Left);
    let saved = serde_json::to_value(&with).unwrap();
    assert_eq!(serde_json::from_value::<GameState>(saved).unwrap(), with);

    let old = serde_json::json!({ "Shuffled": { "player": 0 } });
    let event: GameEvent = serde_json::from_value(old.clone()).unwrap();
    assert_eq!(
        event,
        GameEvent::Shuffled {
            player: P0,
            cause: None
        }
    );
    assert_eq!(serde_json::to_value(&event).unwrap(), old);
}

/// Rule 614.12a: what each player chose as a permanent entered round-trips,
/// and an object saved before it existed loads with no such choice.
#[test]
fn an_object_saved_without_words_chosen_still_loads() {
    let mut s = Scenario::new().battlefield(P0, &[BEAR_CUB]).build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let json = serde_json::to_value(&s).unwrap();
    assert!(
        json["objects"][bear.0.to_string()]
            .get("words_chosen")
            .is_none()
    );
    assert_eq!(serde_json::from_value::<GameState>(json).unwrap(), s);
    s.object_mut(bear).unwrap().words_chosen = vec![(P0, 1), (P1, 0)];
    let json = serde_json::to_value(&s).unwrap();
    assert_eq!(serde_json::from_value::<GameState>(json).unwrap(), s);
}

/// Events saved before they said how much mana an activation spent (rule
/// 601.2h), how many creatures crewed a Vehicle (702.122c) and which
/// attackers had to attack (508.1d) load with none, and none isn't written.
#[test]
fn events_saved_before_activation_mana_crews_and_required_attackers_load() {
    for old in [
        serde_json::json!({ "AbilityActivated": {
            "player": 0, "source": 7, "loyalty": false, "loyalty_removed": 0, "equip": false
        } }),
        serde_json::json!({ "Crewed": { "object": 4 } }),
        serde_json::json!({ "Attacked": { "player": 0, "attackers": [4] } }),
    ] {
        let loaded: GameEvent = serde_json::from_value(old.clone()).expect("old event loads");
        match &loaded {
            GameEvent::AbilityActivated { mana_spent, .. } => assert_eq!(*mana_spent, 0),
            GameEvent::Crewed { by, .. } => assert_eq!(*by, 0),
            GameEvent::Attacked { had_to_attack, .. } => assert!(had_to_attack.is_empty()),
            other => panic!("{other:?}"),
        }
        assert_eq!(serde_json::to_value(&loaded).unwrap(), old);
    }
}

/// A copy effect saved before it kept the choices its permanent had made
/// (607.5a) still loads, with none.
#[test]
fn copy_effects_saved_before_their_choices_load() {
    let kind = |choices: mtg_engine::object::LinkedChoices| ContinuousEffectKind::CopyEnds {
        card: Box::new(mtg_engine::registry::card(&BEAR_CUB).unwrap()),
        original: None,
        components: 0,
        choices: Box::new(choices),
    };
    let chosen = kind(mtg_engine::object::LinkedChoices {
        creature_type: Some("Bear".into()),
        ..Default::default()
    });
    let json = serde_json::to_value(&chosen).unwrap();
    assert_eq!(
        serde_json::from_value::<ContinuousEffectKind>(json.clone()).unwrap(),
        chosen
    );
    let mut old = json;
    old["CopyEnds"].as_object_mut().unwrap().remove("choices");
    assert_eq!(
        serde_json::from_value::<ContinuousEffectKind>(old).unwrap(),
        kind(Default::default())
    );
}

/// `Effect::AttachToPlayer` saved as the objects alone, before it said which
/// player, still loads: any player its controller chooses.
#[test]
fn a_saved_attach_to_player_without_whom_still_loads() {
    for what in [Objects::This, Objects::Target(0)] {
        let json = serde_json::json!({ "AttachToPlayer": what });
        let loaded: Effect = serde_json::from_value(json).expect("old save loads");
        assert_eq!(loaded, Effect::attach_to_a_player(what));
    }
    let random = Effect::attach_to_another_random_opponent(Objects::This);
    let json = serde_json::to_value(&random).unwrap();
    assert_eq!(serde_json::from_value::<Effect>(json).unwrap(), random);
}

/// Saved before a player could name the permission they play a card by (rule
/// 601.3): the actions without `permission` still load, naming none.
#[test]
fn actions_saved_before_naming_a_permission_still_load() {
    let cast = GameAction::cast(P0, ObjectId(3));
    let play = GameAction::play_land(P0, ObjectId(3));
    for (without, with) in [
        (cast.clone().build(), cast.permission(ObjectId(7)).build()),
        (play.clone().build(), play.permission(ObjectId(7)).build()),
    ] {
        let json = serde_json::to_string(&without).unwrap();
        assert!(!json.contains("\"permission\""), "not written: {json}");
        assert_eq!(serde_json::from_str::<GameAction>(&json).unwrap(), without);
        let json = serde_json::to_string(&with).unwrap();
        assert!(json.contains("\"permission\":7"), "{json}");
        assert_eq!(serde_json::from_str::<GameAction>(&json).unwrap(), with);
    }
}

/// "Roll an extra die and ignore the lowest" saved before a card could let
/// its player choose the ignored roll, or have it for the next roll only,
/// still loads as what it was; so do objects without a sector, a noted card
/// or how they were cast.
#[test]
fn an_extra_die_saved_as_ignoring_the_lowest_still_loads() {
    let old = r#"{"RollExtraDieIgnoringLowest":{"who":"You"}}"#;
    let loaded: StaticAbility = serde_json::from_str(old).expect("old save loads");
    let now = StaticAbility::RollExtraDie {
        who: Who::You,
        ignoring: Default::default(),
        next_time: false,
    };
    assert_eq!(loaded, now);
    let s = Scenario::new().battlefield(P0, &[GRIZZLY_BEARS]).build();
    let json = serde_json::to_string(&s).unwrap();
    for new in [
        "\"sector\"",
        "\"noted_card\"",
        "\"cast_by_its_permission\"",
        "\"stored_results\"",
    ] {
        assert!(
            !json.contains(new),
            "{new} is written only when there's one"
        );
    }
}

/// What created a triggered ability (rule 603.7) and what asks the pending
/// decision are written only when there's one, so older saves load as they
/// were; an origin without its card or text has no words.
#[test]
fn what_created_or_asks_is_saved_only_when_there_is_one() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let json = serde_json::to_string(&s).unwrap();
    for new in ["\"created_by\"", "\"asked_by\""] {
        assert!(
            !json.contains(new),
            "{new} is written only when there's one"
        );
    }
    let old = r#"{"origin":{"source":1,"name":"Some Card"},"when":"Reflexive"}"#;
    let by: mtg_engine::state::CreatedBy = serde_json::from_str(old).expect("loads");
    assert_eq!(queries::created_ability_text(&by, false), None);
}

/// "It is [characteristics]" on a permission, saved when it was only what the
/// permanent entered as.
#[test]
fn a_saved_permissions_entering_change_still_loads() {
    use mtg_engine::effect::CharacteristicChanges;
    let now = StaticAbility::PlayedThisWayIs(CharacteristicChanges {
        add_subtypes: vec!["Vampire".into()],
        ..Default::default()
    });
    let json = serde_json::to_string(&now).unwrap();
    let old = json.replace("PlayedThisWayIs", "PlayedThisWayEntersAs");
    assert_ne!(old, json);
    let loaded: StaticAbility = serde_json::from_str(&old).expect("loads");
    assert_eq!(loaded, now);
}
