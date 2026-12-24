//! Behaviour tests for the red Prophecy (PCY) cards, against their oracle text and
//! rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Pays with `n` untapped lands of this name `p` controls.
fn pcy_lands(s: &GameState, p: PlayerId, land: &OracleId, n: usize) -> Payment {
    let lands: Vec<ObjectId> = s
        .find_all_on_battlefield(p, land)
        .into_iter()
        .filter(|id| !s.object(*id).unwrap().tapped)
        .take(n)
        .collect();
    assert_eq!(lands.len(), n);
    Payment::tap(&lands)
}

/// Fickle Efreet: after attacking or blocking, a coin at end of combat; on a
/// lost flip the opponent of its controller gets it for good.
#[test]
fn fickle_efreet_may_change_sides_at_end_of_combat() {
    for blocks in [false, true] {
        let mut seen = std::collections::BTreeSet::new();
        for seed in 0..20 {
            let (active, defending) = if blocks { (P1, P0) } else { (P0, P1) };
            let s = Scenario::new()
                .seed(seed)
                .active_player(active)
                .battlefield(P0, &[FICKLE_EFREET])
                .battlefield(P1, &[LLANOWAR_ELVES])
                .unknown_library(P0, 5)
                .unknown_library(P1, 5)
                .build();
            let efreet = s.find_on_battlefield(P0, &FICKLE_EFREET).unwrap();
            let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
            let attacker = if blocks { elves } else { efreet };
            let s = attack(&to_declare_attackers(&s), active, &[attacker], defending);
            let s = to_declare_blockers(&s);
            let s = if blocks {
                block(&s, P0, efreet, elves)
            } else {
                s
            };
            let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
            assert_eq!(s.object(efreet).unwrap().controller, P0);
            let s = advance_until(&s, |s| s.turn.active_player != active);
            seen.insert(s.object(efreet).unwrap().controller);
        }
        assert_eq!(seen.into_iter().collect::<Vec<_>>(), vec![P0, P1]);
    }
}

/// Latulla's Orders: cast at instant speed; combat damage to the defending
/// player destroys one of their artifacts, if its controller wants; combat
/// damage Mirror Strike turns on the attacker's controller doesn't.
#[test]
fn latullas_orders_destroys_the_defending_players_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, ORNITHOPTER, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[ORNITHOPTER, PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[LATULLAS_ORDERS])
        .hand(P1, &[MIRROR_STRIKE])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mine = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let theirs = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let pay = pcy_lands(&s, P0, &MOUNTAIN, 2);
    let target = vec![Target::Object(bears)];
    let s = resolve_top(&cast(&s, P0, &LATULLAS_ORDERS, target.clone(), pay));
    let hit = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
            || s.turn.step == Step::PostcombatMain
    });
    assert_eq!(hit.player(P1).life, 18);
    let not_mine = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(mine)],
    };
    assert!(apply(&hit, not_mine, &ApplyFlags::NONE).is_err());
    let hit = resolve_top(&choose_targets(&hit, P0, vec![Target::Object(theirs)]));
    assert!(option(&hit, P0, 0).object(theirs).is_some());
    let hit = option(&hit, P0, 1);
    assert!(hit.find_on_battlefield(P1, &ORNITHOPTER).is_none());

    let s = act(
        &advance_until(&s, |s| {
            s.turn.step == Step::DeclareBlockers && s.priority == Some(P0)
        }),
        GameAction::pass(P0),
    );
    let pay = pcy_lands(&s, P1, &PLAINS, 4);
    let s = resolve_top(&cast(&s, P1, &MIRROR_STRIKE, target, pay));
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!((s.player(P0).life, s.player(P1).life), (18, 20));
}

/// Ten mana of each colour in `player`'s pool.
fn rich(scenario: Scenario, player: PlayerId) -> Scenario {
    [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
    ]
    .into_iter()
    .fold(scenario, |sc, m| sc.mana(player, m, 10))
}

/// P0 casts `card` from the pool and it resolves.
fn play(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_top(&cast(s, P0, card, targets, Payment::from_pool()))
}

/// Keldon Firebombers: each player keeps three lands of their choice.
#[test]
fn keldon_firebombers_leaves_three_lands_each() {
    let s = rich(Scenario::new(), P0)
        .battlefield(P0, &[FOREST, FOREST, FOREST, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[ISLAND, ISLAND, GRIZZLY_BEARS])
        .hand(P0, &[KELDON_FIREBOMBERS])
        .build();
    let s = resolve_top(&play(&s, &KELDON_FIREBOMBERS, vec![]));
    let mountains: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.oracle_id.as_ref() == Some(&MOUNTAIN))
        .map(|o| o.id)
        .collect();
    let s = choose(&s, P0, mountains);
    assert!(s.pending.is_none(), "P1 has only two");
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_none());
    assert!(s.player(P1).graveyard.is_empty());
}

/// Search for Survivors: a creature card chosen at random returns under your
/// control; any other card is exiled. An empty graveyard gives nothing.
#[test]
fn search_for_survivors_finds_a_creature_or_exiles() {
    let search = |cards: &[OracleId], seed| {
        let s = rich(Scenario::new(), P0)
            .seed(seed)
            .graveyard(P0, cards)
            .hand(P0, &[SEARCH_FOR_SURVIVORS])
            .build();
        play(&s, &SEARCH_FOR_SURVIVORS, vec![])
    };
    let s = search(&[GRIZZLY_BEARS], 1);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let s = search(&[FOREST], 1);
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
    let s = search(&[], 1);
    assert!(s.exile.is_empty() && s.battlefield.is_empty());
    let (mut found, mut lost) = (0, 0);
    for seed in 0..20 {
        let s = search(&[GRIZZLY_BEARS, FOREST], seed);
        assert_eq!(s.player(P0).graveyard.len(), 2, "one card and the spell");
        found += s.battlefield.len();
        lost += s.exile.len();
    }
    assert_eq!(found + lost, 20);
    assert!(found > 0 && lost > 0);
}

/// Rhystic Lightning: 4 damage, or 2 if the player, or the permanent's
/// controller, pays {2}.
#[test]
fn rhystic_lightning_asks_only_the_player_hit() {
    let board = |target: &dyn Fn(&GameState) -> Target| {
        let s = Scenario::new()
            .hand(P0, &[RHYSTIC_LIGHTNING])
            .battlefield(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Red, 3)
            .mana(P1, ManaType::White, 2)
            .build();
        let to = target(&s);
        resolve_top(&cast(
            &s,
            P0,
            &RHYSTIC_LIGHTNING,
            vec![to],
            Payment::from_pool(),
        ))
    };
    let s = board(&|_| Target::Player(P1));
    assert_eq!(pay(&s, P1, None).player(P1).life, 16);
    let paid = pay(&s, P1, Some(Payment::from_pool()));
    assert_eq!(paid.player(P1).life, 18);
    assert_eq!(paid.pending, None);
    let s = board(&|s| Target::Object(s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap()));
    assert!(
        pay(&s, P1, None)
            .find_on_battlefield(P1, &SERRA_ANGEL)
            .is_none()
    );
    let paid = pay(&s, P1, Some(Payment::from_pool()));
    let angel = paid.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert_eq!(paid.object(angel).unwrap().damage, 2);
    // Your own permanent: you're the one asked.
    let s = Scenario::new()
        .hand(P0, &[RHYSTIC_LIGHTNING])
        .battlefield(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 3)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RHYSTIC_LIGHTNING,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(
        pay(&s, P0, None)
            .find_on_battlefield(P0, &SERRA_ANGEL)
            .is_none()
    );
}

/// Brutal Suppression: activating a nontoken Rebel's ability, whoever's,
/// also takes sacrificing a land; other creatures' abilities don't.
#[test]
fn brutal_suppression_taxes_rebels_a_land() {
    let s = Scenario::new()
        .battlefield(P1, &[BRUTAL_SUPPRESSION])
        .battlefield(P0, &[DEFIANT_FALCON, LLANOWAR_ELVES, PLAINS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::White, 4)
        .build();
    let falcon = s.find_on_battlefield(P0, &DEFIANT_FALCON).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let ability = ability_index(&s, falcon, "Search your library");
    let recruit = |payment| activate(&s, P0, falcon, ability, vec![], payment);
    assert!(recruit(Payment::from_pool()).is_err());
    let next = recruit(Payment {
        additional: vec![AdditionalCost::Sacrifice(plains)],
        ..Payment::from_pool()
    })
    .unwrap();
    assert!(next.find_on_battlefield(P0, &PLAINS).is_none());
    assert_eq!(next.stack.len(), 1);
    assert!(activate(&s, P0, elves, 0, vec![], Payment::default()).is_ok());
}

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn ping(
    s: &GameState,
    p: PlayerId,
    source: ObjectId,
    target: ObjectId,
) -> Result<GameState, InvalidAction> {
    let i = ability_index(s, source, "deals 1 damage");
    activate(
        s,
        p,
        source,
        i,
        vec![Target::Object(target)],
        Payment::from_pool(),
    )
}

#[test]
fn task_mage_assembly_is_usable_by_either_player_only_as_a_sorcery() {
    let s = Scenario::new()
        .battlefield(P0, &[TASK_MAGE_ASSEMBLY])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P1, ManaType::Colorless, 2)
        .build();
    let assembly = on(&s, P0, &TASK_MAGE_ASSEMBLY);
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    // The opponent can't at instant speed, on your turn.
    let passed = act(&s, GameAction::pass(P0));
    assert!(ping(&passed, P1, assembly, bears).is_err());
    let after = resolve_stack(&ping(&s, P0, assembly, bears).unwrap());
    assert_eq!(after.object(bears).unwrap().damage, 1);

    let theirs = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[TASK_MAGE_ASSEMBLY])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Colorless, 2)
        .build();
    let assembly = on(&theirs, P0, &TASK_MAGE_ASSEMBLY);
    let bears = on(&theirs, P1, &GRIZZLY_BEARS);
    let after = resolve_stack(&ping(&theirs, P1, assembly, bears).unwrap());
    assert_eq!(after.object(bears).unwrap().damage, 1);
}

#[test]
fn task_mage_assembly_is_sacrificed_with_no_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[TASK_MAGE_ASSEMBLY])
        .build();
    let s = resolve_stack(&act(&s, GameAction::pass(P0)));
    assert!(s.find_on_battlefield(P0, &TASK_MAGE_ASSEMBLY).is_none());
}

#[test]
fn veteran_brawlers_cannot_attack_into_an_untapped_land() {
    for tapped in [false, true] {
        let mut scenario = Scenario::new().battlefield(P0, &[VETERAN_BRAWLERS]);
        scenario = if tapped {
            scenario.battlefield_tapped(P1, &[FOREST])
        } else {
            scenario.battlefield(P1, &[FOREST])
        };
        // Its controller's lands don't matter for attacking.
        let s = scenario.battlefield(P0, &[MOUNTAIN]).build();
        let brawlers = on(&s, P0, &VETERAN_BRAWLERS);
        let s = to_declare_attackers(&s);
        assert_eq!(try_declare_attack(&s, P0, &[brawlers], P1).is_ok(), tapped);
    }
}

#[test]
fn veteran_brawlers_cannot_block_with_an_untapped_land() {
    for tapped in [false, true] {
        let mut scenario = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[VETERAN_BRAWLERS]);
        scenario = if tapped {
            scenario.battlefield_tapped(P1, &[MOUNTAIN])
        } else {
            scenario.battlefield(P1, &[MOUNTAIN])
        };
        let s = scenario.build();
        let bears = on(&s, P0, &GRIZZLY_BEARS);
        let brawlers = on(&s, P1, &VETERAN_BRAWLERS);
        let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
        // With the block impossible, the engine may not ask at all.
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
                || s.turn.step == Step::CombatDamage
                || s.turn.step == Step::PostcombatMain
        });
        let blocked = matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
            && try_declare_blocks(&s, P1, &[(brawlers, bears)]).is_ok();
        assert_eq!(blocked, tapped);
    }
}

#[test]
fn zerapa_minotaur_loses_first_strike_for_any_player() {
    let s = Scenario::new()
        .battlefield(P0, &[ZERAPA_MINOTAUR])
        .mana(P1, ManaType::Colorless, 2)
        .build();
    let minotaur = on(&s, P0, &ZERAPA_MINOTAUR);
    assert!(s.has_keyword(minotaur, Keyword::FirstStrike));
    let s = act(&s, GameAction::pass(P0));
    let i = ability_index(&s, minotaur, "loses first strike");
    let s = resolve_stack(&activate(&s, P1, minotaur, i, vec![], Payment::from_pool()).unwrap());
    assert!(!s.has_keyword(minotaur, Keyword::FirstStrike));
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

fn all_of(s: &GameState, p: PlayerId, card: &OracleId) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|&id| {
            let o = s.object(id).unwrap();
            o.controller == p && o.card.oracle_id.as_ref() == Some(card)
        })
        .collect()
}

fn pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

fn run(
    s: &GameState,
    p: PlayerId,
    source: ObjectId,
    fragment: &str,
    targets: Vec<Target>,
    payment: Payment,
) -> Result<GameState, InvalidAction> {
    let i = ability_index(s, source, fragment);
    activate(s, p, source, i, targets, payment).map(|s| resolve_stack(&s))
}

fn pool_paying(additional: Vec<AdditionalCost>) -> Payment {
    Payment {
        additional,
        ..Payment::from_pool()
    }
}

fn printed(additional: Vec<AdditionalCost>) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        additional,
        ..Payment::default()
    }
}

#[test]
fn avatar_of_fury_is_cheap_against_seven_lands_and_pumps() {
    let scenario = |lands: usize| {
        Scenario::new()
            .battlefield(P1, &vec![FOREST; lands])
            .hand(P0, &[AVATAR_OF_FURY])
            .mana(P0, ManaType::Red, 3)
            .build()
    };
    let s = scenario(6);
    assert!(try_cast(&s, P0, &AVATAR_OF_FURY, vec![], Payment::from_pool()).is_err());
    let s = scenario(7);
    let s = resolve_top(&cast(&s, P0, &AVATAR_OF_FURY, vec![], Payment::from_pool()));
    let avatar = bf(&s, P0, &AVATAR_OF_FURY);
    assert!(s.has_keyword(avatar, Keyword::Flying));
    let s = run(&s, P0, avatar, "gets +1/+0", vec![], Payment::from_pool()).unwrap();
    assert_eq!(pt(&s, avatar), (7, 6));
}

#[test]
fn barbed_field_gives_the_land_a_ping() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[BARBED_FIELD])
        .mana(P0, ManaType::Red, 4)
        .build();
    let land = bf(&s, P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BARBED_FIELD,
        vec![obj(land)],
        Payment::from_pool(),
    ));
    let s = run(
        &s,
        P0,
        land,
        "1 damage to any target",
        vec![Target::Player(P1)],
        Payment::default(),
    )
    .unwrap();
    assert_eq!(s.player(P1).life, 19);
    assert!(s.object(land).unwrap().tapped);
}

#[test]
fn branded_brawlers_cannot_attack_into_an_untapped_land() {
    for tapped in [false, true] {
        let scenario = Scenario::new()
            .battlefield(P0, &[BRANDED_BRAWLERS])
            .step(Step::DeclareAttackers);
        let s = if tapped {
            scenario.battlefield_tapped(P1, &[FOREST])
        } else {
            scenario.battlefield(P1, &[FOREST])
        }
        .build();
        let brawlers = bf(&s, P0, &BRANDED_BRAWLERS);
        let result = try_declare_attack(&s, P0, &[brawlers], P1);
        assert_eq!(result.is_ok(), tapped);
    }
}

#[test]
fn branded_brawlers_cannot_block_with_an_untapped_land_of_your_own() {
    for tapped in [false, true] {
        let scenario = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[BRANDED_BRAWLERS])
            .step(Step::DeclareAttackers);
        let s = if tapped {
            scenario.battlefield_tapped(P1, &[FOREST])
        } else {
            scenario.battlefield(P1, &[FOREST])
        }
        .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let brawlers = bf(&s, P1, &BRANDED_BRAWLERS);
        let s = attack(&s, P0, &[bears], P1);
        let s = to_declare_blockers(&s);
        let result = try_declare_blocks(&s, P1, &[(brawlers, bears)]);
        assert_eq!(result.is_ok(), tapped);
    }
}

#[test]
fn citadel_of_pain_damages_each_player_for_their_untapped_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[CITADEL_OF_PAIN, MOUNTAIN])
        .battlefield(P1, &[FOREST, FOREST, FOREST])
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 20));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::End && !s.stack.is_empty()
    });
    // Lands tapped in response aren't counted: it counts on resolution.
    let forest = bf(&s, P1, &FOREST);
    let s = act(&s, GameAction::activate(P1, forest, 0).build());
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 18));
}

#[test]
fn devastate_destroys_a_land_and_damages_everyone() {
    let s = Scenario::new()
        .battlefield(P0, &[LLANOWAR_ELVES])
        .battlefield(P1, &[FOREST, HILL_GIANT])
        .hand(P0, &[DEVASTATE])
        .mana(P0, ManaType::Red, 5)
        .build();
    let forest = bf(&s, P1, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEVASTATE,
        vec![obj(forest)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &FOREST).is_none());
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_none());
    assert_eq!(s.object(bf(&s, P1, &HILL_GIANT)).unwrap().damage, 1);
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 19));
}

#[test]
fn fault_riders_eat_a_land_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[FAULT_RIDERS, MOUNTAIN, MOUNTAIN])
        .build();
    let riders = bf(&s, P0, &FAULT_RIDERS);
    let lands = all_of(&s, P0, &MOUNTAIN);
    let pay = |i: usize| pool_paying(vec![AdditionalCost::Sacrifice(lands[i])]);
    let s = run(&s, P0, riders, "Sacrifice a land", vec![], pay(0)).unwrap();
    assert_eq!(pt(&s, riders), (4, 2));
    assert!(s.has_keyword(riders, Keyword::FirstStrike));
    assert!(run(&s, P0, riders, "Sacrifice a land", vec![], pay(1)).is_err());
}

#[test]
fn flameshot_divides_three_damage_and_may_discard_a_mountain() {
    let s = Scenario::new()
        .battlefield(P1, &[LLANOWAR_ELVES, GRIZZLY_BEARS])
        .hand(P0, &[FLAMESHOT, MOUNTAIN])
        .build();
    let mountain = s.find_in_hand(P0, &MOUNTAIN).unwrap();
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let cost = printed(vec![AdditionalCost::Discard(mountain)]);
    assert!(try_cast(&s, P0, &FLAMESHOT, vec![], cost.clone()).is_err());
    let targets = vec![obj(elves), obj(bears), obj(bears)];
    let s = resolve_top(&cast(&s, P0, &FLAMESHOT, targets, cost));
    assert!(s.find_on_battlefield(P1, &LLANOWAR_ELVES).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_none());
}

#[test]
fn inflame_hits_only_creatures_already_damaged() {
    let s = Scenario::new()
        .battlefield(P0, &[LLANOWAR_ELVES])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .hand(P0, &[INFLAME])
        .mana(P0, ManaType::Red, 1)
        .step(Step::DeclareAttackers)
        .build();
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P0, &[elves], P1);
    let s = to_declare_blockers(&s);
    let s = block(&s, P1, giant, elves);
    let mut s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority == Some(P0)
    });
    assert_eq!(s.object(giant).unwrap().damage, 1);
    s.players[0].mana_pool.add(ManaType::Red, 1);
    let s = resolve_top(&cast(&s, P0, &INFLAME, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert_eq!(s.object(bears).unwrap().damage, 0);
}

#[test]
fn keldon_arsonist_sacrifices_two_lands_to_destroy_one() {
    let s = Scenario::new()
        .battlefield(P0, &[KELDON_ARSONIST, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[FOREST])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let arsonist = bf(&s, P0, &KELDON_ARSONIST);
    let lands = all_of(&s, P0, &MOUNTAIN);
    let forest = bf(&s, P1, &FOREST);
    let one = pool_paying(vec![AdditionalCost::Sacrifice(lands[0])]);
    assert!(run(&s, P0, arsonist, "two lands", vec![obj(forest)], one).is_err());
    let both = pool_paying(vec![
        AdditionalCost::Sacrifice(lands[0]),
        AdditionalCost::Sacrifice(lands[1]),
    ]);
    let s = run(&s, P0, arsonist, "two lands", vec![obj(forest)], both).unwrap();
    assert!(s.find_on_battlefield(P1, &FOREST).is_none());
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_none());
}

#[test]
fn keldon_berserker_grows_when_attacking_tapped_out() {
    for tapped in [true, false] {
        let scenario = Scenario::new()
            .battlefield(P0, &[KELDON_BERSERKER])
            .step(Step::DeclareAttackers);
        let s = if tapped {
            scenario.battlefield_tapped(P0, &[MOUNTAIN])
        } else {
            scenario.battlefield(P0, &[MOUNTAIN])
        }
        .build();
        let berserker = bf(&s, P0, &KELDON_BERSERKER);
        let s = attack(&s, P0, &[berserker], P1);
        assert_eq!(s.stack.len(), tapped as usize);
        let s = resolve_stack(&s);
        assert_eq!(s.power(berserker), Some(if tapped { 5 } else { 2 }));
    }
}

#[test]
fn latulla_discards_two_cards_for_x_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[LATULLA_KELDON_OVERSEER])
        .hand(P0, &[MOUNTAIN, FOREST])
        .mana(P0, ManaType::Red, 4)
        .build();
    let latulla = bf(&s, P0, &LATULLA_KELDON_OVERSEER);
    let cards = [
        s.find_in_hand(P0, &MOUNTAIN).unwrap(),
        s.find_in_hand(P0, &FOREST).unwrap(),
    ];
    let i = ability_index(&s, latulla, "Discard two cards");
    let target = vec![Target::Player(P1)];
    let one = pool_paying(vec![AdditionalCost::Discard(cards[0])]);
    assert!(activate_x(&s, P0, latulla, i, target.clone(), one, 3).is_err());
    let two = pool_paying(vec![
        AdditionalCost::Discard(cards[0]),
        AdditionalCost::Discard(cards[1]),
    ]);
    let s = activate_x(&s, P0, latulla, i, target, two, 3).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).hand.len(), 0);
}

#[test]
fn scoria_cat_and_spur_grappler_grow_when_tapped_out() {
    for (card, base, grown) in [
        (SCORIA_CAT, (3, 3), (6, 6)),
        (SPUR_GRAPPLER, (2, 1), (4, 2)),
    ] {
        for tapped in [true, false] {
            let scenario = Scenario::new()
                .battlefield(P0, std::slice::from_ref(&card))
                .battlefield(P1, &[FOREST]);
            let s = if tapped {
                scenario.battlefield_tapped(P0, &[MOUNTAIN])
            } else {
                scenario.battlefield(P0, &[MOUNTAIN])
            }
            .build();
            let id = bf(&s, P0, &card);
            assert_eq!(pt(&s, id), if tapped { grown } else { base });
        }
    }
}

/// Brutal Suppression taxes a Rebel's mana ability too (605.1a: it's an
/// activated ability), and two of them take two lands.
#[test]
fn brutal_suppression_taxes_mana_abilities_and_adds_up() {
    let board = |n: usize| {
        let s = Scenario::new()
            .battlefield(P1, &vec![BRUTAL_SUPPRESSION; n])
            .battlefield(P0, &[DEFIANT_FALCON, CRYPTOLITH_RITE, PLAINS, PLAINS])
            .hand(P0, &[LLANOWAR_ELVES])
            .unknown_library(P0, 3)
            .mana(P0, ManaType::White, 4)
            .build();
        let falcon = bf(&s, P0, &DEFIANT_FALCON);
        (s, falcon)
    };
    let (s, falcon) = board(1);
    assert!(try_cast(&s, P0, &LLANOWAR_ELVES, vec![], Payment::tap(&[falcon])).is_err());
    let (s, falcon) = board(2);
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let i = ability_index(&s, falcon, "Search your library");
    let recruit = |lands: &[ObjectId]| {
        let payment = Payment {
            additional: lands
                .iter()
                .map(|l| AdditionalCost::Sacrifice(*l))
                .collect(),
            ..Payment::from_pool()
        };
        activate(&s, P0, falcon, i, vec![], payment)
    };
    assert!(recruit(&plains[..1]).is_err());
    assert!(recruit(&plains).is_ok());
}

/// Latulla's Orders on the opponent's creature attacking you: you're the
/// defending player, so it's an artifact of yours.
#[test]
fn latullas_orders_on_an_opponents_attacker_hits_your_artifact() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[GRIZZLY_BEARS, ORNITHOPTER])
        .battlefield(P0, &[ORNITHOPTER, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[LATULLAS_ORDERS])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&to_declare_attackers(&s), P1, &[bears], P0);
    let s = act(&s, GameAction::pass(P1));
    let pay = pcy_lands(&s, P0, &MOUNTAIN, 2);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LATULLAS_ORDERS,
        vec![Target::Object(bears)],
        pay,
    ));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
            || s.turn.step == Step::PostcombatMain
    });
    let mine = Target::Object(bf(&s, P0, &ORNITHOPTER));
    let s = option(&resolve_top(&choose_targets(&s, P0, vec![mine])), P0, 1);
    assert!(s.find_on_battlefield(P0, &ORNITHOPTER).is_none());
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_some());
}
