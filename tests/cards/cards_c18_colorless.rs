//! Behaviour tests for the colorless Commander 2018 (C18) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name.trim_end_matches(" Token") == name)
        .count()
}

/// {10} less {1} for each attacking creature, whoever controls it, with
/// flash; dying, it leaves a 6/12 trampling Construct.
#[test]
fn ancient_stone_idol_costs_less_for_attackers() {
    let position = |mana: u32| {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
            .battlefield(P0, &[AIR_ELEMENTAL])
            .hand(P0, &[ANCIENT_STONE_IDOL])
            .mana(P0, ManaType::Colorless, mana)
            .step(Step::DeclareAttackers)
            .build();
        let attackers = [bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT)];
        let s = attack(&s, P1, &attackers, P0);
        act(&s, GameAction::pass(P1))
    };
    let cast = |mana| {
        try_cast(
            &position(mana),
            P0,
            &ANCIENT_STONE_IDOL,
            vec![],
            Payment::from_pool(),
        )
    };
    assert!(cast(7).is_err());
    assert!(cast(8).is_ok());
}

#[test]
fn ancient_stone_idol_dying_makes_a_construct() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[ANCIENT_STONE_IDOL])
            .hand(P0, &[WRATH_OF_GOD]),
        P0,
    )
    .build();
    let s = resolve_stack(&play(&s, P0, &WRATH_OF_GOD, vec![]));
    let construct = s.permanents_controlled_by(P0)[0];
    assert_eq!(pt(&s, construct), (6, 12));
    assert!(s.has_keyword(construct, Keyword::Trample));
    assert!(s.is_creature(construct));
}

fn jewel_attacked(block: bool) -> GameState {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield_tapped(P0, &[COVETED_JEWEL])
        .battlefield(P0, &[AIR_ELEMENTAL])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .unknown_library(P1, 6)
        .step(Step::DeclareAttackers)
        .build();
    let (bears, giant) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let both = if block {
        vec![bears]
    } else {
        vec![bears, giant]
    };
    let s = to_declare_blockers(&attack(&s, P1, &both, P0));
    let elemental = bf(&s, P0, &AIR_ELEMENTAL);
    try_declare_blocks(&s, P0, &[(elemental, bears)]).unwrap()
}

/// One unblocked attacker is enough, and it triggers once.
#[test]
fn coveted_jewel_goes_to_the_player_who_got_through() {
    let s = jewel_attacked(false);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let jewel = bf(&s, P1, &COVETED_JEWEL);
    assert!(!s.object(jewel).unwrap().tapped);
    assert_eq!(s.player(P1).hand.len(), 3);
}

#[test]
fn coveted_jewel_stays_when_every_attacker_is_blocked() {
    let s = jewel_attacked(true);
    assert!(s.stack.is_empty());
}

#[test]
fn coveted_jewel_draws_three_and_makes_three_mana() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[COVETED_JEWEL])
            .unknown_library(P0, 5),
        P0,
    )
    .build();
    let s = resolve_stack(&play(&s, P0, &COVETED_JEWEL, vec![]));
    assert_eq!(s.player(P0).hand.len(), 3);
    let jewel = bf(&s, P0, &COVETED_JEWEL);
    let before = s.player(P0).mana_pool.total();
    let s = activate_for_mana(&s, P0, jewel, 1, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), before + 3);
}

#[test]
fn endless_atlas_needs_three_lands_of_one_name() {
    let with = |lands: &[OracleId]| {
        let s = plenty(
            Scenario::new()
                .battlefield(P0, &[ENDLESS_ATLAS])
                .battlefield(P0, lands)
                .battlefield(P1, &[FOREST])
                .unknown_library(P0, 3),
            P0,
        )
        .build();
        use_ability(&s, P0, &ENDLESS_ATLAS, "Draw a card", vec![])
    };
    assert!(with(&[FOREST, FOREST, ISLAND, PLAINS]).is_err());
    let s = resolve_top(&with(&[FOREST, FOREST, FOREST]).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Servo to Thopter to Construct, untapping in between.
#[test]
fn retrofitter_foundry_builds_up() {
    let s = plenty(Scenario::new().battlefield(P0, &[RETROFITTER_FOUNDRY]), P0).build();
    let foundry = bf(&s, P0, &RETROFITTER_FOUNDRY);
    let untap = |s: &GameState| {
        let s = use_ability(s, P0, &RETROFITTER_FOUNDRY, "Untap", vec![]).unwrap();
        let s = resolve_top(&s);
        assert!(!s.object(foundry).unwrap().tapped);
        s
    };
    let token = |s: &GameState, name: &str| {
        s.permanents()
            .find(|o| o.card.name == format!("{name} Token"))
            .unwrap()
            .id
    };
    let s =
        resolve_top(&use_ability(&s, P0, &RETROFITTER_FOUNDRY, "Servo artifact", vec![]).unwrap());
    let s = untap(&s);
    let i = ability_index(&s, foundry, "Sacrifice a Servo");
    let servo = token(&s, "Servo");
    let s = resolve_top(&activate(&s, P0, foundry, i, vec![], sacrificing(servo)).unwrap());
    let s = untap(&s);
    let thopter = token(&s, "Thopter");
    assert!(s.has_keyword(thopter, Keyword::Flying));
    assert!(activate(&s, P0, foundry, i, vec![], sacrificing(thopter)).is_err());
    let i = ability_index(&s, foundry, "Sacrifice a Thopter");
    let s = resolve_top(&activate(&s, P0, foundry, i, vec![], sacrificing(thopter)).unwrap());
    assert_eq!(pt(&s, token(&s, "Construct")), (4, 4));
    assert_eq!(count_named(&s, P0, "Thopter"), 0);
}

/// Geode Golem: combat damage to a player lets you cast your commander from
/// the command zone for free, even a creature in the middle of combat.
#[test]
fn geode_golem_casts_the_commander_for_free() {
    let commander = |name: &str| {
        CardDefinition::creature(
            OracleId::new(name.to_string()),
            name,
            "{6}{G}",
            &["Bear"],
            7,
            7,
        )
    };
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, with_commanders(&GEODE_GOLEM))
        .card_in_command_zone(P0, commander("test-commander-bear"))
        .card_in_command_zone(P1, commander("test-other-bear"))
        .build();
    let s = attack(&s, P0, &[bf(&s, P0, &GEODE_GOLEM)], P1);
    let s = resolve_top(&advance_until(&s, |s| s.stack.len() == 1));
    assert_eq!(s.player(P1).life, 15);
    let (yours, theirs) = (s.command[0], s.command[1]);
    assert!(cast_from(&s, P0, theirs, vec![], free()).is_err());
    let after = resolve_top(&cast_from(&s, P0, yours, vec![], free()).unwrap());
    assert!(
        after
            .find_on_battlefield_named(P0, "test-commander-bear")
            .is_some()
    );
    // Declined, it can't be cast later.
    let declined = option(&s, P0, 0);
    assert!(cast_from(&declined, P0, yours, vec![], free()).is_err());
}
