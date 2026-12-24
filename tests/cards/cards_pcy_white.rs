//! Behaviour tests for the white Prophecy (PCY) cards, against their oracle text and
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

/// `p` activates `source`'s ability whose text contains `fragment`.
fn pcy_use(
    s: &GameState,
    p: PlayerId,
    source: ObjectId,
    fragment: &str,
    targets: Vec<Target>,
    payment: Payment,
) -> Result<GameState, InvalidAction> {
    activate(
        s,
        p,
        source,
        ability_index(s, source, fragment),
        targets,
        payment,
    )
}

/// The player with priority passes.
fn pcy_pass(s: &GameState) -> GameState {
    act(s, GameAction::pass(s.priority.unwrap()))
}

/// Mirror Strike: the target's combat damage to its caster is dealt to its
/// controller instead, another attacker's isn't; a blocked creature is no
/// target.
#[test]
fn mirror_strike_turns_an_unblocked_creature_on_its_controller() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ORNITHOPTER, PLAINS, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, SERRA_ANGEL])
        .hand(P0, &[MIRROR_STRIKE])
        .build();
    let thopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let [giant, bears, angel] =
        [HILL_GIANT, GRIZZLY_BEARS, SERRA_ANGEL].map(|c| s.find_on_battlefield(P1, &c).unwrap());
    let s = attack(&to_declare_attackers(&s), P1, &[giant, bears, angel], P0);
    let s = pcy_pass(&block(&to_declare_blockers(&s), P0, thopter, angel));
    let strike = |id| {
        let pay = pcy_lands(&s, P0, &PLAINS, 4);
        try_cast(&s, P0, &MIRROR_STRIKE, vec![Target::Object(id)], pay)
    };
    assert!(strike(angel).is_err());
    let s = resolve_top(&strike(giant).unwrap());
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!((s.player(P0).life, s.player(P1).life), (18, 17));
}

/// Shield Dancer: the attacker's next combat damage to it is dealt to the
/// attacker itself.
#[test]
fn shield_dancer_returns_the_attackers_damage() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SHIELD_DANCER, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let dancer = s.find_on_battlefield(P0, &SHIELD_DANCER).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack(&to_declare_attackers(&s), P1, &[giant], P0);
    let s = pcy_pass(&block(&to_declare_blockers(&s), P0, dancer, giant));
    let pay = pcy_lands(&s, P0, &PLAINS, 3);
    let s = pcy_use(
        &s,
        P0,
        dancer,
        "next time",
        vec![Target::Object(giant)],
        pay,
    )
    .unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.object(dancer).unwrap().damage, 0);
    assert!(
        s.find_on_battlefield(P1, &HILL_GIANT).is_none(),
        "3 + 1 damage"
    );
}

/// Entangler: the enchanted creature can block several attackers.
#[test]
fn entangler_lets_a_creature_block_them_all() {
    let build = |enchanted: bool| {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[ORNITHOPTER])
            .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, SERRA_ANGEL]);
        if enchanted {
            s.attached(P0, &ENTANGLER, P0, &ORNITHOPTER).build()
        } else {
            s.build()
        }
    };
    for enchanted in [true, false] {
        let s = build(enchanted);
        let thopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
        let attackers = [HILL_GIANT, GRIZZLY_BEARS, SERRA_ANGEL]
            .map(|c| s.find_on_battlefield(P1, &c).unwrap());
        let s = attack(&to_declare_attackers(&s), P1, &attackers, P0);
        let blocks = attackers.map(|a| (thopter, a));
        let blocked = try_declare_blocks(&to_declare_blockers(&s), P0, &blocks);
        assert_eq!(blocked.is_ok(), enchanted);
    }
}

/// Flowering Field: ruling: the enchanted land's controller has the ability.
#[test]
fn flowering_field_gives_the_lands_controller_the_ability() {
    let s = Scenario::new()
        .battlefield(P1, &[FOREST])
        .attached(P0, &FLOWERING_FIELD, P1, &FOREST)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let me = vec![Target::Player(P1)];
    let garden =
        |s: &GameState, p| pcy_use(s, p, forest, "Prevent", me.clone(), Payment::default());
    assert!(garden(&s, P0).is_err());
    let s = cast(&s, P0, &LIGHTNING_BOLT, me.clone(), Payment::from_pool());
    let s = garden(&pcy_pass(&s), P1).unwrap();
    assert!(s.object(forest).unwrap().tapped);
    assert_eq!(resolve_stack(&s).player(P1).life, 18);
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

/// Glittering Lion and Glittering Lynx: damage to them is prevented until
/// any player pays for them to lose that ability, for the turn; it isn't
/// lost for good (113.10b, 611.2a).
#[test]
fn glittering_cats_lose_their_shield_for_the_turn() {
    for (cat, cost, toughness) in [(GLITTERING_LION, 3, 2), (GLITTERING_LYNX, 2, 1)] {
        let s = rich(Scenario::new(), P0)
            .mana(P1, ManaType::Blue, cost)
            .battlefield(P0, std::slice::from_ref(&cat))
            .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let id = s.find_on_battlefield(P0, &cat).unwrap();
        assert_eq!(s.toughness(id), Some(toughness));
        let s = play(&s, &LIGHTNING_BOLT, vec![Target::Object(id)]);
        assert!(s.find_on_battlefield(P0, &cat).is_some(), "prevented");
        // The opponent activates it.
        let s = act(&s, GameAction::pass(P0));
        let i = ability_index(&s, id, "loses");
        let s = activate(&s, P1, id, i, vec![], Payment::from_pool()).unwrap();
        let s = resolve_top(&s);
        let later = advance_until(&s, |s| s.turn.number == 2);
        assert_eq!(later.abilities_of(id).len(), 2, "it has it back");
        assert_eq!(s.abilities_of(id).len(), 1);
        let s = play(&s, &LIGHTNING_BOLT, vec![Target::Object(id)]);
        assert!(s.find_in_graveyard(P0, &cat).is_some());
    }
}

/// Sheltering Prayers: each player's basic lands have shroud while that
/// player has three or fewer lands.
#[test]
fn sheltering_prayers_covers_players_with_few_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[SHELTERING_PRAYERS, FOREST, FOREST, FOREST])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[MOUNTAIN])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    assert!(s.has_keyword(forest, Keyword::Shroud));
    assert!(!s.has_keyword(island, Keyword::Shroud));
    let s = play_land(&s, P0, &MOUNTAIN);
    assert!(!s.has_keyword(forest, Keyword::Shroud));
    // A nonbasic land counts, and doesn't get shroud.
    let s = Scenario::new()
        .battlefield(P0, &[SHELTERING_PRAYERS, FOREST, FOREST, STRIP_MINE])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let mine = s.find_on_battlefield(P0, &STRIP_MINE).unwrap();
    assert!(s.has_keyword(forest, Keyword::Shroud));
    assert!(!s.has_keyword(mine, Keyword::Shroud));
}

/// Celestial Convergence: enters with seven omen counters.
#[test]
fn celestial_convergence_enters_with_seven_counters() {
    let s = rich(Scenario::new(), P0)
        .hand(P0, &[CELESTIAL_CONVERGENCE])
        .build();
    let s = play(&s, &CELESTIAL_CONVERGENCE, vec![]);
    let id = s.find_on_battlefield(P0, &CELESTIAL_CONVERGENCE).unwrap();
    assert_eq!(
        s.object(id)
            .unwrap()
            .counter(&CounterKind::Named("omen".into())),
        7
    );
}

/// Celestial Convergence: as the last counter goes, the player with the
/// highest life total wins; a tie is a draw; with a counter left, or the
/// enchantment gone with one, nothing.
#[test]
fn celestial_convergence_ends_the_game() {
    let omen = || CounterKind::Named("omen".into());
    let board = |counters: u32, lives: (i32, i32)| {
        rich(Scenario::new(), P1)
            .turn(2)
            .active_player(P1)
            .step(Step::End)
            .life(P0, lives.0)
            .life(P1, lives.1)
            .battlefield(P0, &[CELESTIAL_CONVERGENCE])
            .counters(P0, &CELESTIAL_CONVERGENCE, omen(), counters)
            .hand(P1, &[DISENCHANT])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let upkeep =
        |s: &GameState| advance_until(s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    for (lives, winner) in [((20, 15), Some(P0)), ((3, 15), Some(P1)), ((9, 9), None)] {
        let s = resolve_top(&upkeep(&board(1, lives)));
        assert!(
            matches!(s.status, GameStatus::Finished { winner: w } if w == winner),
            "{lives:?}: {:?}",
            s.status
        );
    }
    let s = resolve_top(&upkeep(&board(2, (20, 15))));
    assert!(!s.is_finished());
    let id = s.find_on_battlefield(P0, &CELESTIAL_CONVERGENCE).unwrap();
    assert_eq!(s.object(id).unwrap().counter(&omen()), 1);
    // Destroyed in response with its counter on it.
    let s = upkeep(&board(1, (20, 15)));
    let mut s = act(&s, GameAction::pass(P0));
    s.player_mut(P1).mana_pool.add(ManaType::White, 2);
    let id = s.find_on_battlefield(P0, &CELESTIAL_CONVERGENCE).unwrap();
    let s = cast(
        &s,
        P1,
        &DISENCHANT,
        vec![Target::Object(id)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert!(!s.is_finished());
}

fn on_board(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn hand(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_in_hand(p, card).unwrap()
}

fn paying(additional: Vec<AdditionalCost>) -> Payment {
    Payment {
        additional,
        ..Payment::from_pool()
    }
}

fn alt(additional: Vec<AdditionalCost>) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        ..paying(additional)
    }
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

#[test]
fn abolish_can_discard_a_plains_to_destroy_an_artifact_or_enchantment() {
    for target in [SOL_RING, HOLY_STRENGTH] {
        let s = Scenario::new()
            .battlefield(P1, &[GRIZZLY_BEARS, target.clone()])
            .hand(P0, &[ABOLISH, PLAINS, ISLAND])
            .build();
        let victim = on_board(&s, P1, &target);
        let island = hand(&s, P0, &ISLAND);
        let plains = hand(&s, P0, &PLAINS);
        let at = vec![Target::Object(victim)];
        // An Island won't do, and the creature isn't a legal target.
        assert!(
            try_cast(
                &s,
                P0,
                &ABOLISH,
                at.clone(),
                alt(vec![AdditionalCost::Discard(island)])
            )
            .is_err()
        );
        let bears = on_board(&s, P1, &GRIZZLY_BEARS);
        let pay_plains = || alt(vec![AdditionalCost::Discard(plains)]);
        assert!(try_cast(&s, P0, &ABOLISH, vec![Target::Object(bears)], pay_plains()).is_err());
        let s = resolve_stack(&cast(&s, P0, &ABOLISH, at, pay_plains()));
        assert!(s.find_on_battlefield(P1, &target).is_none());
        assert!(s.find_in_graveyard(P0, &PLAINS).is_some());
    }
}

#[test]
fn aura_fracture_sacrifices_a_land_to_destroy_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[AURA_FRACTURE, PLAINS, GRIZZLY_BEARS])
        .battlefield(P1, &[HEIGHTENED_AWARENESS])
        .build();
    let fracture = on_board(&s, P0, &AURA_FRACTURE);
    let target = vec![Target::Object(on_board(&s, P1, &HEIGHTENED_AWARENESS))];
    let sacrificing = |id| paying(vec![AdditionalCost::Sacrifice(id)]);
    let bears = on_board(&s, P0, &GRIZZLY_BEARS);
    assert!(
        run(
            &s,
            P0,
            fracture,
            "Sacrifice a land",
            target.clone(),
            sacrificing(bears)
        )
        .is_err()
    );
    let plains = on_board(&s, P0, &PLAINS);
    let s = run(
        &s,
        P0,
        fracture,
        "Sacrifice a land",
        target,
        sacrificing(plains),
    )
    .unwrap();
    assert!(s.find_on_battlefield(P1, &HEIGHTENED_AWARENESS).is_none());
    assert!(s.find_in_graveyard(P0, &PLAINS).is_some());
}

#[test]
fn excise_exiles_the_attacker_unless_its_controller_pays_x() {
    let base = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .hand(P0, &[EXCISE])
        .mana(P0, ManaType::White, 3)
        .mana(P1, ManaType::Colorless, 2)
        .build();
    let giant = on_board(&base, P1, &HILL_GIANT);
    let bears = on_board(&base, P1, &GRIZZLY_BEARS);
    let s = attack(&base, P1, &[giant], P0);
    let s = act(&s, GameAction::pass(P1));
    let card = hand(&s, P0, &EXCISE);
    let cast_at = |target| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(target)])
                .x(2)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    // A creature that isn't attacking can't be targeted.
    assert!(cast_at(bears).is_err());
    let s = resolve_stack(&cast_at(giant).unwrap());
    let paid = resolve_stack(&pay(&s, P1, Some(Payment::from_pool())));
    assert!(paid.find_on_battlefield(P1, &HILL_GIANT).is_some());
    let declined = resolve_stack(&pay(&s, P1, None));
    assert!(declined.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(exiled_owned_by(&declined, P1).len(), 1);
}

#[test]
fn jeweled_spirit_sacrifices_two_lands_for_protection_from_artifacts_or_a_color() {
    let s = Scenario::new()
        .battlefield(P0, &[JEWELED_SPIRIT, PLAINS, ISLAND])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let spirit = on_board(&s, P0, &JEWELED_SPIRIT);
    let plains = on_board(&s, P0, &PLAINS);
    let island = on_board(&s, P0, &ISLAND);
    let sac =
        |ids: &[ObjectId]| paying(ids.iter().map(|i| AdditionalCost::Sacrifice(*i)).collect());
    let go = |p| run(&s, P0, spirit, "Sacrifice two lands", vec![], p);
    assert!(go(sac(&[plains])).is_err());
    assert!(go(sac(&[plains, plains])).is_err());
    let asked = go(sac(&[plains, island])).unwrap();
    let bolt = |s: &GameState| {
        try_cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(spirit)],
            Payment::from_pool(),
        )
    };
    let artifacts = option(&asked, P0, 0);
    assert!(bolt(&artifacts).is_ok());
    // The colour is chosen on resolution; red is index 3 in WUBRG order.
    let red = option(&option(&asked, P0, 1), P0, 3);
    assert!(bolt(&red).is_err());
}

#[test]
fn mageta_destroys_every_other_creature_past_regeneration() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGETA_THE_LION, GRIZZLY_BEARS])
        .battlefield(P1, &[DRUDGE_SKELETONS, HILL_GIANT])
        .hand(P0, &[PLAINS, ISLAND])
        .mana(P0, ManaType::White, 4)
        .mana(P1, ManaType::Black, 1)
        .build();
    let mageta = on_board(&s, P0, &MAGETA_THE_LION);
    let plains = hand(&s, P0, &PLAINS);
    let island = hand(&s, P0, &ISLAND);
    let discards =
        |ids: &[ObjectId]| paying(ids.iter().map(|i| AdditionalCost::Discard(*i)).collect());
    let i = ability_index(&s, mageta, "except for Mageta");
    assert!(activate(&s, P0, mageta, i, vec![], discards(&[plains])).is_err());
    assert!(activate(&s, P0, mageta, i, vec![], discards(&[plains, plains])).is_err());
    let s = activate(&s, P0, mageta, i, vec![], discards(&[plains, island])).unwrap();
    // The Skeletons' shield doesn't save them.
    let s = act(&s, GameAction::pass(P0));
    let skeletons = on_board(&s, P1, &DRUDGE_SKELETONS);
    let j = ability_index(&s, skeletons, "Regenerate");
    let s = activate(&s, P1, skeletons, j, vec![], Payment::from_pool()).unwrap();
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &MAGETA_THE_LION).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &DRUDGE_SKELETONS).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

#[test]
fn magetas_boon_flashes_in_for_plus_one_plus_two() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[MAGETAS_BOON])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = on_board(&s, P0, &GRIZZLY_BEARS);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_stack(&cast(
        &s,
        P0,
        &MAGETAS_BOON,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.toughness(bears), Some(4));
}

#[test]
fn mercenary_informer_cant_be_targeted_by_black_spells_or_sources() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[MERCENARY_INFORMER])
        .battlefield(P0, &[ROYAL_ASSASSIN])
        .hand(P0, &[DOOM_BLADE, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let informer = on_board(&s, P0, &MERCENARY_INFORMER);
    let assassin = on_board(&s, P0, &ROYAL_ASSASSIN);
    let at = || vec![Target::Object(informer)];
    assert!(try_cast(&s, P0, &DOOM_BLADE, at(), Payment::from_pool()).is_err());
    assert!(run(&s, P0, assassin, "Destroy", at(), Payment::from_pool()).is_err());
    assert!(try_cast(&s, P0, &LIGHTNING_BOLT, at(), Payment::from_pool()).is_ok());
}

#[test]
fn mercenary_informer_bottoms_a_nontoken_mercenary() {
    let s = Scenario::new()
        .battlefield(P0, &[MERCENARY_INFORMER])
        .battlefield(P1, &[HIGHWAY_ROBBER, GRIZZLY_BEARS])
        .unknown_library(P1, 2)
        .mana(P0, ManaType::White, 3)
        .build();
    let informer = on_board(&s, P0, &MERCENARY_INFORMER);
    let bears = vec![Target::Object(on_board(&s, P1, &GRIZZLY_BEARS))];
    let robber = vec![Target::Object(on_board(&s, P1, &HIGHWAY_ROBBER))];
    assert!(run(&s, P0, informer, "bottom", bears, Payment::from_pool()).is_err());
    let s = run(&s, P0, informer, "bottom", robber, Payment::from_pool()).unwrap();
    assert!(s.find_on_battlefield(P1, &HIGHWAY_ROBBER).is_none());
    assert_eq!(
        find_in_library(&s, P1, &HIGHWAY_ROBBER),
        s.players[1].library.last().copied()
    );
}

#[test]
fn mine_bearer_destroys_an_attacking_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MINE_BEARER])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let bearer = on_board(&s, P0, &MINE_BEARER);
    let giant = on_board(&s, P1, &HILL_GIANT);
    let bears = on_board(&s, P1, &GRIZZLY_BEARS);
    let s = act(&attack(&s, P1, &[giant], P0), GameAction::pass(P1));
    let go = |t| {
        run(
            &s,
            P0,
            bearer,
            "Sacrifice this",
            vec![Target::Object(t)],
            Payment::from_pool(),
        )
    };
    assert!(go(bears).is_err());
    let s = go(giant).unwrap();
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_in_graveyard(P0, &MINE_BEARER).is_some());
}

#[test]
fn reveille_squad_may_untap_your_creatures_when_attacked_while_untapped() {
    for (squad_tapped, accept) in [(false, 1), (false, 0), (true, 1)] {
        let mut scenario = Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield_tapped(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT]);
        scenario = if squad_tapped {
            scenario.battlefield_tapped(P0, &[REVEILLE_SQUAD])
        } else {
            scenario.battlefield(P0, &[REVEILLE_SQUAD])
        };
        let s = scenario.build();
        let giant = on_board(&s, P1, &HILL_GIANT);
        let mut s = attack(&s, P1, &[giant], P0);
        if !squad_tapped {
            s = resolve_top(&s);
            s = option(&s, P0, accept);
        }
        assert!(s.stack.is_empty());
        let bears = on_board(&s, P0, &GRIZZLY_BEARS);
        assert_eq!(s.objects[&bears].tapped, squad_tapped || accept == 0);
    }
}

#[test]
fn samite_sanctuary_lets_any_player_prevent_one_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[SAMITE_SANCTUARY])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Colorless, 4)
        .build();
    let sanctuary = on_board(&s, P0, &SAMITE_SANCTUARY);
    let bears = vec![Target::Object(on_board(&s, P1, &GRIZZLY_BEARS))];
    let s = cast(&s, P0, &LIGHTNING_BOLT, bears.clone(), Payment::from_pool());
    let mut s = act(&s, GameAction::pass(P0));
    // The opponent uses it twice: 3 damage less 2 doesn't kill a 2/2.
    for _ in 0..2 {
        let i = ability_index(&s, sanctuary, "Prevent");
        s = activate(&s, P1, sanctuary, i, bears.clone(), Payment::from_pool()).unwrap();
        s = act(&resolve_top(&s), GameAction::pass(P0));
    }
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn soul_charmer_gains_life_unless_the_damaged_creatures_controller_pays() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SOUL_CHARMER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let charmer = on_board(&s, P0, &SOUL_CHARMER);
    let bears = on_board(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_blockers(&attack(&s, P0, &[charmer], P1));
    let s = block(&s, P1, bears, charmer);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    // Both creatures died in that damage; the ability still asks their
    // controller.
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let s = resolve_top(&s);
    assert_eq!(pay(&s, P1, None).players[0].life, 22);
}

#[test]
fn soul_charmer_controller_of_the_damaged_creature_can_pay() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SOUL_CHARMER])
        .battlefield(P1, &[HILL_GIANT, PLAINS, PLAINS])
        .build();
    let charmer = on_board(&s, P0, &SOUL_CHARMER);
    let giant = on_board(&s, P1, &HILL_GIANT);
    let lands: Vec<ObjectId> = s
        .objects
        .iter()
        .filter(|(_, o)| o.card.oracle_id.as_ref() == Some(&PLAINS))
        .map(|(id, _)| *id)
        .collect();
    let s = to_declare_blockers(&attack(&s, P0, &[charmer], P1));
    let s = block(&s, P1, giant, charmer);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let paid = pay(&s, P1, Some(Payment::tap(&lands)));
    assert_eq!(paid.players[0].life, 20);
}

#[test]
fn trenching_steed_gets_plus_zero_plus_three_for_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[TRENCHING_STEED, PLAINS])
        .build();
    let steed = on_board(&s, P0, &TRENCHING_STEED);
    let plains = on_board(&s, P0, &PLAINS);
    let s = run(
        &s,
        P0,
        steed,
        "+0/+3",
        vec![],
        paying(vec![AdditionalCost::Sacrifice(plains)]),
    )
    .unwrap();
    assert_eq!(s.power(steed), Some(2));
    assert_eq!(s.toughness(steed), Some(6));
}

#[test]
fn troubled_healer_prevents_two_damage_for_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[TROUBLED_HEALER, PLAINS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let healer = on_board(&s, P0, &TROUBLED_HEALER);
    let plains = on_board(&s, P0, &PLAINS);
    let s = run(
        &s,
        P0,
        healer,
        "Prevent",
        vec![Target::Player(P1)],
        paying(vec![AdditionalCost::Sacrifice(plains)]),
    )
    .unwrap();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.players[1].life, 19);
}

/// Both players' answers to "any player may pay", the active one's first.
fn answers(s: &GameState, p0: Option<Payment>, p1: Option<Payment>) -> GameState {
    pay(&pay(s, P0, p0), P1, p1)
}

fn from_pool() -> Option<Payment> {
    Some(Payment::from_pool())
}

/// Rhystic Circle: if nobody pays {1}, the next damage a chosen source would
/// deal to you this turn is prevented, once.
#[test]
fn rhystic_circle_prevents_one_sources_damage_unless_someone_pays() {
    let s = Scenario::new()
        .battlefield(P0, &[RHYSTIC_CIRCLE])
        .hand(P1, &[SHOCK, SHOCK])
        .mana(P0, ManaType::White, 1)
        .mana(P1, ManaType::Red, 2)
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let circle = s.find_on_battlefield(P0, &RHYSTIC_CIRCLE).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let red = || Payment {
        pool: Some(vec![0]),
        ..Payment::default()
    };
    let s = cast(&s, P1, &SHOCK, vec![Target::Player(P0)], red());
    let shock = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = activate(&s, P0, circle, 0, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let paid = answers(&s, None, from_pool());
    assert_eq!(resolve_stack(&paid).player(P0).life, 18);
    let s = choose(&answers(&s, None, None), P0, vec![shock]);
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).life, 20);
}

/// Rhystic Shield: +0/+1 for your creatures, and +0/+2 more unless a player
/// pays {2}.
#[test]
fn rhystic_shield_toughens_more_unless_someone_pays() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[RHYSTIC_SHIELD])
        .mana(P0, ManaType::White, 2)
        .mana(P1, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &RHYSTIC_SHIELD, vec![], Payment::from_pool()));
    let sizes = |s: &GameState| {
        let of = |p, card| {
            s.toughness(s.find_on_battlefield(p, card).unwrap())
                .unwrap()
        };
        (of(P0, &GRIZZLY_BEARS), of(P1, &HILL_GIANT))
    };
    assert_eq!(sizes(&answers(&s, None, from_pool())), (3, 3));
    assert_eq!(sizes(&answers(&s, None, None)), (5, 3));
}

/// Soul Charmer: once for each creature it deals combat damage to.
#[test]
fn soul_charmer_triggers_for_each_damaged_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SOUL_CHARMER])
        .battlefield(P1, &[ORNITHOPTER, LLANOWAR_ELVES])
        .build();
    let charmer = on_board(&s, P0, &SOUL_CHARMER);
    let blockers = [ORNITHOPTER, LLANOWAR_ELVES].map(|c| on_board(&s, P1, &c));
    let s = to_declare_blockers(&attack(&s, P0, &[charmer], P1));
    let s = try_declare_blocks(&s, P1, &blockers.map(|b| (b, charmer))).unwrap();
    let s = act(&act(&s, GameAction::pass(P0)), GameAction::pass(P1));
    assert!(matches!(
        s.pending,
        Some(Decision::AssignCombatDamage { .. })
    ));
    let s = act(
        &s,
        GameAction::AssignCombatDamage {
            player: P0,
            assignment: blockers
                .iter()
                .map(|b| DamageAssignment {
                    target: Target::Object(*b),
                    amount: 1,
                })
                .collect(),
        },
    );
    assert_eq!(s.stack.len(), 2);
}

/// Excise with X = 0: its controller may still pay {0} (118.5).
#[test]
fn excise_for_zero_can_be_paid() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[EXCISE])
        .mana(P0, ManaType::White, 1)
        .build();
    let giant = on_board(&s, P1, &HILL_GIANT);
    let s = act(&attack(&s, P1, &[giant], P0), GameAction::pass(P1));
    let card = hand(&s, P0, &EXCISE);
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(giant)])
            .x(0)
            .payment(Payment::from_pool())
            .build(),
    );
    let s = resolve_top(&s);
    let paid = pay(&s, P1, Some(Payment::from_pool()));
    assert!(paid.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Shield Dancer: ruling: used twice, a single attack's damage isn't doubled.
#[test]
fn shield_dancer_used_twice_doesnt_double_the_damage() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SHIELD_DANCER])
        .battlefield(P0, &[PLAINS; 6])
        .battlefield(P1, &[JHOVALL_QUEEN])
        .build();
    let dancer = on_board(&s, P0, &SHIELD_DANCER);
    let queen = on_board(&s, P1, &JHOVALL_QUEEN);
    let s = attack(&to_declare_attackers(&s), P1, &[queen], P0);
    let mut s = pcy_pass(&block(&to_declare_blockers(&s), P0, dancer, queen));
    for _ in 0..2 {
        let pay = pcy_lands(&s, P0, &PLAINS, 3);
        let at = vec![Target::Object(queen)];
        s = pcy_use(&s, P0, dancer, "next time", at, pay).unwrap();
    }
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.object(dancer).unwrap().damage, 0);
    assert_eq!(s.object(queen).unwrap().damage, 5, "its own 4 and 1");
}
