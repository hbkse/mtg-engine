//! Marvel's Spider-Man (SPM) black cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Alien Symbiosis: "+1/+1, menace, a Symbiote in addition to its other
/// types. You may cast this card from your graveyard by discarding a card
/// in addition to paying its other costs."
#[test]
fn alien_symbiosis_is_cast_from_the_graveyard_by_discarding() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, SWAMP, BEAR_CUB])
        .graveyard(P0, &[ALIEN_SYMBIOSIS])
        .hand(P0, &[SERRA_ANGEL])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let aura = s.find_in_graveyard(P0, &ALIEN_SYMBIOSIS).unwrap();
    let target = vec![Target::Object(bear)];
    assert!(
        cast_from(&s, P0, aura, target.clone(), Payment::tap(&swamps)).is_err(),
        "a card must be discarded"
    );
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    let s = cast_from(
        &s,
        P0,
        aura,
        target,
        Payment {
            additional: vec![AdditionalCost::Discard(angel)],
            ..Payment::tap(&swamps)
        },
    )
    .unwrap();
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.toughness(bear), Some(3));
    assert!(s.has_keyword(bear, Keyword::Menace));
    let bear_card = s.characteristics_arc(bear).unwrap();
    assert!(bear_card.subtypes.iter().any(|t| t == "Symbiote"));
    assert!(bear_card.subtypes.iter().any(|t| t == "Bear"));
}

/// Sandman's Quicksand: "All creatures get -2/-2 until end of turn. If
/// this spell's mayhem cost was paid, creatures your opponents control get
/// -2/-2 until end of turn instead."
#[test]
fn sandmans_quicksand_spares_your_creatures_with_mayhem() {
    let s = Scenario::new()
        .permanent(P0, discarder())
        .battlefield(P0, &[SWAMP; 4])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[SANDMANS_QUICKSAND])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    // Cast normally: every creature gets -2/-2.
    let normal = resolve_top(&cast(
        &s,
        P0,
        &SANDMANS_QUICKSAND,
        vec![],
        Payment::tap(&swamps[..3]),
    ));
    assert!(normal.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(normal.find_on_battlefield(P1, &BEAR_CUB).is_none());
    // Discarded, then cast for its mayhem cost: only theirs.
    let card = s.find_in_hand(P0, &SANDMANS_QUICKSAND).unwrap();
    let s = discard_for_life(&s, card);
    let card = s.find_in_graveyard(P0, &SANDMANS_QUICKSAND).unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Mayhem),
            ..Payment::tap(&swamps)
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

/// The Soul Stone: its ∞ ability works only once it's harnessed (rules
/// 701.64a, 702.186b); harnessing costs {6}{B}, {T} and exiling a creature
/// you control. Harnessed, it returns a creature card from your graveyard at
/// the beginning of your upkeep.
#[test]
fn the_soul_stone_reanimates_once_harnessed() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_SOUL_STONE, BEAR_CUB])
        .graveyard(P0, &[SAVANNAH_LIONS])
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
        .mana(P0, ManaType::Black, 7)
        .build();
    let stone = s.find_on_battlefield(P0, &THE_SOUL_STONE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let upkeep = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::Upkeep
                || matches!(s.pending, Some(Decision::TriggerTargets { .. }))
        })
    };

    // Not harnessed: nothing at the beginning of the next upkeep.
    let unharnessed = upkeep(&advance_until(&s, |s| s.turn.active_player == P1));
    assert!(unharnessed.pending.is_none());
    assert!(unharnessed.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());

    let s = resolve_top(
        &activate(
            &s,
            P0,
            stone,
            2,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Exile(bear)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(s.object(stone).unwrap().harnessed);
    exiled(&s, &BEAR_CUB);
    let s = upkeep(&advance_until(&s, |s| s.turn.active_player == P1));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(lions)]));
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
}

/// Gwenom, Remorseless: "Whenever Gwenom attacks, until end of turn, you
/// may look at the top card of your library any time and you may play
/// cards from the top of your library. If you cast a spell this way, pay
/// life equal to its mana value rather than pay its mana cost."
#[test]
fn gwenom_lets_you_play_from_the_top_of_your_library_for_life() {
    let s = Scenario::new()
        .battlefield(P0, &[GWENOM_REMORSELESS])
        .library(P0, &[LIGHTNING_BOLT, FOREST, FOREST])
        .step(Step::DeclareAttackers)
        .build();
    let top = s.player(P0).library[0];
    assert!(
        cast_from(
            &s,
            P0,
            top,
            vec![Target::Player(P1)],
            Payment {
                alternative: Some(AlternativeCost::LifeEqualToManaValue),
                ..Payment::default()
            }
        )
        .is_err(),
        "not before it attacks"
    );
    let gwenom = s.find_on_battlefield(P0, &GWENOM_REMORSELESS).unwrap();
    let s = resolve_top(&attack(&s, P0, &[gwenom], P1));

    let s = cast_from(
        &s,
        P0,
        top,
        vec![Target::Player(P1)],
        Payment {
            alternative: Some(AlternativeCost::LifeEqualToManaValue),
            ..Payment::default()
        },
    )
    .unwrap();

    assert_eq!(s.player(P0).life, 19, "paid 1 life for Lightning Bolt");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    // The next card, a land, may be played from the top too (in a main
    // phase, rule 305.1).
    let main = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let forest = main.player(P0).library[0];
    let main = apply(
        &main,
        GameAction::play_land(P0, forest).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(main.find_on_battlefield(P0, &FOREST).is_some());
}

/// Player 0 casts a Lightning Bolt from their hand at `target`, paid from
/// the pool, and it resolves.
fn bolt(s: &GameState, target: ObjectId) -> GameState {
    resolve_top(&cast(
        s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(target)],
        Payment::from_pool(),
    ))
}

/// Answers a pending trigger-target choice, if the engine asks for one.
fn targets(s: &GameState, targets: Vec<Target>) -> GameState {
    match s.pending {
        Some(Decision::TriggerTargets { .. }) => choose_targets(s, P0, targets),
        _ => s.clone(),
    }
}

/// The +1/+1 counters on `id`.
fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Agent Venom: "Whenever another nontoken creature you control dies, you
/// draw a card and lose 1 life." Not for a token or an opponent's creature.
#[test]
fn agent_venom_draws_when_another_nontoken_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[AGENT_VENOM, BEAR_CUB])
        .permanent(
            P0,
            cards::token(&cards::token_ids::SPIDER_2_1_GREEN).unwrap(),
        )
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[LIGHTNING_BOLT; 3])
        .library(P0, &[FOREST; 3])
        .mana(P0, ManaType::Red, 3)
        .build();
    let venom = s.find_on_battlefield(P0, &AGENT_VENOM).unwrap();
    assert!(s.has_keyword(venom, Keyword::Flash));
    assert!(s.has_keyword(venom, Keyword::Menace));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = bolt(&s, bear);
    assert_eq!(s.stack.len(), 1, "the draw trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 3, "two Bolts and the drawn card");
    assert_eq!(s.player(P0).life, 19);

    let spider = s.find_on_battlefield_named(P0, "Spider Token").unwrap();
    let s = bolt(&s, spider);
    assert!(s.stack.is_empty(), "a token doesn't count");
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = bolt(&s, lions);
    assert!(s.stack.is_empty(), "an opponent's creature doesn't count");
    assert_eq!(s.player(P0).life, 19);
}

/// Common Crook: "When this creature dies, create a Treasure token."
#[test]
fn common_crook_leaves_a_treasure() {
    let s = Scenario::new()
        .battlefield(P0, &[COMMON_CROOK])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let crook = s.find_on_battlefield(P0, &COMMON_CROOK).unwrap();
    let s = resolve_top(&bolt(&s, crook));
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
}

/// Inner Demons Gangsters: "Discard a card: +1/+0 and menace until end of
/// turn. Activate only as a sorcery."
#[test]
fn inner_demons_gangsters_discards_for_menace_at_sorcery_speed() {
    let setup = |step: Step| {
        Scenario::new()
            .battlefield(P0, &[INNER_DEMONS_GANGSTERS])
            .hand(P0, &[FOREST])
            .step(step)
            .build()
    };
    let s = setup(Step::PrecombatMain);
    let gangsters = s.find_on_battlefield(P0, &INNER_DEMONS_GANGSTERS).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let index = ability_index(&s, gangsters, "Discard a card");
    let discard = Payment {
        additional: vec![AdditionalCost::Discard(forest)],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, gangsters, index, vec![], discard.clone()).unwrap());
    assert_eq!(s.power(gangsters), Some(4));
    assert_eq!(s.toughness(gangsters), Some(4));
    assert!(s.has_keyword(gangsters, Keyword::Menace));
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());

    let combat = setup(Step::BeginningOfCombat);
    let gangsters = combat
        .find_on_battlefield(P0, &INNER_DEMONS_GANGSTERS)
        .unwrap();
    let forest = combat.find_in_hand(P0, &FOREST).unwrap();
    let discard = Payment {
        additional: vec![AdditionalCost::Discard(forest)],
        ..Payment::default()
    };
    assert!(activate(&combat, P0, gangsters, index, vec![], discard).is_err());
}

/// Merciless Enforcers: "{3}{B}: 1 damage to each opponent", and its
/// lifelink gains life for that damage (rule 702.15b).
#[test]
fn merciless_enforcers_pings_each_opponent_with_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[MERCILESS_ENFORCERS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let enforcers = s.find_on_battlefield(P0, &MERCILESS_ENFORCERS).unwrap();
    let index = ability_index(&s, enforcers, "each opponent");
    let s = resolve_top(&activate(&s, P0, enforcers, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

/// Morlun, Devourer of Spiders: enters with X +1/+1 counters and deals X
/// damage to target opponent (with lifelink).
#[test]
fn morlun_enters_with_x_counters_and_deals_x() {
    let s = Scenario::new()
        .hand(P0, &[MORLUN_DEVOURER_OF_SPIDERS])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &MORLUN_DEVOURER_OF_SPIDERS,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let morlun = s
        .find_on_battlefield(P0, &MORLUN_DEVOURER_OF_SPIDERS)
        .unwrap();
    assert_eq!(plus(&s, morlun), 3);
    assert_eq!(s.power(morlun), Some(5));
    let s = resolve_top(&targets(&s, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23, "lifelink");
}

/// Risky Research: surveil 2, then draw two cards, and lose 2 life.
#[test]
fn risky_research_surveils_then_draws() {
    let s = Scenario::new()
        .hand(P0, &[RISKY_RESEARCH])
        .library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &RISKY_RESEARCH, vec![], Payment::from_pool()));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Surveil { looked, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a surveil, got {:?}", s.pending);
    };
    assert_eq!(looked.len(), 2);
    let s = choose(&s, P0, vec![looked[0]]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
    assert_eq!(s.player(P0).life, 18);
}

/// Scorpion's Sting: target creature gets -3/-3 until end of turn.
#[test]
fn scorpions_sting_shrinks_a_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SCORPIONS_STING])
        .mana(P0, ManaType::Black, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SCORPIONS_STING,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(angel), Some(1));
    assert_eq!(s.toughness(angel), Some(1));
}

/// Swarm, Being of Bees: a flash flier with mayhem {B}, cast from the
/// graveyard for {B} after it's discarded.
#[test]
fn swarm_being_of_bees_is_cast_for_its_mayhem_cost() {
    let s = Scenario::new()
        .permanent(P0, discarder())
        .hand(P0, &[SWARM_BEING_OF_BEES])
        .mana(P0, ManaType::Black, 1)
        .build();
    let card = s.find_in_hand(P0, &SWARM_BEING_OF_BEES).unwrap();
    let s = discard_for_life(&s, card);
    let card = s.find_in_graveyard(P0, &SWARM_BEING_OF_BEES).unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Mayhem),
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    let swarm = s.find_on_battlefield(P0, &SWARM_BEING_OF_BEES).unwrap();
    assert!(s.has_keyword(swarm, Keyword::Flying));
    assert!(s.has_keyword(swarm, Keyword::Flash));
}

/// Venomized Cat: deathtouch; mills two as it enters.
#[test]
fn venomized_cat_mills_two() {
    let s = Scenario::new()
        .hand(P0, &[VENOMIZED_CAT])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &VENOMIZED_CAT,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(s.player(P0).library.len(), 1);
    let cat = s.find_on_battlefield(P0, &VENOMIZED_CAT).unwrap();
    assert!(s.has_keyword(cat, Keyword::Deathtouch));
}

/// Villainous Wrath: the opponent loses life for each creature they
/// control, then every creature is destroyed.
#[test]
fn villainous_wrath_drains_then_destroys_all() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS, SERRA_ANGEL])
        .hand(P0, &[VILLAINOUS_WRATH])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VILLAINOUS_WRATH,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.permanents().count(), 0);
}

/// Tombstone, Career Criminal: returns a Villain card from the graveyard
/// as he enters, and Villain spells cost {1} less.
#[test]
fn tombstone_returns_a_villain_and_makes_villains_cheaper() {
    let s = Scenario::new()
        .hand(P0, &[TOMBSTONE_CAREER_CRIMINAL])
        .graveyard(P0, &[COMMON_CROOK, BEAR_CUB])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TOMBSTONE_CAREER_CRIMINAL,
        vec![],
        Payment::from_pool(),
    ));
    let crook = s.find_in_graveyard(P0, &COMMON_CROOK).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bear)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not a Villain"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(crook)]));
    assert!(s.find_in_hand(P0, &COMMON_CROOK).is_some());
    // {1}{B} less {1}: the one Swamp's worth left pays for it.
    let s = cast(&s, P0, &COMMON_CROOK, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &COMMON_CROOK).is_some());
}

/// Venom's Hunger: {2} less with a Villain; destroys a creature and gains 2.
#[test]
fn venoms_hunger_costs_less_with_a_villain() {
    let setup = |villain: bool| {
        let mut b = Scenario::new()
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[VENOMS_HUNGER])
            .mana(P0, ManaType::Black, 3);
        if villain {
            b = b.battlefield(P0, &[COMMON_CROOK]);
        }
        b.build()
    };
    let s = setup(false);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &VENOMS_HUNGER,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err(),
        "{{4}}{{B}} without a Villain"
    );
    let s = setup(true);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VENOMS_HUNGER,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(s.player(P0).life, 22);
}

/// The Spot's Portal: the creature goes to the bottom of its owner's
/// library; you lose 2 life unless you control a Villain.
#[test]
fn the_spots_portal_bottoms_a_creature() {
    let setup = |villain: bool| {
        let mut b = Scenario::new()
            .battlefield(P1, &[SERRA_ANGEL])
            .library(P1, &[FOREST, FOREST])
            .hand(P0, &[THE_SPOTS_PORTAL])
            .mana(P0, ManaType::Black, 3);
        if villain {
            b = b.battlefield(P0, &[COMMON_CROOK]);
        }
        b.build()
    };
    for villain in [false, true] {
        let s = setup(villain);
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &THE_SPOTS_PORTAL,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        ));
        let bottom = *s.player(P1).library.last().unwrap();
        assert_eq!(
            s.object(bottom).unwrap().card.oracle_id.as_ref(),
            Some(&SERRA_ANGEL)
        );
        assert_eq!(s.player(P0).life, if villain { 20 } else { 18 });
    }
}

/// Advances to the first point something asks player 0 or a trigger is on
/// the stack, or the given step.
fn until_trigger_or(s: &GameState, step: Step) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
            || !s.stack.is_empty()
            || s.turn.step == step
    })
}

/// Scorpion, Seething Striker: at the beginning of your end step, if a
/// creature died this turn, target creature you control connives; no
/// death, no trigger.
#[test]
fn scorpion_connives_at_end_step_if_a_creature_died() {
    let setup = |died: bool| {
        Scenario::new()
            .battlefield(P0, &[SCORPION_SEETHING_STRIKER, BEAR_CUB])
            .library(P0, &[SERRA_ANGEL])
            .step(Step::PostcombatMain)
            .creature_died_this_turn(died)
            .build()
    };
    let s = setup(true);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = until_trigger_or(&s, Step::End);
    assert_eq!(s.turn.step, Step::End);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    // Drew the Angel and discarded it (the only card): a nonland card.
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    assert_eq!(plus(&s, bear), 1);

    let s = until_trigger_or(&setup(false), Step::End);
    assert!(
        s.stack.is_empty() && s.pending.is_none(),
        "no creature died: no trigger"
    );
    let s = setup(false);
    let scorpion = s
        .find_on_battlefield(P0, &SCORPION_SEETHING_STRIKER)
        .unwrap();
    assert!(s.has_keyword(scorpion, Keyword::Deathtouch));
}

/// Prison Break: returns a creature card with an additional +1/+1
/// counter; castable for its mayhem cost {3}{B} after being discarded.
#[test]
fn prison_break_returns_a_creature_with_a_counter_and_has_mayhem() {
    let s = Scenario::new()
        .graveyard(P0, &[SERRA_ANGEL])
        .hand(P0, &[PRISON_BREAK])
        .mana(P0, ManaType::Black, 5)
        .build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PRISON_BREAK,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert_eq!(plus(&s, angel), 1);

    let s = Scenario::new()
        .permanent(P0, discarder())
        .graveyard(P0, &[SERRA_ANGEL])
        .hand(P0, &[PRISON_BREAK])
        .mana(P0, ManaType::Black, 4)
        .build();
    let card = s.find_in_hand(P0, &PRISON_BREAK).unwrap();
    let s = discard_for_life(&s, card);
    let card = s.find_in_graveyard(P0, &PRISON_BREAK).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![Target::Object(angel)],
        Payment {
            alternative: Some(AlternativeCost::Mayhem),
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

/// Venom, Evil Unleashed: from the graveyard, {2}{B} and exiling it puts
/// two +1/+1 counters on a creature, which gains deathtouch; only as a
/// sorcery.
#[test]
fn venom_evil_unleashed_empowers_a_creature_from_the_graveyard() {
    let setup = |step: Step| {
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .graveyard(P0, &[VENOM_EVIL_UNLEASHED])
            .mana(P0, ManaType::Black, 3)
            .step(step)
            .build()
    };
    let s = setup(Step::PrecombatMain);
    let venom = s.find_in_graveyard(P0, &VENOM_EVIL_UNLEASHED).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, venom, "Exile this card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            venom,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(plus(&s, bear), 2);
    assert!(s.has_keyword(bear, Keyword::Deathtouch));
    exiled(&s, &VENOM_EVIL_UNLEASHED);

    let combat = setup(Step::BeginningOfCombat);
    let venom = combat.find_in_graveyard(P0, &VENOM_EVIL_UNLEASHED).unwrap();
    let bear = combat.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        activate(
            &combat,
            P0,
            venom,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Spider-Man Noir: a creature attacking alone gets a +1/+1 counter, then
/// its controller surveils X, X the counters on it; two attackers, no
/// trigger.
#[test]
fn spider_man_noir_rewards_attacking_alone() {
    let s = Scenario::new()
        .battlefield(P0, &[SPIDER_MAN_NOIR, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .step(Step::DeclareAttackers)
        .build();
    let noir = s.find_on_battlefield(P0, &SPIDER_MAN_NOIR).unwrap();
    assert!(s.has_keyword(noir, Keyword::Menace));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();

    let alone = attack(&s, P0, &[bear], P1);
    assert_eq!(alone.stack.len(), 1);
    let alone = resolve_top(&alone);
    assert_eq!(plus(&alone, bear), 2);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Surveil { looked, .. },
        ..
    }) = alone.pending.clone()
    else {
        panic!("expected a surveil, got {:?}", alone.pending);
    };
    assert_eq!(looked.len(), 2, "surveil 2: two counters");
    let alone = choose(&alone, P0, looked);
    assert_eq!(alone.player(P0).graveyard.len(), 2);

    let both = attack(&s, P0, &[bear, noir], P1);
    assert!(both.stack.is_empty());
}

/// Black Cat, Cunning Thief: exiles two of the opponent's top nine face
/// down, the rest go to the bottom; you may play them (a land too), with
/// mana of any type.
#[test]
fn black_cat_steals_two_of_the_top_nine() {
    let s = Scenario::new()
        .hand(P0, &[BLACK_CAT_CUNNING_THIEF])
        .library(P1, &[LIGHTNING_BOLT, FOREST])
        .library(P1, &[ISLAND; 7])
        .library(P1, &[MOUNTAIN])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bolt = s.player(P1).library[0];
    let forest = s.player(P1).library[1];
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLACK_CAT_CUNNING_THIEF,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&targets(&s, vec![Target::Player(P1)]));
    let s = choose(&s, P0, vec![bolt, forest]);
    assert_eq!(s.exile.len(), 2);
    assert_eq!(s.player(P1).library.len(), 8);
    let top = s.player(P1).library[0];
    assert_eq!(
        s.object(top).unwrap().card.oracle_id.as_ref(),
        Some(&MOUNTAIN),
        "the rest went to the bottom"
    );

    // Mana of any type pays for the stolen red spell.
    let s = Scenario::new().mana(P0, ManaType::Black, 1).add_to(&s);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = resolve_top(
        &cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
    let forest = exiled(&s, &FOREST);
    let s = apply(
        &s,
        GameAction::play_land(P0, forest).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Behold the Sinister Six!: up to six creature cards with different names
/// return; two with the same name can't be targeted together.
#[test]
fn behold_the_sinister_six_returns_differently_named_creatures() {
    let s = Scenario::new()
        .graveyard(P0, &[BEAR_CUB, BEAR_CUB, SAVANNAH_LIONS, SERRA_ANGEL])
        .hand(P0, &[BEHOLD_THE_SINISTER_SIX])
        .mana(P0, ManaType::Black, 7)
        .build();
    let yard = s.player(P0).graveyard.clone();
    let targets = |ids: &[ObjectId]| ids.iter().map(|id| Target::Object(*id)).collect();
    assert!(
        try_cast(
            &s,
            P0,
            &BEHOLD_THE_SINISTER_SIX,
            targets(&yard[..2]),
            Payment::from_pool()
        )
        .is_err(),
        "the same name twice"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &BEHOLD_THE_SINISTER_SIX,
        targets(&yard[1..]),
        Payment::from_pool(),
    ));
    assert_eq!(s.permanents().count(), 3);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// The Death of Gwen Stacy: I destroys a creature.
#[test]
fn the_death_of_gwen_stacy_destroys_a_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[THE_DEATH_OF_GWEN_STACY])
        .mana(P0, ManaType::Black, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_DEATH_OF_GWEN_STACY,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// The Death of Gwen Stacy: II — each player may discard; who doesn't
/// loses 3. III — exiles the chosen players' graveyards.
#[test]
fn the_death_of_gwen_stacy_later_chapters() {
    let chapter = |lore: u32| {
        Scenario::new()
            .turn(3)
            .battlefield(P0, &[THE_DEATH_OF_GWEN_STACY])
            .counters(P0, &THE_DEATH_OF_GWEN_STACY, CounterKind::lore(), lore)
            .hand(P0, &[FOREST])
            .hand(P1, &[ISLAND])
            .graveyard(P0, &[BEAR_CUB])
            .graveyard(P1, &[SERRA_ANGEL])
            .unknown_library(P0, 3)
            .step(Step::Draw)
            .build()
    };
    let s = until_trigger_or(&chapter(0), Step::PrecombatMain);
    let s = resolve_top(&s);
    // Player 0 (active, first) declines; player 1 discards.
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::Discard { .. },
            ..
        })
    ));
    let s = choose(&s, P0, vec![]);
    let island = s.find_in_hand(P1, &ISLAND).unwrap();
    let s = choose(&s, P1, vec![island]);
    assert_eq!(s.player(P0).life, 17);
    assert_eq!(s.player(P1).life, 20);
    assert!(s.find_in_graveyard(P1, &ISLAND).is_some());

    let s = until_trigger_or(&chapter(1), Step::PrecombatMain);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert!(s.player(P1).graveyard.is_empty());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// Parker Luck: at your end step, two target players each lose life equal
/// to the mana value of the other's top card, then put their own top card
/// into their hand; the same player can't be both.
#[test]
fn parker_luck_swaps_the_pain_of_the_top_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[PARKER_LUCK])
        .library(P0, &[SERRA_ANGEL, FOREST])
        .library(P1, &[LIGHTNING_BOLT, FOREST])
        .step(Step::PostcombatMain)
        .build();
    let s = until_trigger_or(&s, Step::End);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Player(P1), Target::Player(P1)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "two different players"
    );
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Player(P0), Target::Player(P1)],
    ));
    assert_eq!(s.player(P0).life, 19, "the Bolt's mana value");
    assert_eq!(s.player(P1).life, 15, "the Angel's mana value (5)");
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_in_hand(P1, &LIGHTNING_BOLT).is_some());
}

/// Eddie Brock returns a creature card with mana value 1 or less as he
/// enters, and transforms for {3}{B}{R}{G} as a sorcery.
#[test]
fn eddie_brock_reanimates_a_small_creature_and_transforms() {
    let s = Scenario::new()
        .hand(P0, &[EDDIE_BROCK_VENOM_LETHAL_PROTECTOR])
        .graveyard(P0, &[LLANOWAR_ELVES, BEAR_CUB])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EDDIE_BROCK_VENOM_LETHAL_PROTECTOR,
        vec![],
        Payment::from_pool(),
    ));
    let elves = s.find_in_graveyard(P0, &LLANOWAR_ELVES).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bear)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 2"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(elves)]));
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[EDDIE_BROCK_VENOM_LETHAL_PROTECTOR])
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let eddie = s
        .find_on_battlefield(P0, &EDDIE_BROCK_VENOM_LETHAL_PROTECTOR)
        .unwrap();
    let index = ability_index(&s, eddie, "Transform Eddie Brock");
    let s = resolve_top(&activate(&s, P0, eddie, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, eddie), "Venom, Lethal Protector");
    assert!(s.has_keyword(eddie, Keyword::Trample));
    assert!(s.has_keyword(eddie, Keyword::Haste));
}

/// Venom, Lethal Protector: attacking, you may sacrifice another creature;
/// if you do, draw X and you may put a permanent card with mana value X or
/// less from your hand onto the battlefield (X its mana value).
#[test]
fn venom_lethal_protector_sacrifices_to_draw_and_deploy() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[EDDIE_BROCK_VENOM_LETHAL_PROTECTOR])
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[SAVANNAH_LIONS, SERRA_ANGEL])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .step(Step::DeclareAttackers)
        .build();
    let venom = s
        .find_on_battlefield(P0, &EDDIE_BROCK_VENOM_LETHAL_PROTECTOR)
        .unwrap();
    assert!(s.has_keyword(venom, Keyword::Menace));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&attack(&s, P0, &[venom], P1));

    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert_eq!(declined.player(P0).hand.len(), 2);

    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).hand.len(), 4, "drew two");
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![angel],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 4 is too much"
    );
    let lions = s.find_in_hand(P0, &SAVANNAH_LIONS).unwrap();
    let s = choose(&s, P0, vec![lions]);
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
}
