//! Behaviour tests for the red cards of Commander 2013 (c13).

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Curse of Chaos: "Whenever a player attacks enchanted player with one or
/// more creatures, that attacking player may discard a card. If the player
/// does, they draw a card." Once however many attack (the ruling).
#[test]
fn curse_of_chaos_lets_the_attacker_loot() {
    let start = |hand: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[CURSE_OF_CHAOS])
            .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
            .hand(P1, hand)
            .mana(P0, ManaType::Red, 3)
            .library(P1, &[FOREST, ISLAND, ISLAND])
            .unknown_library(P0, 3)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &CURSE_OF_CHAOS,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        ));
        let s = advance_until(&s, |s| s.turn.active_player == P1);
        let attackers = [bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT)];
        let s = attack(&to_declare_attackers(&s), P1, &attackers, P0);
        assert_eq!(s.stack.len(), 1);
        resolve_top(&s)
    };
    // P1 has drawn the Forest for the turn.
    let s = start(&[SHOCK]);
    let shock = s.find_in_hand(P1, &SHOCK).unwrap();
    let yes = choose(&s, P1, vec![shock]);
    assert!(yes.find_in_graveyard(P1, &SHOCK).is_some());
    assert!(yes.find_in_hand(P1, &ISLAND).is_some());
    assert_eq!(yes.player(P1).hand.len(), 2);
    let no = choose(&s, P1, vec![]);
    assert!(no.find_in_hand(P1, &SHOCK).is_some());
    assert_eq!(no.player(P1).hand.len(), 2);
}

/// From the Ashes: "Destroy all nonbasic lands. For each land destroyed this
/// way, its controller may search their library for a basic land card and put
/// it onto the battlefield. Then each player who searched their library this
/// way shuffles."
#[test]
fn from_the_ashes_offers_a_basic_for_each_land() {
    let s = Scenario::new()
        .hand(P0, &[FROM_THE_ASHES])
        .battlefield(P0, &[TAIGA, FOREST, DARKSTEEL_CITADEL])
        .battlefield(P1, &[BAYOU, WASTELAND, SWAMP])
        .library(P0, &[MOUNTAIN, TAIGA])
        .library(P1, &[SWAMP, FOREST, ISLAND, BAYOU])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = cast(&s, P0, &FROM_THE_ASHES, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    for (player, land) in [(P0, &TAIGA), (P1, &BAYOU), (P1, &WASTELAND)] {
        assert!(s.find_in_graveyard(player, land).is_some());
    }
    assert!(s.find_on_battlefield(P0, &DARKSTEEL_CITADEL).is_some());
    let find = |s: &GameState, player, land: &OracleId| {
        let s = option(s, player, 1);
        let card = find_in_library(&s, player, land).unwrap();
        choose(&s, player, vec![card])
    };
    let shuffles = |s: &GameState| {
        s.history
            .this_turn
            .iter()
            .filter_map(|e| match e {
                GameEvent::Shuffled { player, .. } => Some(*player),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    // P0 declines; P1 takes both, one at a time, and shuffles once.
    let s = option(&s, P0, 0);
    let s = find(&s, P1, &FOREST);
    assert!(shuffles(&s).is_empty());
    let s = find(&s, P1, &ISLAND);
    assert!(s.pending.is_none());
    assert_eq!(shuffles(&s), [P1]);
    for land in [&FOREST, &ISLAND] {
        assert!(!s.object(bf(&s, P1, land)).unwrap().tapped);
    }
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_none());
}

/// Sudden Demise: "Choose a color. Sudden Demise deals X damage to each
/// creature of the chosen color." A multicolored creature counts (the
/// ruling).
#[test]
fn sudden_demise_burns_one_color() {
    let s = Scenario::new()
        .hand(P0, &[SUDDEN_DEMISE])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[LLANOWAR_ELVES, SAVANNAH_LIONS, SHATTERGANG_BROTHERS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = cast_x(&s, P0, &SUDDEN_DEMISE, vec![], 2, Payment::from_pool());
    assert!(s.pending.is_none(), "chosen as it resolves");
    let s = option(&resolve_top(&s), P0, 4);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &LLANOWAR_ELVES).is_some());
    let marked = |player, card: &OracleId| s.object(bf(&s, player, card)).unwrap().damage;
    assert_eq!(marked(P0, &HILL_GIANT), 0);
    assert_eq!(marked(P1, &SAVANNAH_LIONS), 0);
    assert_eq!(marked(P1, &SHATTERGANG_BROTHERS), 2);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 20));
}

/// Tempt with Vengeance: "Create X 1/1 red Elemental creature tokens with
/// haste. Each opponent may create X 1/1 red Elemental creature tokens with
/// haste. For each opponent who does, create X 1/1 red Elemental creature
/// tokens with haste."
#[test]
fn tempt_with_vengeance_makes_elementals_for_takers() {
    let s = Scenario::new()
        .hand(P0, &[TEMPT_WITH_VENGEANCE])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = cast_x(
        &s,
        P0,
        &TEMPT_WITH_VENGEANCE,
        vec![],
        3,
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let tokens = |s: &GameState, player| {
        s.permanents()
            .filter(|o| o.card.is_token && o.controller == player)
            .map(|o| o.id)
            .collect::<Vec<_>>()
    };
    let yes = option(&s, P1, 1);
    assert_eq!((tokens(&yes, P0).len(), tokens(&yes, P1).len()), (6, 3));
    for id in tokens(&yes, P0) {
        assert_eq!(pt(&yes, id), (1, 1));
        assert!(yes.has_keyword(id, Keyword::Haste));
    }
    let no = option(&s, P1, 0);
    assert_eq!((tokens(&no, P0).len(), tokens(&no, P1).len()), (3, 0));
}

/// Terra Ravager: "Whenever this creature attacks, it gets +X/+0 until end of
/// turn, where X is the number of lands defending player controls." Counted
/// as the ability resolves (the ruling).
#[test]
fn terra_ravager_feeds_on_the_defenders_lands() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TERRA_RAVAGER, TAIGA])
        .battlefield(P1, &[FOREST, ISLAND, WASTELAND, SOL_RING])
        .build();
    let ravager = bf(&s, P0, &TERRA_RAVAGER);
    let s = attack(&s, P0, &[ravager], P1);
    let three = resolve_top(&s);
    assert_eq!(pt(&three, ravager), (3, 4));
    // Wasteland sacrificed in response.
    let s = act(&s, GameAction::pass(P0));
    let taiga = vec![Target::Object(bf(&s, P0, &TAIGA))];
    let wasteland = bf(&s, P1, &WASTELAND);
    let destroy = ability_index(&s, wasteland, "Destroy");
    let s = activate(&s, P1, wasteland, destroy, taiga, Payment::default()).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, ravager), (2, 4));
}

/// Widespread Panic: "Whenever a spell or ability causes its controller to
/// shuffle their library, that player puts a card from their hand on top of
/// their library."
#[test]
fn widespread_panic_costs_a_card_for_your_own_shuffles() {
    for searcher in [P0, P1] {
        let s = Scenario::new()
            .active_player(searcher)
            .battlefield(P0, &[WIDESPREAD_PANIC])
            .hand(searcher, &[RAMPANT_GROWTH, SHOCK, HILL_GIANT])
            .library(searcher, &[FOREST, ISLAND, SWAMP])
            .mana(searcher, ManaType::Green, 2)
            .build();
        let s = resolve_top(&cast(
            &s,
            searcher,
            &RAMPANT_GROWTH,
            vec![],
            Payment::from_pool(),
        ));
        let forest = find_in_library(&s, searcher, &FOREST).unwrap();
        let s = choose(&s, searcher, vec![forest]);
        assert_eq!(s.stack.len(), 1);
        let s = resolve_top(&s);
        let shock = s.find_in_hand(searcher, &SHOCK).unwrap();
        let s = choose(&s, searcher, vec![shock]);
        assert_eq!(
            s.player(searcher).library.first().copied(),
            find_in_library(&s, searcher, &SHOCK)
        );
        assert_eq!(s.player(searcher).hand.len(), 1);
        assert!(s.pending.is_none() && s.stack.is_empty());
    }
}

/// Widespread Panic doesn't mind a shuffle another player's spell causes.
#[test]
fn widespread_panic_ignores_a_shuffle_someone_else_causes() {
    let s = Scenario::new()
        .battlefield(P0, &[WIDESPREAD_PANIC])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[PATH_TO_EXILE, SHOCK])
        .hand(P1, &[SHOCK])
        .library(P1, &[FOREST, ISLAND])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PATH_TO_EXILE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = option(&s, P1, 1);
    let forest = find_in_library(&s, P1, &FOREST).unwrap();
    let s = choose(&s, P1, vec![forest]);
    assert!(
        s.history
            .this_turn
            .iter()
            .any(|e| matches!(e, GameEvent::Shuffled { player: P1, .. }))
    );
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Witch Hunt: "Players can't gain life. At the beginning of your upkeep,
/// this enchantment deals 4 damage to you. At the beginning of your end step,
/// target opponent chosen at random gains control of this enchantment."
#[test]
fn witch_hunt_burns_and_moves_on() {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[WITCH_HUNT])
            .hand(P0, &[HEALING_SALVE])
            .battlefield(P0, &[PLAINS]),
        P0,
    );
    let hunt = bf(&s, P0, &WITCH_HUNT);
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (16, 20));
    let plains = bf(&s, P0, &PLAINS);
    let salve = s.find_in_hand(P0, &HEALING_SALVE).unwrap();
    let salve = GameAction::cast(P0, salve)
        .targets(vec![Target::Player(P0)])
        .mode(Some(0))
        .payment(Payment::tap(&[plains]))
        .build();
    let healed = resolve_top(&act(&s, salve));
    assert_eq!(healed.player(P0).life, 16);
    // The target is known as the ability goes on the stack.
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.stack[0].targets, [Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(bf(&s, P1, &WITCH_HUNT), hunt);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (16, 16));
}

/// From the Ashes: the land's controller searches, not its owner.
#[test]
fn from_the_ashes_offers_the_lands_controller() {
    let s = Scenario::new()
        .hand(P0, &[RESTORE, FROM_THE_ASHES])
        .graveyard(P1, &[WASTELAND])
        .library(P0, &[MOUNTAIN])
        .library(P1, &[SWAMP])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 4)
        .build();
    let wasteland = Target::Object(s.find_in_graveyard(P1, &WASTELAND).unwrap());
    let green = Payment {
        pool: Some(vec![0, 1]),
        ..Payment::default()
    };
    let s = resolve_top(&cast(&s, P0, &RESTORE, vec![wasteland], green));
    let s = cast(&s, P0, &FROM_THE_ASHES, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &WASTELAND).is_some());
    let s = option(&s, P0, 1);
    let mountain = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    let s = choose(&s, P0, vec![mountain]);
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
    assert!(s.pending.is_none());
}
