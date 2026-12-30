//! The JSON layer: each binding parses its inputs, answers with the engine
//! (`apply`, `queries`, `Scenario`, the embedded cards) and serializes the
//! answer in the shape clients read. What the answers mean is tested
//! in the engine (`crates/testing/tests/engine/queries_*.rs`).

use super::*;

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);

/// The embedded card named `name` (installing the catalog first).
fn card(name: &str) -> OracleId {
    catalog::install();
    cards::card_named(name)
        .and_then(|c| c.oracle_id)
        .unwrap_or_else(|| panic!("no card {name}"))
}

fn cards_named(names: &[&str]) -> Vec<OracleId> {
    names.iter().map(|n| card(n)).collect()
}

fn value(text: &str) -> serde_json::Value {
    serde_json::from_str(text).unwrap_or_else(|e| panic!("{e}: {text}"))
}

#[test]
fn can_cast_answers_true_or_false() {
    let s = Scenario::new()
        .battlefield(P0, &cards_named(&["Mountain"]))
        .hand(P0, &cards_named(&["Lightning Bolt", "Hill Giant"]))
        .build();
    let bolt = s.find_in_hand(P0, &card("Lightning Bolt")).unwrap();
    let giant = s.find_in_hand(P0, &card("Hill Giant")).unwrap();
    assert_eq!(can_cast(&json(&s), bolt.0, None, None), "true");
    assert_eq!(can_cast(&json(&s), giant.0, None, None), "false");
    assert_eq!(
        value(&can_cast(&json(&s), bolt.0, None, Some("Middle".into())))["error"],
        "no half \"Middle\" (Left or Right)"
    );
    assert!(
        value(&can_cast("{", bolt.0, None, None))["error"]
            .as_str()
            .unwrap()
            .starts_with("invalid state JSON")
    );
}

#[test]
fn playable_cards_lists_lands_and_spells_with_land_plays() {
    let s = Scenario::new()
        .battlefield(P0, &cards_named(&["Mountain"]))
        .hand(P0, &cards_named(&["Lightning Bolt", "Forest"]))
        .build();
    let bolt = s.find_in_hand(P0, &card("Lightning Bolt")).unwrap();
    let forest = s.find_in_hand(P0, &card("Forest")).unwrap();
    let all = value(&playable_cards(&json(&s), 0));
    let listed: Vec<(u64, &str, &str)> = all["cards"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            (
                c["object"].as_u64().unwrap(),
                c["kind"].as_str().unwrap(),
                c["label"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        listed,
        vec![
            (u64::from(bolt.0), "Spell", "Cast Lightning Bolt"),
            (u64::from(forest.0), "Land", "Play Forest"),
        ]
    );
    assert_eq!(all["land_plays"]["remaining"], 1);
    assert_eq!(all["land_plays"]["label"], "1 land play left this turn");
    let lands = value(&playable_lands(&json(&s), 0));
    assert_eq!(lands["cards"].as_array().unwrap().len(), 1);
    assert_eq!(lands["cards"][0]["action"]["PlayLand"]["card"], forest.0);
}

#[test]
fn usable_elsewhere_lists_cards_with_what_lets_them_be_used() {
    let s = Scenario::new()
        .battlefield(P0, &cards_named(&["Island", "Island", "Island"]))
        .hand(P0, &cards_named(&["Think Twice"]))
        .graveyard(P0, &cards_named(&["Think Twice", "Lightning Bolt"]))
        .build();
    let buried = s.find_in_graveyard(P0, &card("Think Twice")).unwrap();
    assert_eq!(
        value(&usable_elsewhere(&json(&s), 0)),
        serde_json::json!([{ "object": buried.0, "zone": { "Graveyard": 0 }, "label": "Flashback" }])
    );
}

/// A card with flashback and no mana for it is offered all the same, and
/// `why_not` says what's wanting.
#[test]
fn offered_elsewhere_and_why_not_cover_what_cant_be_used() {
    let s = Scenario::new()
        .battlefield(P0, &cards_named(&["Island", "Island"]))
        .hand(P0, &cards_named(&["Think Twice"]))
        .graveyard(P0, &cards_named(&["Think Twice", "Lightning Bolt"]))
        .build();
    let buried = s.find_in_graveyard(P0, &card("Think Twice")).unwrap();
    let held = s.find_in_hand(P0, &card("Think Twice")).unwrap();
    let s = json(&s);
    assert_eq!(value(&usable_elsewhere(&s, 0)), serde_json::json!([]));
    assert_eq!(
        value(&offered_elsewhere(&s, 0)),
        serde_json::json!([{ "object": buried.0, "zone": { "Graveyard": 0 },
            "label": "Flashback", "now": false }])
    );
    assert_eq!(value(&why_not(&s, 0, buried.0)), "Not enough mana");
    assert_eq!(value(&why_not(&s, 0, held.0)), serde_json::Value::Null);
}

#[test]
fn opponent_blocks_lists_the_blocks_to_declare() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &cards_named(&["Grizzly Bears", "Wind Drake"]))
        .battlefield(P1, &cards_named(&["Hill Giant"]))
        .build();
    assert_eq!(
        value(&opponent_blocks(&json(&s)))["error"],
        "no blockers to declare"
    );
    let id = |player, name| s.find_on_battlefield(player, &card(name)).unwrap().0;
    let (bears, drake, giant) = (
        id(P0, "Grizzly Bears"),
        id(P0, "Wind Drake"),
        id(P1, "Hill Giant"),
    );
    let act = |state: &str, action: serde_json::Value| apply(state, &action.to_string(), "{}");
    let at_you = serde_json::json!({ "Player": 1 });
    let mut state = act(
        &json(&s),
        serde_json::json!({ "DeclareAttackers": { "player": 0, "attackers": [
            { "attacker": bears, "target": at_you }, { "attacker": drake, "target": at_you },
        ] } }),
    );
    for player in [0, 1] {
        state = act(
            &state,
            serde_json::json!({ "PassPriority": { "player": player } }),
        );
    }
    assert_eq!(
        value(&block_options(&state, 1)),
        serde_json::json!([{ "blocker": giant, "attackers": [bears], "most": 1 }])
    );
    let blocks = value(&opponent_blocks(&state));
    assert_eq!(
        blocks,
        serde_json::json!([{ "blocker": giant, "attacker": bears }])
    );
    let blocked = act(
        &state,
        serde_json::json!({ "DeclareBlockers": { "player": 1, "blockers": blocks } }),
    );
    assert_eq!(
        value(&blocked)["objects"][bears.to_string()]["blocked"],
        true
    );
}

#[test]
fn a_scenario_sets_the_turns_each_player_has_taken() {
    let spec = serde_json::json!({ "turns_taken": [[0, 3], [1, 2]] });
    let state: GameState = serde_json::from_str(&scenario(&spec.to_string())).expect("a state");
    assert_eq!(state.player(P0).turns_taken, 3);
    assert_eq!(state.player(P1).turns_taken, 2);
    assert_eq!(
        value(&scenario(
            r#"{"zones":[{"player":0,"zone":"moon","cards":[]}]}"#
        ))["error"],
        "unknown zone moon"
    );
}

#[test]
fn the_display_data_gives_each_cards_layout() {
    let display = value(&card_display());
    let layout = |name: &str| display["cards"][card(name).to_string()]["layout"].clone();
    assert_eq!(layout("Grizzly Bears"), "normal");
    // A Room (rule 709.5): shown landscape, like other split cards.
    assert_eq!(layout("Bottomless Pool // Locker Room"), "split");
}

#[test]
fn face_up_options_keep_their_shape() {
    let s = Scenario::new()
        .battlefield(P0, &cards_named(&["Mountain", "Mountain", "Mountain"]))
        .hand(P0, &cards_named(&["Battering Craghorn"]))
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let craghorn = s.find_in_hand(P0, &card("Battering Craghorn")).unwrap();
    let cast = GameAction::cast(P0, craghorn)
        .payment(Payment {
            alternative: Some(AlternativeCost::Morph),
            ..Payment::from_pool()
        })
        .build();
    let s: GameState = serde_json::from_str(&apply(
        &json(&s),
        &serde_json::to_string(&cast).unwrap(),
        "{}",
    ))
    .expect("cast face down");
    let s: GameState =
        serde_json::from_str(&apply(&json(&s), r#"{"PassPriority":{"player":0}}"#, "{}")).unwrap();
    let s: GameState =
        serde_json::from_str(&apply(&json(&s), r#"{"PassPriority":{"player":1}}"#, "{}")).unwrap();
    let face_down = *s.battlefield.last().unwrap();
    assert_eq!(
        value(&face_up_options(&json(&s), 0)),
        serde_json::json!([{
            "permanent": face_down.0,
            "kind": "Morph",
            "alternative": "Morph",
            "cost": "{1}{R}{R}",
            "has_x": false,
            "label": "Turn face up: morph {1}{R}{R}",
            "payable": true,
        }])
    );
}

#[test]
fn ability_modes_read_as_their_embedded_oracle_bullets() {
    let s = Scenario::new()
        .battlefield(P0, &cards_named(&["Lost Jitte"]))
        .build();
    let jitte = s.find_on_battlefield(P0, &card("Lost Jitte")).unwrap();
    let list = value(&abilities(&json(&s), jitte.0, None, None));
    let ability = list
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["modes"].as_array().is_some_and(|m| !m.is_empty()))
        .unwrap_or_else(|| panic!("a modal ability: {list}"));
    assert_eq!(ability["kind"], "activated");
    assert_eq!(ability["modes"][0]["description"], "Untap target land.");
}

#[test]
fn pending_cast_is_null_without_a_pending_cast() {
    catalog::install();
    let s = Scenario::new().build();
    assert_eq!(pending_cast(&json(&s)), "null");
}

#[test]
fn target_options_read_their_arguments() {
    // Hail of Arrows: "deals X damage divided as you choose among any
    // number of target attacking creatures."
    let s = Scenario::new()
        .hand(P0, &cards_named(&["Hail of Arrows"]))
        .build();
    let hail = s.find_in_hand(P0, &card("Hail of Arrows")).unwrap();
    let with_x = value(&target_options(
        &json(&s),
        0,
        Some(hail.0),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        Some(3),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ));
    assert_eq!(with_x[0]["divide_total"], 3, "{with_x}");
    let bad = value(&target_options(
        &json(&s),
        0,
        Some(hail.0),
        None,
        None,
        None,
        Some("[".into()),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ));
    assert!(
        bad["error"]
            .as_str()
            .unwrap()
            .starts_with("invalid modes JSON")
    );
    // Consuming Vortex's target, then that of the Glacial Ray spliced onto it.
    let glacial = Scenario::new()
        .hand(P0, &cards_named(&["Consuming Vortex", "Glacial Ray"]))
        .battlefield(P1, &cards_named(&["Grizzly Bears"]))
        .build();
    let vortex = glacial.find_in_hand(P0, &card("Consuming Vortex")).unwrap();
    let ray = glacial.find_in_hand(P0, &card("Glacial Ray")).unwrap();
    let options = |splice: Option<String>| {
        value(&target_options(
            &json(&glacial),
            0,
            Some(vortex.0),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            splice,
            None,
            None,
            None,
            None,
            None,
        ))
        .as_array()
        .unwrap()
        .len()
    };
    assert_eq!(options(None), 1);
    assert_eq!(options(Some(format!("[{}]", ray.0))), 2);
}

/// `apply` adds the definition of a card named for a choice from the
/// embedded cards when the state's card table lacks it (rule 201.4a: the
/// named card is judged by its characteristics); `add_card_definitions` adds definitions a client supplies.
#[test]
fn apply_fetches_a_named_cards_definition_and_definitions_can_be_added() {
    let s = Scenario::new()
        .hand(P0, &cards_named(&["Meddling Mage"]))
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bolt = card("Lightning Bolt");
    assert!(!s.card_table.contains(&bolt));
    let mage = s.find_in_hand(P0, &card("Meddling Mage")).unwrap();
    let cast = GameAction::cast(P0, mage)
        .payment(Payment::from_pool())
        .build();
    let mut state = apply(&json(&s), &serde_json::to_string(&cast).unwrap(), "{}");
    for p in [0, 1] {
        let pass = format!(r#"{{"PassPriority":{{"player":{p}}}}}"#);
        state = apply(&state, &pass, "{}");
    }
    let named = apply(
        &state,
        r#"{"ChooseName":{"player":0,"name":"Lightning Bolt"}}"#,
        "{}",
    );
    let named: GameState = serde_json::from_str(&named).unwrap_or_else(|e| panic!("{e}: {named}"));
    assert!(named.card_table.contains(&bolt));

    let giant = cards::card(&card("Hill Giant")).unwrap();
    let added = add_card_definitions(&json(&s), &serde_json::to_string(&[giant]).unwrap());
    let added: GameState = serde_json::from_str(&added).unwrap();
    assert!(added.card_table.contains(&card("Hill Giant")));
}

#[test]
fn a_games_card_file_has_what_it_can_bring_in_and_none_when_it_asks_for_any_card() {
    let file = |name: &str| {
        let s = Scenario::new().hand(P0, &cards_named(&[name])).build();
        let bears = serde_json::json!([card("Grizzly Bears")]).to_string();
        value(&card_file(&json(&s), &bears))
    };
    let names = |file: serde_json::Value| {
        let (header, _) = file.as_str().unwrap().split_once('\n').unwrap();
        let mut names: Vec<String> =
            serde_json::from_value(value(header)["index"].clone()).unwrap();
        names.sort();
        names
    };
    assert_eq!(
        names(file("Lightning Bolt")),
        ["Grizzly Bears", "Lightning Bolt"]
    );
    // A meld card brings in its partner and what they become (rule 713.1).
    assert_eq!(
        names(file("Urza, Lord Protector")),
        [
            "Grizzly Bears",
            "The Mightstone and Weakstone",
            "Urza, Lord Protector",
            "Urza, Planeswalker",
        ]
    );
    // "Choose a card name" (201.4), and every name there is (201.2a).
    assert!(file("Pithing Needle").is_null());
    assert!(file("Spy Kit").is_null());
}

/// A state is asked about by its JSON or by a reference to it, with the same
/// answers; `apply`'s result is kept, and only the last states used are.
#[test]
fn a_state_the_engine_has_kept_is_named_in_place_of_its_json() {
    let s = Scenario::new()
        .battlefield(P0, &cards_named(&["Mountain"]))
        .hand(P0, &cards_named(&["Lightning Bolt"]))
        .build();
    let bolt = s.find_in_hand(P0, &card("Lightning Bolt")).unwrap();
    let text = json(&s);
    let kept: String = serde_json::from_str(&keep_state(&text)).unwrap();
    assert_eq!(playable_cards(&kept, 0), playable_cards(&text, 0));
    assert_eq!(save_state(&kept), save_state(&text));

    let action = json(
        &GameAction::cast(P0, bolt)
            .targets(vec![Target::Player(P1)])
            .build(),
    );
    assert!(value(&apply(&kept, &action, "{}"))["error"].is_string());
    assert_eq!(applied_state(), None);
    let paid = auto_payment(&kept, &action);
    let after = apply(&kept, &paid, "{}");
    assert_eq!(after, apply(&text, &paid, "{}"));
    let next = applied_state().unwrap();
    assert_eq!(load_state(&next), after);
    assert_eq!(stack_view(&next, None), stack_view(&after, None));

    for _ in 0..100 {
        keep_state(&text);
        assert_eq!(acting(&kept), acting(&text));
    }
    let gone = value(&acting(&next));
    assert_eq!(gone["not_kept"], true);
    assert!(gone["error"].is_string());
    assert_eq!(value(&acting("#x"))["not_kept"], true);
    assert!(value(&keep_state("{"))["error"].is_string());
}
