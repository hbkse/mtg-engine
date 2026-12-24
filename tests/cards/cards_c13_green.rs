//! Behaviour tests for the green cards of Commander 2013 (c13).

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn tokens(s: &GameState, player: PlayerId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.is_token && o.controller == player)
        .map(|o| o.id)
        .collect()
}

/// Bane of Progress: "When this creature enters, destroy all artifacts and
/// enchantments. Put a +1/+1 counter on this creature for each permanent
/// destroyed this way." Yours too; an indestructible one doesn't count, one
/// that is exiled instead of going to a graveyard does (the rulings).
#[test]
fn bane_of_progress_grows_for_each_one_destroyed() {
    let start = |extra: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[BANE_OF_PROGRESS])
            .battlefield(P0, &[MIND_STONE, GRIZZLY_BEARS])
            .battlefield(P1, &[SOL_RING, GLORIOUS_ANTHEM, DARKSTEEL_CITADEL])
            .battlefield(P1, extra)
            .mana(P0, ManaType::Green, 6)
            .build();
        let s = cast(&s, P0, &BANE_OF_PROGRESS, vec![], Payment::from_pool());
        resolve_top(&resolve_top(&s))
    };
    let s = start(&[]);
    let bane = bf(&s, P0, &BANE_OF_PROGRESS);
    assert_eq!((plus(&s, bane), pt(&s, bane)), (3, (5, 5)));
    assert!(s.find_in_graveyard(P0, &MIND_STONE).is_some());
    assert!(s.find_on_battlefield(P1, &DARKSTEEL_CITADEL).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let s = start(&[REST_IN_PEACE]);
    assert_eq!(plus(&s, bf(&s, P0, &BANE_OF_PROGRESS)), 4);
}

/// Curse of Predation: "Whenever a creature attacks enchanted player, put a
/// +1/+1 counter on it."; not on one attacking a planeswalker (the ruling).
#[test]
fn curse_of_predation_grows_the_attackers() {
    let s = Scenario::new()
        .hand(P0, &[CURSE_OF_PREDATION])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, ORNITHOPTER])
        .battlefield(P1, &[CHANDRA_NALAAR])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CURSE_OF_PREDATION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let chandra = AttackTarget::Planeswalker(bf(&s, P1, &CHANDRA_NALAAR));
    let you = AttackTarget::Player(P1);
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let ornithopter = bf(&s, P0, &ORNITHOPTER);
    let attacks = [(bears, you), (giant, you), (ornithopter, chandra)]
        .map(|(attacker, target)| AttackDeclaration { attacker, target });
    let s = to_declare_attackers(&s);
    let s = act(
        &s,
        GameAction::declare_attackers(P0, attacks.to_vec()).build(),
    );
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert_eq!(
        [bears, giant, ornithopter].map(|id| plus(&s, id)),
        [1, 1, 0]
    );
}

/// Naya Soulbeast: "When you cast this spell, each player reveals the top
/// card of their library. This creature enters with X +1/+1 counters on it,
/// where X is the total mana value of all cards revealed this way. Trample"
#[test]
fn naya_soulbeast_enters_with_what_was_revealed() {
    let s = Scenario::new()
        .hand(P0, &[NAYA_SOULBEAST])
        .library(P0, &[SERRA_ANGEL, FOREST])
        .library(P1, &[HILL_GIANT, FOREST])
        .mana(P0, ManaType::Green, 8)
        .build();
    let s = cast(&s, P0, &NAYA_SOULBEAST, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    // The cards stay where they are, seen by both.
    assert_eq!(s.player(P0).library.len(), 2);
    assert_eq!(
        s.player(P0).library.first().copied(),
        find_in_library(&s, P0, &SERRA_ANGEL)
    );
    for player in [P0, P1] {
        assert!(log_names(&s, player, "Serra Angel"));
        assert!(log_names(&s, player, "Hill Giant"));
    }
    let s = resolve_top(&s);
    let beast = bf(&s, P0, &NAYA_SOULBEAST);
    assert_eq!((plus(&s, beast), pt(&s, beast)), (9, (9, 9)));
    assert!(s.has_keyword(beast, Keyword::Trample));
}

/// Naya Soulbeast with only lands revealed is a 0/0, and one put onto the
/// battlefield without being cast gets nothing.
#[test]
fn naya_soulbeast_dies_without_counters() {
    let s = Scenario::new()
        .hand(P0, &[NAYA_SOULBEAST])
        .library(P0, &[FOREST])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::Green, 8)
        .build();
    let s = resolve_stack(&cast(&s, P0, &NAYA_SOULBEAST, vec![], Payment::from_pool()));
    assert!(s.find_in_graveyard(P0, &NAYA_SOULBEAST).is_some());
    let s = Scenario::new()
        .hand(P0, &[RESURRECTION])
        .graveyard(P0, &[NAYA_SOULBEAST])
        .library(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 4)
        .build();
    let beast = s.find_in_graveyard(P0, &NAYA_SOULBEAST).unwrap();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &RESURRECTION,
        vec![Target::Object(beast)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &NAYA_SOULBEAST).is_some());
}

/// Primal Vigor: "If one or more tokens would be created, twice that many of
/// those tokens are created instead.", whoever's they are (the ruling).
#[test]
fn primal_vigor_doubles_everyones_tokens() {
    for player in [P0, P1] {
        for vigors in [1, 2] {
            let s = Scenario::new()
                .active_player(player)
                .battlefield(P0, &vec![PRIMAL_VIGOR; vigors])
                .hand(player, &[DRAGON_FODDER])
                .mana(player, ManaType::Red, 2)
                .build();
            let s = resolve_top(&cast(
                &s,
                player,
                &DRAGON_FODDER,
                vec![],
                Payment::from_pool(),
            ));
            assert_eq!(tokens(&s, player).len(), 2 << vigors);
        }
    }
}

/// Primal Vigor: "If one or more +1/+1 counters would be put on a creature,
/// twice that many +1/+1 counters are put on that creature instead."; as it
/// enters too (the ruling), and no other kind of counter, nor on a permanent
/// that isn't a creature.
#[test]
fn primal_vigor_doubles_counters_on_any_creature() {
    let s = Scenario::new()
        .hand(P0, &[MARATH_WILL_OF_THE_WILD])
        .battlefield(P0, &[PRIMAL_VIGOR])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MARATH_WILL_OF_THE_WILD,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(plus(&s, bf(&s, P0, &MARATH_WILL_OF_THE_WILD)), 6);

    let s = Scenario::new()
        .hand(P0, &[TEMPT_WITH_GLORY])
        .battlefield(P0, &[PRIMAL_VIGOR, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TEMPT_WITH_GLORY,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P1, 1);
    assert_eq!(plus(&s, bf(&s, P1, &HILL_GIANT)), 2);
    assert_eq!(plus(&s, bf(&s, P0, &GRIZZLY_BEARS)), 4);

    // Not a doom counter.
    let s = Scenario::new()
        .hand(P0, &[EYE_OF_DOOM])
        .battlefield(P0, &[PRIMAL_VIGOR, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = cast(&s, P0, &EYE_OF_DOOM, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = choose(&s, P0, vec![bears]);
    let s = choose(&s, P1, vec![bf(&s, P0, &EYE_OF_DOOM)]);
    let doom = CounterKind::Named("doom".into());
    assert_eq!(s.object(bears).unwrap().counter(&doom), 1);
}

/// Restore: "Put target land card from a graveyard onto the battlefield under
/// your control."
#[test]
fn restore_takes_a_land_from_any_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[RESTORE])
        .graveyard(P0, &[FOREST])
        .graveyard(P1, &[WASTELAND, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let restore = |player, card: &OracleId| {
        let target = Target::Object(s.find_in_graveyard(player, card).unwrap());
        try_cast(&s, P0, &RESTORE, vec![target], Payment::from_pool())
    };
    let theirs = resolve_top(&restore(P1, &WASTELAND).unwrap());
    let wasteland = theirs.object(bf(&theirs, P0, &WASTELAND)).unwrap();
    assert!(!wasteland.tapped && wasteland.owner == P1);
    let yours = resolve_top(&restore(P0, &FOREST).unwrap());
    assert!(yours.find_on_battlefield(P0, &FOREST).is_some());
    assert!(restore(P1, &GRIZZLY_BEARS).is_err());
}

/// Spawning Grounds: "Enchanted land has '{T}: Create a 5/5 green Beast
/// creature token with trample.'"
#[test]
fn spawning_grounds_gives_the_land_a_beast_a_turn() {
    let s = Scenario::new()
        .hand(P0, &[SPAWNING_GROUNDS])
        .battlefield(P1, &[FOREST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 8)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let forest = bf(&s, P1, &FOREST);
    let on_bears = vec![Target::Object(bf(&s, P1, &GRIZZLY_BEARS))];
    let grounds = |targets| try_cast(&s, P0, &SPAWNING_GROUNDS, targets, Payment::from_pool());
    assert!(grounds(on_bears).is_err());
    let s = resolve_top(&grounds(vec![Target::Object(forest)]).unwrap());
    let i = ability_index(&s, forest, "Create a 5/5");
    // The land's controller uses it, not the Aura's.
    let make = |s: &GameState, player| activate(s, player, forest, i, vec![], Payment::default());
    assert!(make(&s, P0).is_err());
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&make(&s, P1).unwrap());
    let beast = tokens(&s, P1)[0];
    assert_eq!(pt(&s, beast), (5, 5));
    assert!(s.has_keyword(beast, Keyword::Trample));
    assert_eq!(s.characteristics(beast).unwrap().subtypes, ["Beast"]);
    assert!(s.object(forest).unwrap().tapped);
}

/// Tempt with Discovery: "Search your library for a land card and put it onto
/// the battlefield. Each opponent may search their library for a land card
/// and put it onto the battlefield. For each opponent who searches a library
/// this way, search your library for a land card and put it onto the
/// battlefield. Then each player who searched a library this way shuffles."
#[test]
fn tempt_with_discovery_finds_more_if_they_search() {
    let s = Scenario::new()
        .hand(P0, &[TEMPT_WITH_DISCOVERY])
        .library(P0, &[TAIGA, WASTELAND, SHOCK])
        .library(P1, &[BAYOU, SHOCK])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = cast(&s, P0, &TEMPT_WITH_DISCOVERY, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let find = |s: &GameState, player, land: &OracleId| {
        choose(s, player, vec![find_in_library(s, player, land).unwrap()])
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
    let s = find(&s, P0, &TAIGA);
    assert!(!s.object(bf(&s, P0, &TAIGA)).unwrap().tapped);
    let no = option(&s, P1, 0);
    assert!(no.pending.is_none());
    assert_eq!(shuffles(&no), [P0]);
    let s = option(&s, P1, 1);
    let yes = find(&find(&s, P1, &BAYOU), P0, &WASTELAND);
    assert!(yes.find_on_battlefield(P1, &BAYOU).is_some());
    assert!(yes.find_on_battlefield(P0, &WASTELAND).is_some());
    assert_eq!(shuffles(&yes), [P0, P1]);
    // Finding nothing is still searching.
    let nothing = choose(&s, P1, vec![]);
    let nothing = find(&nothing, P0, &WASTELAND);
    assert_eq!(shuffles(&nothing), [P0, P1]);
    assert!(nothing.pending.is_none());
}
