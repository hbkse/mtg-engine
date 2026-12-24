//! Jumpstart 2022 (J22): black cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// How many permanents called `name` the player controls.
fn count_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

// ----- Tivash, Gloom Summoner --------------------------------------------------------------

/// All the life gained this turn counts, whatever was lost, and it's all or
/// nothing.
#[test]
fn tivash_trades_life_for_a_demon() {
    let s = Scenario::new()
        .battlefield(P0, &[TIVASH_GLOOM_SUMMONER])
        .hand(P0, &[ANGELS_MERCY, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = play(&s, P0, &ANGELS_MERCY, vec![]);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
    assert_eq!(s.player(P0).life, 24);
    let s = through_end_step(&s);
    let paid = pay(&s, P0, Some(Payment::default()));
    assert_eq!(paid.player(P0).life, 17);
    let demon = paid
        .permanents()
        .find(|o| o.card.name == "Demon Token")
        .unwrap()
        .id;
    assert_eq!(pt(&paid, demon), (7, 7));
    assert!(paid.has_keyword(demon, Keyword::Flying));
    let declined = pay(&s, P0, None);
    assert_eq!(declined.player(P0).life, 24);
    assert_eq!(count_named(&declined, P0, "Demon Token"), 0);
}

/// No life gained before the end step, no trigger.
#[test]
fn tivash_needs_life_gained() {
    let s = Scenario::new()
        .battlefield(P0, &[TIVASH_GLOOM_SUMMONER])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty());
}

/// +1/+1 counters on a permanent.
fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// The position with priority in the active player's end step.
fn at_end_step(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.step == Step::End && (s.pending.is_some() || !s.stack.is_empty())
    })
}

/// Ashcoat of the Shadow Swarm: as it attacks, the other Rats you control
/// (not Ashcoat, not other creatures, not an opponent's Rats) get +X/+X for
/// the Rats you control as the ability resolves.
#[test]
fn ashcoat_pumps_the_other_rats_as_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                ASHCOAT_OF_THE_SHADOW_SWARM,
                TYPHOID_RATS,
                RUIN_RAT,
                BEAR_CUB,
            ],
        )
        .battlefield(P1, &[TYPHOID_RATS])
        .build();
    let ashcoat = bf(&s, P0, &ASHCOAT_OF_THE_SHADOW_SWARM);
    let s = resolve_top(&attack(&s, P0, &[ashcoat], P1));
    assert_eq!(pt(&s, ashcoat), (3, 4));
    assert_eq!(pt(&s, bf(&s, P0, &TYPHOID_RATS)), (4, 4));
    assert_eq!(pt(&s, bf(&s, P0, &BEAR_CUB)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P1, &TYPHOID_RATS)), (1, 1));
}

/// Ashcoat of the Shadow Swarm triggers as it blocks, once.
#[test]
fn ashcoat_pumps_the_other_rats_as_it_blocks() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ASHCOAT_OF_THE_SHADOW_SWARM, TYPHOID_RATS])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let ashcoat = bf(&s, P0, &ASHCOAT_OF_THE_SHADOW_SWARM);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = to_declare_blockers(&attack(&s, P1, &[bear], P0));
    let s = block(&s, P0, ashcoat, bear);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, bf(&s, P0, &TYPHOID_RATS)), (3, 3));
}

/// Ashcoat of the Shadow Swarm: four cards milled let you return up to two
/// Rat creature cards, a milled one among them; declining returns nothing.
#[test]
fn ashcoat_mills_four_to_return_two_rats() {
    let s = Scenario::new()
        .battlefield(P0, &[ASHCOAT_OF_THE_SHADOW_SWARM])
        .graveyard(P0, &[TYPHOID_RATS, BEAR_CUB])
        .library(P0, &[RUIN_RAT, FOREST, FOREST, FOREST, FOREST])
        .build();
    let asked = resolve_top(&at_end_step(&s));
    let declined = option(&asked, P0, 1);
    assert!(declined.pending.is_none() && declined.stack.is_empty());
    assert_eq!(declined.player(P0).library.len(), 5);
    assert!(declined.player(P0).hand.is_empty());

    let s = option(&asked, P0, 0);
    assert_eq!(s.player(P0).library.len(), 1);
    let milled = s.find_in_graveyard(P0, &RUIN_RAT).unwrap();
    let old = s.find_in_graveyard(P0, &TYPHOID_RATS).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let not_a_rat = GameAction::ChooseObjects {
        player: P0,
        objects: vec![bear],
    };
    assert!(apply(&s, not_a_rat, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![milled, old]);
    assert!(s.find_in_hand(P0, &RUIN_RAT).is_some());
    assert!(s.find_in_hand(P0, &TYPHOID_RATS).is_some());
}

/// Ashcoat of the Shadow Swarm: rule 701.17b: with three cards left you
/// can't choose to mill four, so nothing comes back.
#[test]
fn ashcoat_cannot_mill_four_of_three() {
    let s = Scenario::new()
        .battlefield(P0, &[ASHCOAT_OF_THE_SHADOW_SWARM])
        .graveyard(P0, &[TYPHOID_RATS])
        .library(P0, &[FOREST, FOREST, FOREST])
        .build();
    let s = resolve_top(&at_end_step(&s));
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.player(P0).library.len(), 3);
    assert!(s.find_in_graveyard(P0, &TYPHOID_RATS).is_some());
}

/// Conductor of Cacophony enters with two counters; each removed deals 1 to
/// every other creature and both players, itself spared.
#[test]
fn conductor_of_cacophony_damages_everything_else() {
    let s = pool_for(Scenario::new(), P0, "{3}{B}{B}")
        .hand(P0, &[CONDUCTOR_OF_CACOPHONY])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[TYPHOID_RATS])
        .build();
    let s = play(&s, P0, &CONDUCTOR_OF_CACOPHONY, vec![]);
    let demon = bf(&s, P0, &CONDUCTOR_OF_CACOPHONY);
    assert_eq!(plus(&s, demon), 2);
    let s = use_ability(&s, P0, &CONDUCTOR_OF_CACOPHONY, "Remove a", vec![]).unwrap();
    assert_eq!(plus(&s, demon), 1);
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 19));
    assert_eq!(s.object(demon).unwrap().damage, 0);
    assert_eq!(s.object(bf(&s, P0, &BEAR_CUB)).unwrap().damage, 1);
    assert!(s.find_on_battlefield(P1, &TYPHOID_RATS).is_none());
}

/// Conductor of Cacophony without a counter can't pay the cost.
#[test]
fn conductor_of_cacophony_needs_a_counter() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[CONDUCTOR_OF_CACOPHONY])
        .build();
    assert!(use_ability(&s, P0, &CONDUCTOR_OF_CACOPHONY, "Remove a", vec![]).is_err());
}

/// Creeping Bloodsucker: 1 damage to the opponent and as much life for you.
#[test]
fn creeping_bloodsucker_drains_each_upkeep() {
    let s = at_upkeep_of(Scenario::new().battlefield(P0, &[CREEPING_BLOODSUCKER]), P0);
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
}

/// P0's Disciple of Perdition dies to P0's own Shock with `life` life: the
/// position where its trigger chooses a mode.
fn disciple_dies(life: i32) -> GameState {
    let s = pool_for(Scenario::new(), P0, "{R}")
        .life(P0, life)
        .battlefield(P0, &[DISCIPLE_OF_PERDITION])
        .hand(P0, &[LIGHTNING_BOLT])
        .graveyard(P1, &[FOREST, BEAR_CUB])
        .unknown_library(P0, 3)
        .build();
    let disciple = bf(&s, P0, &DISCIPLE_OF_PERDITION);
    play(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(disciple)])
}

/// Disciple of Perdition: either mode, and only one, at any other life
/// total.
#[test]
fn disciple_of_perdition_chooses_one() {
    let s = disciple_dies(20);
    let draw = resolve_top(&option(&s, P0, 0));
    assert_eq!(draw.player(P0).life, 19);
    assert_eq!(draw.player(P0).hand.len(), 1);
    assert_eq!(draw.player(P1).graveyard.len(), 2);

    let exile = option(&s, P0, 1);
    let exile = if exile.pending.is_some() {
        choose_targets(&exile, P0, vec![Target::Player(P1)])
    } else {
        exile
    };
    let exile = resolve_top(&exile);
    assert!(exile.player(P1).graveyard.is_empty());
    assert_eq!((exile.player(P0).life, exile.player(P1).life), (20, 19));
    assert!(exile.player(P0).hand.is_empty());
}

/// Disciple of Perdition: at exactly 13 life you may choose both, or stop at
/// one.
#[test]
fn disciple_of_perdition_may_choose_both_at_thirteen() {
    let s = disciple_dies(13);
    let s = option(&s, P0, 0);
    assert!(
        matches!(s.pending, Some(Decision::TriggerMode { .. })),
        "a second mode is offered: {:?}",
        s.pending
    );
    let both = option(&s, P0, 1);
    let both = if both.pending.is_some() {
        choose_targets(&both, P0, vec![Target::Player(P1)])
    } else {
        both
    };
    let both = resolve_top(&both);
    assert_eq!((both.player(P0).life, both.player(P1).life), (12, 19));
    assert_eq!(both.player(P0).hand.len(), 1);
    assert!(both.player(P1).graveyard.is_empty());
}

/// Ossuary Rats deals damage equal to the creature cards in your graveyard,
/// only to an opponent's creature or planeswalker.
#[test]
fn ossuary_rats_counts_dead_creatures() {
    let s = pool_for(Scenario::new(), P0, "{5}{B}")
        .hand(P0, &[OSSUARY_RATS])
        .graveyard(P0, &[BEAR_CUB, TYPHOID_RATS, FOREST])
        .graveyard(P1, &[BEAR_CUB])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[HILL_GIANT, JACE_BELEREN])
        .build();
    let s = play(&s, P0, &OSSUARY_RATS, vec![]);
    let mine = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(bf(&s, P0, &HILL_GIANT))],
    };
    assert!(apply(&s, mine, &ApplyFlags::NONE).is_err());
    let giant = bf(&s, P1, &HILL_GIANT);
    let hit = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert_eq!(hit.object(giant).unwrap().damage, 2);
    let jace = bf(&s, P1, &JACE_BELEREN);
    let hit = resolve_top(&choose_targets(&s, P0, vec![Target::Object(jace)]));
    assert_eq!(hit.object(jace).unwrap().counter(&CounterKind::Loyalty), 1);
}

/// Rodolf Duskbringer: gaining life makes it indestructible, and at your end
/// step {1}{W/B} returns a creature card with mana value at most the life
/// gained this turn, whatever was lost.
#[test]
fn rodolf_returns_a_creature_for_the_life_gained() {
    let s = pool_for(Scenario::new(), P0, "{W}")
        .battlefield(P0, &[RODOLF_DUSKBRINGER, SWAMP, SWAMP])
        .hand(P0, &[HEALING_SALVE])
        .graveyard(P0, &[HILL_GIANT, BEAR_CUB])
        .build();
    let rodolf = bf(&s, P0, &RODOLF_DUSKBRINGER);
    let s = cast_mode(
        &s,
        P0,
        &HEALING_SALVE,
        vec![Target::Player(P0)],
        Payment::from_pool(),
        Some(0),
    );
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).life, 23);
    assert!(s.has_keyword(rodolf, Keyword::Indestructible));
    let asked = resolve_top(&at_end_step(&s));
    let declined = pay(&asked, P0, None);
    assert!(declined.pending.is_none() && declined.stack.is_empty());

    let lands: Vec<ObjectId> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| *id != rodolf)
        .collect();
    let s = pay(&asked, P0, Some(Payment::tap(&lands)));
    // The Hill Giant costs {3}{R}: mana value 4.
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let too_big = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(giant)],
    };
    assert!(apply(&s, too_big, &ApplyFlags::NONE).is_err());
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(bear)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Skullslither Worm: an opponent with a card discards; one with an empty
/// hand gives it two +1/+1 counters.
#[test]
fn skullslither_worm_grows_if_the_opponent_cannot_discard() {
    let position = |cards: usize| {
        let s = pool_for(Scenario::new(), P0, "{3}{B}")
            .hand(P0, &[SKULLSLITHER_WORM])
            .unknown_hand(P1, cards)
            .build();
        resolve_top(&play(&s, P0, &SKULLSLITHER_WORM, vec![]))
    };
    let discarded = position(1);
    assert!(discarded.player(P1).hand.is_empty());
    assert_eq!(plus(&discarded, bf(&discarded, P0, &SKULLSLITHER_WORM)), 0);
    let grown = position(0);
    assert_eq!(plus(&grown, bf(&grown, P0, &SKULLSLITHER_WORM)), 2);
}

/// Termination Facilitator: a creature an opponent controls with a bounty
/// counter is destroyed once it's dealt damage; without one it isn't.
#[test]
fn termination_facilitator_destroys_a_damaged_bounty() {
    let s = pool_for(Scenario::new(), P0, "{R}{R}")
        .battlefield(P0, &[TERMINATION_FACILITATOR])
        .battlefield(P1, &[SERRA_ANGEL, COLOSSAL_DREADMAW])
        .hand(P0, &[SHOCK, SHOCK])
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let dreadmaw = bf(&s, P1, &COLOSSAL_DREADMAW);
    let s = use_ability(
        &s,
        P0,
        &TERMINATION_FACILITATOR,
        "Put a bounty",
        vec![Target::Object(angel)],
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = play(&s, P0, &SHOCK, vec![Target::Object(dreadmaw)]);
    assert!(s.stack.is_empty());
    let s = play(&s, P0, &SHOCK, vec![Target::Object(angel)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &COLOSSAL_DREADMAW).is_some());
}

/// Termination Facilitator: only as a sorcery, and a planeswalker can have
/// a bounty too; your own permanents aren't destroyed.
#[test]
fn termination_facilitator_covers_planeswalkers_not_yours() {
    let s = pool_for(Scenario::new(), P0, "{R}")
        .battlefield(P0, &[TERMINATION_FACILITATOR, SERRA_ANGEL])
        .battlefield(P1, &[CHANDRA_NALAAR])
        .counters(P0, &SERRA_ANGEL, CounterKind::Named("bounty".into()), 1)
        .counters(P1, &CHANDRA_NALAAR, CounterKind::Named("bounty".into()), 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let chandra = bf(&s, P1, &CHANDRA_NALAAR);
    let on_mine = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(angel)]);
    assert!(on_mine.stack.is_empty());
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(chandra)],
        Payment::from_pool(),
    );
    assert!(
        use_ability(
            &s,
            P0,
            &TERMINATION_FACILITATOR,
            "Put a bounty",
            vec![Target::Object(angel)]
        )
        .is_err(),
        "only as a sorcery"
    );
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &CHANDRA_NALAAR).is_none());
}
