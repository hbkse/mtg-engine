//! Behaviour tests for the black Phyrexia: All Will Be One (ONE) cards, each
//! checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn oil() -> CounterKind {
    CounterKind::Named("oil".into())
}

/// Furnace Skullbomb: "{1}{R}, Sacrifice this artifact: Put two oil counters
/// on target artifact or creature you control. Draw a card. Activate only as
/// a sorcery." An artifact or a creature of yours, not an opponent's, not a
/// land.
#[test]
fn furnace_skullbomb_puts_two_oil_counters_on_an_artifact_or_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[FURNACE_SKULLBOMB, GRIZZLY_BEARS, SOL_RING, ISLAND])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let bomb = s.find_on_battlefield(P0, &FURNACE_SKULLBOMB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let index = ability_index(&s, bomb, "oil counters");
    for refused in [theirs, island] {
        assert!(
            activate(
                &s,
                P0,
                bomb,
                index,
                vec![Target::Object(refused)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    for target in [bears, ring] {
        let hand = s.player(P0).hand.len();
        let after = activate(
            &s,
            P0,
            bomb,
            index,
            vec![Target::Object(target)],
            Payment::from_pool(),
        )
        .unwrap();
        let after = resolve_top(&after);
        assert_eq!(after.object(target).unwrap().counter(&oil()), 2);
        assert_eq!(after.player(P0).hand.len(), hand + 1);
    }
}

/// Scheming Aspirant: "Whenever you proliferate, each opponent loses 2 life
/// and you gain 2 life." An opponent's proliferate doesn't trigger it.
#[test]
fn scheming_aspirant_drains_whenever_you_proliferate() {
    let s = Scenario::new()
        .battlefield(P0, &[SCHEMING_ASPIRANT, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[STEADY_PROGRESS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STEADY_PROGRESS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);

    let s = Scenario::new()
        .battlefield(P1, &[SCHEMING_ASPIRANT])
        .hand(P0, &[STEADY_PROGRESS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STEADY_PROGRESS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty(), "only its controller's proliferates");
}

/// Resolves the stack until it's empty or a decision is pending.
fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn oil_on(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&oil())
}

/// Whether the action is refused.
fn refused(s: &GameState, action: GameAction) -> bool {
    apply(s, action, &ApplyFlags::NONE).is_err()
}

/// Whether `player`'s `id` has toxic (total toxic value of at least 1).
fn has_toxic(s: &GameState, player: PlayerId, id: ObjectId) -> bool {
    s.objects_matching(&ObjectFilter::creature().with_toxic(), player, None)
        .contains(&id)
}

/// How many Phyrexian Mite tokens `player` controls.
fn mites(s: &GameState, player: PlayerId) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == "Phyrexian Mite Token")
        .count()
}

/// Answers a pending proliferate choosing `targets`; with none to choose
/// the engine may not ask at all.
fn proliferate_choosing(s: &GameState, targets: Vec<Target>) -> GameState {
    match s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Proliferate { .. },
            ..
        }) => choose_targets(s, P0, targets),
        _ => s.clone(),
    }
}

/// A position in the end step of turn 2 (P1's), so that P0's upkeep of turn
/// 3 is next.
fn before_upkeeps() -> Scenario {
    Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
}

fn to_upkeep_triggers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    })
}

/// Ambulatory Edifice: when it enters, you may pay 2 life; when you do,
/// target creature gets -1/-1 until end of turn.
#[test]
fn ambulatory_edifice_may_pay_life_for_a_shrink() {
    let build = || {
        Scenario::new()
            .battlefield(P1, &[CRAWLING_CHORUS])
            .hand(P0, &[AMBULATORY_EDIFICE])
            .mana(P0, ManaType::Black, 3)
            .build()
    };
    let s = resolve_all(&cast(
        &build(),
        P0,
        &AMBULATORY_EDIFICE,
        vec![],
        Payment::from_pool(),
    ));
    let chorus = s.find_on_battlefield(P1, &CRAWLING_CHORUS).unwrap();
    let paid = pay(&s, P0, Some(Payment::from_pool()));
    let paid = resolve_top(&choose_targets(&paid, P0, vec![Target::Object(chorus)]));
    assert_eq!(paid.player(P0).life, 18);
    assert!(paid.find_in_graveyard(P1, &CRAWLING_CHORUS).is_some());
    let declined = pay(&s, P0, None);
    assert_eq!(declined.player(P0).life, 20);
    assert!(declined.pending.is_none());
    assert!(declined.find_on_battlefield(P1, &CRAWLING_CHORUS).is_some());
}

/// Annihilating Glare: as an additional cost pay {4} or sacrifice an
/// artifact or creature; destroy target creature or planeswalker.
#[test]
fn annihilating_glare_costs_four_or_a_sacrifice() {
    let build = |black: u32| {
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, SOL_RING, FOREST])
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[ANNIHILATING_GLARE])
            .mana(P0, ManaType::Black, black)
            .build()
    };
    let paying = build(5);
    let angel = paying.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let paying = resolve_top(&cast(
        &paying,
        P0,
        &ANNIHILATING_GLARE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(paying.find_in_graveyard(P1, &SERRA_ANGEL).is_some());

    let sacrificing = build(1);
    let ring = sacrificing.find_on_battlefield(P0, &SOL_RING).unwrap();
    let forest = sacrificing.find_on_battlefield(P0, &FOREST).unwrap();
    let angel = sacrificing.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    // A land isn't an artifact or creature.
    assert!(
        cast_from(
            &sacrificing,
            P0,
            sacrificing.find_in_hand(P0, &ANNIHILATING_GLARE).unwrap(),
            vec![Target::Object(angel)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(forest)],
                ..Payment::from_pool()
            }
        )
        .is_err()
    );
    let sacrificed = resolve_top(&cast(
        &sacrificing,
        P0,
        &ANNIHILATING_GLARE,
        vec![Target::Object(angel)],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(ring)],
            ..Payment::from_pool()
        },
    ));
    assert!(sacrificed.find_in_graveyard(P0, &SOL_RING).is_some());
    assert!(sacrificed.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Anoint with Affliction: exile target creature if it has mana value 3 or
/// less; corrupted: exile it instead if its controller has three or more
/// poison counters.
#[test]
fn anoint_with_affliction_exiles_cheap_creatures_or_those_of_the_corrupted() {
    let build = |poison: u32| {
        let mut s = Scenario::new()
            .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[ANOINT_WITH_AFFLICTION])
            .mana(P0, ManaType::Black, 2)
            .build();
        s.player_mut(P1).set_poison(poison);
        s
    };
    let target = |s: &GameState, name: &OracleId, player| {
        Target::Object(s.find_on_battlefield(player, name).unwrap())
    };
    // Mana value 2: exiled.
    let s = build(0);
    let after = resolve_top(&cast(
        &s,
        P0,
        &ANOINT_WITH_AFFLICTION,
        vec![target(&s, &BEAR_CUB, P1)],
        Payment::from_pool(),
    ));
    assert!(after.find_on_battlefield(P1, &BEAR_CUB).is_none());
    exiled(&after, &BEAR_CUB);
    // Mana value 5, its controller not corrupted: nothing.
    let after = resolve_top(&cast(
        &s,
        P0,
        &ANOINT_WITH_AFFLICTION,
        vec![target(&s, &SERRA_ANGEL, P1)],
        Payment::from_pool(),
    ));
    assert!(after.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    // Its controller has three poison counters: exiled whatever its value.
    let s = build(3);
    let after = resolve_top(&cast(
        &s,
        P0,
        &ANOINT_WITH_AFFLICTION,
        vec![target(&s, &SERRA_ANGEL, P1)],
        Payment::from_pool(),
    ));
    assert!(after.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    exiled(&after, &SERRA_ANGEL);
    // The caster's own poison doesn't matter: it's the creature's controller.
    let mut s = build(0);
    s.player_mut(P0).set_poison(5);
    let after = resolve_top(&cast(
        &s,
        P0,
        &ANOINT_WITH_AFFLICTION,
        vec![target(&s, &SERRA_ANGEL, P1)],
        Payment::from_pool(),
    ));
    assert!(after.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// Archfiend of the Dross: enters with four oil counters; each upkeep remove
/// one, and you lose the game when it has none; whenever an opponent's
/// creature dies, its controller loses 2 life.
#[test]
fn archfiend_of_the_dross_counts_down_and_drains_on_deaths() {
    let s = Scenario::new()
        .hand(P0, &[ARCHFIEND_OF_THE_DROSS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARCHFIEND_OF_THE_DROSS,
        vec![],
        Payment::from_pool(),
    ));
    let archfiend = s.find_on_battlefield(P0, &ARCHFIEND_OF_THE_DROSS).unwrap();
    assert_eq!(oil_on(&s, archfiend), 4);
    assert!(s.has_keyword(archfiend, Keyword::Flying));

    for (counters, loses) in [(2, false), (1, true)] {
        let s = before_upkeeps()
            .battlefield(P0, &[ARCHFIEND_OF_THE_DROSS])
            .counters(P0, &ARCHFIEND_OF_THE_DROSS, oil(), counters)
            .build();
        let s = resolve_top(&to_upkeep_triggers(&s));
        assert_eq!(s.is_finished(), loses, "{counters} counters");
        if !loses {
            let archfiend = s.find_on_battlefield(P0, &ARCHFIEND_OF_THE_DROSS).unwrap();
            assert_eq!(oil_on(&s, archfiend), 1);
        }
    }

    // An opponent's creature dying costs its controller 2 life; yours
    // doesn't.
    let s = Scenario::new()
        .battlefield(P0, &[ARCHFIEND_OF_THE_DROSS, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[MURDER, MURDER])
        .mana(P0, ManaType::Black, 6)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mine = resolve_all(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(mine.player(P0).life, 20);
    assert_eq!(mine.player(P1).life, 20);
    let theirs = resolve_all(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(theirs.player(P1).life, 18);
    assert_eq!(theirs.player(P0).life, 20);
}

/// Bilious Skulldweller: deathtouch and toxic 1.
#[test]
fn bilious_skulldweller_has_deathtouch_and_toxic() {
    let s = Scenario::new()
        .battlefield(P0, &[BILIOUS_SKULLDWELLER])
        .build();
    let creature = s.find_on_battlefield(P0, &BILIOUS_SKULLDWELLER).unwrap();
    assert!(s.has_keyword(creature, Keyword::Deathtouch));
    assert!(has_toxic(&s, P0, creature));
}

/// Black Sun's Twilight: up to one target creature gets -X/-X; with X of 5
/// or more, return a creature card with mana value X or less from your
/// graveyard to the battlefield tapped.
#[test]
fn black_suns_twilight_shrinks_and_reanimates_at_five() {
    let build = |x: u32| {
        Scenario::new()
            .battlefield(P1, &[GIANT_SPIDER])
            .graveyard(P0, &[SERRA_ANGEL, GRIZZLY_BEARS])
            .hand(P0, &[BLACK_SUNS_TWILIGHT])
            .mana(P0, ManaType::Black, x + 1)
            .build()
    };
    let s = build(4);
    let spider = s.find_on_battlefield(P1, &GIANT_SPIDER).unwrap();
    let small = resolve_top(&cast_x(
        &s,
        P0,
        &BLACK_SUNS_TWILIGHT,
        vec![Target::Object(spider)],
        4,
        Payment::from_pool(),
    ));
    assert!(small.find_in_graveyard(P1, &GIANT_SPIDER).is_some());
    assert!(small.find_in_graveyard(P0, &SERRA_ANGEL).is_some(), "X < 5");
    // Up to one: no target is fine.
    let none = resolve_top(&cast_x(
        &s,
        P0,
        &BLACK_SUNS_TWILIGHT,
        vec![Target::Unchosen],
        4,
        Payment::from_pool(),
    ));
    assert!(none.find_on_battlefield(P1, &GIANT_SPIDER).is_some());

    let s = build(5);
    let spider = s.find_on_battlefield(P1, &GIANT_SPIDER).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let big = resolve_top(&cast_x(
        &s,
        P0,
        &BLACK_SUNS_TWILIGHT,
        vec![Target::Object(spider)],
        5,
        Payment::from_pool(),
    ));
    let big = if big.pending.is_some() {
        choose(&big, P0, vec![angel])
    } else {
        big
    };
    let returned = big.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert!(big.object(returned).unwrap().tapped);
    assert!(
        big.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some(),
        "only the chosen card returns"
    );
}

/// Blightbelly Rat: toxic 1; when it dies, proliferate.
#[test]
fn blightbelly_rat_proliferates_when_it_dies() {
    let mut s = Scenario::new()
        .battlefield(P0, &[BLIGHTBELLY_RAT])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    s.player_mut(P1).set_poison(1);
    let rat = s.find_on_battlefield(P0, &BLIGHTBELLY_RAT).unwrap();
    assert!(has_toxic(&s, P0, rat));
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(rat)],
        Payment::from_pool(),
    );
    let s = resolve_all(&s);
    let s = proliferate_choosing(&s, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).poison(), 2);
}

/// Bonepicker Skirge: flying; corrupted: deathtouch and lifelink.
#[test]
fn bonepicker_skirge_gains_deathtouch_and_lifelink_when_corrupted() {
    let mut s = Scenario::new()
        .battlefield(P0, &[BONEPICKER_SKIRGE])
        .build();
    let skirge = s.find_on_battlefield(P0, &BONEPICKER_SKIRGE).unwrap();
    assert!(s.has_keyword(skirge, Keyword::Flying));
    s.player_mut(P1).set_poison(2);
    assert!(!s.has_keyword(skirge, Keyword::Deathtouch));
    assert!(!s.has_keyword(skirge, Keyword::Lifelink));
    s.player_mut(P1).set_poison(3);
    assert!(s.has_keyword(skirge, Keyword::Deathtouch));
    assert!(s.has_keyword(skirge, Keyword::Lifelink));
}

/// Chittering Skitterling: corrupted: sacrifice an artifact or creature:
/// draw a card; only once each turn.
#[test]
fn chittering_skitterling_sacrifices_to_draw_once_a_turn_when_corrupted() {
    let build = |poison: u32| {
        let mut s = Scenario::new()
            .battlefield(
                P0,
                &[CHITTERING_SKITTERLING, GRIZZLY_BEARS, SOL_RING, FOREST],
            )
            .library(P0, &[ISLAND, ISLAND, ISLAND])
            .build();
        s.player_mut(P1).set_poison(poison);
        s
    };
    let s = build(2);
    let skitterling = s.find_on_battlefield(P0, &CHITTERING_SKITTERLING).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, skitterling, "Sacrifice an artifact or creature");
    let pay = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, skitterling, index, vec![], pay(bears)).is_err());
    let s = build(3);
    let skitterling = s.find_on_battlefield(P0, &CHITTERING_SKITTERLING).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(
        activate(&s, P0, skitterling, index, vec![], pay(forest)).is_err(),
        "an artifact or creature"
    );
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&activate(&s, P0, skitterling, index, vec![], pay(bears)).unwrap());
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    assert!(
        activate(&s, P0, skitterling, index, vec![], pay(ring)).is_err(),
        "only once each turn"
    );
}

/// Cruel Grimnarch: deathtouch; when it enters each opponent discards a
/// card; for each opponent who can't, you gain 4 life.
#[test]
fn cruel_grimnarch_discards_or_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[CRUEL_GRIMNARCH])
        .hand(P1, &[ISLAND])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &CRUEL_GRIMNARCH,
        vec![],
        Payment::from_pool(),
    ));
    let grimnarch = s.find_on_battlefield(P0, &CRUEL_GRIMNARCH).unwrap();
    assert!(s.has_keyword(grimnarch, Keyword::Deathtouch));
    assert!(s.find_in_graveyard(P1, &ISLAND).is_some());
    assert_eq!(s.player(P0).life, 20, "they had a card to discard");

    let s = Scenario::new()
        .hand(P0, &[CRUEL_GRIMNARCH])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &CRUEL_GRIMNARCH,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 24);
}

/// Cutthroat Centurion: "Sacrifice another artifact or creature: This
/// creature gets +2/+2 until end of turn. Activate only once each turn."
#[test]
fn cutthroat_centurion_sacrifices_for_a_pump_once_a_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[CUTTHROAT_CENTURION, GRIZZLY_BEARS, SOL_RING])
        .build();
    let centurion = s.find_on_battlefield(P0, &CUTTHROAT_CENTURION).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let index = ability_index(&s, centurion, "Sacrifice another");
    let pay = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, centurion, index, vec![], pay(centurion)).is_err(),
        "another"
    );
    let s = resolve_top(&activate(&s, P0, centurion, index, vec![], pay(bears)).unwrap());
    assert_eq!(s.power(centurion), Some(4));
    assert_eq!(s.toughness(centurion), Some(4));
    assert!(activate(&s, P0, centurion, index, vec![], pay(ring)).is_err());
}

/// Drivnod, Carnage Dominus: if a creature dying causes a triggered ability
/// of a permanent you control to trigger, it triggers an additional time;
/// "{B/P}{B/P}, Exile three creature cards from your graveyard: Put an
/// indestructible counter on Drivnod."
#[test]
fn drivnod_applies_when_it_dies_at_the_same_time() {
    // Rulings (603.10a): a creature dying at the same time as Drivnod, and
    // an ability of a permanent leaving at the same time, still trigger an
    // additional time.
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                DRIVNOD_CARNAGE_DOMINUS,
                CRAWLING_CHORUS,
                ARCHFIEND_OF_THE_DROSS,
            ],
        )
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[WRATH_OF_GOD])
        .mana(P0, ManaType::White, 4)
        .build();
    let mut s = cast(&s, P0, &WRATH_OF_GOD, vec![], Payment::from_pool());
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert!(
        s.find_on_battlefield(P0, &DRIVNOD_CARNAGE_DOMINUS)
            .is_none()
    );
    assert_eq!(mites(&s, P0), 2, "Crawling Chorus triggered twice");
    assert_eq!(s.player(P1).life, 16, "Archfiend triggered twice");
}

#[test]
fn drivnod_doubles_death_triggers_and_exiles_for_a_counter() {
    let build = |drivnod: bool| {
        let mut cards = vec![CRAWLING_CHORUS];
        if drivnod {
            cards.push(DRIVNOD_CARNAGE_DOMINUS);
        }
        Scenario::new()
            .battlefield(P0, &cards)
            .hand(P0, &[MURDER])
            .mana(P0, ManaType::Black, 3)
            .build()
    };
    for (drivnod, expected) in [(false, 1), (true, 2)] {
        let s = build(drivnod);
        let chorus = s.find_on_battlefield(P0, &CRAWLING_CHORUS).unwrap();
        let mut s = cast(
            &s,
            P0,
            &MURDER,
            vec![Target::Object(chorus)],
            Payment::from_pool(),
        );
        while !s.stack.is_empty() {
            s = resolve_top(&s);
        }
        assert_eq!(mites(&s, P0), expected, "Drivnod: {drivnod}");
    }
    // An opponent's creature dying also doubles your triggers.
    let s = Scenario::new()
        .battlefield(P0, &[DRIVNOD_CARNAGE_DOMINUS, ARCHFIEND_OF_THE_DROSS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let mut s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P1).life, 16, "Archfiend triggered twice");

    // The counter ability.
    let s = Scenario::new()
        .battlefield(P0, &[DRIVNOD_CARNAGE_DOMINUS])
        .graveyard(P0, &[GRIZZLY_BEARS, BEAR_CUB, GIANT_SPIDER, SOL_RING])
        .build();
    let drivnod = s.find_on_battlefield(P0, &DRIVNOD_CARNAGE_DOMINUS).unwrap();
    let index = ability_index(&s, drivnod, "indestructible counter");
    let creatures: Vec<ObjectId> = [GRIZZLY_BEARS, BEAR_CUB, GIANT_SPIDER]
        .iter()
        .map(|c| s.find_in_graveyard(P0, c).unwrap())
        .collect();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let pay = |cards: &[ObjectId]| Payment {
        additional: cards.iter().map(|id| AdditionalCost::Exile(*id)).collect(),
        phyrexian_life: 2,
        ..Payment::from_pool()
    };
    assert!(
        activate(
            &s,
            P0,
            drivnod,
            index,
            vec![],
            pay(&[creatures[0], creatures[1], ring])
        )
        .is_err(),
        "creature cards only"
    );
    let s = resolve_top(&activate(&s, P0, drivnod, index, vec![], pay(&creatures)).unwrap());
    assert_eq!(s.player(P0).life, 16);
    let counter = CounterKind::Named("indestructible".into());
    assert_eq!(s.object(drivnod).unwrap().counter(&counter), 1);
    assert!(s.has_keyword(drivnod, Keyword::Indestructible));
}

/// Drown in Ichor: -4/-4 until end of turn, then proliferate.
#[test]
fn drown_in_ichor_shrinks_and_proliferates() {
    let mut s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[DROWN_IN_ICHOR])
        .mana(P0, ManaType::Black, 2)
        .build();
    s.player_mut(P1).set_poison(1);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_all(&cast(
        &s,
        P0,
        &DROWN_IN_ICHOR,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let s = proliferate_choosing(&s, vec![Target::Player(P1)]);
    assert!(
        s.find_in_graveyard(P1, &SERRA_ANGEL).is_some(),
        "4/4 gets -4/-4"
    );
    assert_eq!(s.player(P1).poison(), 2);
}

/// Feed the Infection: draw three, lose 3; corrupted: each opponent with
/// three or more poison counters loses 3 life.
#[test]
fn feed_the_infection_drains_the_corrupted() {
    for (poison, life) in [(2, 20), (3, 17)] {
        let mut s = Scenario::new()
            .hand(P0, &[FEED_THE_INFECTION])
            .library(P0, &[ISLAND, ISLAND, ISLAND])
            .mana(P0, ManaType::Black, 4)
            .build();
        s.player_mut(P1).set_poison(poison);
        let s = resolve_top(&cast(
            &s,
            P0,
            &FEED_THE_INFECTION,
            vec![],
            Payment::from_pool(),
        ));
        assert_eq!(s.player(P0).hand.len(), 3);
        assert_eq!(s.player(P0).life, 17);
        assert_eq!(s.player(P1).life, life, "{poison} poison counters");
    }
}

/// Fleshless Gladiator: corrupted: "{2}{B}: Return this card from your
/// graveyard to the battlefield tapped. You lose 1 life."
#[test]
fn fleshless_gladiator_returns_from_the_graveyard_when_corrupted() {
    let build = |poison: u32| {
        let mut s = Scenario::new()
            .graveyard(P0, &[FLESHLESS_GLADIATOR])
            .mana(P0, ManaType::Black, 3)
            .build();
        s.player_mut(P1).set_poison(poison);
        s
    };
    let s = build(2);
    let card = s.find_in_graveyard(P0, &FLESHLESS_GLADIATOR).unwrap();
    let index = s
        .abilities_of(card)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    assert!(activate(&s, P0, card, index, vec![], Payment::from_pool()).is_err());
    let s = build(3);
    let card = s.find_in_graveyard(P0, &FLESHLESS_GLADIATOR).unwrap();
    let s = resolve_top(&activate(&s, P0, card, index, vec![], Payment::from_pool()).unwrap());
    let gladiator = s.find_on_battlefield(P0, &FLESHLESS_GLADIATOR).unwrap();
    assert!(s.object(gladiator).unwrap().tapped);
    assert_eq!(s.player(P0).life, 19);
}

/// Geth, Thane of Contracts: other creatures you control get -1/-1; "{1}{B}{B},
/// {T}: Return target creature card from your graveyard to the battlefield.
/// It gains 'If this creature would leave the battlefield, exile it instead
/// of putting it anywhere else.' Activate only as a sorcery."
#[test]
fn geth_shrinks_your_others_and_reanimates_with_exile_replacement() {
    let s = Scenario::new()
        .battlefield(P0, &[GETH_THANE_OF_CONTRACTS, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .graveyard(P0, &[SERRA_ANGEL])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 6)
        .build();
    let geth = s.find_on_battlefield(P0, &GETH_THANE_OF_CONTRACTS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!(s.power(geth), Some(3));
    assert_eq!(s.power(bears), Some(1));
    assert_eq!(s.power(cub), Some(2), "only yours");
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, geth, "Return target creature card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            geth,
            index,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let returned = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert_eq!(s.power(returned), Some(3), "4/4 with -1/-1");
    // Killed, it's exiled instead of going to the graveyard.
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(returned)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_none());
    exiled(&s, &SERRA_ANGEL);
}

/// Geth: sorcery speed only.
#[test]
fn geth_activates_only_as_a_sorcery() {
    let s = Scenario::new()
        .battlefield(P0, &[GETH_THANE_OF_CONTRACTS])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 3)
        .step(Step::BeginningOfCombat)
        .build();
    let geth = s.find_on_battlefield(P0, &GETH_THANE_OF_CONTRACTS).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, geth, "Return target creature card");
    assert!(
        activate(
            &s,
            P0,
            geth,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Gulping Scraptrap: when it enters or dies, proliferate.
#[test]
fn gulping_scraptrap_proliferates_when_it_enters_and_dies() {
    let mut s = Scenario::new()
        .hand(P0, &[GULPING_SCRAPTRAP, MURDER])
        .mana(P0, ManaType::Black, 8)
        .build();
    s.player_mut(P1).set_poison(1);
    let s = resolve_all(&cast(
        &s,
        P0,
        &GULPING_SCRAPTRAP,
        vec![],
        Payment::from_pool(),
    ));
    let s = proliferate_choosing(&s, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).poison(), 2);
    let scraptrap = s.find_on_battlefield(P0, &GULPING_SCRAPTRAP).unwrap();
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(scraptrap)],
        Payment::from_pool(),
    );
    let s = resolve_all(&s);
    let s = proliferate_choosing(&s, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).poison(), 3);
}

/// Infectious Inquiry: draw two, lose 2, each opponent gets a poison counter.
#[test]
fn infectious_inquiry_draws_and_poisons() {
    let s = Scenario::new()
        .hand(P0, &[INFECTIOUS_INQUIRY])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INFECTIOUS_INQUIRY,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P1).poison(), 1);
    assert_eq!(s.player(P0).poison(), 0);
}

/// Karumonix, the Rat King: toxic 1; other Rats you control have toxic 1;
/// when it enters, look at the top five and take any number of Rats.
#[test]
fn karumonix_grants_toxic_to_rats_and_fetches_rats() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[KARUMONIX_THE_RAT_KING, BLIGHTBELLY_RAT, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[CHITTERING_SKITTERLING])
        .build();
    let karumonix = s.find_on_battlefield(P0, &KARUMONIX_THE_RAT_KING).unwrap();
    let rat = s.find_on_battlefield(P0, &BLIGHTBELLY_RAT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &CHITTERING_SKITTERLING).unwrap();
    assert!(has_toxic(&s, P0, karumonix));
    assert!(has_toxic(&s, P0, rat));
    assert!(!has_toxic(&s, P0, bears), "not a Rat");
    assert!(!has_toxic(&s, P1, theirs), "not yours");

    let s = Scenario::new()
        .hand(P0, &[KARUMONIX_THE_RAT_KING])
        .library(
            P0,
            &[
                BLIGHTBELLY_RAT,
                ISLAND,
                CHITTERING_SKITTERLING,
                ISLAND,
                ISLAND,
                FOREST,
            ],
        )
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &KARUMONIX_THE_RAT_KING,
        vec![],
        Payment::from_pool(),
    ));
    let rat = find_in_library(&s, P0, &BLIGHTBELLY_RAT).unwrap();
    let skitterling = find_in_library(&s, P0, &CHITTERING_SKITTERLING).unwrap();
    let s = choose(&s, P0, vec![rat, skitterling]);
    assert!(s.find_in_hand(P0, &BLIGHTBELLY_RAT).is_some());
    assert!(s.find_in_hand(P0, &CHITTERING_SKITTERLING).is_some());
    assert_eq!(s.player(P0).library.len(), 4);
    // The sixth card, outside the top five, is now on top.
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Forest");
}

/// Necrogen Communion: enchant creature you control; it has toxic 2; when it
/// dies, return that card to the battlefield under your control.
#[test]
fn necrogen_communion_grants_toxic_and_returns_the_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[NECROGEN_COMMUNION, MURDER])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &NECROGEN_COMMUNION,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature you control"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &NECROGEN_COMMUNION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(has_toxic(&s, P0, bears));
    let mut s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &NECROGEN_COMMUNION).is_some());
}

/// Necrosquito: flying; enters with two oil counters; +1/+1 for each oil
/// counter; whenever another creature or artifact you control is put into a
/// graveyard from the battlefield, put an oil counter on it.
#[test]
fn necrosquito_grows_as_your_permanents_die() {
    let s = Scenario::new()
        .hand(P0, &[NECROSQUITO])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &NECROSQUITO, vec![], Payment::from_pool()));
    let mosquito = s.find_on_battlefield(P0, &NECROSQUITO).unwrap();
    assert!(s.has_keyword(mosquito, Keyword::Flying));
    assert_eq!(oil_on(&s, mosquito), 2);
    assert_eq!(s.power(mosquito), Some(2));

    let s = Scenario::new()
        .battlefield(P0, &[NECROSQUITO, SOL_RING])
        .battlefield(P1, &[BEAR_CUB])
        .counters(P0, &NECROSQUITO, oil(), 2)
        .hand(P0, &[MURDER, SHATTER])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 2)
        .build();
    let mosquito = s.find_on_battlefield(P0, &NECROSQUITO).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    // An opponent's creature doesn't count.
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(oil_on(&s, mosquito), 2);
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SHATTER,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    )));
    assert_eq!(oil_on(&s, mosquito), 3);
    assert_eq!(s.power(mosquito), Some(3));
}

/// Nimraiser Paladin: toxic 2; when it enters, return target creature card
/// with mana value 3 or less from your graveyard to your hand.
#[test]
fn nimraiser_paladin_returns_a_cheap_creature_card() {
    let s = Scenario::new()
        .graveyard(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .hand(P0, &[NIMRAISER_PALADIN])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NIMRAISER_PALADIN,
        vec![],
        Payment::from_pool(),
    ));
    let paladin = s.find_on_battlefield(P0, &NIMRAISER_PALADIN).unwrap();
    assert!(has_toxic(&s, P0, paladin));
    assert!(
        refused(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(angel)],
            }
        ),
        "mana value 3 or less"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// The Filigree Sylex: "{T}: Put an oil counter on The Filigree Sylex."
/// "{T}, Sacrifice: Destroy each nonland permanent with mana value equal to
/// the number of oil counters on it." "{T}, Remove ten oil counters from
/// among permanents you control and sacrifice: It deals 10 damage to any
/// target."
#[test]
fn the_filigree_sylex_collects_oil_and_destroys_by_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_FILIGREE_SYLEX])
        .build();
    let sylex = s.find_on_battlefield(P0, &THE_FILIGREE_SYLEX).unwrap();
    let index = ability_index(&s, sylex, "Put an oil counter");
    let s = resolve_top(&activate(&s, P0, sylex, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(oil_on(&s, sylex), 1);

    let s = Scenario::new()
        .battlefield(P0, &[THE_FILIGREE_SYLEX, SOL_RING, GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL, SOL_RING])
        .counters(P0, &THE_FILIGREE_SYLEX, oil(), 2)
        .build();
    let sylex = s.find_on_battlefield(P0, &THE_FILIGREE_SYLEX).unwrap();
    let index = ability_index(&s, sylex, "Destroy each nonland permanent");
    let s = resolve_top(&activate(&s, P0, sylex, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(
        s.find_on_battlefield(P1, &SERRA_ANGEL).is_some(),
        "mana value 5"
    );
    assert!(
        s.find_on_battlefield(P0, &SOL_RING).is_some(),
        "mana value 1"
    );
    assert!(s.find_on_battlefield(P0, &FOREST).is_some(), "a land");

    let s = Scenario::new()
        .battlefield(P0, &[THE_FILIGREE_SYLEX, GRIZZLY_BEARS])
        .counters(P0, &THE_FILIGREE_SYLEX, oil(), 6)
        .counters(P0, &GRIZZLY_BEARS, oil(), 4)
        .build();
    let sylex = s.find_on_battlefield(P0, &THE_FILIGREE_SYLEX).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, sylex, "deals 10 damage");
    let pay = |counters: Vec<(ObjectId, CounterKind, u32)>| Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(counters)],
        ..Payment::from_pool()
    };
    assert!(
        activate(
            &s,
            P0,
            sylex,
            index,
            vec![Target::Player(P1)],
            pay(vec![(sylex, oil(), 6), (bears, oil(), 3)])
        )
        .is_err(),
        "only nine counters"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sylex,
            index,
            vec![Target::Player(P1)],
            pay(vec![(sylex, oil(), 6), (bears, oil(), 4)]),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 10);
    assert!(s.find_on_battlefield(P0, &THE_FILIGREE_SYLEX).is_none());
}

/// Graaz, Unstoppable Juggernaut: Juggernauts you control attack each combat
/// if able and can't be blocked by Walls; other creatures you control have
/// base power and toughness 5/3 and are Juggernauts.
#[test]
fn graaz_makes_your_other_creatures_juggernauts() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAAZ_UNSTOPPABLE_JUGGERNAUT, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let graaz = s
        .find_on_battlefield(P0, &GRAAZ_UNSTOPPABLE_JUGGERNAUT)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!(s.power(graaz), Some(7), "Graaz keeps his own 7/5");
    assert_eq!(s.toughness(graaz), Some(5));
    assert_eq!(s.power(bears), Some(5));
    assert_eq!(s.toughness(bears), Some(3));
    assert!(s.characteristics(bears).unwrap().has_subtype("Juggernaut"));
    assert!(s.characteristics(bears).unwrap().has_subtype("Bear"));
    assert_eq!(s.power(cub), Some(2), "not yours");
    assert!(s.must_attack(graaz));
    assert!(s.must_attack(bears));
    assert!(!s.must_attack(cub));
}

/// Pestilent Syphoner: flying and toxic 1.
#[test]
fn pestilent_syphoner_has_flying_and_toxic() {
    let s = Scenario::new()
        .battlefield(P0, &[PESTILENT_SYPHONER])
        .build();
    let creature = s.find_on_battlefield(P0, &PESTILENT_SYPHONER).unwrap();
    assert!(s.has_keyword(creature, Keyword::Flying));
    assert!(has_toxic(&s, P0, creature));
}

/// Phyrexian Obliterator: trample; whenever a source deals damage to it,
/// that source's controller sacrifices that many permanents.
#[test]
fn phyrexian_obliterator_makes_the_damage_dealers_controller_sacrifice() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[PHYREXIAN_OBLITERATOR])
        .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS, SOL_RING, FOREST])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let obliterator = s.find_on_battlefield(P0, &PHYREXIAN_OBLITERATOR).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    assert!(s.has_keyword(obliterator, Keyword::Trample));
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(obliterator)],
        Payment::from_pool(),
    );
    let s = resolve_all(&s);
    let s = choose(&s, P1, vec![cub, bears, ring]);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
    assert_eq!(s.player(P0).life, 20);
}

/// Ravenous Necrotitan: corrupted: when it enters, sacrifice a creature
/// unless an opponent has three or more poison counters.
#[test]
fn ravenous_necrotitan_sacrifices_a_creature_unless_corrupted() {
    let build = |poison: u32| {
        let mut s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[RAVENOUS_NECROTITAN])
            .mana(P0, ManaType::Black, 4)
            .build();
        s.player_mut(P1).set_poison(poison);
        s
    };
    let s = resolve_all(&cast(
        &build(2),
        P0,
        &RAVENOUS_NECROTITAN,
        vec![],
        Payment::from_pool(),
    ));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_on_battlefield(P0, &RAVENOUS_NECROTITAN).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let s = resolve_all(&cast(
        &build(3),
        P0,
        &RAVENOUS_NECROTITAN,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &RAVENOUS_NECROTITAN).is_some());
}

/// Sheoldred's Edict: choose one: each opponent sacrifices a nontoken
/// creature, a creature token, or a planeswalker.
#[test]
fn sheoldreds_edict_has_three_modes() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS])
        .hand(P0, &[SHEOLDREDS_EDICT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let id = s.find_in_hand(P0, &SHEOLDREDS_EDICT).unwrap();
    let nontoken = resolve_top(&act(
        &s,
        GameAction::cast(P0, id)
            .mode(0)
            .payment(Payment::from_pool())
            .build(),
    ));
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let nontoken = choose(&nontoken, P1, vec![cub]);
    assert!(nontoken.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(nontoken.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Sheoldred's Edict: the token mode takes a creature token, and the
/// planeswalker mode a planeswalker.
#[test]
fn sheoldreds_edict_token_and_planeswalker_modes() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, CRAWLING_CHORUS])
        .permanent(P1, test_jace())
        .hand(P0, &[SHEOLDREDS_EDICT, MURDER])
        .mana(P0, ManaType::Black, 5)
        .build();
    let chorus = s.find_on_battlefield(P1, &CRAWLING_CHORUS).unwrap();
    let s = resolve_all(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(chorus)],
        Payment::from_pool(),
    ));
    assert_eq!(mites(&s, P1), 1);
    let id = s.find_in_hand(P0, &SHEOLDREDS_EDICT).unwrap();
    let tokens = resolve_top(&act(
        &s,
        GameAction::cast(P0, id)
            .mode(1)
            .payment(Payment::from_pool())
            .build(),
    ));
    assert_eq!(mites(&tokens, P1), 0, "the only creature token");
    assert!(tokens.find_on_battlefield(P1, &BEAR_CUB).is_some());
    let walkers = resolve_top(&act(
        &s,
        GameAction::cast(P0, id)
            .mode(2)
            .payment(Payment::from_pool())
            .build(),
    ));
    assert!(walkers.find_on_battlefield_named(P1, "Test Jace").is_none());
    assert_eq!(mites(&walkers, P1), 1);
}

/// Sheoldred's Headcleaver: menace, toxic 2.
#[test]
fn sheoldreds_headcleaver_has_menace_and_toxic_two() {
    let s = Scenario::new()
        .battlefield(P0, &[SHEOLDREDS_HEADCLEAVER])
        .build();
    let headcleaver = s.find_on_battlefield(P0, &SHEOLDREDS_HEADCLEAVER).unwrap();
    assert!(s.has_keyword(headcleaver, Keyword::Menace));
    let s = hit_unblocked(&s, headcleaver);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P1).poison(), 2);
}

/// Stinging Hivemaster: toxic 1; when it dies, a Mite.
#[test]
fn stinging_hivemaster_leaves_a_mite() {
    let s = Scenario::new()
        .battlefield(P0, &[STINGING_HIVEMASTER])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let hivemaster = s.find_on_battlefield(P0, &STINGING_HIVEMASTER).unwrap();
    assert!(has_toxic(&s, P0, hivemaster));
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(hivemaster)],
        Payment::from_pool(),
    );
    let s = resolve_all(&s);
    assert_eq!(mites(&s, P0), 1);
}

/// Testament Bearer: when it dies, look at the top three cards of your
/// library; put one into your hand and the rest into your graveyard.
#[test]
fn testament_bearer_takes_one_of_three() {
    let s = Scenario::new()
        .battlefield(P0, &[TESTAMENT_BEARER])
        .library(P0, &[ISLAND, FOREST, GRIZZLY_BEARS, SOL_RING])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bearer = s.find_on_battlefield(P0, &TESTAMENT_BEARER).unwrap();
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bearer)],
        Payment::from_pool(),
    );
    let s = resolve_all(&s);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).library.len(), 1, "the fourth card stays");
}

/// Vat Emergence: put target creature card from a graveyard onto the
/// battlefield under your control, then proliferate.
#[test]
fn vat_emergence_reanimates_from_any_graveyard() {
    let mut s = Scenario::new()
        .graveyard(P1, &[SERRA_ANGEL])
        .graveyard(P0, &[SOL_RING])
        .hand(P0, &[VAT_EMERGENCE])
        .mana(P0, ManaType::Black, 5)
        .build();
    s.player_mut(P1).set_poison(1);
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &VAT_EMERGENCE,
            vec![Target::Object(ring)],
            Payment::from_pool()
        )
        .is_err(),
        "creature cards only"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &VAT_EMERGENCE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let s = proliferate_choosing(&s, vec![Target::Player(P1)]);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P1).poison(), 2);
}

/// Vat of Rebirth: whenever another artifact or creature you control goes to
/// a graveyard from the battlefield, put an oil counter on it; "{2}{B}, {T},
/// Remove four oil counters: Return target creature card from your
/// graveyard to the battlefield. Activate only as a sorcery."
#[test]
fn vat_of_rebirth_collects_oil_and_returns_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[VAT_OF_REBIRTH, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 6)
        .build();
    let vat = s.find_on_battlefield(P0, &VAT_OF_REBIRTH).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mut mine = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    while !mine.stack.is_empty() {
        mine = resolve_top(&mine);
    }
    assert_eq!(oil_on(&mine, vat), 1);

    let loaded = Scenario::new()
        .battlefield(P0, &[VAT_OF_REBIRTH])
        .counters(P0, &VAT_OF_REBIRTH, oil(), 4)
        .graveyard(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let vat = loaded.find_on_battlefield(P0, &VAT_OF_REBIRTH).unwrap();
    let angel = loaded.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let index = ability_index(&loaded, vat, "Return target creature card");
    let back = resolve_top(
        &activate(
            &loaded,
            P0,
            vat,
            index,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(back.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert_eq!(oil_on(&back, vat), 0);
    let short = Scenario::new()
        .battlefield(P0, &[VAT_OF_REBIRTH])
        .counters(P0, &VAT_OF_REBIRTH, oil(), 3)
        .graveyard(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let vat = short.find_on_battlefield(P0, &VAT_OF_REBIRTH).unwrap();
    let angel = short.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    assert!(
        activate(
            &short,
            P0,
            vat,
            index,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Vraan, Executioner Thane: whenever one or more other creatures you
/// control die, each opponent loses 2 life and you gain 2 life; once each
/// turn.
#[test]
fn vraan_drains_once_a_turn_when_your_creatures_die() {
    let s = Scenario::new()
        .battlefield(P0, &[VRAAN_EXECUTIONER_THANE, GRIZZLY_BEARS, BEAR_CUB])
        .battlefield(P1, &[GIANT_SPIDER])
        .hand(P0, &[MURDER, MURDER, MURDER])
        .mana(P0, ManaType::Black, 9)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let spider = s.find_on_battlefield(P1, &GIANT_SPIDER).unwrap();
    let kill = |s: &GameState, target: ObjectId| {
        let mut s = cast(
            s,
            P0,
            &MURDER,
            vec![Target::Object(target)],
            Payment::from_pool(),
        );
        while !s.stack.is_empty() {
            s = resolve_top(&s);
        }
        s
    };
    // An opponent's creature doesn't trigger it.
    let s = kill(&s, spider);
    assert_eq!(s.player(P1).life, 20);
    let s = kill(&s, bears);
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
    let s = kill(&s, cub);
    assert_eq!(
        (s.player(P0).life, s.player(P1).life),
        (22, 18),
        "once a turn"
    );
}

/// Vraska's Fall: each opponent sacrifices a creature or planeswalker of
/// their choice and gets a poison counter.
#[test]
fn vraskas_fall_sacrifices_and_poisons() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, SOL_RING])
        .hand(P0, &[VRASKAS_FALL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &VRASKAS_FALL, vec![], Payment::from_pool()));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_some());
    assert_eq!(s.player(P1).poison(), 1);
}

/// Whisper of the Dross: -1/-1 until end of turn, then proliferate.
#[test]
fn whisper_of_the_dross_shrinks_and_proliferates() {
    let mut s = Scenario::new()
        .battlefield(P1, &[CRAWLING_CHORUS])
        .hand(P0, &[WHISPER_OF_THE_DROSS])
        .mana(P0, ManaType::Black, 1)
        .build();
    s.player_mut(P1).set_poison(2);
    let chorus = s.find_on_battlefield(P1, &CRAWLING_CHORUS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WHISPER_OF_THE_DROSS,
        vec![Target::Object(chorus)],
        Payment::from_pool(),
    ));
    let s = proliferate_choosing(&s, vec![Target::Player(P1)]);
    assert!(s.find_in_graveyard(P1, &CRAWLING_CHORUS).is_some());
    assert_eq!(s.player(P1).poison(), 3);
}

/// Kinzu of the Bleak Coven: flying; whenever another nontoken creature you
/// control dies, you may pay 2 life and exile it; if you do, create a token
/// copy that's 1/1 with toxic 1.
#[test]
fn kinzu_copies_a_dying_creature_as_a_toxic_one_one() {
    let s = Scenario::new()
        .battlefield(P0, &[KINZU_OF_THE_BLEAK_COVEN, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[MURDER, MURDER])
        .mana(P0, ManaType::Black, 6)
        .build();
    let kinzu = s
        .find_on_battlefield(P0, &KINZU_OF_THE_BLEAK_COVEN)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(kinzu, Keyword::Flying));
    let asked = resolve_all(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let paid = pay(&asked, P0, Some(Payment::from_pool()));
    assert_eq!(paid.player(P0).life, 18);
    exiled(&paid, &GRIZZLY_BEARS);
    let copy = paid.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(paid.object(copy).unwrap().card.is_token);
    assert_eq!((paid.power(copy), paid.toughness(copy)), (Some(1), Some(1)));
    assert!(has_toxic(&paid, P0, copy));
    // Declined: it stays in the graveyard.
    let declined = pay(&asked, P0, None);
    assert_eq!(declined.player(P0).life, 20);
    assert!(declined.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(declined.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    // An opponent's creature dying doesn't trigger it.
    let theirs = resolve_all(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(theirs.pending.is_none());
    assert!(theirs.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

/// Kinzu: the token copies the creature as it last existed on the
/// battlefield (ruling): a Clone that was a Serra Angel makes a Serra Angel.
#[test]
fn kinzu_copies_what_the_dying_creature_was_copying() {
    let s = Scenario::new()
        .battlefield(P0, &[KINZU_OF_THE_BLEAK_COVEN])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[CLONE, MURDER])
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Black, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(&s, P0, &CLONE, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![angel]);
    let clone = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let asked = resolve_all(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(clone)],
        Payment::from_pool(),
    ));
    let paid = pay(&asked, P0, Some(Payment::from_pool()));
    let copy = paid
        .find_on_battlefield(P0, &SERRA_ANGEL)
        .expect("a token copy of the Serra Angel the Clone was");
    assert!(paid.object(copy).unwrap().card.is_token);
    assert!(paid.has_keyword(copy, Keyword::Flying));
    assert_eq!((paid.power(copy), paid.toughness(copy)), (Some(1), Some(1)));
}

/// Kinzu: a token creature dying doesn't trigger it (nontoken only).
#[test]
fn kinzu_ignores_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[KINZU_OF_THE_BLEAK_COVEN, CRAWLING_CHORUS])
        .hand(P0, &[MURDER, MURDER])
        .mana(P0, ManaType::Black, 6)
        .build();
    let chorus = s.find_on_battlefield(P0, &CRAWLING_CHORUS).unwrap();
    // The Chorus dies, leaving a Mite (a token) and triggering Kinzu (it's
    // nontoken): decline, then kill the Mite.
    let s = resolve_all(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(chorus)],
        Payment::from_pool(),
    ));
    let s = if matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::PayCost { .. },
            ..
        })
    ) {
        resolve_all(&pay(&s, P0, None))
    } else {
        s
    };
    let mite = s
        .find_on_battlefield_named(P0, "Phyrexian Mite Token")
        .unwrap();
    let s = resolve_all(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(mite)],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none(), "a token doesn't trigger Kinzu");
}

/// Ichorplate Golem: whenever a creature you control enters, if it has one
/// or more oil counters on it, put an oil counter on it; creatures you
/// control with oil counters get +1/+1.
#[test]
fn ichorplate_golem_adds_oil_to_creatures_that_enter_with_it() {
    let s = Scenario::new()
        .battlefield(P0, &[ICHORPLATE_GOLEM])
        .hand(P0, &[BLADED_AMBASSADOR, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_all(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(oil_on(&s, bears), 0);
    assert_eq!(s.power(bears), Some(2), "no oil counters: no bonus");
    let s = resolve_all(&cast(
        &s,
        P0,
        &BLADED_AMBASSADOR,
        vec![],
        Payment::from_pool(),
    ));
    let ambassador = s.find_on_battlefield(P0, &BLADED_AMBASSADOR).unwrap();
    assert_eq!(oil_on(&s, ambassador), 2, "entered with one, plus one");
    assert_eq!(s.power(ambassador), Some(4), "3/1 with +1/+1");
    assert_eq!(s.toughness(ambassador), Some(2));
}

/// Maze Skullbomb: "{1}, Sacrifice this artifact: Draw a card." and "{2}{G},
/// Sacrifice this artifact: Target creature you control gets +3/+3 and gains
/// trample until end of turn. Draw a card. Activate only as a sorcery."
#[test]
fn maze_skullbomb_pumps_a_creature_you_control_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[MAZE_SKULLBOMB, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bomb = s.find_on_battlefield(P0, &MAZE_SKULLBOMB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let index = ability_index(&s, bomb, "gets +3/+3");
    assert!(
        activate(
            &s,
            P0,
            bomb,
            index,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature you control"
    );
    let hand = s.player(P0).hand.len();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bomb,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bears), Some(5));
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    assert!(s.find_on_battlefield(P0, &MAZE_SKULLBOMB).is_none());
}

/// Mirran Safehouse: it has all activated abilities of all land cards in all
/// graveyards.
#[test]
fn mirran_safehouse_copies_the_activated_abilities_of_graveyard_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[MIRRAN_SAFEHOUSE])
        .graveyard(P1, &[THE_FAIR_BASILICA, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .library(P0, &[ISLAND])
        .build();
    let safehouse = s.find_on_battlefield(P0, &MIRRAN_SAFEHOUSE).unwrap();
    let abilities = s.abilities_of(safehouse);
    let activated: Vec<&Ability> = abilities
        .iter()
        .filter(|a| matches!(a, Ability::Activated(_)))
        .collect();
    assert_eq!(
        activated.len(),
        2,
        "mana and sacrifice-to-draw, not the Bear"
    );
    // The mana ability taps the Safehouse for white.
    let mana_index = abilities
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let tapped = activate(&s, P0, safehouse, mana_index, vec![], Payment::from_pool()).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::White), 2);

    // No land cards in graveyards: no abilities of its own.
    let empty = Scenario::new().battlefield(P0, &[MIRRAN_SAFEHOUSE]).build();
    let safehouse = empty.find_on_battlefield(P0, &MIRRAN_SAFEHOUSE).unwrap();
    assert!(
        !empty
            .abilities_of(safehouse)
            .iter()
            .any(|a| matches!(a, Ability::Activated(_)))
    );
}

/// Monument to Perfection: "{3}, {T}: Search your library for a basic,
/// Sphere, or Locus land card, reveal it, put it into your hand, then
/// shuffle."
#[test]
fn monument_to_perfection_searches_for_basic_and_sphere_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[MONUMENT_TO_PERFECTION])
        .library(P0, &[GRIZZLY_BEARS, THE_FAIR_BASILICA, FOREST, SOL_RING])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let monument = s.find_on_battlefield(P0, &MONUMENT_TO_PERFECTION).unwrap();
    let index = ability_index(&s, monument, "Search your library");
    let searching =
        resolve_top(&activate(&s, P0, monument, index, vec![], Payment::from_pool()).unwrap());
    let sphere = find_in_library(&searching, P0, &THE_FAIR_BASILICA).unwrap();
    let forest = find_in_library(&searching, P0, &FOREST).unwrap();
    let bears = find_in_library(&searching, P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        refused(
            &searching,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears],
            }
        ),
        "a basic, Sphere, or Locus land card only"
    );
    let found = choose(&searching, P0, vec![sphere]);
    assert!(found.find_in_hand(P0, &THE_FAIR_BASILICA).is_some());
    let found = choose(&searching, P0, vec![forest]);
    assert!(found.find_in_hand(P0, &FOREST).is_some());
}

/// Monument to Perfection: "{3}: This artifact becomes a 9/9 Phyrexian
/// Construct artifact creature, loses all abilities, and gains indestructible
/// and toxic 9. Activate only if there are nine or more lands with different
/// names among the basic, Sphere, and Locus lands you control."
#[test]
fn monument_to_perfection_becomes_a_creature_with_nine_different_lands() {
    let nine = [
        PLAINS,
        ISLAND,
        SWAMP,
        MOUNTAIN,
        FOREST,
        THE_AUTONOMOUS_FURNACE,
        THE_DROSS_PITS,
        THE_HUNTER_MAZE,
        THE_SURGICAL_BAY,
    ];
    let build = |lands: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[MONUMENT_TO_PERFECTION])
            .battlefield(P0, lands)
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    let s = build(&nine);
    let monument = s.find_on_battlefield(P0, &MONUMENT_TO_PERFECTION).unwrap();
    let index = ability_index(&s, monument, "becomes a 9/9");
    let s = resolve_top(&activate(&s, P0, monument, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        (s.power(monument), s.toughness(monument)),
        (Some(9), Some(9))
    );
    assert!(s.has_keyword(monument, Keyword::Indestructible));
    assert!(has_toxic(&s, P0, monument));
    let characteristics = s.characteristics(monument).unwrap();
    assert!(characteristics.has_type(CardType::Artifact));
    assert!(characteristics.has_type(CardType::Creature));
    assert!(characteristics.has_subtype("Construct"));
    assert!(
        !s.abilities_of(monument)
            .iter()
            .any(|a| matches!(a, Ability::Activated(_))),
        "loses all abilities"
    );

    // Eight different names: refused; a repeated name doesn't count twice.
    let mut eight: Vec<OracleId> = nine[1..].to_vec();
    let s = build(&eight);
    let monument = s.find_on_battlefield(P0, &MONUMENT_TO_PERFECTION).unwrap();
    assert!(activate(&s, P0, monument, index, vec![], Payment::from_pool()).is_err());
    eight.push(ISLAND);
    let s = build(&eight);
    let monument = s.find_on_battlefield(P0, &MONUMENT_TO_PERFECTION).unwrap();
    assert!(activate(&s, P0, monument, index, vec![], Payment::from_pool()).is_err());
    // An opponent's lands don't count.
    let theirs = Scenario::new()
        .battlefield(P0, &[MONUMENT_TO_PERFECTION])
        .battlefield(P1, &nine)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let monument = theirs
        .find_on_battlefield(P0, &MONUMENT_TO_PERFECTION)
        .unwrap();
    assert!(activate(&theirs, P0, monument, index, vec![], Payment::from_pool()).is_err());
}

/// Myr Convert: toxic 1; "{T}, Pay 2 life: Add one mana of any color."
#[test]
fn myr_convert_pays_life_for_mana_of_any_color() {
    let s = Scenario::new().battlefield(P0, &[MYR_CONVERT]).build();
    let convert = s.find_on_battlefield(P0, &MYR_CONVERT).unwrap();
    assert!(has_toxic(&s, P0, convert));
    let index = s
        .abilities_of(convert)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s =
        activate_for_mana(&s, P0, convert, index, Payment::from_pool(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert_eq!(s.player(P0).life, 18);
    assert!(s.object(convert).unwrap().tapped);
}

/// Myr Custodian: when it enters, scry 2; then each opponent may scry 1.
#[test]
fn myr_custodian_scrys_and_lets_each_opponent_scry() {
    let s = Scenario::new()
        .hand(P0, &[MYR_CUSTODIAN])
        .library(P0, &[ISLAND, FOREST, PLAINS])
        .library(P1, &[SWAMP, MOUNTAIN])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_all(&cast(&s, P0, &MYR_CUSTODIAN, vec![], Payment::from_pool()));
    assert!(is_scry(&s));
    let s = keep_all(&s);
    // The opponent's choice.
    let asked = s.clone();
    let swamp = asked.player(P1).library[0];
    let scrying = option(&asked, P1, 1);
    assert!(is_scry(&scrying));
    let bottomed = choose(&scrying, P1, vec![swamp]);
    assert_ne!(bottomed.player(P1).library[0], swamp);
    let declined = option(&asked, P1, 0);
    assert!(declined.pending.is_none());
    assert_eq!(declined.player(P1).library[0], swamp);
}

/// Myr Kinsmith: when it enters, you may search for a Myr card.
#[test]
fn myr_kinsmith_may_search_for_a_myr() {
    let s = Scenario::new()
        .hand(P0, &[MYR_KINSMITH])
        .library(P0, &[ISLAND, MYR_CONVERT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let asked = resolve_all(&cast(&s, P0, &MYR_KINSMITH, vec![], Payment::from_pool()));
    let declined = option(&asked, P0, 0);
    assert!(declined.find_in_hand(P0, &MYR_CONVERT).is_none());
    let searching = option(&asked, P0, 1);
    let convert = find_in_library(&searching, P0, &MYR_CONVERT).unwrap();
    let bears = find_in_library(&searching, P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        refused(
            &searching,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears],
            }
        ),
        "a Myr card only"
    );
    let found = choose(&searching, P0, vec![convert]);
    assert!(found.find_in_hand(P0, &MYR_CONVERT).is_some());
}

/// Phyrexian Atlas: "{T}: Add one mana of any color."; corrupted: whenever it
/// becomes tapped, each opponent with three or more poison counters loses 1
/// life.
#[test]
fn phyrexian_atlas_drains_corrupted_opponents_when_tapped() {
    for (poison, life) in [(2, 20), (3, 19)] {
        let mut s = Scenario::new().battlefield(P0, &[PHYREXIAN_ATLAS]).build();
        s.player_mut(P1).set_poison(poison);
        let atlas = s.find_on_battlefield(P0, &PHYREXIAN_ATLAS).unwrap();
        let s = activate_for_mana(&s, P0, atlas, 0, Payment::from_pool(), ManaType::Green).unwrap();
        let s = resolve_all(&s);
        assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
        assert_eq!(s.player(P1).life, life, "{poison} poison counters");
    }
}

/// Prophetic Prism: when it enters, draw a card; "{1}, {T}: Add one mana of
/// any color."
#[test]
fn prophetic_prism_draws_and_filters_mana() {
    let s = Scenario::new()
        .hand(P0, &[PROPHETIC_PRISM])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &PROPHETIC_PRISM,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    let prism = s.find_on_battlefield(P0, &PROPHETIC_PRISM).unwrap();
    let index = s
        .abilities_of(prism)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = activate_for_mana(&s, P0, prism, index, Payment::from_pool(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
}

/// Prosthetic Injector: equipped creature gets +0/+2 and has toxic 1; equip
/// {1}.
#[test]
fn prosthetic_injector_adds_toughness_and_toxic() {
    let s = Scenario::new()
        .battlefield(P0, &[PROSTHETIC_INJECTOR, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let injector = s.find_on_battlefield(P0, &PROSTHETIC_INJECTOR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!has_toxic(&s, P0, bears));
    let index = ability_index(&s, injector, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            injector,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(has_toxic(&s, P0, bears));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(4)));
}

/// Whether a scry is waiting for an answer.
fn is_scry(s: &GameState) -> bool {
    matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    )
}

/// Vraska, Betrayal's Sting: "Compleated ({B/P} can be paid with {B} or 2
/// life. If life was paid, this planeswalker enters with two fewer loyalty
/// counters.)"
#[test]
fn vraska_betrayals_sting_enters_with_fewer_loyalty_when_life_pays() {
    let cast_vraska = |life: u32| {
        let s = Scenario::new()
            .hand(P0, &[VRASKA_BETRAYALS_STING])
            .mana(P0, ManaType::Black, 6 - life)
            .build();
        let paid = Payment {
            phyrexian_life: life,
            ..Payment::from_pool()
        };
        let s = resolve_top(&try_cast(&s, P0, &VRASKA_BETRAYALS_STING, vec![], paid).unwrap());
        let id = s.find_on_battlefield(P0, &VRASKA_BETRAYALS_STING).unwrap();
        (
            s.object(id).unwrap().counter(&CounterKind::Loyalty),
            s.player(P0).life,
        )
    };
    assert_eq!(cast_vraska(0), (6, 20));
    assert_eq!(cast_vraska(1), (4, 18));
}

/// Vraska: "0: You draw a card and lose 1 life. Proliferate."
#[test]
fn vraska_betrayals_sting_draws_and_proliferates() {
    let s = Scenario::new()
        .battlefield(P0, &[VRASKA_BETRAYALS_STING, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .unknown_library(P0, 3)
        .build();
    let vraska = s.find_on_battlefield(P0, &VRASKA_BETRAYALS_STING).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, vraska, "0: You draw a card");
    let s = resolve_top(&activate(&s, P0, vraska, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 19);
    let s = proliferate_choosing(&s, vec![Target::Object(cub)]);
    assert_eq!(s.power(cub), Some(4));
}

/// Vraska: "−2: Target creature becomes a Treasure artifact with "{T},
/// Sacrifice this artifact: Add one mana of any color" and loses all other
/// card types and abilities."
#[test]
fn vraska_betrayals_sting_turns_a_creature_into_a_treasure() {
    let s = Scenario::new()
        .battlefield(P0, &[VRASKA_BETRAYALS_STING, BLIGHTBELLY_RAT])
        .build();
    let vraska = s.find_on_battlefield(P0, &VRASKA_BETRAYALS_STING).unwrap();
    let rat = s.find_on_battlefield(P0, &BLIGHTBELLY_RAT).unwrap();
    assert!(total_toxic_of(&s, rat) > 0);
    let i = ability_index(&s, vraska, "−2:");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            vraska,
            i,
            vec![Target::Object(rat)],
            Payment::default(),
        )
        .unwrap(),
    );
    let chars = s.characteristics(rat).unwrap();
    assert!(chars.has_type(CardType::Artifact));
    assert!(!chars.has_type(CardType::Creature));
    assert!(chars.has_subtype("Treasure"));
    assert_eq!(total_toxic_of(&s, rat), 0, "it lost its abilities");
    assert!(s.power(rat).is_none());
    // It taps and is sacrificed for one mana of any color.
    let mana = s
        .abilities_of(rat)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .expect("the Treasure's mana ability");
    let s = activate_for_mana(&s, P0, rat, mana, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert!(s.find_on_battlefield(P0, &BLIGHTBELLY_RAT).is_none());
}

fn total_toxic_of(s: &GameState, id: ObjectId) -> i32 {
    s.evaluate_amount(
        &Amount::Quantity {
            of: Objects::This,
            what: Quantity::TotalToxicValue,
        },
        P0,
        Some(id),
    )
}

/// Vraska: "−9: If target player has fewer than nine poison counters, they
/// get a number of poison counters equal to the difference."
#[test]
fn vraska_betrayals_sting_ultimate_brings_a_player_to_nine_poison_counters() {
    let ultimate = |poison: u32| {
        let mut s = Scenario::new()
            .battlefield(P0, &[VRASKA_BETRAYALS_STING])
            .build();
        let vraska = s.find_on_battlefield(P0, &VRASKA_BETRAYALS_STING).unwrap();
        s.objects
            .get_mut(&vraska)
            .unwrap()
            .counters
            .insert(CounterKind::Loyalty, 9);
        s.player_mut(P1).set_poison(poison);
        let i = ability_index(&s, vraska, "−9:");
        let s = resolve_top(
            &activate(
                &s,
                P0,
                vraska,
                i,
                vec![Target::Player(P1)],
                Payment::default(),
            )
            .unwrap(),
        );
        s.player(P1).poison()
    };
    assert_eq!(ultimate(0), 9);
    assert_eq!(ultimate(4), 9);
    assert_eq!(ultimate(9), 9);
    assert_eq!(ultimate(12), 12, "no fewer than nine: nothing");
}
