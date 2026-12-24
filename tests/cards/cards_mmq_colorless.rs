//! Behaviour tests for the colorless Mercadian Masques (MMQ) cards, against their oracle text and
//! rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Pays with `n` untapped lands of this name `p` controls.
fn mmq_lands(s: &GameState, p: PlayerId, land: &OracleId, n: usize) -> Payment {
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
fn mmq_use(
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

/// Barbed Wire: 1 damage in each player's upkeep; anyone's upkeep damage can
/// be prevented for {2}, even once the Wire is gone (113.7a).
#[test]
fn barbed_wire_pricks_each_player_unless_paid_off() {
    let s = Scenario::new()
        .step(Step::End)
        .battlefield(P0, &[BARBED_WIRE, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[NATURALIZE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let wire = s.find_on_battlefield(P0, &BARBED_WIRE).unwrap();
    let upkeep = |s: &GameState, p| {
        advance_until(s, |s| {
            s.turn.active_player == p && s.turn.step == Step::Upkeep && !s.stack.is_empty()
        })
    };
    let theirs = upkeep(&s, P1);
    let hurt = resolve_top(&theirs);
    assert_eq!(hurt.player(P1).life, 19);
    let hurt = resolve_top(&upkeep(&hurt, P0));
    assert_eq!((hurt.player(P0).life, hurt.player(P1).life), (19, 19));

    let s = act(&theirs, GameAction::pass(P1));
    let pay = mmq_lands(&s, P0, &FOREST, 2);
    let s = resolve_top(&mmq_use(&s, P0, wire, "Prevent the next 1", vec![], pay).unwrap());
    assert_eq!(resolve_top(&s).player(P1).life, 20);
    // The Wire destroyed in response.
    let s = act(&s, GameAction::pass(P1));
    let pay = mmq_lands(&s, P0, &FOREST, 2);
    let s = resolve_top(&cast(&s, P0, &NATURALIZE, vec![Target::Object(wire)], pay));
    assert!(s.find_on_battlefield(P0, &BARBED_WIRE).is_none());
    assert_eq!(resolve_top(&s).player(P1).life, 20);

    // Destroyed in response to the prevention itself.
    let s = act(&theirs, GameAction::pass(P1));
    let pay = mmq_lands(&s, P0, &FOREST, 2);
    let s = mmq_use(&s, P0, wire, "Prevent the next 1", vec![], pay).unwrap();
    let pay = mmq_lands(&s, P0, &FOREST, 2);
    let s = resolve_top(&cast(&s, P0, &NATURALIZE, vec![Target::Object(wire)], pay));
    assert!(s.find_on_battlefield(P0, &BARBED_WIRE).is_none());
    let s = resolve_top(&resolve_top(&s));
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P1).life, 20);
}

/// Crumbling Sanctuary: damage to any player exiles that many cards from the
/// top of their library instead; ruling: as many as there are, and the
/// damage still isn't dealt. Damage to creatures is dealt.
#[test]
fn crumbling_sanctuary_exiles_cards_instead_of_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[CRUMBLING_SANCTUARY, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .library(P0, &[ISLAND, SWAMP])
        .library(P1, &[ISLAND, SWAMP, PLAINS, FOREST, MOUNTAIN])
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let bolt = |target| {
        let s = cast(&s, P0, &LIGHTNING_BOLT, vec![target], Payment::from_pool());
        resolve_top(&s)
    };
    let theirs = bolt(Target::Player(P1));
    assert_eq!(theirs.player(P1).life, 20);
    assert_eq!(theirs.player(P1).library, s.player(P1).library[3..]);
    assert_eq!(exiled_owned_by(&theirs, P1).len(), 3);
    // Two cards for 3 damage.
    let own = bolt(Target::Player(P0));
    assert_eq!((own.player(P0).life, own.player(P0).library.len()), (20, 0));
    assert_eq!(exiled_owned_by(&own, P0).len(), 2);
    assert_eq!(own.status, GameStatus::InProgress);
    let creature = bolt(Target::Object(bears));
    assert!(creature.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(creature.player(P1).library.len(), 5);
    // Combat damage too.
    let hit = hit_unblocked(&s, giant);
    assert_eq!((hit.player(P1).life, hit.player(P1).library.len()), (20, 2));
}

/// General's Regalia: the chosen source's next damage to its controller is
/// dealt to a creature they control instead.
#[test]
fn generals_regalia_moves_damage_onto_your_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GENERALS_REGALIA, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 3)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let regalia = s.find_on_battlefield(P0, &GENERALS_REGALIA).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P1));
    let on = |id| {
        let targets = vec![Target::Object(id)];
        mmq_use(&s, P0, regalia, "next time", targets, Payment::from_pool())
    };
    assert!(on(giant).is_err(), "not a creature you control");
    let chosen = resolve_top(&on(bears).unwrap());
    let moved = resolve_top(&choose(&chosen, P0, vec![bolt]));
    assert_eq!(moved.player(P0).life, 20);
    assert!(moved.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    // Another source chosen: the Bolt hits P0.
    let missed = resolve_top(&choose(&chosen, P0, vec![giant]));
    assert_eq!(missed.player(P0).life, 17);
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

/// `player` activates the ability of `id` its text names, from the pool.
fn use_ability(
    s: &GameState,
    player: PlayerId,
    id: ObjectId,
    fragment: &str,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let i = ability_index(s, id, fragment);
    activate(s, player, id, i, targets, Payment::from_pool())
}

/// Assembly Hall: reveal a creature card, find another with its name.
#[test]
fn assembly_hall_finds_a_second_copy() {
    let s = rich(Scenario::new(), P0)
        .battlefield(P0, &[ASSEMBLY_HALL])
        .hand(P0, &[GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .library(P0, &[FOREST, HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let hall = s.find_on_battlefield(P0, &ASSEMBLY_HALL).unwrap();
    let s = resolve_top(&use_ability(&s, P0, hall, "Reveal a creature", vec![]).unwrap());
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let pick = |s: &GameState, id| {
        apply(
            s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![id],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(&s, forest).is_err());
    let s = pick(&s, s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap()).unwrap();
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    assert!(pick(&s, giant).is_err());
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = pick(&s, bears).unwrap();
    assert_eq!(s.player(P0).hand.len(), 4);
    assert!(find_in_library(&s, P0, &GRIZZLY_BEARS).is_none());
    // No creature card in hand: nothing is found.
    let s = rich(Scenario::new(), P0)
        .battlefield(P0, &[ASSEMBLY_HALL])
        .hand(P0, &[FOREST])
        .library(P0, &[FOREST, HILL_GIANT])
        .build();
    let hall = s.find_on_battlefield(P0, &ASSEMBLY_HALL).unwrap();
    let s = resolve_top(&use_ability(&s, P0, hall, "Reveal a creature", vec![]).unwrap());
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![])
    } else {
        s
    };
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Kyren Archive: exiles your top card face down each upkeep if you like;
/// cashing it in discards your hand for all of them.
#[test]
fn kyren_archive_stores_cards() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[KYREN_ARCHIVE])
        .hand(P0, &[FOREST])
        .library(P0, &[SOL_RING, GRIZZLY_BEARS, GRIZZLY_BEARS])
        .build();
    let s = resolve_top(&advance_until(&s, |s| {
        s.turn.step == Step::Upkeep && !s.stack.is_empty()
    }));
    assert!(option(&s, P0, 0).exile.is_empty());
    let s = option(&s, P0, 1);
    let card = exiled_owned_by(&s, P0)[0];
    assert!(s.object(card).unwrap().face_down);
    let s = rich(Scenario::new(), P0).add_to(&s);
    let archive = s.find_on_battlefield(P0, &KYREN_ARCHIVE).unwrap();
    let s = use_ability(&s, P0, archive, "Discard your hand", vec![]).unwrap();
    assert!(s.player(P0).hand.is_empty());
    assert!(s.find_in_graveyard(P0, &KYREN_ARCHIVE).is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// Mercadian Lift: winch counters, then a creature card with mana value
/// exactly X, if you like (ruling).
#[test]
fn mercadian_lift_lowers_a_creature() {
    let winch = || CounterKind::Named("winch".into());
    let s = rich(Scenario::new(), P0)
        .battlefield(P0, &[MERCADIAN_LIFT])
        .counters(P0, &MERCADIAN_LIFT, winch(), 2)
        .hand(P0, &[GRIZZLY_BEARS, HILL_GIANT, SOL_RING])
        .build();
    let lift = s.find_on_battlefield(P0, &MERCADIAN_LIFT).unwrap();
    let more = resolve_top(&use_ability(&s, P0, lift, "Put a winch", vec![]).unwrap());
    assert_eq!(more.object(lift).unwrap().counter(&winch()), 3);
    let i = ability_index(&s, lift, "Remove X");
    let lower = |x| activate_x(&s, P0, lift, i, vec![], Payment::default(), x);
    assert!(lower(3).is_err());
    let s = resolve_top(&lower(2).unwrap());
    let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let pick = |ids: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: ids,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(vec![giant]).is_err());
    assert_eq!(pick(vec![]).unwrap().battlefield.len(), 1);
    let s = pick(vec![bears]).unwrap();
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.object(lift).unwrap().counter(&winch()), 0);
}

/// Monkey Cage: the first creature to enter, anyone's, opens it for as many
/// Monkeys as its mana value; the Monkeys don't trigger it, as it's gone.
#[test]
fn monkey_cage_opens_for_a_creature() {
    let s = rich(Scenario::new(), P1)
        .active_player(P1)
        .battlefield(P0, &[MONKEY_CAGE])
        .hand(P1, &[HILL_GIANT])
        .build();
    let s = resolve_top(&cast(&s, P1, &HILL_GIANT, vec![], Payment::from_pool()));
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P0, &MONKEY_CAGE).is_some());
    let monkeys: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.is_token && o.controller == P0)
        .map(|o| o.id)
        .collect();
    assert_eq!(monkeys.len(), 4);
    assert_eq!(
        (s.power(monkeys[0]), s.toughness(monkeys[0])),
        (Some(2), Some(2))
    );
}

/// Monkey Cage: a creature gone before the trigger resolves counts with the
/// mana value it had (608.2h).
#[test]
fn monkey_cage_remembers_a_creature_that_left() {
    let s = rich(Scenario::new(), P0)
        .battlefield(P0, &[MONKEY_CAGE])
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let s = play(&s, &GRIZZLY_BEARS, vec![]);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = rich(Scenario::new(), P0).hand(P0, &[UNSUMMON]).add_to(&s);
    let s = cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert_eq!(s.battlefield.len(), 2, "two Monkeys");
}

/// Bargaining Table: X is the number of cards in the opponent's hand, not a
/// number its controller picks.
#[test]
fn bargaining_table_costs_the_opponents_hand() {
    let board = |cards: usize, mana: u32| {
        Scenario::new()
            .battlefield(P0, &[BARGAINING_TABLE])
            .unknown_hand(P1, cards)
            .unknown_library(P0, 2)
            .mana(P0, ManaType::Colorless, mana)
            .build()
    };
    let draw = |s: &GameState| {
        let table = s.find_on_battlefield(P0, &BARGAINING_TABLE).unwrap();
        activate(s, P0, table, 0, vec![], Payment::from_pool())
    };
    assert!(draw(&board(3, 2)).is_err());
    let s = draw(&board(3, 4)).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 1);
    assert_eq!(resolve_top(&s).player(P0).hand.len(), 1);
    assert!(draw(&board(0, 0)).is_ok());
}

/// Crooked Scales: a won flip destroys the opponent's creature; a lost one
/// yours, unless {3} is paid to flip again for the same creatures. It needs
/// both targets.
#[test]
fn crooked_scales_flips_until_won_or_not_paid() {
    let (mut won, mut won_after_paying, mut lost_twice) = (false, false, false);
    for seed in 0..40 {
        let s = Scenario::new()
            .seed(seed)
            .battlefield(P0, &[CROOKED_SCALES, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .mana(P0, ManaType::Colorless, 10)
            .build();
        let scales = s.find_on_battlefield(P0, &CROOKED_SCALES).unwrap();
        let bears = Target::Object(s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap());
        let giant = Target::Object(s.find_on_battlefield(P1, &HILL_GIANT).unwrap());
        let flip = |targets| activate(&s, P0, scales, 0, targets, Payment::from_pool());
        assert!(flip(vec![giant]).is_err());
        let s = resolve_top(&flip(vec![giant, bears]).unwrap());
        let alive = |s: &GameState| {
            (
                s.find_on_battlefield(P1, &HILL_GIANT).is_some(),
                s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
            )
        };
        if s.pending.is_none() {
            assert_eq!(alive(&s), (false, true));
            won = true;
            continue;
        }
        assert_eq!(alive(&s), (true, true));
        assert_eq!(alive(&pay(&s, P0, None)), (true, false));
        let s = pay(&s, P0, Some(Payment::from_pool()));
        if s.pending.is_none() {
            assert_eq!(alive(&s), (false, true));
            won_after_paying = true;
        } else {
            let s = pay(&s, P0, None);
            assert_eq!(alive(&s), (true, false));
            assert_eq!(s.player(P0).mana_pool.total(), 3);
            lost_twice = true;
        }
    }
    assert!(won && won_after_paying && lost_twice);
}

/// Horn of Plenty: whoever casts a spell may pay {1} to draw a card at the
/// beginning of the next end step.
#[test]
fn horn_of_plenty_pays_whoever_casts() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[HORN_OF_PLENTY])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 2)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let end = |s: &GameState| {
        let s = advance_until(&resolve_stack(s), |s| s.turn.step == Step::End);
        let s = resolve_stack(&s);
        (s.player(P0).hand.len(), s.player(P1).hand.len())
    };
    assert_eq!(end(&pay(&s, P1, None)), (0, 0));
    let paid = pay(&s, P1, Some(Payment::from_pool()));
    assert_eq!(paid.player(P1).hand.len(), 0);
    assert_eq!(end(&paid), (0, 1));
}

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn pool() -> Payment {
    Payment::from_pool()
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

fn paying(additional: AdditionalCost) -> Payment {
    Payment {
        additional: vec![additional],
        ..Payment::from_pool()
    }
}

fn counters(s: &GameState, id: ObjectId, name: &str) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::Named(name.into()))
}

fn untap(s: &GameState, id: ObjectId) -> GameState {
    let mut s = s.clone();
    s.object_mut(id).unwrap().tapped = false;
    s
}

#[test]
fn jeweled_torque_charges_two_for_two_life_on_the_chosen_color() {
    let s = Scenario::new()
        .hand(P0, &[JEWELED_TORQUE, SHOCK, GIANT_GROWTH])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 6)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = cast(&s, P0, &JEWELED_TORQUE, vec![], pool());
    let s = resolve_top(&s);
    // Red is colour index 3 in WUBRG order.
    let s = option(&s, P0, 3);
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    // A green spell doesn't trigger it.
    let green = cast(&s, P0, &GIANT_GROWTH, vec![Target::Object(bears)], pool());
    assert_eq!(green.stack.len(), 1);
    let red = cast(&s, P0, &SHOCK, vec![Target::Player(P1)], pool());
    assert_eq!(red.stack.len(), 2);
    let asked = resolve_top(&red);
    let paid = pay(&asked, P0, Some(pool()));
    assert_eq!(paid.players[0].life, 22);
    let declined = pay(&asked, P0, None);
    assert_eq!(declined.players[0].life, 20);
}

#[test]
fn kyren_toy_adds_one_more_colorless_than_counters_removed() {
    let charged = |n| {
        Scenario::new()
            .battlefield(P0, &[KYREN_TOY])
            .counters(P0, &KYREN_TOY, CounterKind::Named("charge".into()), n)
            .build()
    };
    for x in [0, 2, 3] {
        let s = charged(3);
        let toy = on(&s, P0, &KYREN_TOY);
        let s = apply(
            &s,
            GameAction::activate(P0, toy, 1)
                .mana_choice(ManaType::Colorless)
                .x(x)
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap();
        assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), x + 1);
        assert_eq!(counters(&s, toy, "charge"), 3 - x);
    }
    let s = charged(1);
    let toy = on(&s, P0, &KYREN_TOY);
    assert!(
        apply(
            &s,
            GameAction::activate(P0, toy, 1)
                .mana_choice(ManaType::Colorless)
                .x(2)
                .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
}

#[test]
fn kyren_toy_charges_up() {
    let s = Scenario::new()
        .battlefield(P0, &[KYREN_TOY])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let toy = on(&s, P0, &KYREN_TOY);
    let s = run(&s, P0, toy, "Put a charge", vec![], pool()).unwrap();
    assert_eq!(counters(&s, toy, "charge"), 1);
}

#[test]
fn mercadian_atlas_draws_only_without_a_land_played() {
    let base = || {
        Scenario::new()
            .battlefield(P0, &[MERCADIAN_ATLAS])
            .unknown_library(P0, 3)
    };
    let at_end =
        |s: &GameState| advance_until(s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = at_end(&base().build());
    let s = resolve_top(&s);
    let yes = option(&s, P0, 1);
    assert_eq!(yes.players[0].hand.len(), 1);
    let no = option(&s, P0, 0);
    assert_eq!(no.players[0].hand.len(), 0);

    // A land played: no trigger.
    let s = base().hand(P0, &[FOREST]).build();
    let s = play_land(&s, P0, &FOREST);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty());

    // Ruling: putting a land onto the battlefield isn't playing one.
    let s = Scenario::new()
        .battlefield(P0, &[MERCADIAN_ATLAS])
        .hand(P0, &[RAMPANT_GROWTH])
        .library(P0, &[FOREST, GRIZZLY_BEARS, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &RAMPANT_GROWTH, vec![], pool());
    let s = resolve_top(&s);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert_eq!(at_end(&s).stack.len(), 1);
}

#[test]
fn panacea_prevents_the_next_x_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[PANACEA])
        .hand(P0, &[LIGHTNING_BOLT, SHOCK])
        .mana(P0, ManaType::Colorless, 4)
        .mana(P0, ManaType::Red, 2)
        .build();
    let panacea = on(&s, P0, &PANACEA);
    let s = apply(
        &s,
        GameAction::activate(P0, panacea, 0)
            .targets(vec![Target::Player(P0)])
            .x(2)
            .payment(pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_stack(&s);
    let s = cast(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P0)], pool());
    let s = resolve_stack(&s);
    assert_eq!(s.players[0].life, 19);
    // The shield is used up.
    let s = cast(&s, P0, &SHOCK, vec![Target::Player(P0)], pool());
    assert_eq!(resolve_stack(&s).players[0].life, 17);
}

#[test]
fn power_matrix_grants_the_three_keywords_and_a_counterless_pump() {
    let s = Scenario::new()
        .battlefield(P0, &[POWER_MATRIX, GRIZZLY_BEARS])
        .build();
    let matrix = on(&s, P0, &POWER_MATRIX);
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let s = run(
        &s,
        P0,
        matrix,
        "flying",
        vec![Target::Object(bears)],
        pool(),
    )
    .unwrap();
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.toughness(bears), Some(3));
    let chars = s.characteristics(bears).unwrap();
    for k in [Keyword::Flying, Keyword::FirstStrike, Keyword::Trample] {
        assert!(chars.has_printed_keyword(k), "{k:?}");
    }
}

#[test]
fn puffer_extract_pumps_then_destroys_at_the_next_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[PUFFER_EXTRACT, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let extract = on(&s, P0, &PUFFER_EXTRACT);
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let go = |target| {
        apply(
            &s,
            GameAction::activate(P0, extract, 0)
                .targets(vec![Target::Object(target)])
                .x(3)
                .payment(pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    // Only a creature you control.
    assert!(go(on(&s, P1, &HILL_GIANT)).is_err());
    let s = resolve_stack(&go(bears).unwrap());
    assert_eq!(s.power(bears), Some(5));
    assert_eq!(s.toughness(bears), Some(5));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn rishadan_pawnshop_shuffles_only_your_nontoken_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[RISHADAN_PAWNSHOP, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let shop = on(&s, P0, &RISHADAN_PAWNSHOP);
    let theirs = on(&s, P1, &HILL_GIANT);
    assert!(
        run(
            &s,
            P0,
            shop,
            "Shuffle",
            vec![Target::Object(theirs)],
            pool()
        )
        .is_err()
    );
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let s = run(&s, P0, shop, "Shuffle", vec![Target::Object(bears)], pool()).unwrap();
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(find_in_library(&s, P0, &GRIZZLY_BEARS).is_some());
}

fn check_ramos_part(card: &OracleId, mana: ManaType) {
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(card))
        .build();
    let id = on(&s, P0, card);
    let tapped = activate(&s, P0, id, 0, vec![], Payment::default()).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.get(mana), 1);
    // Ruling: the sacrifice ability works while it's tapped.
    let gone = activate(&tapped, P0, id, 1, vec![], Payment::default()).unwrap();
    assert_eq!(gone.player(P0).mana_pool.get(mana), 2);
    assert!(gone.find_in_graveyard(P0, card).is_some());
}

#[test]
fn skull_of_ramos_taps_then_sacrifices_for_black() {
    check_ramos_part(&SKULL_OF_RAMOS, ManaType::Black);
}

#[test]
fn tooth_of_ramos_taps_then_sacrifices_for_white() {
    check_ramos_part(&TOOTH_OF_RAMOS, ManaType::White);
}

#[test]
fn toymaker_animates_a_noncreature_artifact_at_its_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[TOYMAKER, POWER_MATRIX, ORNITHOPTER])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let maker = on(&s, P0, &TOYMAKER);
    let matrix = on(&s, P0, &POWER_MATRIX);
    let card = s.find_in_hand(P0, &SHOCK).unwrap();
    let discard = paying(AdditionalCost::Discard(card));
    let thopter = on(&s, P0, &ORNITHOPTER);
    assert!(
        run(
            &s,
            P0,
            maker,
            "noncreature",
            vec![Target::Object(thopter)],
            discard.clone()
        )
        .is_err()
    );
    let s = run(
        &s,
        P0,
        maker,
        "noncreature",
        vec![Target::Object(matrix)],
        discard,
    )
    .unwrap();
    let chars = s.characteristics(matrix).unwrap();
    assert!(chars.is_creature());
    assert!(chars.has_type(CardType::Artifact));
    assert_eq!(s.power(matrix), Some(4));
    assert_eq!(s.toughness(matrix), Some(4));
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
    // It retains its abilities, and has been controlled long enough to tap.
    assert!(
        run(
            &s,
            P0,
            matrix,
            "flying",
            vec![Target::Object(matrix)],
            pool()
        )
        .is_ok()
    );
}

#[test]
fn toymaker_animated_new_artifact_cannot_tap() {
    let s = Scenario::new()
        .battlefield(P0, &[TOYMAKER])
        .hand(P0, &[POWER_MATRIX, SHOCK])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = cast(&s, P0, &POWER_MATRIX, vec![], pool());
    let s = resolve_top(&s);
    let maker = on(&s, P0, &TOYMAKER);
    let matrix = on(&s, P0, &POWER_MATRIX);
    let card = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = run(
        &s,
        P0,
        maker,
        "noncreature",
        vec![Target::Object(matrix)],
        paying(AdditionalCost::Discard(card)),
    )
    .unwrap();
    // Ruling: it wasn't controlled since the turn began.
    assert!(
        run(
            &s,
            P0,
            matrix,
            "flying",
            vec![Target::Object(matrix)],
            pool()
        )
        .is_err()
    );
}

#[test]
fn worry_beads_mills_whoever_has_the_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[WORRY_BEADS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let upkeep =
        |s: &GameState| advance_until(s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_top(&upkeep(&s));
    assert_eq!(s.players[1].graveyard.len(), 1);
    assert_eq!(s.players[0].graveyard.len(), 0);
    let s = resolve_top(&upkeep(&s));
    assert_eq!(s.players[0].graveyard.len(), 1);
    assert_eq!(s.players[1].graveyard.len(), 1);
}

#[test]
fn dust_bowl_sacrifices_a_land_to_destroy_a_nonbasic_one() {
    let s = Scenario::new()
        .battlefield(P0, &[DUST_BOWL])
        .battlefield(P1, &[HIGH_MARKET, FOREST])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bowl = on(&s, P0, &DUST_BOWL);
    let market = on(&s, P1, &HIGH_MARKET);
    let forest = on(&s, P1, &FOREST);
    // It can be the land sacrificed.
    let sacrificing = paying(AdditionalCost::Sacrifice(bowl));
    assert!(
        run(
            &s,
            P0,
            bowl,
            "nonbasic",
            vec![Target::Object(forest)],
            sacrificing.clone()
        )
        .is_err()
    );
    let s = run(
        &s,
        P0,
        bowl,
        "nonbasic",
        vec![Target::Object(market)],
        sacrificing,
    )
    .unwrap();
    assert!(s.find_in_graveyard(P1, &HIGH_MARKET).is_some());
    assert!(s.find_in_graveyard(P0, &DUST_BOWL).is_some());
}

#[test]
fn henge_of_ramos_turns_two_into_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[HENGE_OF_RAMOS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let henge = on(&s, P0, &HENGE_OF_RAMOS);
    let s = activate_for_mana(&s, P0, henge, 1, pool(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 0);
    let s = untap(&s, henge);
    let s = activate(&s, P0, henge, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
}

#[test]
fn high_market_sacrifices_your_creature_for_a_life() {
    let s = Scenario::new()
        .battlefield(P0, &[HIGH_MARKET, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let market = on(&s, P0, &HIGH_MARKET);
    let theirs = on(&s, P1, &HILL_GIANT);
    assert!(
        run(
            &s,
            P0,
            market,
            "gain 1 life",
            vec![],
            paying(AdditionalCost::Sacrifice(theirs))
        )
        .is_err()
    );
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let s = run(
        &s,
        P0,
        market,
        "gain 1 life",
        vec![],
        paying(AdditionalCost::Sacrifice(bears)),
    )
    .unwrap();
    assert_eq!(s.players[0].life, 21);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn rishadan_port_taps_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[RISHADAN_PORT])
        .battlefield(P1, &[FOREST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let port = on(&s, P0, &RISHADAN_PORT);
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    assert!(
        run(
            &s,
            P0,
            port,
            "Tap target",
            vec![Target::Object(bears)],
            pool()
        )
        .is_err()
    );
    let forest = on(&s, P1, &FOREST);
    let s = run(
        &s,
        P0,
        port,
        "Tap target",
        vec![Target::Object(forest)],
        pool(),
    )
    .unwrap();
    assert!(s.object(forest).unwrap().tapped);
}

#[test]
fn tower_of_the_magistrate_grants_protection_from_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[TOWER_OF_THE_MAGISTRATE, GRIZZLY_BEARS, POWER_MATRIX])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let tower = on(&s, P0, &TOWER_OF_THE_MAGISTRATE);
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let s = run(
        &s,
        P0,
        tower,
        "protection",
        vec![Target::Object(bears)],
        pool(),
    )
    .unwrap();
    let matrix = on(&s, P0, &POWER_MATRIX);
    assert!(
        run(
            &s,
            P0,
            matrix,
            "flying",
            vec![Target::Object(bears)],
            pool()
        )
        .is_err()
    );
}

/// "This land enters tapped. {T}: Put a storage counter on this land. {T},
/// Remove any number of storage counters: add that much `mana`."
fn check_storage_counter_land(land: &OracleId, mana: ManaType) {
    let s = Scenario::new().hand(P0, std::slice::from_ref(land)).build();
    let s = play_land(&s, P0, land);
    let id = on(&s, P0, land);
    assert!(s.object(id).unwrap().tapped);

    let s = run(&untap(&s, id), P0, id, "Put a storage", vec![], pool()).unwrap();
    assert_eq!(counters(&s, id, "storage"), 1);
    assert!(s.object(id).unwrap().tapped);

    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(land))
        .counters(P0, land, CounterKind::Named("storage".into()), 3)
        .build();
    let id = on(&s, P0, land);
    let take = |x| {
        apply(
            &s,
            GameAction::activate(P0, id, 2)
                .mana_choice(mana)
                .x(x)
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(take(4).is_err());
    let s = take(2).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(mana), 2);
    assert_eq!(counters(&s, id, "storage"), 1);
    assert!(s.object(id).unwrap().tapped);
}

#[test]
fn fountain_of_cho_stores_white() {
    check_storage_counter_land(&FOUNTAIN_OF_CHO, ManaType::White);
}

#[test]
fn mercadian_bazaar_stores_red() {
    check_storage_counter_land(&MERCADIAN_BAZAAR, ManaType::Red);
}

#[test]
fn rushwood_grove_stores_green() {
    check_storage_counter_land(&RUSHWOOD_GROVE, ManaType::Green);
}

#[test]
fn saprazzan_cove_stores_blue() {
    check_storage_counter_land(&SAPRAZZAN_COVE, ManaType::Blue);
}

#[test]
fn subterranean_hangar_stores_black() {
    check_storage_counter_land(&SUBTERRANEAN_HANGAR, ManaType::Black);
}

/// Enters tapped with two depletion counters; two `mana` per counter, and it
/// is sacrificed with the last one.
fn check_depletion_land(land: &OracleId, mana: ManaType) {
    let s = Scenario::new().hand(P0, std::slice::from_ref(land)).build();
    let s = play_land(&s, P0, land);
    let id = on(&s, P0, land);
    assert!(s.object(id).unwrap().tapped);
    assert_eq!(counters(&s, id, "depletion"), 2);

    let s = activate(&untap(&s, id), P0, id, 2, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(mana), 2);
    assert_eq!(counters(&s, id, "depletion"), 1);
    assert!(s.find_on_battlefield(P0, land).is_some());

    let s = activate(&untap(&s, id), P0, id, 2, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(mana), 4);
    assert!(s.find_in_graveyard(P0, land).is_some());
}

#[test]
fn hickory_woodlot_runs_out_of_green() {
    check_depletion_land(&HICKORY_WOODLOT, ManaType::Green);
}

#[test]
fn peat_bog_runs_out_of_black() {
    check_depletion_land(&PEAT_BOG, ManaType::Black);
}

#[test]
fn remote_farm_runs_out_of_white() {
    check_depletion_land(&REMOTE_FARM, ManaType::White);
}

#[test]
fn sandstone_needle_runs_out_of_red() {
    check_depletion_land(&SANDSTONE_NEEDLE, ManaType::Red);
}

#[test]
fn saprazzan_skerry_runs_out_of_blue() {
    check_depletion_land(&SAPRAZZAN_SKERRY, ManaType::Blue);
}

fn activated(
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
fn credit_voucher_trades_chosen_cards_for_new_ones() {
    for n in [0, 2] {
        let s = Scenario::new()
            .battlefield(P0, &[CREDIT_VOUCHER])
            .hand(P0, &[GRIZZLY_BEARS, HILL_GIANT, ISLAND])
            .library(P0, &[FOREST, FOREST, FOREST, FOREST])
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let voucher = on(&s, P0, &CREDIT_VOUCHER);
        let cards = [
            s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap(),
            s.find_in_hand(P0, &HILL_GIANT).unwrap(),
        ];
        let s = activated(&s, P0, voucher, "Shuffle", vec![], pool()).unwrap();
        assert!(s.find_in_graveyard(P0, &CREDIT_VOUCHER).is_some());
        let s = choose(&s, P0, cards[..n].to_vec());
        assert_eq!(s.player(P0).hand.len(), 3);
        assert_eq!(s.player(P0).library.len(), 4);
        assert!(s.find_in_hand(P0, &ISLAND).is_some());
        // One shuffle (701.24d), whether or not a card was chosen.
        let shuffles = s
            .history
            .this_turn
            .iter()
            .filter(|e| matches!(e, GameEvent::Shuffled { player: P0, .. }))
            .count();
        assert_eq!(shuffles, 1);
        // Nothing chosen: the hand is as it was.
        assert!(n == 2 || s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    }
}

#[test]
fn crenellated_wall_shores_up_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[CRENELLATED_WALL, GRIZZLY_BEARS])
        .build();
    let wall = on(&s, P0, &CRENELLATED_WALL);
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let s = activated(&s, P0, wall, "+0/+4", vec![Target::Object(bears)], pool()).unwrap();
    assert_eq!(s.toughness(bears), Some(6));
    assert!(s.object(wall).unwrap().tapped);
}

#[test]
fn ramos_artifacts_tap_or_sacrifice_for_their_color() {
    for (card, color) in [
        (EYE_OF_RAMOS, ManaType::Blue),
        (HEART_OF_RAMOS, ManaType::Red),
        (HORN_OF_RAMOS, ManaType::Green),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .build();
        let id = on(&s, P0, &card);
        let s = activate(&s, P0, id, 0, vec![], pool()).unwrap();
        // Sacrificing works while it's tapped (ruling).
        let s = activate(&s, P0, id, 1, vec![], pool()).unwrap();
        assert_eq!(s.player(P0).mana_pool.get(color), 2);
        assert!(s.find_in_graveyard(P0, &card).is_some());
    }
}

#[test]
fn henge_guardian_gains_trample_for_the_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[HENGE_GUARDIAN])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let guardian = on(&s, P0, &HENGE_GUARDIAN);
    let s = activated(&s, P0, guardian, "trample", vec![], pool()).unwrap();
    assert!(s.has_keyword(guardian, Keyword::Trample));
}

#[test]
fn iron_lance_grants_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[IRON_LANCE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let lance = on(&s, P0, &IRON_LANCE);
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let s = activated(
        &s,
        P0,
        lance,
        "first strike",
        vec![Target::Object(bears)],
        pool(),
    )
    .unwrap();
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
}
