//! Ice Age (ICE): red cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Snow lands of the chosen type only; the creature returns to hand.
#[test]
fn barbarian_guides_gives_snow_landwalk_of_a_type() {
    let run = |land: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[BARBARIAN_GUIDES, BEAR_CUB])
            .battlefield(P1, &[BEAR_CUB, land])
            .mana(P0, ManaType::Red, 3)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let guides = s.find_on_battlefield(P0, &BARBARIAN_GUIDES).unwrap();
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let blocker = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        let s = resolve_top(
            &activate(
                &s,
                P0,
                guides,
                0,
                vec![Target::Object(bear)],
                Payment::from_pool(),
            )
            .unwrap(),
        );
        let s = name(&s, P0, "Forest");
        let s = attack(&to_declare_attackers(&s), P0, &[bear], P1);
        let s = to_declare_blockers(&s);
        let blocked = try_declare_blocks(&s, P1, &[(blocker, bear)]).is_ok();
        let s = resolve_stack(&advance_until(&s, |s| s.turn.step == Step::End));
        assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
        blocked
    };
    assert!(run(FOREST));
    assert!(!run(SNOW_COVERED_FOREST));
}

/// Lava Burst: a prevention shield doesn't stop its damage to a creature,
/// but does to a player.
#[test]
fn lava_burst_cant_be_prevented_for_a_creature() {
    let after = |at_player: bool| {
        let s = Scenario::new()
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[LAVA_BURST, HEALING_SALVE])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Red, 3)
            .build();
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let target = if at_player {
            Target::Player(P1)
        } else {
            Target::Object(giant)
        };
        let s = resolve_top(&cast_mode(
            &s,
            P0,
            &HEALING_SALVE,
            vec![target],
            Payment::from_pool(),
            Some(1),
        ));
        let s = resolve_top(&cast_x(
            &s,
            P0,
            &LAVA_BURST,
            vec![target],
            2,
            Payment::from_pool(),
        ));
        (s.object(giant).unwrap().damage, s.player(P1).life)
    };
    assert_eq!(after(false), (2, 20));
    assert_eq!(after(true), (0, 20));
}

/// Lava Burst's ruling: its damage to a player can be dealt to a creature
/// instead (Pariah), and is then damage to a creature, which can't be
/// prevented; its damage to a creature with X 0 is none.
#[test]
fn lava_burst_redirected_to_a_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, &[PARIAH])
        .active_player(P1)
        .mana(P1, ManaType::White, 3)
        .hand(P0, &[LAVA_BURST, HEALING_SALVE])
        .unknown_library(P0, 5)
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, PLAINS])
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let at = |t| vec![t];
    let s = resolve_top(&cast(
        &s,
        P1,
        &PARIAH,
        at(Target::Object(giant)),
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    let lands = |name: &str| -> Vec<ObjectId> {
        s.permanents()
            .filter(|o| o.card.name == name)
            .map(|o| o.id)
            .collect()
    };
    let s1 = resolve_top(&cast_mode(
        &s,
        P0,
        &HEALING_SALVE,
        at(Target::Object(giant)),
        Payment::tap(&lands("Plains")),
        Some(1),
    ));
    let s1 = resolve_top(&cast_x(
        &s1,
        P0,
        &LAVA_BURST,
        at(Target::Player(P1)),
        2,
        Payment::tap(&lands("Mountain")),
    ));
    assert_eq!(s1.player(P1).life, 20);
    assert_eq!(s1.object(giant).unwrap().damage, 2);
}

/// Chaos Moon with an odd or an even number of permanents, its trigger in
/// P1's upkeep resolved: Chaos Moon, P0's Mountain and red creature, P1's
/// Mountain, and `more` Forests.
fn chaos_moon_after_upkeep(more: usize) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[CHAOS_MOON, MOUNTAIN, RAGING_GOBLIN])
        .battlefield(P0, &vec![FOREST; more])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[MOUNTAIN, RAGING_GOBLIN])
        .step(Step::PrecombatMain)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = advance_until(&s, |s| s.turn.number == 2 && !s.stack.is_empty());
    resolve_top(&s)
}

/// Chaos Moon: odd: "red creatures get +1/+1 and whenever a player taps a
/// Mountain for mana, that player adds an additional {R}", a Mountain
/// played later too; until end of turn.
#[test]
fn chaos_moon_with_an_odd_number_of_permanents() {
    let s = chaos_moon_after_upkeep(1);
    let goblin = s.find_on_battlefield(P0, &RAGING_GOBLIN).unwrap();
    assert_eq!((s.power(goblin), s.toughness(goblin)), (Some(2), Some(2)));
    let mine = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let tapped = activate(
        &act(&s, GameAction::pass(P1)),
        P0,
        mine,
        0,
        vec![],
        Payment::default(),
    )
    .unwrap();
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::Red), 2);
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let before = s.battlefield.clone();
    let s = play_land(&s, P1, &MOUNTAIN);
    let new = *s.battlefield.iter().find(|i| !before.contains(i)).unwrap();
    let s = activate(&s, P1, new, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P1).mana_pool.get(ManaType::Red), 2);
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    assert_eq!(s.power(goblin), Some(1));
    let s = activate(&s, P0, mine, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 1, "the turn ended");
}

/// Chaos Moon: even: "red creatures get -1/-1 and if a player taps a
/// Mountain for mana, that Mountain produces colorless mana instead of any
/// other type"; a red creature that enters later is unaffected (611.2c).
#[test]
fn chaos_moon_with_an_even_number_of_permanents() {
    let s = chaos_moon_after_upkeep(0);
    assert!(s.find_in_graveyard(P0, &RAGING_GOBLIN).is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let theirs = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let tapped = activate(&s, P1, theirs, 0, vec![], Payment::default()).unwrap();
    assert_eq!(tapped.player(P1).mana_pool.get(ManaType::Colorless), 1);
    assert_eq!(tapped.player(P1).mana_pool.total(), 1);
    let s = Scenario::new().mana(P1, ManaType::Red, 1).add_to(&s);
    let s = cast(&s, P1, &RAGING_GOBLIN, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let goblin = s.find_on_battlefield(P1, &RAGING_GOBLIN).unwrap();
    assert_eq!(s.power(goblin), Some(1));
}

/// Game of Chaos: each flip's winner gains the stakes, the loser loses
/// them, the winner decides whether to flip again, and the stakes double.
#[test]
fn game_of_chaos_doubles_the_stakes() {
    let mut winners = std::collections::BTreeSet::new();
    for seed in 0..6 {
        let s = Scenario::new()
            .seed(seed)
            .hand(P0, &[GAME_OF_CHAOS])
            .mana(P0, ManaType::Red, 3)
            .build();
        let mut s = resolve_top(&cast(
            &s,
            P0,
            &GAME_OF_CHAOS,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ));
        let mut life = (20, 20);
        for (flip, stakes) in [1, 2, 4].into_iter().enumerate() {
            // Whoever is asked won the flip.
            let Some(Decision::EffectChoice { player, .. }) = s.pending.clone() else {
                panic!("nobody asked: {:?}", s.pending);
            };
            winners.insert(player);
            let gain = if player == P0 { stakes } else { -stakes };
            life = (life.0 + gain, life.1 - gain);
            assert_eq!((s.player(P0).life, s.player(P1).life), life);
            s = option(&s, player, usize::from(flip < 2));
        }
        assert!(s.pending.is_none());
        assert_eq!((s.player(P0).life, s.player(P1).life), life);
    }
    assert_eq!(winners.len(), 2);
}

/// `player`'s permanent of this card.
fn on(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card)
        .unwrap_or_else(|| panic!("{card} isn't {player}'s"))
}

/// Activates the ability with this text, paying from the pool.
fn activated(
    s: &GameState,
    player: PlayerId,
    source: ObjectId,
    text: &str,
    targets: &[ObjectId],
    additional: Vec<AdditionalCost>,
) -> Result<GameState, InvalidAction> {
    let payment = Payment {
        additional,
        ..Payment::from_pool()
    };
    let targets = targets.iter().map(|t| Target::Object(*t)).collect();
    activate(
        s,
        player,
        source,
        ability_index(s, source, text),
        targets,
        payment,
    )
}

/// The next upkeep, with something on the stack or a target to choose.
fn next_upkeep(s: &GameState) -> GameState {
    let turn = s.turn.number;
    advance_until(s, |s| {
        s.turn.number > turn
            && s.turn.step == Step::Upkeep
            && (s.pending.is_some() || !s.stack.is_empty())
    })
}

fn size(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

/// Aggression: destroyed at its controller's end step if it didn't attack;
/// the creature it enchanted as the step began, though the Aura moves.
#[test]
fn aggression_destroys_a_creature_that_stayed_home() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .attached(P0, &AGGRESSION, P1, &HILL_GIANT)
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .build();
    let (giant, bears) = (on(&s, P1, &HILL_GIANT), on(&s, P1, &GRIZZLY_BEARS));
    let aura = on(&s, P0, &AGGRESSION);
    let at_end = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.step == Step::End && !s.stack.is_empty() || s.turn.step == Step::Cleanup
        })
    };
    let attacked = at_end(&attack(&s, P1, &[giant], P0));
    assert!(through_end_step(&attacked).object(giant).is_some());
    let stayed = at_end(&attack(&s, P1, &[bears], P0));
    assert_eq!(stayed.stack.len(), 1);
    assert!(resolve_top(&stayed).object(giant).is_none());
    let mut moved = stayed.clone();
    moved.object_mut(aura).unwrap().attached_to = Some(bears);
    let moved = resolve_top(&moved);
    assert!(moved.object(giant).is_none() && moved.object(bears).is_some());
}

/// Avalanche: exactly X snow lands.
#[test]
fn avalanche_destroys_snow_lands() {
    let s = Scenario::new()
        .battlefield(P1, &[SNOW_COVERED_FOREST, SNOW_COVERED_ISLAND, FOREST])
        .hand(P0, &[AVALANCHE])
        .mana(P0, ManaType::Red, 6)
        .build();
    let card = s.find_in_hand(P0, &AVALANCHE).unwrap();
    let snowy = [&SNOW_COVERED_FOREST, &SNOW_COVERED_ISLAND].map(|c| Target::Object(on(&s, P1, c)));
    let at = |targets: Vec<Target>| {
        let action = GameAction::cast(P0, card).targets(targets).x(2);
        apply(
            &s,
            action.payment(Payment::from_pool()).build(),
            &ApplyFlags::NONE,
        )
    };
    let plain = Target::Object(on(&s, P1, &FOREST));
    assert!(at(vec![snowy[0], plain]).is_err());
    assert!(at(vec![snowy[0]]).is_err());
    let s = resolve_top(&at(snowy.to_vec()).unwrap());
    assert_eq!(s.battlefield.len(), 1);
}

/// Balduvian Hydra: X +1/+0 counters, spent to prevent damage to it and
/// regrown only in your upkeep.
#[test]
fn balduvian_hydra_spends_heads() {
    let s = Scenario::new()
        .hand(P0, &[BALDUVIAN_HYDRA])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Red, 8)
        .build();
    let card = s.find_in_hand(P0, &BALDUVIAN_HYDRA).unwrap();
    let action = GameAction::cast(P0, card).x(3);
    let pool = Payment::from_pool().with_pool((0..5).collect());
    let s = act(&s, action.payment(pool).build());
    let s = resolve_top(&s);
    let hydra = on(&s, P0, &BALDUVIAN_HYDRA);
    assert_eq!(size(&s, hydra), (3, 1));
    assert!(activated(&s, P0, hydra, "Put a +1/+0", &[], vec![]).is_err());
    let i = ability_index(&s, hydra, "Prevent the next 1");
    let mut s = s;
    for _ in 0..2 {
        s = resolve_top(&activate(&s, P0, hydra, i, vec![], Payment::default()).unwrap());
    }
    assert_eq!(size(&s, hydra), (1, 1));
    let s = act(&s, GameAction::pass(P0));
    let at = vec![Target::Object(hydra)];
    let s = resolve_top(&cast(&s, P1, &SHOCK, at, Payment::from_pool()));
    assert!(
        s.object(hydra).is_some(),
        "both points of damage are prevented"
    );
}

/// Bone Shaman: what it damaged this turn can't regenerate, before the
/// ability too.
#[test]
fn bone_shaman_stops_regeneration_of_what_it_damaged() {
    for used in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[BONE_SHAMAN, SWAMP])
            .battlefield(P1, &[DRUDGE_SKELETONS, SWAMP])
            .step(Step::DeclareAttackers)
            .build();
        let (shaman, skeletons) = (on(&s, P0, &BONE_SHAMAN), on(&s, P1, &DRUDGE_SKELETONS));
        let s = to_declare_blockers(&attack(&s, P0, &[shaman], P1));
        let mut s = block(&s, P1, skeletons, shaman);
        if used {
            let i = ability_index(&s, shaman, "gains");
            let swamp = Payment::tap(&[on(&s, P0, &SWAMP)]);
            s = resolve_top(&activate(&s, P0, shaman, i, vec![], swamp).unwrap());
        }
        let s = act(&s, GameAction::pass(P0));
        let i = ability_index(&s, skeletons, "Regenerate");
        let swamp = Payment::tap(&[on(&s, P1, &SWAMP)]);
        let s = resolve_top(&activate(&s, P1, skeletons, i, vec![], swamp).unwrap());
        let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
        assert_eq!(s.object(skeletons).is_none(), used);
    }
}

/// Brand of Ill Omen: the enchanted creature's controller casts no
/// creatures.
#[test]
fn brand_of_ill_omen_stops_creature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .attached(P1, &BRAND_OF_ILL_OMEN, P0, &HILL_GIANT)
        .hand(P0, &[RAGING_GOBLIN, SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    assert!(try_cast(&s, P0, &RAGING_GOBLIN, vec![], Payment::from_pool()).is_err());
    let at = vec![Target::Player(P1)];
    assert!(try_cast(&s, P0, &SHOCK, at, Payment::from_pool()).is_ok());
}

/// Chaos Lord changes sides at an even count, judged on resolution, and
/// attacks at once for its new controller, but not the turn it entered.
#[test]
fn chaos_lord_changes_sides_when_permanents_are_even() {
    for (lands, controller) in [(1, P1), (2, P0)] {
        let s = Scenario::new()
            .battlefield(P0, &[CHAOS_LORD])
            .battlefield(P1, &vec![FOREST; lands])
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .active_player(P1)
            .step(Step::PostcombatMain)
            .build();
        let lord = on(&s, P0, &CHAOS_LORD);
        let s = turn_sides(&next_upkeep(&s), P0);
        assert_eq!(s.object(lord).unwrap().controller, controller);
        if controller == P1 {
            let s = turn_sides(&next_upkeep(&s), P1);
            assert_eq!(s.object(lord).unwrap().controller, P0, "even again");
        }
    }
    let s = Scenario::new()
        .battlefield(P1, &[FOREST])
        .hand(P0, &[CHAOS_LORD])
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = resolve_top(&cast(&s, P0, &CHAOS_LORD, vec![], Payment::from_pool()));
    let lord = on(&s, P0, &CHAOS_LORD);
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[lord], P1).is_err());
}

/// Resolves the Lord's upkeep ability, aimed at its controller's opponent.
fn turn_sides(s: &GameState, controller: PlayerId) -> GameState {
    let opponent = if controller == P0 { P1 } else { P0 };
    match s.pending {
        Some(_) => resolve_top(&choose_targets(
            s,
            controller,
            vec![Target::Player(opponent)],
        )),
        None => resolve_top(s),
    }
}

/// Goblin Mutant: no attack into an untapped creature with power 3, and it
/// can't block one.
#[test]
fn goblin_mutant_fears_power_three() {
    let board = |theirs: OracleId, tapped| {
        let s = Scenario::new()
            .battlefield(P0, &[GOBLIN_MUTANT])
            .step(Step::DeclareAttackers);
        let s = match tapped {
            true => s.battlefield_tapped(P1, &[theirs]),
            false => s.battlefield(P1, &[theirs]),
        }
        .build();
        try_declare_attack(&s, P0, &[on(&s, P0, &GOBLIN_MUTANT)], P1).is_ok()
    };
    assert!(!board(HILL_GIANT, false));
    assert!(board(HILL_GIANT, true) && board(GRIZZLY_BEARS, false));
    let s = Scenario::new()
        .battlefield(P1, &[GOBLIN_MUTANT])
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .step(Step::DeclareAttackers)
        .build();
    let (giant, bears) = (on(&s, P0, &HILL_GIANT), on(&s, P0, &GRIZZLY_BEARS));
    let mutant = on(&s, P1, &GOBLIN_MUTANT);
    let s = to_declare_blockers(&attack(&s, P0, &[giant, bears], P1));
    assert!(try_declare_blocks(&s, P1, &[(mutant, giant)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(mutant, bears)]).is_ok());
}

/// Goblin Sappers: the creature can't be blocked and is destroyed at end of
/// combat, with the Sappers for {R}{R} and without them for {R}{R}{R}{R}.
#[test]
fn goblin_sappers_blow_up_their_escort() {
    for (mana, survives) in [(2, false), (4, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[GOBLIN_SAPPERS, HILL_GIANT])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Red, mana)
            .build();
        let (sappers, giant) = (on(&s, P0, &GOBLIN_SAPPERS), on(&s, P0, &HILL_GIANT));
        let text = match survives {
            false => "Destroy it and this creature",
            true => "Destroy it at end",
        };
        let s = resolve_top(&activated(&s, P0, sappers, text, &[giant], vec![]).unwrap());
        let s = attack(&to_declare_attackers(&s), P0, &[giant], P1);
        let bears = on(&s, P1, &GRIZZLY_BEARS);
        let s = to_declare_blockers(&s);
        assert!(try_declare_blocks(&s, P1, &[(bears, giant)]).is_err());
        let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
        assert_eq!(s.player(P1).life, 17);
        assert!(s.object(giant).is_none());
        assert_eq!(s.object(sappers).is_some(), survives);
    }
}

/// Goblin Ski Patrol: once, with a snow Mountain, then sacrificed.
#[test]
fn goblin_ski_patrol_flies_once() {
    let on_land = |land| {
        Scenario::new()
            .battlefield(P0, &[GOBLIN_SKI_PATROL, land])
            .mana(P0, ManaType::Red, 4)
            .build()
    };
    let ski = |s: &GameState| {
        let patrol = on(s, P0, &GOBLIN_SKI_PATROL);
        let two = Payment::from_pool().with_pool(vec![0, 1]);
        activate(
            s,
            P0,
            patrol,
            ability_index(s, patrol, "+2/+0"),
            vec![],
            two,
        )
    };
    assert!(ski(&on_land(MOUNTAIN)).is_err());
    let s = resolve_top(&ski(&on_land(SNOW_COVERED_MOUNTAIN)).unwrap());
    assert_eq!(size(&s, on(&s, P0, &GOBLIN_SKI_PATROL)), (3, 1));
    assert!(ski(&s).is_err());
    let s = through_end_step(&s);
    assert!(s.find_in_graveyard(P0, &GOBLIN_SKI_PATROL).is_some());
}

/// Grizzled Wolverine: in the declare blockers step, while it's blocked,
/// once a turn.
#[test]
fn grizzled_wolverine_rages_when_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLED_WOLVERINE, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[WALL_OF_STONE])
        .step(Step::DeclareAttackers)
        .build();
    let (wolverine, wall) = (on(&s, P0, &GRIZZLED_WOLVERINE), on(&s, P1, &WALL_OF_STONE));
    let rage = |s: &GameState, n: usize| {
        let mountain = s.find_all_on_battlefield(P0, &MOUNTAIN)[n];
        let i = ability_index(s, wolverine, "+2/+0");
        activate(s, P0, wolverine, i, vec![], Payment::tap(&[mountain]))
    };
    let s = attack(&s, P0, &[wolverine], P1);
    assert!(rage(&s, 0).is_err());
    let s = to_declare_blockers(&s);
    let unblocked = try_declare_blocks(&s, P1, &[]).unwrap();
    assert!(rage(&unblocked, 0).is_err());
    let s = resolve_top(&rage(&block(&s, P1, wall, wolverine), 0).unwrap());
    assert_eq!(size(&s, wolverine), (4, 2));
    assert!(rage(&s, 1).is_err());
}

/// Márton Stromgald: +1/+1 for each other attacker, to the others only.
#[test]
fn marton_stromgald_leads_attackers_and_blockers() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[MARTON_STROMGALD, HILL_GIANT, GRIZZLY_BEARS, AIR_ELEMENTAL],
        )
        .step(Step::DeclareAttackers)
        .build();
    let ids = [&MARTON_STROMGALD, &HILL_GIANT, &GRIZZLY_BEARS].map(|c| on(&s, P0, c));
    let s = resolve_top(&attack(&s, P0, &ids, P1));
    assert_eq!(ids.map(|id| size(&s, id)), [(1, 1), (5, 5), (4, 4)]);
    assert_eq!(size(&s, on(&s, P0, &AIR_ELEMENTAL)), (4, 4));

    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, AIR_ELEMENTAL])
        .battlefield(P1, &[MARTON_STROMGALD, GRIZZLY_BEARS])
        .step(Step::DeclareAttackers)
        .build();
    let attackers = [&HILL_GIANT, &AIR_ELEMENTAL].map(|c| on(&s, P0, c));
    let [marton, bears] = [&MARTON_STROMGALD, &GRIZZLY_BEARS].map(|c| on(&s, P1, c));
    let s = to_declare_blockers(&attack(&s, P0, &attackers, P1));
    let s = try_declare_blocks(&s, P1, &[(marton, attackers[0]), (bears, attackers[0])]).unwrap();
    let s = resolve_top(&s);
    assert_eq!((size(&s, marton), size(&s, bears)), ((1, 1), (3, 3)));
}

/// Melting: a snow land is an ordinary one.
#[test]
fn melting_thaws_every_land() {
    let s = Scenario::new()
        .battlefield(P0, &[MELTING, SNOW_COVERED_MOUNTAIN, GOBLIN_SKI_PATROL])
        .mana(P0, ManaType::Red, 2)
        .build();
    let patrol = on(&s, P0, &GOBLIN_SKI_PATROL);
    assert!(activated(&s, P0, patrol, "+2/+0", &[], vec![]).is_err());
}

/// Meteor Shower: X plus 1 damage for {X}{X}{R}, at least 1 to each target.
#[test]
fn meteor_shower_divides_x_plus_one() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[METEOR_SHOWER])
        .mana(P0, ManaType::Red, 5)
        .build();
    let card = s.find_in_hand(P0, &METEOR_SHOWER).unwrap();
    let bears = Target::Object(on(&s, P1, &GRIZZLY_BEARS));
    let you = Target::Player(P1);
    let at = |targets: Vec<Target>| {
        let action = GameAction::cast(P0, card).targets(targets).x(2);
        apply(
            &s,
            action.payment(Payment::from_pool()).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(at(vec![bears, bears]).is_err() && at(vec![you; 4]).is_err());
    let s = resolve_top(&at(vec![bears, bears, you]).unwrap());
    assert_eq!(s.player(P1).life, 19);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Mudslide: nothing without flying untaps, except for {2} each in its
/// controller's upkeep.
#[test]
fn mudslide_charges_two_for_each_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[MUDSLIDE])
        .battlefield_tapped(P1, &[HILL_GIANT, GRIZZLY_BEARS, AIR_ELEMENTAL])
        .battlefield(P1, &[FOREST, FOREST])
        .unknown_library(P1, 3)
        .step(Step::PostcombatMain)
        .build();
    let (giant, bears) = (on(&s, P1, &HILL_GIANT), on(&s, P1, &GRIZZLY_BEARS));
    let s = resolve_top(&next_upkeep(&s));
    let tapped = |s: &GameState, id| s.object(id).unwrap().tapped;
    assert!(tapped(&s, giant) && tapped(&s, bears));
    assert!(!tapped(&s, on(&s, P1, &AIR_ELEMENTAL)));
    let forests = Payment::tap(&s.find_all_on_battlefield(P1, &FOREST));
    let s = pay(&choose(&s, P1, vec![giant]), P1, Some(forests));
    assert!(!tapped(&s, giant) && tapped(&s, bears));
}

/// Orcish Healer: a target creature can't be regenerated this turn, or a
/// black or green one is.
#[test]
fn orcish_healer_heals_and_harms() {
    let s = Scenario::new()
        .battlefield(P0, &[ORCISH_HEALER, GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let healer = on(&s, P0, &ORCISH_HEALER);
    let (bears, giant) = (on(&s, P0, &GRIZZLY_BEARS), on(&s, P0, &HILL_GIANT));
    let heal = |target| {
        let i = ability_index(&s, healer, "{G}{G}");
        let three = Payment::from_pool().with_pool(vec![0, 2, 3]);
        activate(&s, P0, healer, i, vec![Target::Object(target)], three)
    };
    assert!(heal(giant).is_err());
    let s = resolve_top(&heal(bears).unwrap());
    let at = vec![Target::Object(bears)];
    let s = resolve_top(&cast(&s, P0, &LIGHTNING_BOLT, at, Payment::from_pool()));
    assert!(s.object(bears).unwrap().tapped, "regenerated");
}

/// Total War: the untapped non-Wall creatures that could have attacked and
/// didn't; not one its player just got.
#[test]
fn total_war_leaves_nobody_at_home() {
    let s = Scenario::new()
        .battlefield(P1, &[TOTAL_WAR])
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS, WALL_OF_STONE])
        .battlefield_tapped(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[RAGING_GOBLIN])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &RAGING_GOBLIN, vec![], Payment::from_pool()));
    let giant = on(&s, P0, &HILL_GIANT);
    let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[giant], P1));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    for stays in [&HILL_GIANT, &WALL_OF_STONE, &SAVANNAH_LIONS, &RAGING_GOBLIN] {
        on(&s, P0, stays);
    }
}

/// Melee: you declare the defending player's blocks, and each unblocked
/// attacker is untapped and out of combat.
#[test]
fn melee_lets_the_attacker_choose_the_blocks() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[HILL_GIANT, AIR_ELEMENTAL, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MELEE])
        .step(Step::DeclareAttackers)
        .build();
    let mountains = Payment::tap(&s.find_all_on_battlefield(P0, &MOUNTAIN));
    let (giant, air) = (on(&s, P0, &HILL_GIANT), on(&s, P0, &AIR_ELEMENTAL));
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[giant, air], P1);
    let s = resolve_top(&cast(&s, P0, &MELEE, vec![], mountains));
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(bears, giant)]).is_err());
    let s = try_declare_blocks(&s, P0, &[(bears, giant)]).unwrap();
    let s = resolve_top(&s);
    assert!(!s.object(air).unwrap().tapped && s.object(giant).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 20);
    assert!(s.object(bears).is_none());
}
