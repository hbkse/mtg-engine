//! Dungeons (rule 309) and venturing into the dungeon (701.49): bringing a
//! dungeon in (309.2a, 309.4a), room abilities (309.4c), forks (309.5a),
//! completing a dungeon (309.6, 309.7, 704.5t) and starting a new one
//! (309.5b), and "can't venture more than once each turn".

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::mechanics::dungeon::LOST_MINE_OF_PHANDELVER;
use mtg_engine::*;

fn venture_card() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-venture"), "Test Venture", "{0}")
        .spell(vec![], Effect::venture())
}

/// Casts a Test Venture from P0's hand and resolves it (not its room
/// ability).
fn venture(s: &GameState) -> GameState {
    let card = s.find_in_hand_named(P0, "Test Venture").unwrap();
    resolve_top(&cast_from(s, P0, card, vec![], Payment::from_pool()).unwrap())
}

/// Picks the dungeon (Lost Mine of Phandelver) if asked.
fn pick_lost_mine(s: &GameState) -> GameState {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseDungeon { options, .. },
            ..
        }) => {
            let i = options
                .iter()
                .position(|d| *d == LOST_MINE_OF_PHANDELVER)
                .unwrap();
            option(s, P0, i)
        }
        _ => s.clone(),
    }
}

fn room(s: &GameState) -> Option<u32> {
    queries::dungeon_view(s, P0).map(|v| v.room)
}

/// Rules 309.2a / 309.4a / 309.4c / 309.5a / 309.6 / 309.7 / 704.5t / 701.49
/// / 701.49a-c: the first venture brings the dungeon in at its topmost room
/// (701.49a), whose ability triggers; at a fork the player chooses
/// (701.49b); the dungeon is removed only once the bottommost room's
/// ability has left the stack, completing it; the next venture starts a
/// new one (701.49c).
#[test]
fn venturing_through_a_dungeon() {
    let mut scenario = Scenario::new().library(P0, &[ISLAND, ISLAND, ISLAND]);
    for _ in 0..5 {
        scenario = scenario.card_in_hand(P0, venture_card());
    }
    let s = scenario.build();
    // Cave Entrance: scry 1.
    let s = pick_lost_mine(&venture(&s));
    // Rule 309.2c: in the command zone, but no emblem.
    let emblem = ObjectFilter::in_zone(FilterZone::Any).with(Predicate::Emblem);
    assert!(s.objects_matching(&emblem, P0, None).is_empty());
    assert_eq!(room(&s), Some(0));
    assert_eq!(s.stack.len(), 1, "the room ability");
    // Rule 309.2b: a dungeon in the command zone isn't an emblem: `dungeon_view` shows it.
    assert_eq!(queries::effects_view(&s, Some(P0)), vec![]);
    let s = keep_all(&resolve_top(&s));
    // A fork: Goblin Lair or Mine Tunnels.
    let s = venture(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseRoom { rooms, .. },
        ..
    }) = &s.pending
    else {
        panic!("a fork: {:?}", s.pending);
    };
    assert_eq!(rooms, &vec![1, 2]);
    assert_eq!(
        queries::choice_labels(&s),
        vec!["Goblin Lair".to_string(), "Mine Tunnels".to_string()]
    );
    let s = resolve_top(&option(&s, P0, 1));
    assert_eq!(room(&s), Some(2));
    assert!(
        s.permanents().any(|o| o.card.name == "Treasure Token"),
        "Mine Tunnels"
    );
    // Dark Pool, then Temple of Dumathoin.
    let s = resolve_top(&option(&venture(&s), P0, 0));
    assert_eq!(s.player(P1).life, 19);
    let s = venture(&s);
    assert_eq!(room(&s), Some(6));
    assert!(
        s.player(P0).completed_dungeons.is_empty(),
        "its ability waits"
    );
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1, "drew a card");
    assert_eq!(room(&s), None, "completed and removed");
    assert_eq!(
        s.player(P0).completed_dungeons,
        vec![LOST_MINE_OF_PHANDELVER]
    );
    // A new one.
    let s = pick_lost_mine(&venture(&s));
    assert_eq!(room(&s), Some(0));
}

/// Rule 309.7: "if you've completed a dungeon"; "whenever you complete a
/// dungeon".
#[test]
fn completing_a_dungeon_is_remembered_and_triggers() {
    let fan = CardDefinition::enchantment(OracleId::new("test-fan"), "Test Fan", "{0}")
        .with_ability(
            Ability::triggered(
                Trigger::completes_dungeon(Who::You),
                vec![],
                Effect::gain_life(5),
            )
            .with_text("complete"),
        );
    let mut scenario = Scenario::new()
        .permanent(P0, fan)
        .library(P0, &[ISLAND, ISLAND, ISLAND]);
    for _ in 0..5 {
        scenario = scenario.card_in_hand(P0, venture_card());
    }
    let reward = |id: &str, which| {
        CardDefinition::sorcery(OracleId::new(id), id, "{0}").spell(
            vec![],
            Effect::when(Condition::completed_dungeon(which), Effect::gain_life(3)),
        )
    };
    scenario = scenario
        .card_in_hand(P0, reward("test-reward-a", None))
        .card_in_hand(P0, reward("test-reward-b", Some(LOST_MINE_OF_PHANDELVER)));
    let mut s = scenario.build();
    let cast_reward = |s: &GameState, id: &str| {
        let card = s.find_in_hand_named(P0, id).unwrap();
        resolve_top(&cast_from(s, P0, card, vec![], Payment::from_pool()).unwrap())
    };
    assert_eq!(
        cast_reward(&s, "test-reward-a").player(P0).life,
        20,
        "not yet"
    );
    // Cave Entrance, Goblin Lair, Dark Pool, Temple of Dumathoin.
    s = keep_all(&resolve_top(&pick_lost_mine(&venture(&s))));
    s = resolve_top(&option(&venture(&s), P0, 0));
    s = resolve_top(&option(&venture(&s), P0, 1));
    s = resolve_top(&venture(&s));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 20 + 1 + 5, "Dark Pool, then the trigger");
    assert_eq!(cast_reward(&s, "test-reward-a").player(P0).life, 29);
    assert_eq!(cast_reward(&s, "test-reward-b").player(P0).life, 29);
}

/// "Each opponent can't venture into the dungeon more than once each
/// turn".
#[test]
fn venturing_only_once_each_turn() {
    let sentry = CardDefinition::enchantment(OracleId::new("test-sentry"), "Test Sentry", "{0}")
        .with_ability(Ability::Static(StaticAbility::ForPlayers {
            players: ControllerFilter::Opponent,
            ability: Box::new(StaticAbility::CantVentureMoreThanOnceEachTurn),
        }));
    let mut scenario = Scenario::new()
        .permanent(P1, sentry)
        .library(P0, &[ISLAND, ISLAND]);
    for _ in 0..2 {
        scenario = scenario.card_in_hand(P0, venture_card());
    }
    let s = scenario.build();
    let s = keep_all(&resolve_top(&pick_lost_mine(&venture(&s))));
    let s = venture(&s);
    assert!(s.pending.is_none(), "no second venture");
    assert_eq!(room(&s), Some(0));
}
