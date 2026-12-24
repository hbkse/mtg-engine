//! The initiative (rule 727) and venturing into Undercity (701.49d).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::mechanics::dungeon::{LOST_MINE_OF_PHANDELVER, UNDERCITY};
use mtg_engine::stack::StackSource;
use mtg_engine::*;

fn sorcery(id: &str, effect: Effect) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new(id), id, "{0}").spell(vec![], effect)
}

fn seize() -> CardDefinition {
    sorcery("Seize", Effect::take_the_initiative())
}

fn cast_named(s: &GameState, p: PlayerId, name: &str) -> GameState {
    let card = s.find_in_hand_named(p, name).unwrap();
    resolve_top(&cast_from(s, p, card, vec![], Payment::from_pool()).unwrap())
}

fn room(s: &GameState, p: PlayerId) -> Option<String> {
    queries::dungeon_view(s, p).map(|v| v.rooms[v.room as usize].name.clone())
}

/// The controllers of the abilities with no source on the stack.
fn sourceless(s: &GameState) -> Vec<PlayerId> {
    s.stack
        .iter()
        .filter(|e| {
            e.triggered
                && matches!(e.source, StackSource::Ability { source, .. } if source == ObjectId::NONE)
        })
        .map(|e| e.controller)
        .collect()
}

/// Rules 727.1 / 727.2 / 701.49a / 701.49d: nobody has the initiative until
/// an effect has a player take it; taking it triggers an ability with no
/// source, which ventures into Undercity: no other dungeon is offered.
#[test]
fn taking_the_initiative_ventures_into_undercity() {
    let s = Scenario::new()
        .card_in_hand(P0, seize())
        .library(P0, &[ISLAND, ISLAND])
        .build();
    assert_eq!(s.initiative, None);
    let s = cast_named(&s, P0, "Seize");
    assert_eq!(s.initiative, Some(P0));
    assert_eq!(sourceless(&s), vec![P0]);
    assert_eq!(room(&s, P0), None, "not until it resolves");
    let s = resolve_top(&s);
    assert_eq!(room(&s, P0).as_deref(), Some("Secret Entrance"));
    assert_eq!(s.stack.len(), 1, "the room ability");
    assert!(
        queries::turn_view(&s)
            .player_designations
            .iter()
            .any(|d| d.player == P0 && d.label == "The initiative")
    );
}

/// Rule 727.5: a player who has the initiative and takes it again ventures
/// again; there's still one initiative.
#[test]
fn taking_it_again_ventures_again() {
    let s = Scenario::new()
        .card_in_hand(P0, seize())
        .initiative(P0)
        .build();
    let s = cast_named(&s, P0, "Seize");
    assert_eq!(s.initiative, Some(P0));
    let s = resolve_top(&s);
    assert_eq!(room(&s, P0).as_deref(), Some("Secret Entrance"));
}

/// Rule 701.49d: venturing into Undercity while in another dungeon moves on
/// in that one; and "venture into the dungeon" while in Undercity moves on
/// in Undercity, but never brings it in.
#[test]
fn a_dungeon_already_entered_goes_on() {
    let s = Scenario::new()
        .card_in_hand(P0, sorcery("Venture", Effect::venture()))
        .card_in_hand(P0, sorcery("Undercity", Effect::VentureIntoUndercity))
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .build();
    let first = cast_named(&s, P0, "Venture");
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseDungeon { options, .. },
        ..
    }) = &first.pending
    else {
        panic!("a dungeon: {:?}", first.pending);
    };
    assert!(!options.contains(&UNDERCITY));
    let mine = options
        .iter()
        .position(|d| *d == LOST_MINE_OF_PHANDELVER)
        .unwrap();
    let in_mine = keep_all(&resolve_top(&option(&first, P0, mine)));
    let on = option(&cast_named(&in_mine, P0, "Undercity"), P0, 0);
    assert_eq!(room(&on, P0).as_deref(), Some("Goblin Lair"));

    let s = cast_named(&s, P0, "Undercity");
    assert_eq!(room(&s, P0).as_deref(), Some("Secret Entrance"));
    let s = choose(&resolve_top(&s), P0, vec![]);
    let s = option(&cast_named(&s, P0, "Venture"), P0, 0);
    assert_eq!(room(&s, P0).as_deref(), Some("Forge"));
}

/// Rule 727.2: at the beginning of the upkeep of the player who has the
/// initiative, and no other player's.
#[test]
fn its_player_ventures_in_their_upkeep() {
    let mine = at_upkeep_of(Scenario::new().initiative(P0), P0);
    assert_eq!(sourceless(&mine), vec![P0]);
    let s = resolve_top(&mine);
    assert_eq!(room(&s, P0).as_deref(), Some("Secret Entrance"));
    let theirs = at_upkeep_of(Scenario::new().initiative(P0), P1);
    assert!(theirs.stack.is_empty());
}

/// Rules 727.2 / 727.3: one or more creatures dealing combat damage to the
/// player who has it: one ability, controlled by that player, and the
/// creatures' controller takes the initiative, then ventures.
#[test]
fn combat_damage_takes_it() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .initiative(P1)
        .step(Step::DeclareAttackers)
        .build();
    let bears: Vec<ObjectId> = s.permanents().map(|o| o.id).collect();
    let s = attack(&s, P0, &bears, P1);
    let s = advance_until(&s, |s| s.player(P1).life < 20);
    assert_eq!(s.initiative, Some(P1));
    assert_eq!(sourceless(&s), vec![P1], "once, controlled by its player");
    let s = resolve_top(&s);
    assert_eq!(s.initiative, Some(P0), "only one player has it");
    assert_eq!(sourceless(&s), vec![P0]);
    let s = resolve_top(&s);
    assert_eq!(room(&s, P0).as_deref(), Some("Secret Entrance"));
    assert_eq!(room(&s, P1), None);
}

/// Rule 727.2: only combat damage, and only a creature's.
#[test]
fn other_damage_doesnt_take_it() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .initiative(P1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    assert!(s.stack.is_empty());
    assert_eq!(s.initiative, Some(P1));
}

/// "If you have the initiative" is about the player who has it now.
#[test]
fn if_you_have_the_initiative() {
    let gain = || {
        sorcery(
            "Gain",
            Effect::when(Condition::you_have_the_initiative(), Effect::gain_life(4)),
        )
    };
    let life = |sc: Scenario| {
        cast_named(&sc.card_in_hand(P0, gain()).build(), P0, "Gain")
            .player(P0)
            .life
    };
    assert_eq!(life(Scenario::new()), 20);
    assert_eq!(life(Scenario::new().initiative(P1)), 20);
    assert_eq!(life(Scenario::new().initiative(P0)), 24);
}

/// Rules 309.6 / 309.7: through Undercity to its last room, which completes
/// it: ten cards revealed, a creature card put onto the battlefield with
/// three +1/+1 counters and hexproof, and the next venture starts again.
#[test]
fn undercity_to_the_throne() {
    let mut scenario = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .library(P0, &[ISLAND, ISLAND, SERRA_ANGEL, ISLAND, ISLAND, ISLAND]);
    for _ in 0..6 {
        scenario = scenario.card_in_hand(P0, sorcery("Undercity", Effect::VentureIntoUndercity));
    }
    let s = scenario.build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // Secret Entrance: find nothing.
    let s = choose(&resolve_top(&cast_named(&s, P0, "Undercity")), P0, vec![]);
    // Lost Well: scry 2.
    let s = option(&cast_named(&s, P0, "Undercity"), P0, 1);
    assert_eq!(room(&s, P0).as_deref(), Some("Lost Well"));
    let s = keep_all(&resolve_top(&s));
    // Arena: goad.
    let s = option(&cast_named(&s, P0, "Undercity"), P0, 0);
    assert_eq!(room(&s, P0).as_deref(), Some("Arena"));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    // Catacombs: a 4/1 with menace.
    let s = resolve_top(&option(&cast_named(&s, P0, "Undercity"), P0, 1));
    let skeleton = s.find_on_battlefield_named(P0, "Skeleton Token").unwrap();
    assert_eq!(pt(&s, skeleton), (4, 1));
    assert!(s.has_keyword(skeleton, Keyword::Menace));
    // The Throne.
    let s = cast_named(&s, P0, "Undercity");
    assert_eq!(room(&s, P0).as_deref(), Some("Throne of the Dead Three"));
    let s = resolve_top(&s);
    let s = match s.pending {
        Some(_) => {
            let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
            choose(&s, P0, vec![angel])
        }
        None => s,
    };
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert_eq!(pt(&s, angel), (7, 7));
    assert!(s.has_keyword(angel, Keyword::Hexproof));
    assert_eq!(s.player(P0).completed_dungeons, vec![UNDERCITY]);
    let s = cast_named(&s, P0, "Undercity");
    assert_eq!(room(&s, P0).as_deref(), Some("Secret Entrance"));
}

/// Speed's inherent ability triggers once each turn whatever the
/// initiative's, which has no source either, did (rule 702.179d).
#[test]
fn the_initiative_doesnt_use_up_speeds_trigger() {
    let s = Scenario::new()
        .card_in_hand(P0, seize())
        .card_in_hand(
            P0,
            sorcery(
                "Drain",
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: Amount::Fixed(1),
                },
            ),
        )
        .speed(P0, 1)
        .build();
    let s = choose_nothing(&resolve_top(&resolve_top(&cast_named(&s, P0, "Seize"))));
    let s = resolve_top(&cast_named(&s, P0, "Drain"));
    assert_eq!(s.player(P0).speed, Some(2));
}

/// Finds nothing, if a search asks.
fn choose_nothing(s: &GameState) -> GameState {
    match s.pending {
        Some(_) => choose(s, P0, vec![]),
        None => s.clone(),
    }
}
