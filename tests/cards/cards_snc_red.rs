//! Streets of New Capenna, red cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Paid with these sources, for the blitz cost (rule 702.152a).
fn blitz(sources: &[ObjectId]) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Blitz),
        ..Payment::tap(sources)
    }
}

/// Up to the declare attackers decision, then attacks P1 with `attackers`
/// and resolves the attack triggers (choosing `targets` for the first one
/// that asks), stopping with priority in the declare attackers step.
fn attack_with(s: &GameState, attackers: &[ObjectId], targets: Vec<Target>) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let mut s = attack(&s, P0, attackers, P1);
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        s = choose_targets(&s, P0, targets);
    }
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Jaxis, the Troublemaker: {R}, {T}, discard a card: a token copy of
/// another creature you control with haste and "When this token dies,
/// draw a card", sacrificed at the next end step.
#[test]
fn jaxis_copies_a_creature_until_the_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[JAXIS_THE_TROUBLEMAKER, BEAR_CUB, MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let jaxis = s.find_on_battlefield(P0, &JAXIS_THE_TROUBLEMAKER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let index = ability_index(&s, jaxis, "Discard a card");
    // Not itself: "another target creature".
    assert!(
        activate(
            &s,
            P0,
            jaxis,
            index,
            vec![Target::Object(jaxis)],
            Payment {
                additional: vec![AdditionalCost::Discard(bolt)],
                ..Payment::tap(&[mountain])
            },
        )
        .is_err()
    );
    let s = activate(
        &s,
        P0,
        jaxis,
        index,
        vec![Target::Object(bear)],
        Payment {
            additional: vec![AdditionalCost::Discard(bolt)],
            ..Payment::tap(&[mountain])
        },
    )
    .unwrap();
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    let s = resolve_top(&s);
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    assert_eq!(bears.len(), 2);
    let token = *bears.iter().find(|b| **b != bear).unwrap();
    assert!(s.object(token).unwrap().card.is_token);
    assert!(s.has_keyword(token, Keyword::Haste));
    assert!(!s.has_keyword(bear, Keyword::Haste));
    let s = through_end_step(&s);
    assert_eq!(s.find_all_on_battlefield(P0, &BEAR_CUB), vec![bear]);
    assert_eq!(s.player(P0).hand.len(), 1, "the token's death drew a card");
}

/// Jaxis, the Troublemaker: with Doubling Season two tokens are created,
/// and "sacrifice it" reaches both (rule 603.7c).
#[test]
fn jaxis_sacrifices_every_token_a_doubler_made() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[JAXIS_THE_TROUBLEMAKER, BEAR_CUB, MOUNTAIN, DOUBLING_SEASON],
        )
        .hand(P0, &[LIGHTNING_BOLT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let jaxis = s.find_on_battlefield(P0, &JAXIS_THE_TROUBLEMAKER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let index = ability_index(&s, jaxis, "Discard a card");
    let s = activate(
        &s,
        P0,
        jaxis,
        index,
        vec![Target::Object(bear)],
        Payment {
            additional: vec![AdditionalCost::Discard(bolt)],
            ..Payment::tap(&[mountain])
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.find_all_on_battlefield(P0, &BEAR_CUB).len(), 3);
    let s = through_end_step(&s);
    assert_eq!(s.find_all_on_battlefield(P0, &BEAR_CUB), vec![bear]);
    assert_eq!(s.player(P0).hand.len(), 2, "each token's death drew a card");
}

/// Jaxis, the Troublemaker: blitz {1}{R}.
#[test]
fn jaxis_blitzes_for_two() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 2])
        .hand(P0, &[JAXIS_THE_TROUBLEMAKER])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &JAXIS_THE_TROUBLEMAKER,
        vec![],
        blitz(&mountains),
    ));
    let jaxis = s.find_on_battlefield(P0, &JAXIS_THE_TROUBLEMAKER).unwrap();
    assert!(s.has_keyword(jaxis, Keyword::Haste));
    assert_eq!(s.delayed_triggers.len(), 1);
}

/// Mayhem Patrol: menace; attacking, target creature gets +1/+0 until end
/// of turn. Blitzed, it attacks the turn it arrives.
#[test]
fn mayhem_patrol_attacks_at_once_and_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 2])
        .hand(P0, &[MAYHEM_PATROL])
        .unknown_library(P1, 5)
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(&s, P0, &MAYHEM_PATROL, vec![], blitz(&mountains)));
    let patrol = s.find_on_battlefield(P0, &MAYHEM_PATROL).unwrap();
    assert!(s.has_keyword(patrol, Keyword::Menace));
    let s = attack_with(&s, &[patrol], vec![Target::Object(patrol)]);
    assert_eq!((s.power(patrol), s.toughness(patrol)), (Some(2), Some(2)));
}

/// Plasma Jockey: attacking, target creature an opponent controls can't
/// block this turn.
#[test]
fn plasma_jockey_stops_a_blocker() {
    let s = Scenario::new()
        .battlefield(P0, &[PLASMA_JOCKEY])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P1, 5)
        .build();
    let jockey = s.find_on_battlefield(P0, &PLASMA_JOCKEY).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack_with(&s, &[jockey], vec![Target::Object(bear)]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocked = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: bear,
                attacker: jockey,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(blocked.is_err(), "the Bear Cub can't block");
}

/// Pugnacious Pugilist: attacking, it makes a tapped and attacking 1/1 red
/// Devil, which deals 1 damage to any target when it dies.
#[test]
fn pugnacious_pugilist_brings_an_attacking_devil() {
    let s = Scenario::new()
        .battlefield(P0, &[PUGNACIOUS_PUGILIST, MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .unknown_library(P1, 5)
        .build();
    let pugilist = s.find_on_battlefield(P0, &PUGNACIOUS_PUGILIST).unwrap();
    let s = attack_with(&s, &[pugilist], vec![]);
    let devil = s
        .find_on_battlefield_named(P0, "Devil Token")
        .expect("a Devil");
    assert!(s.object(devil).unwrap().tapped);
    assert!(s.object(devil).unwrap().attacking.is_some());
    // The Devil dies: 1 damage to any target.
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(devil)],
        Payment::tap(&[mountain]),
    );
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
}

/// Riveteers Requisitioner: dying makes a Treasure; blitzed, the end step
/// sacrifice also draws a card.
#[test]
fn riveteers_requisitioner_leaves_a_treasure() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 3])
        .hand(P0, &[RIVETEERS_REQUISITIONER])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &RIVETEERS_REQUISITIONER,
        vec![],
        blitz(&mountains),
    ));
    let s = through_end_step(&s);
    assert!(s.find_in_graveyard(P0, &RIVETEERS_REQUISITIONER).is_some());
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
}

/// Sizzling Soloist: each other creature entering under P0's control makes
/// target creature an opponent controls unable to block this turn; only the
/// second resolution this turn adds the attack requirement.
#[test]
fn sizzling_soloist_stops_blockers_and_forces_an_attack_the_second_time() {
    let s = Scenario::new()
        .battlefield(P0, &[SIZZLING_SOLOIST])
        .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS])
        .hand(P0, &[ORNITHOPTER, ORNITHOPTER])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let grizzly = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let enter = |s: &GameState, target: ObjectId| {
        let thopter = s.find_in_hand(P0, &ORNITHOPTER).unwrap();
        let mut s = resolve_top(&cast_from(s, P0, thopter, vec![], Payment::default()).unwrap());
        if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            s = choose_targets(&s, P0, vec![Target::Object(target)]);
        }
        resolve_top(&s)
    };
    let s = enter(&s, cub);
    assert!(s.cant_block(cub));
    assert!(!s.cant_block(grizzly));
    let s = enter(&s, grizzly);
    assert!(s.cant_block(grizzly));
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::BeginningOfCombat
    });
    assert!(s.must_attack(grizzly));
    assert!(
        !s.must_attack(cub),
        "the first resolution adds no requirement"
    );
}

/// Pays `n` red mana from the pool.
fn red(s: Scenario, n: u32) -> Scenario {
    s.mana(P0, ManaType::Red, n)
}

/// Antagonize: target creature gets +4/+3 until end of turn; not a player.
#[test]
fn antagonize_pumps_a_creature() {
    let s = red(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[ANTAGONIZE]),
        2,
    )
    .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ANTAGONIZE,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANTAGONIZE,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(6), Some(5)));
}

/// Daring Escape: +1/+0 and first strike until end of turn, then scry 1.
#[test]
fn daring_escape_pumps_and_scries() {
    let s = red(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[DARING_ESCAPE])
            .unknown_library(P0, 3),
        1,
    )
    .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DARING_ESCAPE,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(2)));
    assert!(s.has_keyword(cub, Keyword::FirstStrike));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let s = keep_all(&s);
    assert!(s.pending.is_none());
}

/// Big Score: as an additional cost, discard a card; draw two cards and
/// create two Treasure tokens.
#[test]
fn big_score_discards_draws_and_makes_treasures() {
    let s = red(
        Scenario::new()
            .hand(P0, &[BIG_SCORE, LIGHTNING_BOLT])
            .unknown_library(P0, 5),
        4,
    )
    .build();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    assert!(
        try_cast(&s, P0, &BIG_SCORE, vec![], Payment::from_pool()).is_err(),
        "the discard is required"
    );
    let s = cast(
        &s,
        P0,
        &BIG_SCORE,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(bolt)],
            ..Payment::from_pool()
        },
    );
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(
        s.battlefield
            .iter()
            .filter(|id| s
                .object(**id)
                .is_some_and(|o| o.card.name == "Treasure Token"))
            .count(),
        2
    );
}

/// Call In a Professional: 3 damage to any target; damage can't be
/// prevented this turn, so a shield counter doesn't save the creature.
#[test]
fn call_in_a_professional_ignores_shield_counters() {
    let s = red(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .counters(P0, &BEAR_CUB, CounterKind::shield(), 1)
            .hand(P0, &[CALL_IN_A_PROFESSIONAL]),
        3,
    )
    .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CALL_IN_A_PROFESSIONAL,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// Call In a Professional: hits a player too.
#[test]
fn call_in_a_professional_hits_a_player() {
    let s = red(Scenario::new().hand(P0, &[CALL_IN_A_PROFESSIONAL]), 3).build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CALL_IN_A_PROFESSIONAL,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
}

/// Strangle: 3 damage to a creature or planeswalker, not a player.
#[test]
fn strangle_kills_a_creature_but_not_a_player() {
    let s = red(
        Scenario::new()
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[STRANGLE]),
        1,
    )
    .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &STRANGLE,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &STRANGLE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Ready to Rumble: 5 damage to a creature, or destroy an artifact; each
/// mode refuses the other's targets.
#[test]
fn ready_to_rumble_has_two_modes() {
    let s = red(
        Scenario::new()
            .battlefield(P1, &[SERRA_ANGEL, SOL_RING])
            .hand(P0, &[READY_TO_RUMBLE]),
        5,
    )
    .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    for (mode, bad) in [(0, ring), (1, angel)] {
        assert!(
            try_cast_mode(&s, mode, bad).is_err(),
            "mode {mode} refuses {bad:?}"
        );
    }
    let damaged = resolve_top(&cast_mode(
        &s,
        P0,
        &READY_TO_RUMBLE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(damaged.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(damaged.find_on_battlefield(P1, &SOL_RING).is_some());
    let destroyed = resolve_top(&cast_mode(
        &s,
        P0,
        &READY_TO_RUMBLE,
        vec![Target::Object(ring)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(destroyed.find_in_graveyard(P1, &SOL_RING).is_some());
    assert!(destroyed.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// `Ready to Rumble` cast in `mode` at `target`, as a `Result`.
fn try_cast_mode(s: &GameState, mode: usize, target: ObjectId) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &READY_TO_RUMBLE).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(target)])
            .payment(Payment::from_pool())
            .mode(Some(mode))
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Light 'Em Up: 2 damage to a creature or planeswalker; casualty 2 copies
/// it, and a power-1 creature can't pay the casualty.
#[test]
fn light_em_up_with_casualty_hits_twice() {
    let s = red(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
            .hand(P0, &[LIGHT_EM_UP]),
        2,
    )
    .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    // Not a player.
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHT_EM_UP,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    // Without casualty: one 2-damage hit.
    let plain = cast(
        &s,
        P0,
        &LIGHT_EM_UP,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    );
    assert_eq!(plain.stack.len(), 1);
    assert!(
        resolve_top(&plain)
            .find_in_graveyard(P1, &GRIZZLY_BEARS)
            .is_some()
    );
    // With casualty (sacrificing the power-2 Bears): the copy goes after the
    // Serra Angel's 4 toughness too: 2 + 2.
    let s = cast(
        &s,
        P0,
        &LIGHT_EM_UP,
        vec![Target::Object(angel)],
        Payment {
            additional: vec![AdditionalCost::Casualty(mine)],
            ..Payment::from_pool()
        },
    );
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.stack.len(), 2, "the spell and the casualty trigger");
    let mut s = resolve_top(&s);
    // "You may choose a new target for the copy."
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::NewTargets { .. },
            ..
        })
    ));
    s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    assert_eq!(s.stack.len(), 2, "the copy over the spell");
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Rob the Archives: exile the top two cards, play them this turn; casualty
/// 1 copies it.
#[test]
fn rob_the_archives_plays_the_exiled_cards() {
    let s = red(
        Scenario::new()
            .hand(P0, &[ROB_THE_ARCHIVES])
            .library(P0, &[MOUNTAIN, GRIZZLY_BEARS, FOREST, FOREST]),
        2,
    )
    .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROB_THE_ARCHIVES,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).library.len(), 2);
    let mountain = exiled(&s, &MOUNTAIN);
    let s = play_exiled_land(&s, mountain);
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
    assert!(
        s.exile.iter().any(|id| s
            .object(*id)
            .is_some_and(|o| o.card.name == "Grizzly Bears")),
        "the second exiled card is still there to play"
    );
}

/// `card` (in exile) played as P0's land.
fn play_exiled_land(s: &GameState, card: ObjectId) -> GameState {
    act(s, GameAction::play_land(P0, card).build())
}

/// Structural Assault: destroys every artifact, then deals damage to each
/// creature equal to the artifacts put into graveyards this turn.
#[test]
fn structural_assault_counts_the_destroyed_artifacts() {
    let s = red(
        Scenario::new()
            .battlefield(P0, &[SOL_RING, SOL_RING, GRIZZLY_BEARS, HILL_GIANT])
            .battlefield(P1, &[SOL_RING, SERRA_ANGEL])
            .hand(P0, &[STRUCTURAL_ASSAULT]),
        5,
    )
    .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STRUCTURAL_ASSAULT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_none());
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    // Three artifacts: 3 damage kills the Bears and the Giant, not the Angel.
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// Torch Breath: X damage to a creature or planeswalker; it costs {2} less
/// against a blue permanent and can't be countered.
#[test]
fn torch_breath_deals_x_and_costs_less_against_blue() {
    let s = red(
        Scenario::new()
            .battlefield(P1, &[HILL_GIANT, WIND_DRAKE])
            .hand(P0, &[TORCH_BREATH]),
        2,
    )
    .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let drake = s.find_on_battlefield(P1, &WIND_DRAKE).unwrap();
    // X = 3 against a red/green creature needs {3}{R}: refused with 2 mana.
    assert!(
        try_cast_x(&s, giant, 3).is_err(),
        "no discount against a non-blue creature"
    );
    // X = 2 against the blue Wind Drake needs just {R} ({2} less than
    // {2}{R}); 2 mana is plenty.
    let done = resolve_top(&cast_x(
        &s,
        P0,
        &TORCH_BREATH,
        vec![Target::Object(drake)],
        2,
        Payment::from_pool(),
    ));
    assert!(done.find_in_graveyard(P1, &WIND_DRAKE).is_some());
    let one = resolve_top(&cast_x(
        &s,
        P0,
        &TORCH_BREATH,
        vec![Target::Object(giant)],
        1,
        Payment::from_pool(),
    ));
    assert!(one.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert_eq!(one.object(giant).unwrap().damage, 1);
}

/// Torch Breath at X = 3 on the blue Wind Drake: {3}{R} less {2} is {1}{R},
/// so two mana pay for it.
#[test]
fn torch_breath_discount_is_two_generic() {
    let s = red(
        Scenario::new()
            .battlefield(P1, &[WIND_DRAKE])
            .hand(P0, &[TORCH_BREATH]),
        2,
    )
    .build();
    let drake = s.find_on_battlefield(P1, &WIND_DRAKE).unwrap();
    // {3}{R} less {2} = {1}{R}: two mana pay for X = 3.
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &TORCH_BREATH,
        vec![Target::Object(drake)],
        3,
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &WIND_DRAKE).is_some());
}

/// Torch Breath with this X at `target`, paid from the pool, as a `Result`.
fn try_cast_x(s: &GameState, target: ObjectId, x: u32) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &TORCH_BREATH).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(target)])
            .x(x)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Torch Breath can't be countered.
#[test]
fn torch_breath_cant_be_countered() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .active_player(P0)
        .hand(P0, &[TORCH_BREATH])
        .hand(P1, &[COUNTERSPELL])
        .mana(P0, ManaType::Red, 2)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast_x(
        &s,
        P0,
        &TORCH_BREATH,
        vec![Target::Object(giant)],
        1,
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let spell = s.stack[0].source_object();
    // It can be targeted, but the Counterspell does nothing to it.
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(s.object(giant).unwrap().damage, 1, "Torch Breath resolved");
}

/// Jackhammer: equipped creature gets +2/+0; equip {2}.
#[test]
fn jackhammer_gives_plus_two_power() {
    let s = red(
        Scenario::new().battlefield(P0, &[JACKHAMMER, GRIZZLY_BEARS]),
        2,
    )
    .build();
    let hammer = s.find_on_battlefield(P0, &JACKHAMMER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, hammer, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            hammer,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(2)));
}

/// How many Treasure tokens `player` controls.
fn treasures(s: &GameState, player: PlayerId) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == "Treasure Token")
        .count()
}

/// Runs to the declare attackers decision, attacks P1 with `attackers`, and
/// passes (nobody blocks) to the combat damage step's first priority.
fn attack_unblocked(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, attackers, P1);
    advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    })
}

/// Goldhound: an artifact creature Treasure Dog with first strike and menace;
/// "{T}, Sacrifice this creature: Add one mana of any color."
#[test]
fn goldhound_sacrifices_for_mana() {
    let s = Scenario::new().battlefield(P0, &[GOLDHOUND]).build();
    let dog = s.find_on_battlefield(P0, &GOLDHOUND).unwrap();
    let c = s.characteristics(dog).unwrap();
    assert!(c.has_subtype("Treasure") && c.has_subtype("Dog"));
    assert!(c.has_type(CardType::Artifact));
    assert!(c.has_type(CardType::Creature));
    assert!(s.has_keyword(dog, Keyword::FirstStrike));
    assert!(s.has_keyword(dog, Keyword::Menace));
    let s = (0..6)
        .find_map(|i| activate_for_mana(&s, P0, dog, i, Payment::default(), ManaType::Blue).ok())
        .expect("a mana ability");
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert!(s.find_in_graveyard(P0, &GOLDHOUND).is_some());
}

/// Glittering Stockpile: tapping for {R} puts a stash counter on it.
#[test]
fn glittering_stockpile_counts_stashes() {
    let s = Scenario::new()
        .battlefield(P0, &[GLITTERING_STOCKPILE])
        .build();
    let pile = s.find_on_battlefield(P0, &GLITTERING_STOCKPILE).unwrap();
    assert!(s.characteristics(pile).unwrap().has_subtype("Treasure"));
    let s = activate(&s, P0, pile, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(s.object(pile).unwrap().counter(&named_counter("stash")), 1);
}

/// Glittering Stockpile: sacrificed, it adds X mana of one color, X the
/// stash counters on it.
#[test]
fn glittering_stockpile_sacrifices_for_x_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[GLITTERING_STOCKPILE])
        .counters(P0, &GLITTERING_STOCKPILE, named_counter("stash"), 3)
        .build();
    let pile = s.find_on_battlefield(P0, &GLITTERING_STOCKPILE).unwrap();
    let s = activate_for_mana(&s, P0, pile, 1, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 3);
    assert!(s.find_in_graveyard(P0, &GLITTERING_STOCKPILE).is_some());
}

fn named_counter(name: &str) -> CounterKind {
    CounterKind::Named(name.to_string())
}

/// Hoard Hauler: crewed, it connects and makes a Treasure for each artifact
/// the damaged player controls (its own controller's artifacts don't count).
#[test]
fn hoard_hauler_steals_a_treasure_per_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[HOARD_HAULER, HILL_GIANT, SOL_RING])
        .battlefield(P1, &[SOL_RING, SOL_RING])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let hauler = s.find_on_battlefield(P0, &HOARD_HAULER).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let i = ability_index(&s, hauler, "Crew");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            hauler,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![giant])],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(s.has_keyword(hauler, Keyword::Trample));
    let s = attack_unblocked(&s, &[hauler]);
    assert_eq!(s.player(P1).life, 15);
    let s = resolve_top(&s);
    assert_eq!(treasures(&s, P0), 2);
}

/// Professional Face-Breaker: two creatures connecting make one Treasure.
#[test]
fn professional_face_breaker_makes_one_treasure_per_hit() {
    let s = Scenario::new()
        .battlefield(P0, &[PROFESSIONAL_FACE_BREAKER, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let breaker = s
        .find_on_battlefield(P0, &PROFESSIONAL_FACE_BREAKER)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(breaker, Keyword::Menace));
    let s = attack_unblocked(&s, &[breaker, bears]);
    assert_eq!(s.stack.len(), 1, "one trigger for the group");
    let s = resolve_top(&s);
    assert_eq!(treasures(&s, P0), 1);
    // A blocked creature that deals no damage to the player doesn't make one.
}

/// Professional Face-Breaker: sacrificing a Treasure (Glittering Stockpile is
/// one) exiles the top card, which may be played this turn.
#[test]
fn professional_face_breaker_sacrifices_a_treasure_to_play_a_card() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[PROFESSIONAL_FACE_BREAKER, GLITTERING_STOCKPILE, SOL_RING],
        )
        .library(P0, &[MOUNTAIN, FOREST])
        .build();
    let breaker = s
        .find_on_battlefield(P0, &PROFESSIONAL_FACE_BREAKER)
        .unwrap();
    let pile = s.find_on_battlefield(P0, &GLITTERING_STOCKPILE).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let i = ability_index(&s, breaker, "Sacrifice a Treasure");
    let sacrificing = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::default()
    };
    assert!(
        activate(&s, P0, breaker, i, vec![], sacrificing(ring)).is_err(),
        "Sol Ring isn't a Treasure"
    );
    let s = resolve_top(&activate(&s, P0, breaker, i, vec![], sacrificing(pile)).unwrap());
    assert!(s.find_in_graveyard(P0, &GLITTERING_STOCKPILE).is_some());
    let mountain = exiled(&s, &MOUNTAIN);
    let s = play_exiled_land(&s, mountain);
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
    assert_eq!(
        s.player(P0).library.len(),
        1,
        "only the top card was exiled"
    );
}

/// Pyre-Sledge Arsonist: X is the number of permanents you've sacrificed
/// this turn: none, then two Goldhounds.
#[test]
fn pyre_sledge_arsonist_counts_sacrifices() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[PYRE_SLEDGE_ARSONIST, GOLDHOUND, GOLDHOUND])
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let s = setup();
    let arsonist = s.find_on_battlefield(P0, &PYRE_SLEDGE_ARSONIST).unwrap();
    let i = ability_index(&s, arsonist, "{1}, {T}");
    let none = resolve_top(
        &activate(
            &s,
            P0,
            arsonist,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(none.player(P1).life, 20);
    // Sacrifice both Goldhounds for mana first.
    let mut s = s;
    for dog in s.find_all_on_battlefield(P0, &GOLDHOUND) {
        s = (0..6)
            .find_map(|i| activate_for_mana(&s, P0, dog, i, Payment::default(), ManaType::Red).ok())
            .expect("a mana ability");
    }
    let s = resolve_top(
        &activate(
            &s,
            P0,
            arsonist,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
}

/// Riveteers Initiate: {1}{B/G} gives deathtouch until end of turn; red
/// mana can't pay the hybrid symbol.
#[test]
fn riveteers_initiate_gains_deathtouch_for_black_or_green() {
    let with = |mana: ManaType| {
        Scenario::new()
            .battlefield(P0, &[RIVETEERS_INITIATE])
            .mana(P0, mana, 1)
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    for mana in [ManaType::Black, ManaType::Green] {
        let s = with(mana);
        let initiate = s.find_on_battlefield(P0, &RIVETEERS_INITIATE).unwrap();
        let i = ability_index(&s, initiate, "gains deathtouch");
        assert!(!s.has_keyword(initiate, Keyword::Deathtouch));
        let s = resolve_top(&activate(&s, P0, initiate, i, vec![], Payment::from_pool()).unwrap());
        assert!(s.has_keyword(initiate, Keyword::Deathtouch));
    }
    let s = with(ManaType::Red);
    let initiate = s.find_on_battlefield(P0, &RIVETEERS_INITIATE).unwrap();
    let i = ability_index(&s, initiate, "gains deathtouch");
    assert!(activate(&s, P0, initiate, i, vec![], Payment::from_pool()).is_err());
}

/// Sticky Fingers: enchanted creature has menace and makes a Treasure when
/// it deals combat damage to a player; it enchants creatures only.
#[test]
fn sticky_fingers_grants_menace_and_treasure_making() {
    let s = red(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, MOUNTAIN])
            .hand(P0, &[STICKY_FINGERS])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
        1,
    )
    .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &STICKY_FINGERS,
            vec![Target::Object(mountain)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &STICKY_FINGERS,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(cub, Keyword::Menace));
    let s = attack_unblocked(&s, &[cub]);
    let s = resolve_top(&s);
    assert_eq!(treasures(&s, P0), 1);
}

/// Sticky Fingers: when the enchanted creature dies, draw a card.
#[test]
fn sticky_fingers_draws_when_the_creature_dies() {
    let s = red(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .attached(P0, &STICKY_FINGERS, P0, &BEAR_CUB)
            .hand(P0, &[LIGHTNING_BOLT])
            .unknown_library(P0, 5),
        1,
    )
    .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
}

/// Unlucky Witness: dying exiles the top two cards and lets you play only
/// one of them.
#[test]
fn unlucky_witness_lets_you_play_one_of_two() {
    let s = red(
        Scenario::new()
            .battlefield(P0, &[UNLUCKY_WITNESS])
            .hand(P0, &[LIGHTNING_BOLT])
            .library(P0, &[MOUNTAIN, GRIZZLY_BEARS, FOREST, FOREST])
            .mana(P0, ManaType::Green, 1),
        2,
    )
    .build();
    let witness = s.find_on_battlefield(P0, &UNLUCKY_WITNESS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(witness)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).library.len(), 2);
    let mountain = exiled(&s, &MOUNTAIN);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let s = play_exiled_land(&s, mountain);
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
    assert!(
        cast_from(&s, P0, bears, vec![], Payment::from_pool()).is_err(),
        "only one of the cards"
    );
    // The other way round: the Bears are cast, then the Mountain is unplayable.
    let s = Scenario::new()
        .battlefield(P0, &[UNLUCKY_WITNESS])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[MOUNTAIN, GRIZZLY_BEARS, FOREST, FOREST])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Green, 1)
        .build();
    let witness = s.find_on_battlefield(P0, &UNLUCKY_WITNESS).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(witness)],
        Payment::from_pool(),
    )));
    let mountain = exiled(&s, &MOUNTAIN);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(
        try_play_exiled_land(&s, mountain).is_err(),
        "only one of the cards"
    );
}

/// `card` (in exile) played as P0's land, as a `Result`.
fn try_play_exiled_land(s: &GameState, card: ObjectId) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::play_land(P0, card).build(),
        &ApplyFlags::NONE,
    )
}

/// Witty Roastmaster: another creature entering under your control deals 1
/// damage to each opponent; an opponent's creature doesn't.
#[test]
fn witty_roastmaster_pings_when_your_other_creatures_enter() {
    let s = red(
        Scenario::new()
            .battlefield(P0, &[WITTY_ROASTMASTER])
            .hand(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 1),
        1,
    )
    .build();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[WITTY_ROASTMASTER])
        .hand(P1, &[ORNITHOPTER])
        .build();
    let s = resolve_top(&cast(&s, P1, &ORNITHOPTER, vec![], Payment::default()));
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).life, 20);
}

/// Wrecking Crew: a 4/5 with reach and trample.
#[test]
fn wrecking_crew_has_reach_and_trample() {
    let s = Scenario::new().battlefield(P0, &[WRECKING_CREW]).build();
    let crew = s.find_on_battlefield(P0, &WRECKING_CREW).unwrap();
    assert!(s.has_keyword(crew, Keyword::Reach));
    assert!(s.has_keyword(crew, Keyword::Trample));
    assert_eq!((s.power(crew), s.toughness(crew)), (Some(4), Some(5)));
}

/// Devilish Valet: each other creature entering under your control doubles
/// its power until end of turn.
#[test]
fn devilish_valet_doubles_its_power() {
    let s = Scenario::new()
        .battlefield(P0, &[DEVILISH_VALET])
        .hand(P0, &[ORNITHOPTER, ORNITHOPTER])
        .build();
    let valet = s.find_on_battlefield(P0, &DEVILISH_VALET).unwrap();
    assert!(s.has_keyword(valet, Keyword::Trample));
    assert!(s.has_keyword(valet, Keyword::Haste));
    let enter = |s: &GameState| {
        let thopter = s.find_in_hand(P0, &ORNITHOPTER).unwrap();
        resolve_top(&resolve_top(
            &cast_from(s, P0, thopter, vec![], Payment::default()).unwrap(),
        ))
    };
    let s = enter(&s);
    assert_eq!(s.power(valet), Some(2));
    let s = enter(&s);
    assert_eq!(s.power(valet), Some(4));
    assert_eq!(s.toughness(valet), Some(3));
}

/// Devilish Valet: an opponent's creature, or the Valet itself, doesn't
/// trigger it.
#[test]
fn devilish_valet_ignores_other_entries() {
    let s = red(Scenario::new().hand(P0, &[DEVILISH_VALET]), 3).build();
    let s = resolve_top(&cast(&s, P0, &DEVILISH_VALET, vec![], Payment::from_pool()));
    let valet = s.find_on_battlefield(P0, &DEVILISH_VALET).unwrap();
    assert!(s.stack.is_empty());
    assert_eq!(s.power(valet), Some(1));
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DEVILISH_VALET])
        .hand(P1, &[ORNITHOPTER])
        .build();
    let valet = s.find_on_battlefield(P0, &DEVILISH_VALET).unwrap();
    let s = resolve_top(&cast(&s, P1, &ORNITHOPTER, vec![], Payment::default()));
    assert!(s.stack.is_empty());
    assert_eq!(s.power(valet), Some(1));
}

/// Exhibition Magician: choose a Citizen token or a Treasure.
#[test]
fn exhibition_magician_chooses_a_citizen_or_a_treasure() {
    let enter = |mode: usize| {
        let s = red(Scenario::new().hand(P0, &[EXHIBITION_MAGICIAN]), 3).build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &EXHIBITION_MAGICIAN,
            vec![],
            Payment::from_pool(),
        ));
        assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
        resolve_top(&option(&s, P0, mode))
    };
    let citizen = enter(0);
    assert!(
        citizen
            .find_on_battlefield_named(P0, "Citizen Token")
            .is_some()
    );
    assert_eq!(treasures(&citizen, P0), 0);
    let treasure = enter(1);
    assert_eq!(treasures(&treasure, P0), 1);
    assert!(
        treasure
            .find_on_battlefield_named(P0, "Citizen Token")
            .is_none()
    );
}

/// Urabrask, Heretic Praetor: your upkeep exiles the top card, which you may
/// play this turn.
#[test]
fn urabrask_exiles_and_lets_you_play_your_top_card() {
    let s = Scenario::new()
        .battlefield(P0, &[URABRASK_HERETIC_PRAETOR])
        .library(P0, &[MOUNTAIN, FOREST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    // Turn 3 is P0's again.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let top = s
        .exile
        .iter()
        .copied()
        .find(|id| s.object(*id).is_some_and(|o| o.owner == P0))
        .expect("the top card was exiled at upkeep");
    // The upkeep exile took the Mountain; the draw took the Forest.
    assert_eq!(s.object(top).unwrap().card.name, "Mountain");
    let s = play_exiled_land(&s, top);
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

/// Urabrask, Heretic Praetor: an opponent's draw in their upkeep's turn is
/// replaced once: they exile the top card instead and may play it this turn.
#[test]
fn urabrask_replaces_the_opponents_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[URABRASK_HERETIC_PRAETOR])
        .library(P1, &[PLAINS, ISLAND])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    assert_eq!(s.player(P1).hand.len(), 0, "the draw was replaced");
    let plains = exiled(&s, &PLAINS);
    assert_eq!(s.player(P1).library.len(), 6);
    let played = act(&s, GameAction::play_land(P1, plains).build());
    assert!(played.find_on_battlefield(P1, &PLAINS).is_some());
}

/// Widespread Thieving: casting a multicolored spell makes a Treasure and
/// offers {W}{U}{B}{R}{G} for the hidden card; a mono-colored spell does
/// nothing.
#[test]
fn widespread_thieving_pays_for_the_hidden_card() {
    let setup = || {
        let s = Scenario::new()
            .battlefield(P0, &[MOUNTAIN; 3])
            .hand(P0, &[WIDESPREAD_THIEVING, LIGHTNING_HELIX, GRIZZLY_BEARS])
            .library(
                P0,
                &[FOREST, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
            )
            .unknown_library(P1, 5)
            .build();
        let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
        let forest = find_in_library(&s, P0, &FOREST).unwrap();
        let s = resolve_top(&resolve_top(&cast(
            &s,
            P0,
            &WIDESPREAD_THIEVING,
            vec![],
            Payment::tap(&mountains),
        )));
        let s = choose(&s, P0, vec![forest]);
        // R, W for the Helix and a full set of five colors for the trigger.
        let mut s = s;
        for mana in [
            ManaType::White,
            ManaType::White,
            ManaType::Blue,
            ManaType::Black,
            ManaType::Red,
            ManaType::Red,
            ManaType::Green,
        ] {
            s.players[0].mana_pool.add(mana, 1);
        }
        s
    };
    let cast_helix = |s: &GameState| {
        resolve_top(&cast(
            s,
            P0,
            &LIGHTNING_HELIX,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ))
    };
    // Paid: the Treasure, then the hidden Forest is played.
    let s = cast_helix(&setup());
    assert_eq!(treasures(&s, P0), 1);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    // Declined: the Treasure only.
    let s = cast_helix(&setup());
    let s = pay(&s, P0, None);
    assert_eq!(treasures(&s, P0), 1);
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
    // A mono-colored spell doesn't trigger it.
    let s = cast(&setup(), P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

/// Arcane Bombardment: your first instant or sorcery each turn exiles one at
/// random from your graveyard and lets you cast its copy for free; the
/// second one does nothing.
#[test]
fn arcane_bombardment_casts_a_copy_of_the_exiled_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCANE_BOMBARDMENT])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .hand(P0, &[SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = cast_from(
        &s,
        P0,
        shock,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(s.stack.len(), 2, "the spell and the trigger");
    let mut s = resolve_top(&s);
    assert!(exiled_present(&s, &LIGHTNING_BOLT));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastOneOfCopies { copies, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a copy to cast, got {:?}", s.pending);
    };
    s = cast_from(&s, P0, copies[0], vec![Target::Player(P1)], free()).unwrap();
    // Offered again: the one cast is the only one, so nothing is left.
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P1).life, 20 - 3 - 2);
    // The second instant this turn: no trigger.
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = cast_from(
        &s,
        P0,
        shock,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(s.stack.len(), 1);
}

/// Whether a card with this oracle id is in exile.
fn exiled_present(s: &GameState, card: &OracleId) -> bool {
    s.exile.iter().any(|id| {
        s.object(*id)
            .is_some_and(|o| o.card.oracle_id.as_ref() == Some(card))
    })
}

/// Arcane Bombardment: the copies need not be cast, and with nothing in the
/// graveyard it exiles nothing.
#[test]
fn arcane_bombardment_copies_can_be_declined() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCANE_BOMBARDMENT])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = cast_from(
        &s,
        P0,
        shock,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastOneOfCopies { .. },
            ..
        })
    ));
    // Declined: the copy ceases to exist, the Bolt stays exiled.
    let s = option(&s, P0, 0);
    assert!(s.pending.is_none());
    assert_eq!(s.stack.len(), 1, "just the Shock");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18, "only the Shock hit");
    assert!(exiled_present(&s, &LIGHTNING_BOLT));
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none());
    // Nothing to exile: the trigger just resolves.
    let s = Scenario::new()
        .battlefield(P0, &[ARCANE_BOMBARDMENT])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = cast_from(
        &s,
        P0,
        shock,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    assert!(s.exile.is_empty());
}
