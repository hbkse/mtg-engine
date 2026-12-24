//! Behaviour tests for the white Fate Reforged (FRF) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Soul Summons: "Manifest the top card of your library": it's a face-down
/// 2/2 that turns face up for its mana cost if it's a creature card.
#[test]
fn soul_summons_manifests_the_top_card_of_the_library() {
    let s = Scenario::new()
        .hand(P0, &[SOUL_SUMMONS])
        .library(P0, &[BEAR_CUB, ISLAND])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &SOUL_SUMMONS, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let id = *s.battlefield.last().unwrap();
    let o = s.object(id).unwrap();
    assert!(o.face_down && o.card.oracle_id == Some(BEAR_CUB));
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(s.characteristics(id).unwrap().name, "");
    assert!(s.visible_to(id, P0) && !s.visible_to(id, P1));
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id)
            .payment(Payment::from_pool())
            .build(),
    );
    assert_eq!(s.characteristics(id).unwrap().oracle_id, Some(BEAR_CUB));
    assert!(s.player(P0).mana_pool.is_empty(), "paid {{1}}{{G}}");
}

fn frf_settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn frf_target_if_asked(s: &GameState, target: Target) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, vec![target])
    } else {
        s.clone()
    }
}

/// Abzan Runemark: +2/+2, and vigilance only while you control a black or
/// green permanent.
#[test]
fn abzan_runemark_gives_vigilance_with_a_black_or_green_permanent() {
    let build = |extra: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[ARASHIN_CLERIC])
            .battlefield(P0, extra)
            .attached(P0, &ABZAN_RUNEMARK, P0, &ARASHIN_CLERIC)
            .build()
    };
    let s = build(&[]);
    let c = s.find_on_battlefield(P0, &ARASHIN_CLERIC).unwrap();
    assert_eq!((s.power(c), s.toughness(c)), (Some(3), Some(5)));
    assert!(
        !s.has_keyword(c, Keyword::Vigilance),
        "no black or green permanent"
    );
    for extra in [BEAR_CUB, SENGIR_VAMPIRE] {
        let s = build(&[extra]);
        let c = s.find_on_battlefield(P0, &ARASHIN_CLERIC).unwrap();
        assert!(s.has_keyword(c, Keyword::Vigilance));
    }
}

#[test]
fn arashin_cleric_gains_three_life() {
    let s = Scenario::new()
        .hand(P0, &[ARASHIN_CLERIC])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = frf_settle(&cast(&s, P0, &ARASHIN_CLERIC, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 23);
}

#[test]
fn aven_skirmisher_great_horn_krushok_and_dragon_bell_monk() {
    let s = Scenario::new()
        .battlefield(P0, &[AVEN_SKIRMISHER, GREAT_HORN_KRUSHOK, DRAGON_BELL_MONK])
        .build();
    let a = s.find_on_battlefield(P0, &AVEN_SKIRMISHER).unwrap();
    let k = s.find_on_battlefield(P0, &GREAT_HORN_KRUSHOK).unwrap();
    let m = s.find_on_battlefield(P0, &DRAGON_BELL_MONK).unwrap();
    assert!(s.has_keyword(a, Keyword::Flying));
    assert_eq!((s.power(k), s.toughness(k)), (Some(3), Some(5)));
    assert!(s.has_keyword(m, Keyword::Vigilance));
}

/// Daghatar the Adamant: enters with four counters; moves a counter between
/// two different creatures.
#[test]
fn daghatar_the_adamant_moves_counters() {
    let s = Scenario::new()
        .hand(P0, &[DAGHATAR_THE_ADAMANT])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Black, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = frf_settle(&cast(
        &s,
        P0,
        &DAGHATAR_THE_ADAMANT,
        vec![],
        Payment::from_pool(),
    ));
    let d = s.find_on_battlefield(P0, &DAGHATAR_THE_ADAMANT).unwrap();
    assert_eq!((s.power(d), s.toughness(d)), (Some(4), Some(4)));
    assert!(s.has_keyword(d, Keyword::Vigilance));
    let i = ability_index(&s, d, "Move a +1/+1 counter");
    let s = frf_settle(
        &activate(
            &s,
            P0,
            d,
            i,
            vec![Target::Object(d), Target::Object(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(
        s.object(d).unwrap().counter(&CounterKind::PlusOnePlusOne),
        3
    );
    assert_eq!(
        s.object(cub).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Daghatar's two targets must be different creatures.
#[test]
fn daghatar_the_adamant_needs_two_different_targets() {
    let s = Scenario::new()
        .battlefield(P0, &[DAGHATAR_THE_ADAMANT])
        .counters(P0, &DAGHATAR_THE_ADAMANT, CounterKind::PlusOnePlusOne, 4)
        .mana(P0, ManaType::Black, 3)
        .build();
    let d = s.find_on_battlefield(P0, &DAGHATAR_THE_ADAMANT).unwrap();
    let i = ability_index(&s, d, "Move a +1/+1 counter");
    assert!(
        activate(
            &s,
            P0,
            d,
            i,
            vec![Target::Object(d), Target::Object(d)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Jeskai Barricade: flash, defender, and a may-bounce of another creature.
#[test]
fn jeskai_barricade_may_return_another_creature() {
    let s = Scenario::new()
        .hand(P0, &[JESKAI_BARRICADE])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &JESKAI_BARRICADE,
        vec![],
        Payment::from_pool(),
    ));
    let s = frf_target_if_asked(&s, Target::Object(cub));
    let s = frf_settle(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    let s = frf_settle(&s);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    let b = s.find_on_battlefield(P0, &JESKAI_BARRICADE).unwrap();
    assert!(s.has_keyword(b, Keyword::Flash) && s.has_keyword(b, Keyword::Defender));
}

/// Lotus-Eye Mystics: returns an enchantment card from your graveyard.
#[test]
fn lotus_eye_mystics_returns_an_enchantment() {
    let s = Scenario::new()
        .hand(P0, &[LOTUS_EYE_MYSTICS])
        .graveyard(P0, &[SIEGECRAFT, BEAR_CUB])
        .mana(P0, ManaType::White, 4)
        .build();
    let aura = s.find_in_graveyard(P0, &SIEGECRAFT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LOTUS_EYE_MYSTICS,
        vec![],
        Payment::from_pool(),
    ));
    let s = frf_target_if_asked(&s, Target::Object(aura));
    let s = frf_settle(&s);
    assert!(s.find_in_hand(P0, &SIEGECRAFT).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// Mardu Woe-Reaper: when it or another Warrior you control enters, you
/// may exile a creature card from a graveyard and gain 1 life.
#[test]
fn mardu_woe_reaper_exiles_a_creature_card_for_life() {
    let s = Scenario::new()
        .hand(P0, &[MARDU_WOE_REAPER])
        .graveyard(P1, &[GRIZZLY_BEARS, SHOCK])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MARDU_WOE_REAPER,
        vec![],
        Payment::from_pool(),
    ));
    let s = frf_target_if_asked(&s, Target::Object(bears));
    let s = frf_settle(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    let s = frf_settle(&s);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P0).life, 21);
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some());
}

/// Mastery of the Unseen: manifest for {3}{W}; turning a permanent face up
/// gains life for each creature you control.
#[test]
fn mastery_of_the_unseen_manifests_and_gains_life_when_turned_up() {
    let s = Scenario::new()
        .battlefield(P0, &[MASTERY_OF_THE_UNSEEN, GRIZZLY_BEARS])
        .library(P0, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Green, 2)
        .build();
    let m = s.find_on_battlefield(P0, &MASTERY_OF_THE_UNSEEN).unwrap();
    let i = ability_index(&s, m, "Manifest the top card");
    let s = frf_settle(&activate(&s, P0, m, i, vec![], Payment::from_pool()).unwrap());
    let id = *s.battlefield.last().unwrap();
    assert!(s.object(id).unwrap().face_down);
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id)
            .payment(Payment::from_pool())
            .build(),
    );
    let s = frf_settle(&s);
    // Two creatures: the Bears and the (now face-up) Cub.
    assert_eq!(s.player(P0).life, 22);
}

/// Rally the Ancestors: returns each creature card with mana value X or less
/// and exiles them at your next upkeep; it exiles itself.
#[test]
fn rally_the_ancestors_returns_and_later_exiles_creatures() {
    let s = Scenario::new()
        .hand(P0, &[RALLY_THE_ANCESTORS])
        .graveyard(P0, &[BEAR_CUB, GRIZZLY_BEARS, SERRA_ANGEL])
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .mana(P0, ManaType::White, 4)
        .build();
    let s = frf_settle(&cast_x(
        &s,
        P0,
        &RALLY_THE_ANCESTORS,
        vec![],
        2,
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(
        s.find_in_graveyard(P0, &SERRA_ANGEL).is_some(),
        "mana value 5 stays"
    );
    assert!(
        s.find_in_graveyard(P0, &RALLY_THE_ANCESTORS).is_none(),
        "exiled"
    );
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = frf_settle(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Sage's Reverie: draws for and gets +1/+1 per Aura you control attached to
/// a creature, itself included.
#[test]
fn sages_reverie_counts_auras_attached_to_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SIEGECRAFT, P0, &GRIZZLY_BEARS)
        .hand(P0, &[SAGES_REVERIE])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::White, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &SAGES_REVERIE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = frf_settle(&s);
    assert_eq!(s.player(P0).hand.len(), 2, "Siegecraft and Reverie");
    // 2/2 + Siegecraft +2/+4 + Reverie +2/+2 (two Auras).
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(6), Some(8)));
}

/// Sandsteppe Outcast: either a counter on itself or a flying Spirit.
#[test]
fn sandsteppe_outcast_chooses_a_mode() {
    let build = || {
        Scenario::new()
            .hand(P0, &[SANDSTEPPE_OUTCAST])
            .mana(P0, ManaType::White, 3)
            .build()
    };
    let s = build();
    let s = cast_mode(
        &s,
        P0,
        &SANDSTEPPE_OUTCAST,
        vec![],
        Payment::from_pool(),
        None,
    );
    let s = frf_settle(&s);
    let s = if matches!(s.pending, Some(Decision::TriggerMode { .. })) {
        frf_settle(&option(&s, P0, 0))
    } else {
        s
    };
    let o = s.find_on_battlefield(P0, &SANDSTEPPE_OUTCAST).unwrap();
    assert_eq!((s.power(o), s.toughness(o)), (Some(3), Some(2)));

    let s = build();
    let s = cast(&s, P0, &SANDSTEPPE_OUTCAST, vec![], Payment::from_pool());
    let s = frf_settle(&s);
    let s = if matches!(s.pending, Some(Decision::TriggerMode { .. })) {
        frf_settle(&option(&s, P0, 1))
    } else {
        s
    };
    assert!(s.find_on_battlefield_named(P0, "Spirit Token").is_some());
}

/// Wandering Champion: needs a blue or red permanent to trigger; then you may
/// discard to draw.
#[test]
fn wandering_champion_loots_with_a_blue_or_red_permanent() {
    let build = |extra: Vec<OracleId>| {
        Scenario::new()
            .battlefield(P0, &[WANDERING_CHAMPION])
            .battlefield(P0, &extra)
            .hand(P0, &[SHOCK])
            .library(P0, &[FOREST, FOREST])
            .unknown_library(P1, 10)
            .build()
    };
    let hit = |s: &GameState| {
        let champ = s.find_on_battlefield(P0, &WANDERING_CHAMPION).unwrap();
        let s = advance_until(s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[champ], P1);
        advance_until(&s, |s| {
            s.turn.step == Step::CombatDamage && s.priority.is_some()
        })
    };
    // With a red permanent: the trigger asks to discard.
    let s = frf_settle(&hit(&build(vec![MOUNTAIN, SHIVAN_DRAGON])));
    let shock = s.find_in_hand(P0, &SHOCK);
    if let (Some(Decision::EffectChoice { .. }), Some(shock)) = (&s.pending, shock) {
        let s = frf_settle(&choose(&s, P0, vec![shock]));
        assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
        assert!(s.find_in_hand(P0, &FOREST).is_some());
    } else {
        panic!("expected the optional discard, got {:?}", s.pending);
    }
    // Without: nothing.
    let s = frf_settle(&hit(&build(vec![])));
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
}

/// Wardscale Dragon: while it attacks, the defending player can't cast
/// spells.
#[test]
fn wardscale_dragon_stops_the_defender_casting_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[WARDSCALE_DRAGON])
        .hand(P1, &[SHOCK])
        .battlefield(P1, &[MOUNTAIN])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let dragon = s.find_on_battlefield(P0, &WARDSCALE_DRAGON).unwrap();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[dragon], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::tap(&[mountain])
        )
        .is_err()
    );
}

/// P0 controls a Hill Giant (3/3) and Savannah Lions (2/1): bolster puts
/// its counters on the Lions, the least toughness.
fn bolster_board() -> Scenario {
    Scenario::new()
        .battlefield(P0, &[HILL_GIANT, SAVANNAH_LIONS])
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// The +1/+1 counters on P0's Savannah Lions and Hill Giant.
fn bolstered(s: &GameState) -> (u32, u32) {
    let count = |card: &OracleId| {
        let id = s.find_on_battlefield(P0, card).unwrap();
        s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
    };
    (count(&SAVANNAH_LIONS), count(&HILL_GIANT))
}

/// Abzan Advantage: "Target player sacrifices an enchantment of their
/// choice. Bolster 1."
#[test]
fn abzan_advantage_strips_an_enchantment_and_bolsters() {
    let s = bolster_board()
        .battlefield(P1, &[GLORIOUS_ANTHEM])
        .hand(P0, &[ABZAN_ADVANTAGE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = settle_all(&cast(
        &s,
        P0,
        &ABZAN_ADVANTAGE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GLORIOUS_ANTHEM).is_some());
    assert_eq!(bolstered(&s), (1, 0));
}

/// Abzan Skycaptain: "Flying. When this creature dies, bolster 2."
#[test]
fn abzan_skycaptain_bolsters_when_it_dies() {
    let s = bolster_board()
        .battlefield(P0, &[ABZAN_SKYCAPTAIN])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let sky = s.find_on_battlefield(P0, &ABZAN_SKYCAPTAIN).unwrap();
    assert!(s.has_keyword(sky, Keyword::Flying));
    let s = settle_all(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(sky)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &ABZAN_SKYCAPTAIN).is_some());
    assert_eq!(bolstered(&s), (2, 0));
}

/// Dragonscale General: "At the beginning of your end step, bolster X,
/// where X is the number of tapped creatures you control."
#[test]
fn dragonscale_general_bolsters_by_tapped_creatures() {
    let s = bolster_board()
        .battlefield(P0, &[DRAGONSCALE_GENERAL])
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[lions, giant], P1);
    let s = through_end_step(&s);
    // Two tapped creatures: two counters on the Lions.
    assert_eq!(bolstered(&s), (2, 0));
}

/// Elite Scaleguard: "When this creature enters, bolster 2. Whenever a
/// creature you control with a +1/+1 counter on it attacks, tap target
/// creature defending player controls."
#[test]
fn elite_scaleguard_bolsters_and_taps_blockers() {
    let s = bolster_board()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[ELITE_SCALEGUARD])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = settle_all(&cast(
        &s,
        P0,
        &ELITE_SCALEGUARD,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(bolstered(&s), (2, 0));
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[lions], P1);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(bears)])
    } else {
        s
    };
    let s = settle_all(&s);
    assert!(s.object(bears).unwrap().tapped);
}

/// Honor's Reward: "You gain 4 life. Bolster 2."
#[test]
fn honors_reward_gains_life_and_bolsters() {
    let s = bolster_board()
        .hand(P0, &[HONORS_REWARD])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = settle_all(&cast(&s, P0, &HONORS_REWARD, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 24);
    assert_eq!(bolstered(&s), (2, 0));
}

/// Rules 205.1a, 303.4, 701.3a: as it enters it becomes an Aura with enchant
/// creature and is attached to the creature it manifests, which gains its
/// keywords.
fn form_check(card: &OracleId, colour: ManaType, keywords: &[Keyword]) {
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(card))
        .library(P0, &[FOREST; 2])
        .mana(P0, colour, 4)
        .build();
    let id = s.find_in_hand(P0, card).unwrap();
    let s = resolve_top(&resolve_top(
        &cast_from(&s, P0, id, vec![], Payment::from_pool()).unwrap(),
    ));
    let aura = s.find_on_battlefield(P0, card).unwrap();
    let creature = s.object(aura).unwrap().attached_to.expect("attached");
    assert!(s.object(creature).unwrap().face_down, "manifested");
    for k in keywords {
        assert!(s.has_keyword(creature, *k), "{k:?}");
    }
}

#[test]
fn lightform_manifests_and_grants_flying_and_lifelink() {
    form_check(
        &LIGHTFORM,
        ManaType::White,
        &[Keyword::Flying, Keyword::Lifelink],
    );
}

/// Rules 611.2f, 608.2n: the next instant or sorcery spell cast from hand
/// this turn returns to its owner's hand as it resolves; instant and
/// sorcery spells you control have lifelink.
#[test]
fn soulfire_grand_master_returns_the_next_spell_to_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[SOULFIRE_GRAND_MASTER])
        .battlefield(P0, &[MOUNTAIN; 5])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let master = s.find_on_battlefield(P0, &SOULFIRE_GRAND_MASTER).unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let index = ability_index(&s, master, "The next time");
    let s = resolve_top(
        &activate(&s, P0, master, index, vec![], Payment::tap(&mountains[..4])).unwrap(),
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::tap(&mountains[4..]),
    ));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23, "lifelink");
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
}

/// P1 (active) holds Lightning Bolt with its mana; P0 holds Channel Harm
/// with its mana and controls Grizzly Bears; P1 controls Craw Wurm (6/4).
fn channel_harm_position() -> GameState {
    Scenario::new()
        .active_player(P1)
        .hand(P0, &[CHANNEL_HARM])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P1, &[CRAW_WURM])
        .mana(P0, ManaType::White, 6)
        .mana(P1, ManaType::Red, 1)
        .build()
}

/// P0 casts Channel Harm targeting `target`, and it resolves; then P1 bolts
/// `bolt_at` and it resolves.
fn harm_then_bolt(target: ObjectId, bolt_at: Target) -> GameState {
    let s = channel_harm_position();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHANNEL_HARM,
        vec![Target::Object(target)],
        Payment::from_pool(),
    ));
    resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![bolt_at],
        Payment::from_pool(),
    ))
}

fn asks_may(s: &GameState) -> bool {
    matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::Optional { .. },
            ..
        })
    )
}

/// Channel Harm: damage an opponent's source would deal to you is
/// prevented, and you may have Channel Harm deal that much to the target
/// creature (rulings: chosen as it's cast).
#[test]
fn channel_harm_prevents_damage_to_you_and_may_send_it_at_a_creature() {
    let wurm = channel_harm_position()
        .find_on_battlefield(P1, &CRAW_WURM)
        .unwrap();
    for accept in [true, false] {
        let s = harm_then_bolt(wurm, Target::Player(P0));
        assert_eq!(s.player(P0).life, 20);
        assert!(asks_may(&s), "{:?}", s.pending);
        let s = frf_settle(&option(&s, P0, usize::from(accept)));
        assert_eq!(s.object(wurm).unwrap().damage, if accept { 3 } else { 0 });
    }
}

/// Channel Harm: damage to a permanent you control is prevented too; and
/// (rulings) you may target your own creature, whose damage from Channel
/// Harm isn't prevented.
#[test]
fn channel_harm_protects_your_permanents_and_may_hit_your_own_creature() {
    let s = channel_harm_position();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let wurm = s.find_on_battlefield(P1, &CRAW_WURM).unwrap();
    let s = harm_then_bolt(wurm, Target::Object(bears));
    assert_eq!(s.object(bears).unwrap().damage, 0);
    let s = frf_settle(&option(&s, P0, 1));
    assert_eq!(s.object(wurm).unwrap().damage, 3);

    let s = harm_then_bolt(bears, Target::Player(P0));
    let s = frf_settle(&option(&s, P0, 1));
    assert!(
        s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some(),
        "its own damage isn't prevented"
    );
}

/// Channel Harm (rulings): an illegal target as it resolves means it
/// doesn't resolve, so no damage is prevented.
#[test]
fn channel_harm_with_an_illegal_target_prevents_nothing() {
    let s = channel_harm_position();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &CHANNEL_HARM,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    // P1 bolts the targeted Bears in response.
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &CHANNEL_HARM).is_some());
    assert!(
        s.continuous_effects.is_empty(),
        "no shield was created: {:?}",
        s.continuous_effects
    );
}
