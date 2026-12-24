//! Behaviour tests for the white Marvel Super Heroes Commander (MSC)
//! cards, each checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn msc_white_1_creature(
    name: &str,
    cost: &str,
    subtypes: &[&str],
    p: i32,
    t: i32,
) -> CardDefinition {
    CardDefinition::creature(OracleId::new(name), name, cost, subtypes, p, t)
}

fn msc_white_1_hero() -> CardDefinition {
    msc_white_1_creature("Test Hero", "{1}", &["Hero"], 2, 2)
}

fn msc_white_1_soldier() -> CardDefinition {
    msc_white_1_creature("Test Soldier", "{1}", &["Soldier"], 2, 2)
}

fn msc_white_1_charm() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("Test Charm"), "Test Charm", "{0}")
}

fn msc_white_1_named(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(player, name)
        .unwrap_or_else(|| panic!("no {name}"))
}

/// How many +1/+1 counters it has.
fn msc_white_1_plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// How many permanents with that name the player controls.
fn msc_white_1_count(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.characteristics(*id).unwrap().name == name)
        .count()
}

/// The other player gets priority and casts the card, which stays on the
/// stack.
fn msc_white_1_respond(
    s: &GameState,
    player: PlayerId,
    card: &OracleId,
    target: Target,
) -> GameState {
    let other = if player == P0 { P1 } else { P0 };
    let s = if s.priority == Some(other) {
        act(s, GameAction::pass(other))
    } else {
        s.clone()
    };
    cast(&s, player, card, vec![target], Payment::from_pool())
}

fn msc_white_1_ready(scenario: Scenario) -> Scenario {
    plenty(plenty(scenario, P0), P1)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
}

fn msc_white_1_attacking() -> Scenario {
    msc_white_1_ready(Scenario::new().step(Step::DeclareAttackers))
}

fn msc_white_1_refuses_target(s: &GameState, target: ObjectId) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(target)],
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

fn msc_white_1_after_damage(s: &GameState) -> GameState {
    advance_until(s, |s| s.turn.step == Step::EndOfCombat)
}

#[test]
fn amazing_spider_girl_web_slings() {
    let s = Scenario::new()
        .hand(P0, &[AMAZING_SPIDER_GIRL])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let girl = s.find_in_hand(P0, &AMAZING_SPIDER_GIRL).unwrap();
    let web = |returned| Payment {
        additional: vec![AdditionalCost::Return(returned)],
        alternative: Some(AlternativeCost::WebSlinging),
        ..Payment::from_pool()
    };
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    assert!(
        cast_from(&s, P0, girl, vec![], web(lions)).is_err(),
        "untapped"
    );
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast_from(&s, P0, girl, vec![], web(bear)).unwrap());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    let girl = bf(&s, P0, &AMAZING_SPIDER_GIRL);
    assert_eq!(pt(&s, girl), (5, 4));
    assert!(s.has_keyword(girl, Keyword::Flying) && s.has_keyword(girl, Keyword::Vigilance));
}

#[test]
fn ant_man_scott_lang_grows() {
    let s = Scenario::new()
        .battlefield(P0, &[ANT_MAN_SCOTT_LANG])
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &ANT_MAN_SCOTT_LANG, "{4}", vec![]).unwrap());
    let s = resolve_top(&use_ability(&s, P0, &ANT_MAN_SCOTT_LANG, "{4}", vec![]).unwrap());
    assert_eq!(msc_white_1_plus(&s, bf(&s, P0, &ANT_MAN_SCOTT_LANG)), 2);
}

#[test]
fn black_panther_claws_of_bast_grows_a_lone_attacker() {
    let s = msc_white_1_attacking()
        .battlefield(P0, &[BLACK_PANTHER_CLAWS_OF_BAST, BEAR_CUB])
        .build();
    let panther = bf(&s, P0, &BLACK_PANTHER_CLAWS_OF_BAST);
    let bear = bf(&s, P0, &BEAR_CUB);
    let alone = resolve_stack(&attack(&s, P0, &[bear], P1));
    assert_eq!(msc_white_1_plus(&alone, bear), 1);
    assert_eq!(msc_white_1_plus(&alone, panther), 0);
    let together = attack(&s, P0, &[bear, panther], P1);
    assert!(together.stack.is_empty());
}

#[test]
fn black_panther_most_dangerous_strikes_back_at_any_other_target() {
    let s = msc_white_1_ready(Scenario::new())
        .battlefield(P0, &[BLACK_PANTHER_MOST_DANGEROUS])
        .hand(P1, &[SHOCK])
        .build();
    let panther = bf(&s, P0, &BLACK_PANTHER_MOST_DANGEROUS);
    let s = resolve_top(&msc_white_1_respond(
        &s,
        P1,
        &SHOCK,
        Target::Object(panther),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(msc_white_1_refuses_target(&s, panther), "any other target");
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 18));
}

#[test]
fn black_panther_most_dangerous_powers_up_once() {
    let s = msc_white_1_ready(Scenario::new())
        .battlefield(P0, &[BLACK_PANTHER_MOST_DANGEROUS, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let panther = bf(&s, P0, &BLACK_PANTHER_MOST_DANGEROUS);
    let power_up =
        |s: &GameState| use_ability(s, P0, &BLACK_PANTHER_MOST_DANGEROUS, "Power-up", vec![]);
    let s = resolve_top(&power_up(&s).unwrap());
    assert_eq!(msc_white_1_plus(&s, panther), 2);
    assert_eq!(pt(&s, panther), (5, 5), "other creatures");
    assert_eq!(pt(&s, bf(&s, P0, &BEAR_CUB)), (4, 4));
    assert_eq!(pt(&s, bf(&s, P1, &BEAR_CUB)), (2, 2));
    assert!(power_up(&s).is_err(), "only once");
}

#[test]
fn black_panther_most_dangerous_power_up_is_cheaper_the_turn_he_enters() {
    let cast_with = |extra: u32| {
        let s = Scenario::new()
            .hand(P0, &[BLACK_PANTHER_MOST_DANGEROUS])
            .mana(P0, ManaType::White, 3 + extra)
            .build();
        let s = play(&s, P0, &BLACK_PANTHER_MOST_DANGEROUS, vec![]);
        use_ability(&s, P0, &BLACK_PANTHER_MOST_DANGEROUS, "Power-up", vec![]).is_ok()
    };
    // {5}{W}{W} less {2}{W}.
    assert!(cast_with(4));
    assert!(!cast_with(3));
}

#[test]
fn black_widow_intel_expert_both_draw_two() {
    let s = msc_white_1_attacking()
        .battlefield(P0, &[BLACK_WIDOW_INTEL_EXPERT])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let widow = bf(&s, P0, &BLACK_WIDOW_INTEL_EXPERT);
    let s = attack(&s, P0, &[widow], P1);
    let hit = msc_white_1_after_damage(&s);
    assert_eq!(
        (hit.player(P0).hand.len(), hit.player(P1).hand.len()),
        (2, 2)
    );
    let giant = bf(&s, P1, &HILL_GIANT);
    let blocks = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocked = msc_white_1_after_damage(&block(&blocks, P1, giant, widow));
    assert_eq!(
        (blocked.player(P0).hand.len(), blocked.player(P1).hand.len()),
        (0, 0)
    );
}

#[test]
fn blur_of_heroism_draws_and_gives_heroes_flash() {
    let s = msc_white_1_ready(Scenario::new())
        .hand(P0, &[BLUR_OF_HEROISM])
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &BLUR_OF_HEROISM,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 1);

    let s = msc_white_1_ready(Scenario::new().active_player(P1))
        .battlefield(P0, &[BLUR_OF_HEROISM])
        .card_in_hand(P0, msc_white_1_hero())
        .hand(P0, &[BEAR_CUB])
        .build();
    let s = act(&s, GameAction::pass(P1));
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_err());
    let hero = OracleId::new("Test Hero");
    assert!(try_cast(&s, P0, &hero, vec![], Payment::from_pool()).is_ok());
}

#[test]
fn bucky_barnes_eager_ally_finds_an_equipment_hero_or_soldier() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[BUCKY_BARNES_EAGER_ALLY])
        .hand(P0, &[MURDER])
        .library(P0, &[BEAR_CUB, SHORT_SWORD, FOREST])
        .card_in_library(P0, msc_white_1_hero())
        .card_in_library(P0, msc_white_1_soldier())
        .build();
    let bucky = bf(&s, P0, &BUCKY_BARNES_EAGER_ALLY);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bucky)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let library = s.player(P0).library.clone();
    let choosing = |cards: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: cards,
            },
            &ApplyFlags::NONE,
        )
    };
    let id = |card: &OracleId| {
        *library
            .iter()
            .find(|i| s.object(**i).unwrap().card.oracle_id.as_ref() == Some(card))
            .unwrap()
    };
    assert!(choosing(vec![id(&BEAR_CUB)]).is_err());
    assert!(
        choosing(vec![id(&OracleId::new("Test Soldier"))]).is_err(),
        "the fifth card"
    );
    assert!(
        choosing(vec![id(&SHORT_SWORD), id(&OracleId::new("Test Hero"))]).is_err(),
        "one card"
    );
    let took = choose(&s, P0, vec![id(&OracleId::new("Test Hero"))]);
    assert!(took.find_in_hand(P0, &OracleId::new("Test Hero")).is_some());
    assert_eq!(took.player(P0).library.len(), 4);
    assert_eq!(
        took.object(took.player(P0).library[0])
            .unwrap()
            .card
            .oracle_id,
        Some(OracleId::new("Test Soldier")),
        "the rest went to the bottom"
    );
    assert!(
        choose(&s, P0, vec![id(&SHORT_SWORD)])
            .find_in_hand(P0, &SHORT_SWORD)
            .is_some()
    );
    assert_eq!(choose(&s, P0, vec![]).player(P0).library.len(), 5);
}

#[test]
fn captain_america_liberator_finds_a_cheap_equipment() {
    let big = CardDefinition::equipment(OracleId::new("Test Hammer"), "Test Hammer", "{4}", "{1}");
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[CAPTAIN_AMERICA_LIBERATOR])
        .library(P0, &[LOXODON_WARHAMMER, FOREST])
        .card_in_library(P0, big)
        .build();
    let s = resolve_top(&play(&s, P0, &CAPTAIN_AMERICA_LIBERATOR, vec![]));
    let no = option(&s, P0, 0);
    assert_eq!(no.player(P0).library.len(), 3);
    let s = option(&s, P0, 1);
    let library = s.player(P0).library.clone();
    let id = |name: &str| {
        *library
            .iter()
            .find(|i| s.object(**i).unwrap().card.name == name)
            .unwrap()
    };
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![id("Test Hammer")]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![id("Loxodon Warhammer")]);
    assert!(s.find_on_battlefield(P0, &LOXODON_WARHAMMER).is_some());
}

#[test]
fn captain_america_liberator_makes_a_soldier_for_each_equipment_attached() {
    let s = msc_white_1_attacking()
        .battlefield(P0, &[CAPTAIN_AMERICA_LIBERATOR, BONESPLITTER])
        .attached(P0, &SHORT_SWORD, P0, &CAPTAIN_AMERICA_LIBERATOR)
        .attached(P0, &LEONIN_SCIMITAR, P0, &CAPTAIN_AMERICA_LIBERATOR)
        .hand(P1, &[MURDER])
        .build();
    let cap = bf(&s, P0, &CAPTAIN_AMERICA_LIBERATOR);
    let s = attack(&s, P0, &[cap], P1);
    let after = resolve_stack(&s);
    assert_eq!(msc_white_1_count(&after, P0, "Soldier Token"), 2);
    let soldier = msc_white_1_named(&after, P0, "Soldier Token");
    assert_eq!(pt(&after, soldier), (1, 1));
    // Rule 608.2h: as he last existed.
    let killed = resolve_stack(&msc_white_1_respond(&s, P1, &MURDER, Target::Object(cap)));
    assert_eq!(msc_white_1_count(&killed, P0, "Soldier Token"), 2);
}

#[test]
fn captain_america_skybound_battalion() {
    let s = msc_white_1_attacking()
        .battlefield(
            P0,
            &[
                CAPTAIN_AMERICA_SKYBOUND,
                BEAR_CUB,
                SAVANNAH_LIONS,
                HILL_GIANT,
            ],
        )
        .build();
    let cap = bf(&s, P0, &CAPTAIN_AMERICA_SKYBOUND);
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let giant = bf(&s, P0, &HILL_GIANT);
    assert!(
        attack(&s, P0, &[cap, bear], P1).stack.is_empty(),
        "two others needed"
    );
    assert!(
        attack(&s, P0, &[giant, bear, lions], P1).stack.is_empty(),
        "he must attack"
    );
    let s = resolve_stack(&attack(&s, P0, &[cap, bear, lions], P1));
    for id in [cap, bear, lions] {
        assert_eq!(msc_white_1_plus(&s, id), 1);
        assert!(s.has_keyword(id, Keyword::Indestructible));
    }
    assert_eq!(msc_white_1_plus(&s, giant), 0);
    assert!(!s.has_keyword(giant, Keyword::Indestructible));
}

#[test]
fn captain_america_steve_rogers_helps_another_creature() {
    let s = msc_white_1_attacking()
        .battlefield(P0, &[CAPTAIN_AMERICA_STEVE_ROGERS, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let cap = bf(&s, P0, &CAPTAIN_AMERICA_STEVE_ROGERS);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = attack(&s, P0, &[cap], P1);
    assert!(msc_white_1_refuses_target(&s, cap), "another");
    assert!(
        msc_white_1_refuses_target(&s, bf(&s, P1, &HILL_GIANT)),
        "you control"
    );
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(msc_white_1_plus(&s, bear), 1);
    assert!(s.has_keyword(bear, Keyword::Indestructible));
    assert!(!s.has_keyword(cap, Keyword::Indestructible));
    let s = msc_white_1_after_damage(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (24, 16));
}

#[test]
fn captain_america_unbowed_protects_soldiers_and_heroes() {
    let s = msc_white_1_ready(Scenario::new().active_player(P1))
        .hand(P0, &[CAPTAIN_AMERICA_UNBOWED])
        .permanent(P0, msc_white_1_hero())
        .permanent(P0, msc_white_1_soldier())
        .permanent(P1, msc_white_1_hero())
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_stack(&cast(
        &s,
        P0,
        &CAPTAIN_AMERICA_UNBOWED,
        vec![],
        Payment::from_pool(),
    ));
    let safe = |id| s.has_keyword(id, Keyword::Indestructible);
    assert!(safe(bf(&s, P0, &CAPTAIN_AMERICA_UNBOWED)));
    assert!(safe(msc_white_1_named(&s, P0, "Test Hero")));
    assert!(safe(msc_white_1_named(&s, P0, "Test Soldier")));
    assert!(!safe(msc_white_1_named(&s, P1, "Test Hero")));
    assert!(!safe(bf(&s, P0, &BEAR_CUB)));
}

#[test]
fn captain_marvel_shooting_star_exiles_and_both_gain() {
    let s = msc_white_1_ready(Scenario::new())
        .hand(P0, &[CAPTAIN_MARVEL_SHOOTING_STAR])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &CAPTAIN_MARVEL_SHOOTING_STAR, vec![]);
    let none = resolve_stack(&choose_targets(&s, P0, vec![]));
    assert_eq!((none.player(P0).life, none.player(P1).life), (20, 20));
    assert!(none.object(giant).unwrap().is_on_battlefield());
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    // Its controller by the first ability, you by the second.
    assert_eq!((s.player(P0).life, s.player(P1).life), (23, 23));
}

#[test]
fn captain_marvel_shooting_star_attacks_too() {
    let s = msc_white_1_attacking()
        .battlefield(P0, &[CAPTAIN_MARVEL_SHOOTING_STAR])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let marvel = bf(&s, P0, &CAPTAIN_MARVEL_SHOOTING_STAR);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P0, &[marvel], P1);
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert_eq!((s.player(P0).life, s.player(P1).life), (23, 23));
}

#[test]
fn captain_marvel_shooting_star_sees_any_other_creature_exiled() {
    let s = msc_white_1_ready(Scenario::new())
        .battlefield(P0, &[CAPTAIN_MARVEL_SHOOTING_STAR, BEAR_CUB])
        .hand(P0, &[GIANT_GROWTH, MURDER])
        .hand(P1, &[SWORDS_TO_PLOWSHARES])
        .build();
    let marvel = bf(&s, P0, &CAPTAIN_MARVEL_SHOOTING_STAR);
    let bear = bf(&s, P0, &BEAR_CUB);
    let to = vec![Target::Object(bear)];
    let grown = resolve_top(&cast(
        &s,
        P0,
        &GIANT_GROWTH,
        to.clone(),
        Payment::from_pool(),
    ));
    let exiled = resolve_stack(&msc_white_1_respond(
        &grown,
        P1,
        &SWORDS_TO_PLOWSHARES,
        to[0],
    ));
    // 5 from Swords and 5 from her: its power as it last existed.
    assert_eq!(exiled.player(P0).life, 30);
    let died = resolve_stack(&cast(&s, P0, &MURDER, to, Payment::from_pool()));
    assert_eq!(died.player(P0).life, 20, "exiled, not dead");
    let her = resolve_stack(&msc_white_1_respond(
        &s,
        P1,
        &SWORDS_TO_PLOWSHARES,
        Target::Object(marvel),
    ));
    assert_eq!(her.player(P0).life, 26, "a creature other than her");
}

#[test]
fn captains_defense_needs_a_blocking_creature() {
    let s = msc_white_1_attacking()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[CAPTAINS_DEFENSE])
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let bear = bf(&s, P1, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = attack(&s, P0, &[giant], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, bear, giant);
    let s = Scenario::new().mana(P0, ManaType::White, 1).add_to(&s);
    let defend = |t| {
        try_cast(
            &s,
            P0,
            &CAPTAINS_DEFENSE,
            vec![Target::Object(t)],
            Payment::from_pool(),
        )
    };
    assert!(defend(giant).is_err(), "attacking");
    assert!(defend(lions).is_err(), "not blocking");
    let s = resolve_top(&defend(bear).unwrap());
    assert_eq!(pt(&s, bear), (4, 4));
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn doctor_jane_foster_returns_a_card() {
    let s = msc_white_1_ready(Scenario::new())
        .hand(P0, &[DOCTOR_JANE_FOSTER, ANGELS_MERCY])
        .graveyard(P0, &[BEAR_CUB, HILL_GIANT])
        .graveyard(P1, &[BEAR_CUB])
        .build();
    let bear = Target::Object(s.find_in_graveyard(P0, &BEAR_CUB).unwrap());
    let to_hand = play(&s, P0, &DOCTOR_JANE_FOSTER, vec![]);
    assert!(msc_white_1_refuses_target(
        &to_hand,
        to_hand.find_in_graveyard(P0, &HILL_GIANT).unwrap()
    ));
    assert!(msc_white_1_refuses_target(
        &to_hand,
        to_hand.find_in_graveyard(P1, &BEAR_CUB).unwrap()
    ));
    let to_hand = resolve_stack(&choose_targets(&to_hand, P0, vec![bear]));
    assert!(to_hand.find_in_hand(P0, &BEAR_CUB).is_some());
    let s = play(&s, P0, &ANGELS_MERCY, vec![]);
    let s = play(&s, P0, &DOCTOR_JANE_FOSTER, vec![]);
    let s = resolve_stack(&choose_targets(&s, P0, vec![bear]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_none());
}

#[test]
fn doctor_spectrum_modes() {
    let s = msc_white_1_ready(Scenario::new())
        .hand(P0, &[DOCTOR_SPECTRUM])
        .permanent(P0, msc_white_1_hero())
        .permanent(P1, msc_white_1_hero())
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P1, msc_white_1_charm())
        .build();
    let s = play(&s, P0, &DOCTOR_SPECTRUM, vec![]);
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    let walled = resolve_stack(&option(&s, P0, 0));
    let wall = msc_white_1_named(&walled, P0, "Wall Token");
    assert_eq!(pt(&walled, wall), (0, 4));
    assert!(walled.has_keyword(wall, Keyword::Defender));
    let grown = resolve_stack(&option(&s, P0, 1));
    assert_eq!(
        msc_white_1_plus(&grown, msc_white_1_named(&grown, P0, "Test Hero")),
        1
    );
    assert_eq!(
        msc_white_1_plus(&grown, msc_white_1_named(&grown, P1, "Test Hero")),
        0
    );
    assert_eq!(msc_white_1_plus(&grown, bf(&grown, P0, &BEAR_CUB)), 0);
    assert_eq!(
        msc_white_1_plus(&grown, bf(&grown, P0, &DOCTOR_SPECTRUM)),
        0,
        "other"
    );
    let mut broken = option(&s, P0, 2);
    if matches!(broken.pending, Some(Decision::TriggerTargets { .. })) {
        let charm = msc_white_1_named(&broken, P1, "Test Charm");
        broken = choose_targets(&broken, P0, vec![Target::Object(charm)]);
    }
    let broken = resolve_stack(&broken);
    assert!(broken.find_on_battlefield_named(P1, "Test Charm").is_none());
}

#[test]
fn doctor_strange_surgeon_doubles_life() {
    let s = msc_white_1_ready(Scenario::new())
        .battlefield(P0, &[DOCTOR_STRANGE_SURGEON])
        .hand(P0, &[ANGELS_MERCY])
        .hand(P1, &[ANGELS_MERCY])
        .build();
    let s = play(&s, P0, &ANGELS_MERCY, vec![]);
    assert_eq!(s.player(P0).life, 34);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(&s, P1, &ANGELS_MERCY, vec![], Payment::from_pool()));
    assert_eq!(s.player(P1).life, 27);
}

#[test]
fn doctor_strange_surgeon_each_combat() {
    let at_combat = |active, life| {
        let s = Scenario::new()
            .turn(2)
            .active_player(active)
            .life(P0, life)
            .battlefield(P0, &[DOCTOR_STRANGE_SURGEON, BEAR_CUB])
            .battlefield(P1, &[BEAR_CUB, MOUNTAIN])
            .hand(P1, &[SHOCK])
            .build();
        advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat)
    };
    let bear = |s: &GameState, p| {
        (
            pt(s, bf(s, p, &BEAR_CUB)),
            s.has_keyword(bf(s, p, &BEAR_CUB), Keyword::Vigilance),
        )
    };
    assert!(at_combat(P0, 29).stack.is_empty());
    for active in [P0, P1] {
        let s = resolve_stack(&at_combat(active, 30));
        assert_eq!(bear(&s, P0), ((4, 4), true));
        assert_eq!(bear(&s, P1), ((2, 2), false));
        assert_eq!(pt(&s, bf(&s, P0, &DOCTOR_STRANGE_SURGEON)), (4, 7));
    }
    // Rule 603.4: checked again as it resolves.
    let s = act(&at_combat(P0, 30), GameAction::pass(P0));
    let land = bf(&s, P1, &MOUNTAIN);
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::tap(&[land]),
    );
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).life, 28);
    assert_eq!(bear(&s, P0), ((2, 2), false));
}

#[test]
fn donald_blake_guise_of_thor_becomes_a_god() {
    let s = msc_white_1_ready(Scenario::new())
        .battlefield(P0, &[DONALD_BLAKE_GUISE_OF_THOR])
        .build();
    let blake = bf(&s, P0, &DONALD_BLAKE_GUISE_OF_THOR);
    let s =
        resolve_top(&use_ability(&s, P0, &DONALD_BLAKE_GUISE_OF_THOR, "Power-up", vec![]).unwrap());
    let check = |s: &GameState| {
        assert_eq!(pt(s, blake), (3, 5));
        assert!(s.has_keyword(blake, Keyword::Flying) && s.has_keyword(blake, Keyword::Lifelink));
        let c = s.characteristics(blake).unwrap();
        for t in ["God", "Warrior", "Hero"] {
            assert!(c.has_subtype(t), "{t}");
        }
        assert!(!c.has_subtype("Human") && !c.has_subtype("Doctor"));
        assert!(c.supertypes.contains(&Supertype::Legendary));
    };
    check(&s);
    check(&advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::Upkeep
    }));
}

#[test]
fn dora_milaje_elite_catches_up_on_lands() {
    let enters = |mine: &[OracleId], theirs: &[OracleId]| {
        let s = msc_white_1_ready(Scenario::new())
            .hand(P0, &[DORA_MILAJE_ELITE])
            .battlefield(P0, mine)
            .battlefield(P1, theirs)
            .build();
        resolve_stack(&play(&s, P0, &DORA_MILAJE_ELITE, vec![]))
    };
    let s = enters(&[FOREST], &[FOREST, FOREST]);
    let vibranium = msc_white_1_named(&s, P0, "Vibranium Token");
    assert!(s.object(vibranium).unwrap().tapped);
    assert!(s.has_keyword(vibranium, Keyword::Indestructible));
    let even = enters(&[FOREST], &[FOREST]);
    assert!(
        even.find_on_battlefield_named(P0, "Vibranium Token")
            .is_none()
    );
}

#[test]
fn dora_milaje_elite_protects_legends() {
    let s = Scenario::new()
        .battlefield(P0, &[DORA_MILAJE_ELITE, HAWKEYE_CLINT_BARTON, BEAR_CUB])
        .battlefield(P1, &[HAWKEYE_CLINT_BARTON])
        .build();
    let s = resolve_top(&use_ability(&s, P0, &DORA_MILAJE_ELITE, "Sacrifice", vec![]).unwrap());
    assert!(s.find_in_graveyard(P0, &DORA_MILAJE_ELITE).is_some());
    let safe = |p, card: OracleId| s.has_keyword(bf(&s, p, &card), Keyword::Indestructible);
    assert!(safe(P0, HAWKEYE_CLINT_BARTON));
    assert!(!safe(P0, BEAR_CUB));
    assert!(!safe(P1, HAWKEYE_CLINT_BARTON));
}

#[test]
fn everett_k_ross_draws_when_two_attack_you() {
    let s = msc_white_1_ready(
        Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers),
    )
    .battlefield(P0, &[EVERETT_K_ROSS_HAPLESS_ATTACHE, JACE_BELEREN])
    .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
    .build();
    // No card is a commander (903.3).
    let ross = bf(&s, P0, &EVERETT_K_ROSS_HAPLESS_ATTACHE);
    assert_eq!(pt(&s, ross), (1, 3));
    assert!(!s.has_keyword(ross, Keyword::Lifelink));
    let bear = bf(&s, P1, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let jace = bf(&s, P0, &JACE_BELEREN);
    let s2 = resolve_stack(&attack(&s, P1, &[bear, lions], P0));
    assert_eq!(s2.player(P0).hand.len(), 1);
    assert!(attack(&s, P1, &[bear], P0).stack.is_empty());
    let split = vec![
        AttackDeclaration {
            attacker: bear,
            target: AttackTarget::Player(P0),
        },
        AttackDeclaration {
            attacker: lions,
            target: AttackTarget::Planeswalker(jace),
        },
    ];
    let split = act(&s, GameAction::declare_attackers(P1, split).build());
    assert!(split.stack.is_empty(), "only one attacks you");
}

#[test]
fn everett_k_ross_ignores_your_own_attack() {
    let s = msc_white_1_attacking()
        .battlefield(
            P0,
            &[EVERETT_K_ROSS_HAPLESS_ATTACHE, BEAR_CUB, SAVANNAH_LIONS],
        )
        .build();
    let both = [bf(&s, P0, &BEAR_CUB), bf(&s, P0, &SAVANNAH_LIONS)];
    assert!(attack(&s, P0, &both, P1).stack.is_empty());
}

#[test]
fn falcon_and_redwing_make_birds() {
    let s = msc_white_1_attacking()
        .battlefield(P0, &[FALCON_AND_REDWING])
        .hand(P0, &[GIANT_GROWTH])
        .build();
    let falcon = bf(&s, P0, &FALCON_AND_REDWING);
    let s = attack(&s, P0, &[falcon], P1);
    let hit = msc_white_1_after_damage(&s);
    assert_eq!(msc_white_1_count(&hit, P0, "Bird Token"), 1);
    assert_eq!(msc_white_1_plus(&hit, falcon), 1);
    let grown = resolve_top(&cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(falcon)],
        Payment::from_pool(),
    ));
    let hit = msc_white_1_after_damage(&grown);
    assert_eq!(msc_white_1_count(&hit, P0, "Bird Token"), 4);
    assert_eq!(msc_white_1_plus(&hit, falcon), 1);
    let bird = msc_white_1_named(&hit, P0, "Bird Token");
    assert_eq!(pt(&hit, bird), (1, 1));
    assert!(hit.has_keyword(bird, Keyword::Flying));
}

#[test]
fn falcon_joaquin_torres_battalion() {
    let s = msc_white_1_attacking()
        .battlefield(P0, &[FALCON_JOAQUIN_TORRES, BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let falcon = bf(&s, P0, &FALCON_JOAQUIN_TORRES);
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    assert!(attack(&s, P0, &[falcon, bear], P1).stack.is_empty());
    let s = resolve_stack(&attack(&s, P0, &[falcon, bear, lions], P1));
    assert!(s.pending.is_some(), "scry 1");
    assert_eq!(msc_white_1_plus(&s, falcon), 1);
    assert_eq!(msc_white_1_plus(&s, bear), 0);
    let s = keep_all(&s);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

#[test]
fn fall_to_earth_exiles_and_each_player_gains() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[FALL_TO_EARTH])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &FALL_TO_EARTH, vec![Target::Object(giant)]);
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    assert_eq!((s.player(P0).life, s.player(P1).life), (23, 23));
}

#[test]
fn fall_to_earth_cycles_for_a_basic_land() {
    let s = Scenario::new()
        .hand(P0, &[FALL_TO_EARTH])
        .library(P0, &[BEAR_CUB, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &FALL_TO_EARTH).unwrap();
    let i = ability_index(&s, card, "cycling");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &FALL_TO_EARTH).is_some());
}

#[test]
fn foggy_nelson_on_retainer_protects_another() {
    let s = msc_white_1_ready(Scenario::new().active_player(P1))
        .hand(P0, &[FOGGY_NELSON_ON_RETAINER])
        .battlefield(P0, &[BEAR_CUB])
        .hand(P1, &[SHOCK])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &FOGGY_NELSON_ON_RETAINER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(msc_white_1_refuses_target(
        &s,
        bf(&s, P0, &FOGGY_NELSON_ON_RETAINER)
    ));
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(msc_white_1_plus(&s, bear), 1);
    assert_eq!(s.priority, Some(P1));
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let foggy = Target::Object(bf(&s, P0, &FOGGY_NELSON_ON_RETAINER));
    assert!(try_cast(&s, P1, &SHOCK, vec![foggy], Payment::from_pool()).is_ok());
}

#[test]
fn general_thunderbolt_ross_battalion() {
    let s = msc_white_1_attacking()
        .battlefield(
            P0,
            &[
                GENERAL_THUNDERBOLT_ROSS,
                BEAR_CUB,
                SAVANNAH_LIONS,
                HILL_GIANT,
            ],
        )
        .build();
    let ross = bf(&s, P0, &GENERAL_THUNDERBOLT_ROSS);
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    assert!(attack(&s, P0, &[ross, bear], P1).stack.is_empty());
    let s = resolve_stack(&attack(&s, P0, &[ross, bear, lions], P1));
    assert_eq!(pt(&s, ross), (2, 1));
    assert_eq!(pt(&s, bear), (3, 2));
    assert_eq!(pt(&s, lions), (3, 1));
    assert_eq!(pt(&s, bf(&s, P0, &HILL_GIANT)), (3, 3));
}

#[test]
fn hatut_zeraze_strike_force_destroys_and_makes_no_copy() {
    let s = msc_white_1_ready(Scenario::new())
        .hand(P0, &[HATUT_ZERAZE_STRIKE_FORCE])
        .permanent(P1, msc_white_1_charm())
        .build();
    let charm = msc_white_1_named(&s, P1, "Test Charm");
    let s = cast(
        &s,
        P0,
        &HATUT_ZERAZE_STRIKE_FORCE,
        vec![],
        Payment::from_pool(),
    );
    // No card is a commander (903.3), so there's nothing to copy it for.
    let s = resolve_stack(&s);
    assert_eq!(
        s.find_all_on_battlefield(P0, &HATUT_ZERAZE_STRIKE_FORCE)
            .len(),
        1
    );
    let none = resolve_stack(&choose_targets(&s, P0, vec![]));
    assert!(none.find_on_battlefield_named(P1, "Test Charm").is_some());
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(charm)]));
    assert!(s.find_on_battlefield_named(P1, "Test Charm").is_none());
}

#[test]
fn hawkeyes_shot_is_cheaper_at_a_tapped_creature() {
    let s = Scenario::new()
        .hand(P0, &[HAWKEYES_SHOT])
        .battlefield(P1, &[HILL_GIANT])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 3)
        .build();
    let shot = |t| {
        try_cast(
            &s,
            P0,
            &HAWKEYES_SHOT,
            vec![Target::Object(t)],
            Payment::from_pool(),
        )
    };
    assert!(shot(bf(&s, P1, &HILL_GIANT)).is_err());
    let s = resolve_top(&shot(bf(&s, P1, &BEAR_CUB)).unwrap());
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
}

#[test]
fn hawkeye_bowslinger_watches_spells_that_target_creatures() {
    let s = msc_white_1_ready(Scenario::new())
        .battlefield(P0, &[HAWKEYE_BOWSLINGER])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[SHOCK])
        .hand(P1, &[SHOCK])
        .build();
    let hawkeye = bf(&s, P0, &HAWKEYE_BOWSLINGER);
    let bear = Target::Object(bf(&s, P1, &BEAR_CUB));
    let at_player = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(at_player.stack.len(), 1);
    let theirs = msc_white_1_respond(&s, P1, &SHOCK, bear);
    assert_eq!(theirs.stack.len(), 1, "you cast");
    let s = resolve_top(&cast(&s, P0, &SHOCK, vec![bear], Payment::from_pool()));
    assert_eq!(msc_white_1_plus(&s, hawkeye), 1);
    assert!(s.pending.is_some(), "scry 1");
    assert_eq!(keep_all(&s).stack.len(), 1);
}

#[test]
fn hercules_olympian_hero_grows_as_he_attacks() {
    let s = msc_white_1_attacking()
        .battlefield(P0, &[HERCULES_OLYMPIAN_HERO])
        .battlefield(P1, &[BEAR_CUB, HILL_GIANT])
        .build();
    let hercules = bf(&s, P0, &HERCULES_OLYMPIAN_HERO);
    let s = resolve_stack(&attack(&s, P0, &[hercules], P1));
    assert_eq!(pt(&s, hercules), (4, 4));
    assert!(s.has_keyword(hercules, Keyword::Indestructible));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = [bf(&s, P1, &BEAR_CUB), bf(&s, P1, &HILL_GIANT)]
        .into_iter()
        .map(|blocker| BlockDeclaration {
            blocker,
            attacker: hercules,
        })
        .collect();
    let s = act(&s, GameAction::declare_blockers(P1, blocks).build());
    // 2 and 3 at the same time are one time he's dealt damage.
    let s = msc_white_1_after_damage(&s);
    assert_eq!(msc_white_1_plus(&s, hercules), 6);
}

#[test]
fn hercules_olympian_hero_first_damage_each_turn() {
    let s = msc_white_1_ready(Scenario::new())
        .battlefield(P0, &[HERCULES_OLYMPIAN_HERO])
        .hand(P1, &[SHOCK, SHOCK])
        .hand(P0, &[SHOCK])
        .build();
    let hercules = bf(&s, P0, &HERCULES_OLYMPIAN_HERO);
    let s = resolve_stack(&msc_white_1_respond(
        &s,
        P1,
        &SHOCK,
        Target::Object(hercules),
    ));
    assert_eq!(msc_white_1_plus(&s, hercules), 2);
    let s = resolve_stack(&msc_white_1_respond(
        &s,
        P1,
        &SHOCK,
        Target::Object(hercules),
    ));
    assert_eq!(
        msc_white_1_plus(&s, hercules),
        2,
        "the second time this turn"
    );
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    let s = plenty(Scenario::new(), P0).add_to(&s);
    let s = resolve_stack(&msc_white_1_respond(
        &s,
        P0,
        &SHOCK,
        Target::Object(hercules),
    ));
    assert_eq!(
        msc_white_1_plus(&s, hercules),
        4,
        "the first time next turn"
    );
}

#[test]
fn hercules_olympian_hero_must_survive() {
    let s = msc_white_1_ready(Scenario::new())
        .battlefield(P0, &[HERCULES_OLYMPIAN_HERO])
        .hand(P1, &[LIGHTNING_BOLT])
        .build();
    let hercules = bf(&s, P0, &HERCULES_OLYMPIAN_HERO);
    let s = resolve_stack(&msc_white_1_respond(
        &s,
        P1,
        &LIGHTNING_BOLT,
        Target::Object(hercules),
    ));
    let card = s.find_in_graveyard(P0, &HERCULES_OLYMPIAN_HERO).unwrap();
    assert_eq!(msc_white_1_plus(&s, card), 0);
}

#[test]
fn heroic_return_grows_only_a_hero() {
    let s = msc_white_1_ready(Scenario::new())
        .hand(P0, &[HEROIC_RETURN])
        .card_in_graveyard(P0, msc_white_1_hero())
        .graveyard(P0, &[BEAR_CUB])
        .graveyard(P1, &[HILL_GIANT])
        .build();
    let back = |p, card: &OracleId| {
        let target = Target::Object(s.find_in_graveyard(p, card).unwrap());
        try_cast(&s, P0, &HEROIC_RETURN, vec![target], Payment::from_pool())
            .map(|s| resolve_top(&s))
    };
    assert!(back(P1, &HILL_GIANT).is_err());
    let hero = back(P0, &OracleId::new("Test Hero")).unwrap();
    assert_eq!(pt(&hero, msc_white_1_named(&hero, P0, "Test Hero")), (4, 4));
    let bear = back(P0, &BEAR_CUB).unwrap();
    assert_eq!(pt(&bear, bf(&bear, P0, &BEAR_CUB)), (2, 2));
}

#[test]
fn heroic_return_is_cheaper_while_attacked() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .hand(P0, &[HEROIC_RETURN])
        .graveyard(P0, &[BEAR_CUB])
        .battlefield(P0, &[JACE_BELEREN])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 4)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let jace = bf(&s, P0, &JACE_BELEREN);
    let castable = |target| {
        let at = vec![AttackDeclaration {
            attacker: giant,
            target,
        }];
        let s = act(&s, GameAction::declare_attackers(P1, at).build());
        let s = act(&s, GameAction::pass(P1));
        let bear = Target::Object(s.find_in_graveyard(P0, &BEAR_CUB).unwrap());
        try_cast(&s, P0, &HEROIC_RETURN, vec![bear], Payment::from_pool()).is_ok()
    };
    assert!(castable(AttackTarget::Player(P0)));
    assert!(!castable(AttackTarget::Planeswalker(jace)), "attacking you");
}

/// P0 has cast Heroic Sacrifice on their Bear Cub with two +1/+1 counters.
fn msc_white_1_sacrificed() -> GameState {
    let s = msc_white_1_ready(Scenario::new())
        .battlefield(P0, &[BEAR_CUB, HILL_GIANT])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[HEROIC_SACRIFICE, SAVANNAH_LIONS])
        .hand(P1, &[SHOCK, SHOCK, MURDER, SWORDS_TO_PLOWSHARES])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    play(&s, P0, &HEROIC_SACRIFICE, vec![Target::Object(bear)])
}

#[test]
fn heroic_sacrifice_takes_the_damage() {
    let s = msc_white_1_sacrificed();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_stack(&msc_white_1_respond(&s, P1, &SHOCK, Target::Player(P0)));
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.object(bear).unwrap().damage, 2);
    // A creature that arrives later is covered too (611.2c).
    let s = play(&s, P0, &SAVANNAH_LIONS, vec![]);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let s = resolve_top(&msc_white_1_respond(&s, P1, &SHOCK, Target::Object(lions)));
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    // Its counters go on up to one creature you control; you draw either way.
    assert!(msc_white_1_refuses_target(&s, bf(&s, P1, &BEAR_CUB)));
    let hand = s.player(P0).hand.len();
    let none = resolve_stack(&choose_targets(&s, P0, vec![]));
    assert_eq!(none.player(P0).hand.len(), hand + 1);
    assert_eq!(msc_white_1_plus(&none, lions), 0);
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(lions)]));
    assert_eq!(msc_white_1_plus(&s, lions), 2);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

#[test]
fn heroic_sacrifice_ends_when_the_creature_leaves() {
    let s = msc_white_1_sacrificed();
    let bear = Target::Object(bf(&s, P0, &BEAR_CUB));
    let s = resolve_stack(&msc_white_1_respond(&s, P1, &SWORDS_TO_PLOWSHARES, bear));
    assert!(s.pending.is_none(), "it didn't die");
    assert_eq!(s.player(P0).life, 24);
    let s = resolve_stack(&msc_white_1_respond(&s, P1, &SHOCK, Target::Player(P0)));
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn heroic_teamwork_with_and_without_teamwork() {
    let s = msc_white_1_ready(Scenario::new())
        .hand(P0, &[HEROIC_TEAMWORK])
        .battlefield(P0, &[BEAR_CUB, HILL_GIANT])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P0, &HILL_GIANT);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let both = vec![Target::Object(bear), Target::Object(lions)];
    let plain = play(&s, P0, &HEROIC_TEAMWORK, both);
    assert_eq!((pt(&plain, bear), pt(&plain, lions)), ((4, 3), (4, 2)));
    assert_eq!(plain.player(P0).hand.len(), 0);
    let team = |tapped: ObjectId| {
        let payment = Payment {
            additional: vec![AdditionalCost::Teamwork(vec![tapped])],
            ..Payment::from_pool()
        };
        try_cast(
            &s,
            P0,
            &HEROIC_TEAMWORK,
            vec![Target::Object(bear)],
            payment,
        )
    };
    assert!(team(bear).is_err(), "total power 3 or more");
    let teamed = resolve_top(&team(giant).unwrap());
    assert!(teamed.object(giant).unwrap().tapped);
    assert_eq!(pt(&teamed, bear), (4, 3));
    assert_eq!(teamed.player(P0).hand.len(), 1);
}

#[test]
fn hyperions_atomic_vision_scries_if_a_hero_was_beheld() {
    let s = msc_white_1_ready(Scenario::new())
        .hand(P0, &[HYPERIONS_ATOMIC_VISION])
        .card_in_hand(P0, msc_white_1_hero())
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .build();
    let tapped = vec![Target::Object(bf(&s, P1, &BEAR_CUB))];
    let untapped = vec![Target::Object(bf(&s, P1, &HILL_GIANT))];
    assert!(
        try_cast(
            &s,
            P0,
            &HYPERIONS_ATOMIC_VISION,
            untapped,
            Payment::from_pool()
        )
        .is_err()
    );
    let plain = play(&s, P0, &HYPERIONS_ATOMIC_VISION, tapped.clone());
    assert!(plain.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(plain.pending.is_none());
    let behold = |id| Payment {
        additional: vec![AdditionalCost::OptionalCost, AdditionalCost::Behold(id)],
        ..Payment::from_pool()
    };
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &HYPERIONS_ATOMIC_VISION,
            tapped.clone(),
            behold(bear)
        )
        .is_err()
    );
    let hero = s.find_in_hand(P0, &OracleId::new("Test Hero")).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HYPERIONS_ATOMIC_VISION,
        tapped,
        behold(hero),
    ));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.pending.is_some(), "scry 2");
    assert!(keep_all(&s).pending.is_none());
}

#[test]
fn hyperion_supreme_hero_prevents_all_but_one() {
    let s = msc_white_1_ready(Scenario::new())
        .battlefield(P0, &[HYPERION_SUPREME_HERO, HILL_GIANT])
        .permanent(P0, msc_white_1_hero())
        .hand(P1, &[LIGHTNING_BOLT])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let bolt = |t| resolve_stack(&msc_white_1_respond(&s, P1, &LIGHTNING_BOLT, t));
    assert_eq!(bolt(Target::Player(P0)).player(P0).life, 19);
    for id in [
        bf(&s, P0, &HYPERION_SUPREME_HERO),
        msc_white_1_named(&s, P0, "Test Hero"),
    ] {
        assert_eq!(bolt(Target::Object(id)).object(id).unwrap().damage, 1);
    }
    let giant = Target::Object(bf(&s, P0, &HILL_GIANT));
    assert!(bolt(giant).find_on_battlefield(P0, &HILL_GIANT).is_none());
    let theirs = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert_eq!(theirs.player(P1).life, 17);
}

#[test]
fn hyperion_supreme_hero_counts_each_source() {
    let s = msc_white_1_ready(
        Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers),
    )
    .battlefield(P0, &[HYPERION_SUPREME_HERO])
    .battlefield(P1, &[BEAR_CUB, HILL_GIANT])
    .build();
    let both = [bf(&s, P1, &BEAR_CUB), bf(&s, P1, &HILL_GIANT)];
    let s = msc_white_1_after_damage(&attack(&s, P1, &both, P0));
    assert_eq!(s.player(P0).life, 18);
}

#[test]
fn iconic_shield_protects_another_attacker() {
    let s = msc_white_1_attacking()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS, HILL_GIANT])
        .attached(P0, &ICONIC_SHIELD, P0, &BEAR_CUB)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let giant = bf(&s, P0, &HILL_GIANT);
    assert_eq!(pt(&s, bear), (3, 4));
    let alone = attack(&s, P0, &[bear], P1);
    assert!(alone.pending.is_none() && alone.stack.is_empty());
    let s = attack(&s, P0, &[bear, lions], P1);
    assert!(msc_white_1_refuses_target(&s, bear), "another");
    assert!(msc_white_1_refuses_target(&s, giant), "attacking");
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(lions)]));
    assert!(s.has_keyword(lions, Keyword::Indestructible));
    assert!(!s.has_keyword(bear, Keyword::Indestructible));
}

#[test]
fn iconic_shield_equips_for_three() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, ICONIC_SHIELD])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(
        &use_ability(&s, P0, &ICONIC_SHIELD, "Equip", vec![Target::Object(bear)]).unwrap(),
    );
    assert_eq!(pt(&s, bear), (3, 4));
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// P0's next main phase, after P1's turn 2 attack as declared here (on P0,
/// on Jace, or none), with a creature on each side.
fn msc_white_1_after_attack(on: impl Fn(&GameState) -> Option<AttackTarget>) -> GameState {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .hand(P0, &[AVENGE])
        .battlefield(P0, &[JACE_BELEREN, DARKSTEEL_MYR, SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB, HILL_GIANT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let attacks = on(&s)
        .into_iter()
        .map(|target| AttackDeclaration {
            attacker: bear,
            target,
        })
        .collect();
    let s = act(&s, GameAction::declare_attackers(P1, attacks).build());
    msc_white_1_main_of(&s, 3)
}

fn msc_white_1_main_of(s: &GameState, turn: u32) -> GameState {
    advance_until(s, |s| {
        s.turn.number == turn && s.turn.step == Step::PrecombatMain && s.stack.is_empty()
    })
}

/// Whether P0 can cast Avenge with this much white mana.
fn msc_white_1_avenge_for(s: &GameState, white: u32) -> bool {
    let s = Scenario::new().mana(P0, ManaType::White, white).add_to(s);
    try_cast(&s, P0, &AVENGE, vec![], Payment::from_pool()).is_ok()
}

#[test]
fn avenge_costs_less_after_an_opponent_attacked_you() {
    let s = msc_white_1_after_attack(|_| Some(AttackTarget::Player(P0)));
    assert!(msc_white_1_avenge_for(&s, 4));
    assert!(!msc_white_1_avenge_for(&s, 3));
    // Two turns later, that isn't their last turn any more.
    let later = advance_until(&s, |s| {
        s.turn.number == 4 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let later = act(&later, GameAction::declare_attackers(P1, vec![]).build());
    let later = msc_white_1_main_of(&later, 5);
    assert!(msc_white_1_avenge_for(&later, 6));
    assert!(!msc_white_1_avenge_for(&later, 5));
}

#[test]
fn avenge_costs_full_unless_the_attack_was_on_you() {
    // Rule 508.6: attacking a planeswalker you control isn't attacking you.
    let jace =
        msc_white_1_after_attack(|s| Some(AttackTarget::Planeswalker(bf(s, P0, &JACE_BELEREN))));
    let quiet = msc_white_1_after_attack(|_| None);
    for s in [jace, quiet] {
        assert!(msc_white_1_avenge_for(&s, 6));
        assert!(!msc_white_1_avenge_for(&s, 5));
    }
}

/// Your own attacks on them are no reason.
#[test]
fn avenge_ignores_your_own_attack() {
    let s = msc_white_1_ready(Scenario::new().step(Step::DeclareAttackers))
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[AVENGE])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = attack(&s, P0, &[bear], P1);
    let s = msc_white_1_main_of(&s, 3);
    assert!(!msc_white_1_avenge_for(&s, 5));
    assert!(msc_white_1_avenge_for(&s, 6));
}

#[test]
fn avenge_gains_a_life_for_each_creature_destroyed() {
    let s = msc_white_1_after_attack(|_| None);
    let life = s.player(P0).life;
    let s = Scenario::new().mana(P0, ManaType::White, 6).add_to(&s);
    let s = play(&s, P0, &AVENGE, vec![]);
    // The Lions, the Bear and the Giant; the Myr is indestructible.
    assert!(s.find_on_battlefield(P0, &DARKSTEEL_MYR).is_some());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(s.player(P0).life, life + 3);
}

/// Rule 603.10a: she sees the creatures exiled at the same time as she is.
#[test]
fn captain_marvel_shooting_star_sees_creatures_exiled_with_her() {
    let s = msc_white_1_ready(Scenario::new())
        .hand(P0, &[FINAL_JUDGMENT])
        .battlefield(P0, &[CAPTAIN_MARVEL_SHOOTING_STAR, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let s = resolve_stack(&play(&s, P0, &FINAL_JUDGMENT, vec![]));
    assert_eq!(s.player(P0).life, 25, "2 and 3, not her own 6");
}

#[test]
fn captain_marvel_shooting_star_may_exile_herself() {
    let s = msc_white_1_attacking()
        .battlefield(P0, &[CAPTAIN_MARVEL_SHOOTING_STAR])
        .build();
    let marvel = bf(&s, P0, &CAPTAIN_MARVEL_SHOOTING_STAR);
    let s = attack(&s, P0, &[marvel], P1);
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(marvel)]));
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
    assert_eq!(s.player(P0).life, 26);
}

#[test]
fn donald_blake_guise_of_thor_power_up_costs_less_the_turn_he_enters() {
    let after_casting_with = |extra: u32| {
        let s = Scenario::new()
            .hand(P0, &[DONALD_BLAKE_GUISE_OF_THOR])
            .mana(P0, ManaType::White, 2 + extra)
            .build();
        let s = play(&s, P0, &DONALD_BLAKE_GUISE_OF_THOR, vec![]);
        use_ability(&s, P0, &DONALD_BLAKE_GUISE_OF_THOR, "Power-up", vec![]).is_ok()
    };
    // {4}{W}{W} less {1}{W}.
    assert!(after_casting_with(4));
    assert!(!after_casting_with(3));
}

/// With every object a commander: yours get the bonus, theirs don't.
#[test]
fn everett_k_ross_helps_your_commander_creatures() {
    let s = Scenario::new()
        .permanent(P0, with_commanders(&EVERETT_K_ROSS_HAPLESS_ATTACHE))
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let ross = bf(&s, P0, &EVERETT_K_ROSS_HAPLESS_ATTACHE);
    let (mine, theirs) = (bf(&s, P0, &BEAR_CUB), bf(&s, P1, &BEAR_CUB));
    assert_eq!((pt(&s, ross), pt(&s, mine)), ((2, 4), (3, 3)));
    assert_eq!(pt(&s, theirs), (2, 2));
    assert!(s.has_keyword(ross, Keyword::Lifelink) && s.has_keyword(mine, Keyword::Lifelink));
    assert!(!s.has_keyword(theirs, Keyword::Lifelink));
}

/// P0 casts a Bear Cub, which may die, then this Strike Force: how many
/// Strike Forces enter.
fn msc_white_1_strike_forces(card: CardDefinition, bear_dies: bool) -> usize {
    let s = msc_white_1_ready(Scenario::new())
        .hand(P0, &[BEAR_CUB, MURDER])
        .card_in_hand(P0, card)
        .build();
    let mut s = play(&s, P0, &BEAR_CUB, vec![]);
    if bear_dies {
        let bear = bf(&s, P0, &BEAR_CUB);
        s = play(&s, P0, &MURDER, vec![Target::Object(bear)]);
    }
    let mut s = cast(
        &s,
        P0,
        &HATUT_ZERAZE_STRIKE_FORCE,
        vec![],
        Payment::from_pool(),
    );
    while !s.stack.is_empty() || s.pending.is_some() {
        s = match s.pending {
            Some(Decision::TriggerTargets { .. }) => choose_targets(&s, P0, vec![]),
            _ => resolve_top(&s),
        };
    }
    msc_white_1_count(&s, P0, "Hatut Zeraze Strike Force")
}

/// With every object a commander, one cast from hand still isn't cast from
/// the command zone, whether or not it's still around.
#[test]
fn hatut_zeraze_strike_force_ignores_a_commander_cast_from_hand() {
    let card = with_commanders(&HATUT_ZERAZE_STRIKE_FORCE);
    assert_eq!(msc_white_1_strike_forces(card.clone(), false), 1);
    assert_eq!(msc_white_1_strike_forces(card, true), 1);
}

/// A copy for each time, were every spell a commander.
#[test]
fn hatut_zeraze_strike_force_copies_for_each_time() {
    let s = plenty(Scenario::new(), P0)
        .card_in_command_zone(P0, test_commander())
        .card_in_command_zone(P0, test_commander())
        .card_in_hand(P0, with_commanders(&HATUT_ZERAZE_STRIKE_FORCE))
        .build();
    let s = cast_test_commanders(&s, P0, 2);
    let force = &HATUT_ZERAZE_STRIKE_FORCE;
    let mut s = cast(&s, P0, force, vec![], Payment::from_pool());
    while !s.stack.is_empty() || s.pending.is_some() {
        s = match s.pending {
            Some(Decision::TriggerTargets { .. }) => choose_targets(&s, P0, vec![]),
            _ => resolve_top(&s),
        };
    }
    assert_eq!(msc_white_1_count(&s, P0, "Hatut Zeraze Strike Force"), 3);
}

#[test]
fn heroic_sacrifice_takes_combat_damage_to_you() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT, SAVANNAH_LIONS])
        .hand(P0, &[HEROIC_SACRIFICE])
        .mana(P0, ManaType::White, 2)
        .unknown_library(P0, 5)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let both = [bf(&s, P1, &HILL_GIANT), bf(&s, P1, &SAVANNAH_LIONS)];
    let s = act(&attack(&s, P1, &both, P0), GameAction::pass(P1));
    let s = play(&s, P0, &HEROIC_SACRIFICE, vec![Target::Object(bear)]);
    let s = msc_white_1_after_damage(&s);
    assert_eq!(s.player(P0).life, 20);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn heroic_sacrifice_lasts_only_this_turn() {
    let s = msc_white_1_sacrificed();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    let s = plenty(Scenario::new(), P1).add_to(&s);
    let hit = play(&s, P1, &SHOCK, vec![Target::Player(P0)]);
    assert_eq!(hit.player(P0).life, 18);
    let hand = s.player(P0).hand.len();
    let died = play(&s, P1, &MURDER, vec![Target::Object(bear)]);
    assert!(died.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(died.stack.is_empty() && died.pending.is_none());
    assert_eq!(died.player(P0).hand.len(), hand);
}

#[test]
fn heroic_teamwork_needs_one_or_two_different_creatures() {
    let s = msc_white_1_ready(Scenario::new())
        .hand(P0, &[HEROIC_TEAMWORK])
        .battlefield(P0, &[BEAR_CUB, HILL_GIANT, SAVANNAH_LIONS])
        .build();
    let on = |cards: &[OracleId]| {
        let targets = cards
            .iter()
            .map(|c| Target::Object(bf(&s, P0, c)))
            .collect();
        try_cast(&s, P0, &HEROIC_TEAMWORK, targets, Payment::from_pool()).is_ok()
    };
    assert!(on(&[BEAR_CUB]));
    assert!(on(&[BEAR_CUB, HILL_GIANT]));
    assert!(!on(&[]));
    assert!(!on(&[BEAR_CUB, BEAR_CUB]));
    assert!(!on(&[BEAR_CUB, HILL_GIANT, SAVANNAH_LIONS]));
}

/// Behold chooses a Hero you control too (701.4a), not an opponent's.
#[test]
fn hyperions_atomic_vision_beholds_a_hero_you_control() {
    let s = msc_white_1_ready(Scenario::new())
        .hand(P0, &[HYPERIONS_ATOMIC_VISION])
        .permanent(P0, msc_white_1_hero())
        .permanent(P1, msc_white_1_hero())
        .battlefield_tapped(P1, &[BEAR_CUB])
        .build();
    let bear = Target::Object(bf(&s, P1, &BEAR_CUB));
    let behold = |id| {
        let payment = Payment {
            additional: vec![AdditionalCost::OptionalCost, AdditionalCost::Behold(id)],
            ..Payment::from_pool()
        };
        try_cast(&s, P0, &HYPERIONS_ATOMIC_VISION, vec![bear], payment)
    };
    assert!(behold(msc_white_1_named(&s, P1, "Test Hero")).is_err());
    let s = resolve_top(&behold(msc_white_1_named(&s, P0, "Test Hero")).unwrap());
    assert!(s.pending.is_some(), "scry 2");
}

fn white_2_obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn white_2_plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn white_2_stun(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::Named("stun".into()))
}

fn white_2_tapped(s: &GameState, id: ObjectId) -> bool {
    s.object(id).unwrap().tapped
}

/// The permanents named `name` that `p` controls.
fn white_2_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Whether P0 may choose these targets for the trigger being put on the
/// stack.
fn white_2_may_target(s: &GameState, targets: Vec<Target>) -> bool {
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "{:?}",
        s.pending
    );
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets,
        },
        &ApplyFlags::NONE,
    )
    .is_ok()
}

/// P0 casts `card` from the pool with these targets and it alone resolves.
fn white_2_play(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_top(&cast(s, P0, card, targets, Payment::from_pool()))
}

/// P0 may cast `card` with these targets.
fn white_2_castable(s: &GameState, card: &OracleId, targets: Vec<Target>) -> bool {
    try_cast(s, P0, card, targets, Payment::from_pool()).is_ok()
}

/// P0's main phase: nine white and nine of each other mana, `hand` in hand.
fn white_2_main(hand: &[OracleId]) -> Scenario {
    plenty(Scenario::new(), P0).hand(P0, hand)
}

/// P0's declare attackers step with these creatures.
fn white_2_attacking(cards: &[OracleId]) -> Scenario {
    Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, cards)
}

/// From P0's main phase to the beginning of combat trigger on the stack.
fn white_2_combat_trigger(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    })
}

fn white_2_pending_targets(s: &GameState) -> bool {
    matches!(s.pending, Some(Decision::TriggerTargets { .. }))
}

// ----- Infinity Formula

#[test]
fn infinity_formula_attaches_to_your_creature_and_gains_life_on_attack() {
    let s = white_2_main(&[INFINITY_FORMULA])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = white_2_play(&s, &INFINITY_FORMULA, vec![]);
    assert!(!white_2_may_target(&s, vec![white_2_obj(giant)]));
    let s = resolve_top(&choose_targets(&s, P0, vec![white_2_obj(bears)]));
    let formula = bf(&s, P0, &INFINITY_FORMULA);
    assert_eq!(s.object(formula).unwrap().attached_to, Some(bears));
    assert_eq!(pt(&s, bears), (3, 4));
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let life = s.player(P0).life;
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, life + 2);
}

#[test]
fn infinity_formula_equips_for_two() {
    let s = Scenario::new()
        .battlefield(P0, &[INFINITY_FORMULA, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(
        &use_ability(&s, P0, &INFINITY_FORMULA, "Equip", vec![white_2_obj(bears)]).unwrap(),
    );
    assert_eq!(pt(&s, bears), (3, 4));
}

// ----- Invisible Force Field

#[test]
fn invisible_force_field_protects_up_to_four_and_rebounds() {
    let s = white_2_main(&[INVISIBLE_FORCE_FIELD])
        .battlefield(P0, &[GRIZZLY_BEARS, SOL_RING, FOREST, HILL_GIANT, PLAINS])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let ids: Vec<ObjectId> = [GRIZZLY_BEARS, SOL_RING, FOREST, HILL_GIANT, PLAINS]
        .iter()
        .map(|c| bf(&s, P0, c))
        .collect();
    let all: Vec<Target> = ids.iter().map(|i| white_2_obj(*i)).collect();
    let angel = white_2_obj(bf(&s, P1, &SERRA_ANGEL));
    assert!(!white_2_castable(&s, &INVISIBLE_FORCE_FIELD, all.clone()));
    assert!(!white_2_castable(&s, &INVISIBLE_FORCE_FIELD, vec![angel]));
    assert!(white_2_castable(&s, &INVISIBLE_FORCE_FIELD, vec![]));
    let s = white_2_play(&s, &INVISIBLE_FORCE_FIELD, all[..4].to_vec());
    for id in &ids[..4] {
        assert!(s.has_keyword(*id, Keyword::Indestructible));
    }
    assert!(!s.has_keyword(ids[4], Keyword::Indestructible));
    exiled(&s, &INVISIBLE_FORCE_FIELD);
    // Rebound (702.88a): cast it again at your next upkeep.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 1 && s.turn.step == Step::Upkeep
    });
    assert!(
        !s.has_keyword(ids[0], Keyword::Indestructible),
        "until end of turn"
    );
    let s = resolve_top(&s);
    let card = exiled(&s, &INVISIBLE_FORCE_FIELD);
    let s = resolve_top(&cast_from(&s, P0, card, vec![all[4]], free()).unwrap());
    assert!(s.has_keyword(ids[4], Keyword::Indestructible));
    assert!(s.find_in_graveyard(P0, &INVISIBLE_FORCE_FIELD).is_some());
}

// ----- Invisible Woman

#[test]
fn invisible_woman_makes_a_wall_after_a_noncreature_spell() {
    let position = || {
        white_2_main(&[SHOCK, GRIZZLY_BEARS])
            .battlefield(P0, &[INVISIBLE_WOMAN])
            .build()
    };
    let s = white_2_play(&position(), &SHOCK, vec![Target::Player(P1)]);
    let s = resolve_top(&white_2_combat_trigger(&s));
    let walls = white_2_named(&s, P0, "Wall Token");
    assert_eq!(walls.len(), 1);
    assert_eq!(pt(&s, walls[0]), (0, 3));
    assert!(s.has_keyword(walls[0], Keyword::Defender));
    assert!(s.has_keyword(walls[0], Keyword::Reach));
    // A creature spell doesn't count.
    let s = white_2_play(&position(), &GRIZZLY_BEARS, vec![]);
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert!(s.stack.is_empty());
}

#[test]
fn invisible_woman_may_pay_to_pump_an_unblockable_attacker() {
    let s = plenty(white_2_attacking(&[INVISIBLE_WOMAN, GRIZZLY_BEARS]), P0)
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&attack(&s, P0, &[bears], P1));
    let declined = pay(&s, P0, None);
    assert!(declined.stack.is_empty() && declined.pending.is_none());
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(
        white_2_may_target(&s, vec![white_2_obj(giant)]),
        "any creature"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![white_2_obj(bears)]));
    assert_eq!(pt(&s, bears), (4, 2), "two creatures you control");
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(giant, bears)]).is_err());
}

// ----- Mandroid Squadron

#[test]
fn mandroid_squadron_gains_two_life() {
    let (s, _) = cast_creature(&MANDROID_SQUADRON, "{1}{W}");
    assert_eq!(s.player(P0).life, 22);
}

// ----- Matt Murdock, Justice Seeker

#[test]
fn matt_murdock_may_pay_one_for_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[MATT_MURDOCK_JUSTICE_SEEKER, GRIZZLY_BEARS, PLAINS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let plains = bf(&s, P0, &PLAINS);
    let s = resolve_top(&white_2_combat_trigger(&s));
    let declined = pay(&s, P0, None);
    assert!(declined.stack.is_empty() && declined.pending.is_none());
    let s = pay(&s, P0, Some(Payment::tap(&[plains])));
    assert!(!white_2_may_target(&s, vec![white_2_obj(giant)]));
    let s = resolve_top(&choose_targets(&s, P0, vec![white_2_obj(bears)]));
    assert_eq!(white_2_plus(&s, bears), 1);
}

#[test]
fn matt_murdock_gives_ward_to_creatures_with_counters() {
    let position = |counter: Option<CounterKind>| {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[MATT_MURDOCK_JUSTICE_SEEKER, GRIZZLY_BEARS])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 2);
        match counter {
            Some(c) => s.counters(P0, &GRIZZLY_BEARS, c, 1),
            None => s,
        }
        .build()
    };
    let bolt = |s: &GameState| {
        let bears = bf(s, P0, &GRIZZLY_BEARS);
        cast(
            s,
            P1,
            &LIGHTNING_BOLT,
            vec![white_2_obj(bears)],
            Payment::from_pool(),
        )
    };
    let s = bolt(&position(None));
    assert_eq!(s.stack.len(), 1, "no counter, no ward");
    // Any kind of counter.
    for kind in [
        CounterKind::PlusOnePlusOne,
        CounterKind::Named("stun".into()),
    ] {
        let s = resolve_top(&bolt(&position(Some(kind))));
        let countered = pay(&s, P1, None);
        assert!(countered.stack.is_empty());
        assert!(countered.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
        assert!(countered.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
        let paid = pay(&s, P1, Some(Payment::from_pool()));
        let paid = resolve_stack(&paid);
        assert!(paid.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    }
}

// ----- Methods of the Mighty

fn white_2_methods(modes: Vec<usize>, targets: &[OracleId]) -> Result<GameState, InvalidAction> {
    let s = white_2_main(&[METHODS_OF_THE_MIGHTY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SOL_RING, SERRA_ANGEL])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .build();
    let targets = targets.iter().map(|c| white_2_obj(bf(&s, P1, c))).collect();
    let card = s.find_in_hand(P0, &METHODS_OF_THE_MIGHTY).unwrap();
    apply(
        &s,
        GameAction::cast(P0, card)
            .targets(targets)
            .payment(Payment::from_pool())
            .modes(modes)
            .build(),
        &ApplyFlags::NONE,
    )
    .map(|s| resolve_top(&s))
}

#[test]
fn methods_of_the_mighty_does_each_chosen_mode() {
    let s = white_2_methods(vec![0, 1, 2], &[SOL_RING, HILL_GIANT]).unwrap();
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(white_2_plus(&s, bf(&s, P0, &GRIZZLY_BEARS)), 1);
    assert_eq!(white_2_plus(&s, bf(&s, P1, &SERRA_ANGEL)), 0);
    let s = white_2_methods(vec![2], &[]).unwrap();
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_some());
    assert_eq!(white_2_plus(&s, bf(&s, P0, &GRIZZLY_BEARS)), 1);
}

#[test]
fn methods_of_the_mighty_refuses_no_mode_and_untapped_creatures() {
    assert!(white_2_methods(vec![], &[]).is_err());
    assert!(white_2_methods(vec![1], &[SERRA_ANGEL]).is_err());
    assert!(white_2_methods(vec![0], &[HILL_GIANT]).is_err());
}

/// Rule 601.2c: each mode's "target" is its own, so both may name one
/// tapped artifact creature.
#[test]
fn methods_of_the_mighty_may_target_one_permanent_twice() {
    let s = white_2_main(&[METHODS_OF_THE_MIGHTY])
        .battlefield_tapped(P1, &[MEMNITE])
        .build();
    let memnite = white_2_obj(bf(&s, P1, &MEMNITE));
    let card = s.find_in_hand(P0, &METHODS_OF_THE_MIGHTY).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![memnite, memnite])
            .payment(Payment::from_pool())
            .modes(vec![0, 1])
            .build(),
    );
    assert!(resolve_top(&s).find_in_graveyard(P1, &MEMNITE).is_some());
}

// ----- Midnight Angel Armor

#[test]
fn midnight_angel_armor_arms_a_new_soldier() {
    let s = white_2_main(&[MIDNIGHT_ANGEL_ARMOR]).build();
    let s = resolve_top(&white_2_play(&s, &MIDNIGHT_ANGEL_ARMOR, vec![]));
    let soldiers = white_2_named(&s, P0, "Soldier Token");
    assert_eq!(soldiers.len(), 1);
    assert_eq!(pt(&s, soldiers[0]), (4, 4));
    assert!(s.has_keyword(soldiers[0], Keyword::Flying));
    assert!(s.has_keyword(soldiers[0], Keyword::Vigilance));
    let armor = bf(&s, P0, &MIDNIGHT_ANGEL_ARMOR);
    assert_eq!(s.object(armor).unwrap().attached_to, Some(soldiers[0]));
}

// ----- Mockingbird, Bobbi Morse

#[test]
fn mockingbird_bobbi_morse_grows_when_she_survives_damage() {
    let s = white_2_main(&[SHOCK, LIGHTNING_BOLT])
        .battlefield(P0, &[MOCKINGBIRD_BOBBI_MORSE])
        .build();
    let bird = bf(&s, P0, &MOCKINGBIRD_BOBBI_MORSE);
    let shocked = resolve_stack(&white_2_play(&s, &SHOCK, vec![white_2_obj(bird)]));
    assert_eq!(white_2_plus(&shocked, bird), 1, "one, not that many");
    let bolted = resolve_stack(&white_2_play(&s, &LIGHTNING_BOLT, vec![white_2_obj(bird)]));
    assert!(
        bolted
            .find_in_graveyard(P0, &MOCKINGBIRD_BOBBI_MORSE)
            .is_some()
    );
}

#[test]
fn mockingbird_bobbi_morse_gets_one_counter_for_simultaneous_damage() {
    let s = white_2_attacking(&[MOCKINGBIRD_BOBBI_MORSE])
        .battlefield(P1, &[LLANOWAR_ELVES, LLANOWAR_ELVES])
        .build();
    let bird = bf(&s, P0, &MOCKINGBIRD_BOBBI_MORSE);
    let elves = s.find_all_on_battlefield(P1, &LLANOWAR_ELVES);
    let s = to_declare_blockers(&attack(&s, P0, &[bird], P1));
    let s = try_declare_blocks(&s, P1, &[(elves[0], bird), (elves[1], bird)]).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.object(bird).unwrap().damage, 2);
    assert_eq!(white_2_plus(&s, bird), 1);
}

// ----- Nick Fury, Spymaster

#[test]
fn nick_fury_spymaster_drops_in_a_cheap_creature_attacking() {
    let s = white_2_attacking(&[NICK_FURY_SPYMASTER, GRIZZLY_BEARS])
        .hand(P0, &[HILL_GIANT])
        .library(P0, &[AGENT_OF_ATLAS, ISLAND])
        .build();
    let fury = bf(&s, P0, &NICK_FURY_SPYMASTER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let together = attack(&s, P0, &[fury, bears], P1);
    assert!(together.stack.is_empty(), "not alone");
    let s = resolve_top(&attack(&s, P0, &[bears], P1));
    let atlas = s.find_in_hand(P0, &AGENT_OF_ATLAS).expect("drawn first");
    let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![giant],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 4"
    );
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_in_hand(P0, &AGENT_OF_ATLAS).is_some());
    let s = choose(&s, P0, vec![atlas]);
    let atlas = bf(&s, P0, &AGENT_OF_ATLAS);
    assert!(white_2_tapped(&s, atlas));
    assert!(s.object(atlas).unwrap().is_attacking());
    assert!(s.has_keyword(atlas, Keyword::Indestructible));
    assert!(!s.has_keyword(bears, Keyword::Indestructible));
    assert!(s.stack.is_empty(), "it wasn't declared as an attacker");
}

// ----- Nighthawk, Dark Defender

#[test]
fn nighthawk_dark_defender_pumps_for_himself_and_other_heroes() {
    let s = white_2_main(&[NIGHTHAWK_DARK_DEFENDER, AGENT_OF_ATLAS, SAVANNAH_LIONS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = white_2_play(&s, &NIGHTHAWK_DARK_DEFENDER, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![white_2_obj(bears)]));
    assert_eq!(pt(&s, bears), (3, 3));
    let nighthawk = bf(&s, P0, &NIGHTHAWK_DARK_DEFENDER);
    let s = white_2_play(&s, &AGENT_OF_ATLAS, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![white_2_obj(nighthawk)]));
    assert_eq!(pt(&s, nighthawk), (3, 2));
    let s = white_2_play(&s, &SAVANNAH_LIONS, vec![]);
    assert!(s.stack.is_empty() && s.pending.is_none(), "not a Hero");
}

#[test]
fn nighthawk_dark_defender_ignores_an_opponents_hero() {
    let s = plenty(Scenario::new().active_player(P1), P1)
        .hand(P1, &[AGENT_OF_ATLAS])
        .battlefield(P0, &[NIGHTHAWK_DARK_DEFENDER])
        .build();
    let s = play(&s, P1, &AGENT_OF_ATLAS, vec![]);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

// ----- Origin of Captain America

#[test]
fn origin_of_captain_america_chapter_one_grows_your_creature() {
    let s = white_2_main(&[ORIGIN_OF_CAPTAIN_AMERICA])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = white_2_play(&s, &ORIGIN_OF_CAPTAIN_AMERICA, vec![]);
    assert!(!white_2_may_target(&s, vec![white_2_obj(giant)]));
    let s = resolve_top(&choose_targets(&s, P0, vec![white_2_obj(bears)]));
    assert_eq!(pt(&s, bears), (3, 3));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
    assert!(s.has_keyword(bears, Keyword::Vigilance));
}

/// The Origin with `lore` counters as P0's draw step begins.
fn white_2_origin(lore: u32) -> GameState {
    Scenario::new()
        .turn(2)
        .step(Step::Draw)
        .battlefield(P0, &[ORIGIN_OF_CAPTAIN_AMERICA, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .counters(
            P0,
            &ORIGIN_OF_CAPTAIN_AMERICA,
            CounterKind::lore(),
            lore - 1,
        )
        .unknown_library(P0, 5)
        .build()
}

#[test]
fn origin_of_captain_america_chapter_two_makes_a_sturdy_shield() {
    let s = resolve_top(&advance_until(&white_2_origin(1), |s| !s.stack.is_empty()));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let shields: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name.starts_with("Sturdy Shield"))
        .map(|o| o.id)
        .collect();
    assert_eq!(shields.len(), 1);
    assert_eq!(s.object(shields[0]).unwrap().attached_to, None);
    let s = Scenario::new().mana(P0, ManaType::Colorless, 2).add_to(&s);
    let equip = ability_index(&s, shields[0], "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            shields[0],
            equip,
            vec![white_2_obj(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(pt(&s, bears), (3, 4));
}

#[test]
fn origin_of_captain_america_chapter_three_stuns_up_to_one_creature() {
    let s = advance_until(&white_2_origin(2), white_2_pending_targets);
    let giant = bf(&s, P1, &HILL_GIANT);
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(!white_2_tapped(&none, giant));
    let s = resolve_top(&choose_targets(&s, P0, vec![white_2_obj(giant)]));
    assert!(white_2_tapped(&s, giant));
    assert_eq!(white_2_stun(&s, giant), 1);
    assert!(
        s.find_in_graveyard(P0, &ORIGIN_OF_CAPTAIN_AMERICA)
            .is_some()
    );
}

// ----- Peggy Carter, Secret Agent

#[test]
fn peggy_carter_secret_agent_makes_a_lone_attacker_indestructible() {
    let s = white_2_attacking(&[PEGGY_CARTER_SECRET_AGENT, GRIZZLY_BEARS]).build();
    let peggy = bf(&s, P0, &PEGGY_CARTER_SECRET_AGENT);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(attack(&s, P0, &[peggy, bears], P1).stack.is_empty());
    let s = resolve_top(&attack(&s, P0, &[bears], P1));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    assert!(!s.has_keyword(peggy, Keyword::Indestructible));
}

// ----- Photon, Lady of Light

#[test]
fn photon_lady_of_light_blinks_up_to_one_other_creature() {
    let s = white_2_attacking(&[PHOTON_LADY_OF_LIGHT, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .build();
    let photon = bf(&s, P0, &PHOTON_LADY_OF_LIGHT);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P0, &[photon], P1);
    assert!(!white_2_may_target(&s, vec![white_2_obj(photon)]));
    assert!(!white_2_may_target(&s, vec![white_2_obj(giant)]));
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!(bf(&none, P0, &GRIZZLY_BEARS), bears);
    let s = resolve_top(&choose_targets(&s, P0, vec![white_2_obj(bears)]));
    let back = bf(&s, P0, &GRIZZLY_BEARS);
    assert_ne!(back, bears, "a new object (400.7)");
    assert_eq!(white_2_plus(&s, back), 0);
}

#[test]
fn photon_lady_of_light_returns_it_under_its_owners_control() {
    let s = plenty(Scenario::new().active_player(P1), P1)
        .hand(P1, &[HARMLESS_OFFERING])
        .battlefield(P0, &[PHOTON_LADY_OF_LIGHT])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = give_away(&s, P1, giant);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let photon = bf(&s, P0, &PHOTON_LADY_OF_LIGHT);
    let s = attack(&s, P0, &[photon], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![white_2_obj(giant)]));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

// ----- Quantum Entanglement

#[test]
fn quantum_entanglement_blinks_when_it_enters_if_you_pay() {
    let s = white_2_main(&[QUANTUM_ENTANGLEMENT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&white_2_play(&s, &QUANTUM_ENTANGLEMENT, vec![]));
    let declined = pay(&s, P0, None);
    assert!(declined.stack.is_empty() && declined.pending.is_none());
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(!white_2_may_target(&s, vec![white_2_obj(giant)]));
    let s = resolve_top(&choose_targets(&s, P0, vec![white_2_obj(bears)]));
    assert_ne!(bf(&s, P0, &GRIZZLY_BEARS), bears);
}

#[test]
fn quantum_entanglement_blinks_at_your_end_step_only() {
    let s = Scenario::new()
        .battlefield(P0, &[QUANTUM_ENTANGLEMENT, GRIZZLY_BEARS, PLAINS, PLAINS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = pay(&resolve_top(&s), P0, Some(Payment::tap(&plains)));
    let s = resolve_top(&choose_targets(&s, P0, vec![white_2_obj(bears)]));
    assert_ne!(bf(&s, P0, &GRIZZLY_BEARS), bears);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::End
    });
    assert!(s.stack.is_empty(), "not the opponent's end step");
}

// ----- Royal Talon Fighter Jet

#[test]
fn royal_talon_fighter_jet_makes_a_soldier_per_counter_as_it_enters() {
    let s = white_2_main(&[ROYAL_TALON_FIGHTER_JET, DISENCHANT]).build();
    let cast_for = |x| {
        resolve_top(&cast_x(
            &s,
            P0,
            &ROYAL_TALON_FIGHTER_JET,
            vec![],
            x,
            Payment::from_pool(),
        ))
    };
    let two = cast_for(2);
    let jet = bf(&two, P0, &ROYAL_TALON_FIGHTER_JET);
    assert_eq!(white_2_plus(&two, jet), 2);
    let done = resolve_stack(&two);
    assert_eq!(white_2_named(&done, P0, "Soldier Token").len(), 2);
    // Rule 113.7a: gone by then, its last known counters count.
    let gone = white_2_play(&two, &DISENCHANT, vec![white_2_obj(jet)]);
    assert!(
        gone.find_on_battlefield(P0, &ROYAL_TALON_FIGHTER_JET)
            .is_none()
    );
    let gone = resolve_stack(&gone);
    assert_eq!(white_2_named(&gone, P0, "Soldier Token").len(), 2);
    let zero = resolve_stack(&cast_for(0));
    assert!(white_2_named(&zero, P0, "Soldier Token").is_empty());
}

#[test]
fn royal_talon_fighter_jet_makes_soldiers_attacking_crewed() {
    let s = Scenario::new()
        .battlefield(P0, &[ROYAL_TALON_FIGHTER_JET, GRIZZLY_BEARS])
        .counters(P0, &ROYAL_TALON_FIGHTER_JET, CounterKind::PlusOnePlusOne, 3)
        .build();
    let jet = bf(&s, P0, &ROYAL_TALON_FIGHTER_JET);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let crew = ability_index(&s, jet, "Crew 2");
    let s = resolve_top(&activate(&s, P0, jet, crew, vec![], tapping(&[bears])).unwrap());
    assert_eq!(pt(&s, jet), (4, 4));
    assert!(s.has_keyword(jet, Keyword::Flying));
    let s = attack(&to_declare_attackers(&s), P0, &[jet], P1);
    let s = resolve_top(&s);
    assert_eq!(white_2_named(&s, P0, "Soldier Token").len(), 3);
}

// ----- Secure Detention

#[test]
fn secure_detention_stops_a_creature_and_its_abilities() {
    let s = white_2_main(&[SECURE_DETENTION])
        .battlefield(P0, &[GRIZZLY_BEARS, GLORIOUS_ANTHEM])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .build();
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let anthem = bf(&s, P0, &GLORIOUS_ANTHEM);
    assert!(!white_2_castable(
        &s,
        &SECURE_DETENTION,
        vec![white_2_obj(anthem)]
    ));
    let tap = |s: &GameState| {
        let s = act(s, GameAction::pass(P0));
        activate(&s, P1, elves, 0, vec![], Payment::default()).is_ok()
    };
    assert!(tap(&s));
    let s = white_2_play(&s, &SECURE_DETENTION, vec![white_2_obj(elves)]);
    let s = resolve_stack(&s);
    assert_eq!(white_2_named(&s, P0, "Soldier Token").len(), 1);
    assert!(!tap(&s), "mana abilities included");
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let blocked = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
            || s.turn.step == Step::EndOfCombat
    });
    assert!(try_declare_blocks(&blocked, P1, &[(elves, bears)]).is_err());
}

#[test]
fn secure_detention_may_enchant_an_artifact() {
    let s = white_2_main(&[SECURE_DETENTION])
        .battlefield(P1, &[SOL_RING])
        .build();
    let ring = bf(&s, P1, &SOL_RING);
    let s = resolve_stack(&white_2_play(
        &s,
        &SECURE_DETENTION,
        vec![white_2_obj(ring)],
    ));
    let s = act(&s, GameAction::pass(P0));
    assert!(activate(&s, P1, ring, 0, vec![], Payment::default()).is_err());
}

// ----- Soldier On

#[test]
fn soldier_on_grows_and_untaps() {
    let s = white_2_main(&[SOLDIER_ON])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = white_2_play(&s, &SOLDIER_ON, vec![white_2_obj(bears)]);
    assert_eq!(pt(&s, bears), (4, 4));
    assert!(!white_2_tapped(&s, bears));
}

// ----- Strategic Intervention

#[test]
fn strategic_intervention_pumps_a_lone_attacker_and_taps() {
    let s = white_2_attacking(&[STRATEGIC_INTERVENTION, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let together = attack(&s, P0, &[bears, lions], P1);
    assert!(together.stack.is_empty() && together.pending.is_none());
    let s = attack(&s, P0, &[bears], P1);
    assert!(!white_2_may_target(&s, vec![white_2_obj(lions)]));
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!(pt(&none, bears), (3, 3));
    assert!(!white_2_tapped(&none, giant));
    let s = resolve_top(&choose_targets(&s, P0, vec![white_2_obj(giant)]));
    assert_eq!(pt(&s, bears), (3, 3));
    assert!(white_2_tapped(&s, giant));
}

// ----- Stunning Shot

#[test]
fn stunning_shot_grows_yours_and_stuns_theirs() {
    let s = white_2_main(&[STUNNING_SHOT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let (mine, theirs) = (white_2_obj(bears), white_2_obj(giant));
    assert!(!white_2_castable(&s, &STUNNING_SHOT, vec![theirs, mine]));
    for (targets, plus, stun) in [
        (vec![mine, theirs], 2, 1),
        (vec![mine, Target::Unchosen], 2, 0),
        (vec![Target::Unchosen, theirs], 0, 1),
    ] {
        let s = white_2_play(&s, &STUNNING_SHOT, targets);
        assert_eq!(white_2_plus(&s, bears), plus);
        assert_eq!(white_2_stun(&s, giant), stun);
        assert_eq!(white_2_tapped(&s, giant), stun == 1);
        assert!(!white_2_tapped(&s, bears));
    }
}

// ----- The Falcon, Sam Wilson

#[test]
fn the_falcon_sam_wilson_grows_your_other_creatures() {
    let s = white_2_main(&[THE_FALCON_SAM_WILSON])
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let s = resolve_stack(&white_2_play(&s, &THE_FALCON_SAM_WILSON, vec![]));
    assert_eq!(white_2_plus(&s, bf(&s, P0, &GRIZZLY_BEARS)), 1);
    assert_eq!(white_2_plus(&s, bf(&s, P0, &SAVANNAH_LIONS)), 1);
    assert_eq!(white_2_plus(&s, bf(&s, P0, &THE_FALCON_SAM_WILSON)), 0);
    assert_eq!(white_2_plus(&s, bf(&s, P1, &HILL_GIANT)), 0);
}

// ----- The Howling Commandos

#[test]
fn the_howling_commandos_pump_creatures_and_give_soldiers_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_HOWLING_COMMANDOS, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &THE_HOWLING_COMMANDOS, "{5}", vec![]).unwrap());
    let commandos = bf(&s, P0, &THE_HOWLING_COMMANDOS);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, commandos), (4, 2));
    assert_eq!(pt(&s, bears), (3, 3));
    assert_eq!(pt(&s, bf(&s, P1, &HILL_GIANT)), (3, 3));
    assert!(s.has_keyword(commandos, Keyword::Vigilance));
    assert!(!s.has_keyword(bears, Keyword::Vigilance));
}

// ----- The Wasp, Janet Van Dyne

#[test]
fn the_wasp_janet_van_dyne_hits_a_tapped_opposing_creature() {
    let s = white_2_main(&[THE_WASP_JANET_VAN_DYNE])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = white_2_play(&s, &THE_WASP_JANET_VAN_DYNE, vec![]);
    assert!(!white_2_may_target(&s, vec![white_2_obj(mine)]));
    assert!(!white_2_may_target(&s, vec![white_2_obj(giant)]));
    let s = resolve_top(&choose_targets(&s, P0, vec![white_2_obj(angel)]));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

// ----- Ultimate Alliance

#[test]
fn ultimate_alliance_counts_your_creatures() {
    let s = white_2_main(&[ULTIMATE_ALLIANCE])
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS, SOL_RING])
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert!(!white_2_castable(
        &s,
        &ULTIMATE_ALLIANCE,
        vec![Target::Player(P1)]
    ));
    let s = white_2_play(&s, &ULTIMATE_ALLIANCE, vec![white_2_obj(angel)]);
    assert_eq!(s.object(angel).unwrap().damage, 2);
}

// ----- Ultimate Nullification

#[test]
fn ultimate_nullification_exiles_all_creatures_and_graveyards() {
    let s = white_2_main(&[ULTIMATE_NULLIFICATION])
        .battlefield(P0, &[ISAMARU_HOUND_OF_KONDA, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SOL_RING])
        .graveyard(P0, &[SHOCK])
        .graveyard(P1, &[SERRA_ANGEL, FOREST])
        .library(P0, &[ISLAND, PLAINS])
        .build();
    let isamaru = bf(&s, P0, &ISAMARU_HOUND_OF_KONDA);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(!white_2_castable(&s, &ULTIMATE_NULLIFICATION, vec![]));
    let with = |id| try_cast(&s, P0, &ULTIMATE_NULLIFICATION, vec![], sacrificing(id));
    assert!(with(bears).is_err(), "not legendary");
    let s = resolve_top(&with(isamaru).unwrap());
    for p in [P0, P1] {
        assert!(s.player(p).graveyard.is_empty());
    }
    for card in [
        &ISAMARU_HOUND_OF_KONDA,
        &GRIZZLY_BEARS,
        &HILL_GIANT,
        &SHOCK,
        &SERRA_ANGEL,
        &FOREST,
    ] {
        exiled(&s, card);
    }
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_some());
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 3);
    assert_eq!(
        s.object(*library.last().unwrap())
            .unwrap()
            .card
            .oracle_id
            .as_ref(),
        Some(&ULTIMATE_NULLIFICATION)
    );
}

// ----- Valkyrior Skyrider

#[test]
fn valkyrior_skyrider_gains_four_life() {
    let (s, _) = cast_creature(&VALKYRIOR_SKYRIDER, "{4}{W}");
    assert_eq!(s.player(P0).life, 24);
}

// ----- Vault Guardsman

#[test]
fn vault_guardsman_exiles_until_it_leaves() {
    let s = white_2_main(&[VAULT_GUARDSMAN, MURDER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SOL_RING, FOREST])
        .build();
    let ring = bf(&s, P1, &SOL_RING);
    let forest = bf(&s, P1, &FOREST);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = white_2_play(&s, &VAULT_GUARDSMAN, vec![]);
    assert!(!white_2_may_target(&s, vec![white_2_obj(forest)]));
    assert!(!white_2_may_target(&s, vec![white_2_obj(bears)]));
    let s = resolve_top(&choose_targets(&s, P0, vec![white_2_obj(ring)]));
    exiled(&s, &SOL_RING);
    let guardsman = bf(&s, P0, &VAULT_GUARDSMAN);
    let s = white_2_play(&s, &MURDER, vec![white_2_obj(guardsman)]);
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_some());
}

#[test]
fn vault_guardsman_has_convoke() {
    let s = Scenario::new()
        .hand(P0, &[VAULT_GUARDSMAN])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(!white_2_castable(&s, &VAULT_GUARDSMAN, vec![]));
    let s = cast(
        &s,
        P0,
        &VAULT_GUARDSMAN,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Convoke(vec![bears])],
            ..Payment::from_pool()
        },
    );
    assert!(white_2_tapped(&s, bears));
}

// ----- Virtuous Variant

#[test]
fn virtuous_variant_puts_a_counter_on_your_creature() {
    let s = white_2_main(&[VIRTUOUS_VARIANT])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = white_2_play(&s, &VIRTUOUS_VARIANT, vec![]);
    let variant = bf(&s, P0, &VIRTUOUS_VARIANT);
    if white_2_pending_targets(&s) {
        assert!(!white_2_may_target(&s, vec![white_2_obj(giant)]));
        let s = resolve_top(&choose_targets(&s, P0, vec![white_2_obj(variant)]));
        assert_eq!(pt(&s, variant), (2, 3));
    } else {
        panic!("expected its target, got {:?}", s.pending);
    }
}

// ----- Wakandan Shield Guard

#[test]
fn wakandan_shield_guard_brings_a_soldier() {
    let (s, _) = cast_creature(&WAKANDAN_SHIELD_GUARD, "{1}{W}");
    let soldiers = white_2_named(&s, P0, "Soldier Token");
    assert_eq!(soldiers.len(), 1);
    assert_eq!(pt(&s, soldiers[0]), (1, 1));
}

// ----- Wall Off

#[test]
fn wall_off_costs_less_for_each_opposing_creature() {
    let position = |theirs: usize, white: u32| {
        Scenario::new()
            .hand(P0, &[WALL_OFF])
            .battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
            .battlefield(P1, &vec![HILL_GIANT; theirs])
            .mana(P0, ManaType::White, white)
            .build()
    };
    for (theirs, cost) in [(0, 4), (2, 2), (5, 1)] {
        assert!(!white_2_castable(
            &position(theirs, cost - 1),
            &WALL_OFF,
            vec![]
        ));
        let s = white_2_play(&position(theirs, cost), &WALL_OFF, vec![]);
        let walls = white_2_named(&s, P0, "Wall Token");
        assert_eq!(walls.len(), 1);
        assert_eq!(pt(&s, walls[0]), (0, 4));
        assert!(s.has_keyword(walls[0], Keyword::Defender));
        assert!(!s.has_keyword(walls[0], Keyword::Reach));
        assert_eq!(s.player(P0).life, 24);
    }
}

// ----- Winter Soldier, Bucky Barnes

#[test]
fn winter_soldier_bucky_barnes_enters_tapped() {
    let (s, id) = cast_creature(&WINTER_SOLDIER_BUCKY_BARNES, "{W}");
    assert!(white_2_tapped(&s, id));
}

// ----- Winter Soldier, Reborn Avenger

#[test]
fn winter_soldier_reborn_avenger_returns_a_creature_up_to_his_power() {
    let s = white_2_attacking(&[WINTER_SOLDIER_REBORN_AVENGER])
        .graveyard(P0, &[AGENT_OF_ATLAS, GRIZZLY_BEARS, HILL_GIANT, SOL_RING])
        .graveyard(P1, &[SAVANNAH_LIONS])
        .build();
    let winter = bf(&s, P0, &WINTER_SOLDIER_REBORN_AVENGER);
    let card = |p, c: &OracleId| white_2_obj(s.find_in_graveyard(p, c).unwrap());
    let (atlas, bears) = (card(P0, &AGENT_OF_ATLAS), card(P0, &GRIZZLY_BEARS));
    let refused = [
        card(P0, &HILL_GIANT),
        card(P0, &SOL_RING),
        card(P1, &SAVANNAH_LIONS),
    ];
    let s = attack(&s, P0, &[winter], P1);
    for t in refused {
        assert!(!white_2_may_target(&s, vec![t]));
    }
    let hero = resolve_top(&choose_targets(&s, P0, vec![atlas]));
    assert_eq!(white_2_plus(&hero, bf(&hero, P0, &AGENT_OF_ATLAS)), 1);
    let other = resolve_top(&choose_targets(&s, P0, vec![bears]));
    assert_eq!(white_2_plus(&other, bf(&other, P0, &GRIZZLY_BEARS)), 0);
}

/// Rule 608.2h: if he has left the battlefield, his last known power counts.
#[test]
fn winter_soldier_reborn_avenger_uses_his_last_known_power() {
    let s = plenty(white_2_attacking(&[WINTER_SOLDIER_REBORN_AVENGER]), P0)
        .hand(P0, &[MURDER])
        .graveyard(P0, &[AGENT_OF_ATLAS])
        .build();
    let winter = bf(&s, P0, &WINTER_SOLDIER_REBORN_AVENGER);
    let atlas = s.find_in_graveyard(P0, &AGENT_OF_ATLAS).unwrap();
    let s = attack(&s, P0, &[winter], P1);
    let s = choose_targets(&s, P0, vec![white_2_obj(atlas)]);
    let s = white_2_play(&s, &MURDER, vec![white_2_obj(winter)]);
    let s = resolve_top(&s);
    assert_eq!(white_2_plus(&s, bf(&s, P0, &AGENT_OF_ATLAS)), 1);
}

// ----- Wondrous Revival

#[test]
fn wondrous_revival_returns_up_to_three_heroes() {
    let heroes = [
        AGENT_OF_ATLAS,
        MOCKINGBIRD_BOBBI_MORSE,
        PEGGY_CARTER_SECRET_AGENT,
        CAPTAIN_MARVEL_EARTHS_PROTECTOR,
    ];
    let s = white_2_main(&[WONDROUS_REVIVAL])
        .graveyard(P0, &heroes)
        .graveyard(P0, &[GRIZZLY_BEARS])
        .graveyard(P1, &[HERO_IN_TRAINING])
        .build();
    let ids: Vec<Target> = heroes
        .iter()
        .map(|c| white_2_obj(s.find_in_graveyard(P0, c).unwrap()))
        .collect();
    let bears = white_2_obj(s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap());
    let theirs = white_2_obj(s.find_in_graveyard(P1, &HERO_IN_TRAINING).unwrap());
    assert!(!white_2_castable(&s, &WONDROUS_REVIVAL, ids.clone()));
    assert!(!white_2_castable(&s, &WONDROUS_REVIVAL, vec![bears]));
    assert!(!white_2_castable(&s, &WONDROUS_REVIVAL, vec![theirs]));
    let s = white_2_play(&s, &WONDROUS_REVIVAL, ids[..3].to_vec());
    for hero in &heroes[..3] {
        bf(&s, P0, hero);
    }
    assert!(s.find_in_graveyard(P0, &heroes[3]).is_some());
}

// ----- Zarda, the Power Princess

#[test]
fn zarda_the_power_princess_gives_other_heroes_exalted() {
    let s = white_2_attacking(&[
        ZARDA_THE_POWER_PRINCESS,
        AGENT_OF_ATLAS,
        MOCKINGBIRD_BOBBI_MORSE,
        GRIZZLY_BEARS,
    ])
    .battlefield(P1, &[HERO_IN_TRAINING])
    .build();
    let zarda = bf(&s, P0, &ZARDA_THE_POWER_PRINCESS);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(attack(&s, P0, &[zarda, bears], P1).stack.is_empty());
    let s = attack(&s, P0, &[bears], P1);
    assert_eq!(s.stack.len(), 2, "the two other Heroes, not Zarda");
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, bears), (4, 4));
}

/// Rule 608.2b: his power is asked again as the ability resolves.
#[test]
fn winter_soldier_reborn_avenger_fizzles_if_his_power_drops() {
    let id = OracleId::new("Test Weakness");
    let weaken = CardDefinition::instant(id.clone(), "Test Weakness", "{0}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, -2, 0));
    let s = white_2_attacking(&[WINTER_SOLDIER_REBORN_AVENGER])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, weaken)
        .build();
    let winter = bf(&s, P0, &WINTER_SOLDIER_REBORN_AVENGER);
    let bears = white_2_obj(s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap());
    let s = choose_targets(&attack(&s, P0, &[winter], P1), P0, vec![bears]);
    let s = resolve_stack(&white_2_play(&s, &id, vec![white_2_obj(winter)]));
    assert_eq!(pt(&s, winter), (1, 5));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn matt_murdock_gives_opponents_creatures_no_ward() {
    let s = white_2_main(&[SHOCK])
        .active_player(P0)
        .battlefield(P1, &[MATT_MURDOCK_JUSTICE_SEEKER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = white_2_obj(bf(&s, P0, &GRIZZLY_BEARS));
    let s = act(&s, GameAction::pass(P0));
    let s = cast(&s, P1, &SHOCK, vec![bears], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn invisible_woman_ignores_an_opponents_noncreature_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[INVISIBLE_WOMAN])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = act(&s, GameAction::pass(P0));
    let shock = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = resolve_top(&shock);
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert!(s.stack.is_empty());
}

#[test]
fn secure_detention_stops_attacks() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .attached(P0, &SECURE_DETENTION, P1, &HILL_GIANT)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(try_declare_attack(&s, P1, &[giant], P0).is_err());
    assert!(try_declare_attack(&s, P1, &[bears], P0).is_ok());
}

#[test]
fn midnight_angel_armor_equips_for_three() {
    let s = Scenario::new()
        .battlefield(P0, &[MIDNIGHT_ANGEL_ARMOR, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = white_2_obj(bf(&s, P0, &GRIZZLY_BEARS));
    let equip = |s: &GameState| use_ability(s, P0, &MIDNIGHT_ANGEL_ARMOR, "Equip", vec![bears]);
    let s = resolve_top(&equip(&s).unwrap());
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (5, 5));
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// Rule 508.4: a creature Nick Fury put in isn't declared, so Fury himself
/// attacking alone drops one in, and the damage of both is dealt.
#[test]
fn nick_fury_spymaster_attacking_alone_brings_help() {
    let s = white_2_attacking(&[NICK_FURY_SPYMASTER])
        .hand(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .build();
    let fury = bf(&s, P0, &NICK_FURY_SPYMASTER);
    let s = resolve_top(&attack(&s, P0, &[fury], P1));
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 14);
}

/// Rule 111.8: a token that left the battlefield can't come back.
#[test]
fn photon_lady_of_light_does_not_return_a_token() {
    let s = white_2_main(&[WAKANDAN_SHIELD_GUARD])
        .battlefield(P0, &[PHOTON_LADY_OF_LIGHT])
        .build();
    let photon = bf(&s, P0, &PHOTON_LADY_OF_LIGHT);
    let s = resolve_stack(&white_2_play(&s, &WAKANDAN_SHIELD_GUARD, vec![]));
    let soldier = white_2_named(&s, P0, "Soldier Token")[0];
    let s = attack(&to_declare_attackers(&s), P0, &[photon], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![white_2_obj(soldier)]));
    assert!(white_2_named(&s, P0, "Soldier Token").is_empty());
}

#[test]
fn quantum_entanglement_exiles_nothing_unless_paid_with_flash_on_their_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[QUANTUM_ENTANGLEMENT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_stack(&white_2_play(&s, &QUANTUM_ENTANGLEMENT, vec![]));
    let s = if s.pending.is_some() {
        pay(&s, P0, None)
    } else {
        s
    };
    assert_eq!(bf(&s, P0, &GRIZZLY_BEARS), bears);
    assert!(s.pending.is_none() && s.stack.is_empty());
}

// ----- The monarch (rule 726) --------------------------------------------------

/// Two players with cards to draw, `monarch` being it.
fn white_monarchy(scenario: Scenario, monarch: Option<PlayerId>) -> GameState {
    let scenario = plenty(scenario, P0)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9);
    match monarch {
        Some(player) => scenario.monarch(player).build(),
        None => scenario.build(),
    }
}

#[test]
fn king_solomons_frogs_exile_a_permanent_whose_controller_draws() {
    let s = white_monarchy(
        Scenario::new()
            .active_player(P1)
            .hand(P0, &[KING_SOLOMONS_FROGS])
            .battlefield(P0, &[SERRA_ANGEL])
            .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS]),
        None,
    );
    // Flash.
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &KING_SOLOMONS_FROGS,
        vec![],
        Payment::from_pool(),
    ));
    let choose = |id: ObjectId| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(id)],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(choose(bf(&s, P1, &GRIZZLY_BEARS)).is_err(), "mana value 2");
    assert!(choose(bf(&s, P0, &SERRA_ANGEL)).is_err(), "yours");
    let taken = resolve_top(&choose(bf(&s, P1, &SERRA_ANGEL)).unwrap());
    exiled(&taken, &SERRA_ANGEL);
    let hands = |s: &GameState| (s.player(P0).hand.len(), s.player(P1).hand.len());
    assert_eq!(hands(&taken), (0, 1));
    // "Up to one".
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!((none.exile.len(), hands(&none)), (0, (0, 0)));
}

#[test]
fn king_solomons_frogs_not_cast_exile_nothing_and_crown_you_when_exiled() {
    let blink = CardDefinition::instant(OracleId::new("test-white-blink"), "Blink", "{0}").spell(
        vec![TargetSpec::permanent()],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("exiled"),
            Effect::put_onto_battlefield(Objects::named("exiled")),
        ]),
    );
    let s = white_monarchy(
        Scenario::new()
            .battlefield(P0, &[KING_SOLOMONS_FROGS])
            .battlefield(P1, &[SERRA_ANGEL])
            .card_in_hand(P0, blink),
        Some(P1),
    );
    let frogs = bf(&s, P0, &KING_SOLOMONS_FROGS);
    let blink = s.find_in_hand_named(P0, "Blink").unwrap();
    let back = cast_from(
        &s,
        P0,
        blink,
        vec![Target::Object(frogs)],
        Payment::from_pool(),
    );
    let back = resolve_top(&back.unwrap());
    assert!(back.stack.is_empty() && back.pending.is_none(), "not cast");

    let s = activate(&s, P0, frogs, 2, vec![], Payment::from_pool()).unwrap();
    exiled(&s, &KING_SOLOMONS_FROGS);
    assert_eq!(s.monarch, Some(P1));
    assert_eq!(resolve_top(&s).monarch, Some(P0));
}

#[test]
fn queen_mother_ramonda_keeps_small_creatures_from_attacking_the_monarch() {
    let s = white_monarchy(Scenario::new().hand(P0, &[QUEEN_MOTHER_RAMONDA]), None);
    let s = resolve_stack(&play(&s, P0, &QUEEN_MOTHER_RAMONDA, vec![]));
    assert_eq!(s.monarch, Some(P0));

    let attacks = |monarch: Option<PlayerId>, card: &OracleId| {
        let s = white_monarchy(
            Scenario::new()
                .active_player(P1)
                .step(Step::DeclareAttackers)
                .battlefield(P0, &[QUEEN_MOTHER_RAMONDA])
                .battlefield(P1, std::slice::from_ref(card)),
            monarch,
        );
        try_declare_attack(&s, P1, &[bf(&s, P1, card)], P0).is_ok()
    };
    assert!(!attacks(Some(P0), &GRIZZLY_BEARS));
    assert!(attacks(Some(P0), &HILL_GIANT), "power 3");
    assert!(attacks(Some(P1), &GRIZZLY_BEARS));
    assert!(attacks(None, &GRIZZLY_BEARS));
}

#[test]
fn queen_mother_ramonda_doesnt_guard_planeswalkers_or_restrict_your_creatures() {
    let s = white_monarchy(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[QUEEN_MOTHER_RAMONDA, GRIZZLY_BEARS]),
        Some(P0),
    );
    assert!(try_declare_attack(&s, P0, &[bf(&s, P0, &GRIZZLY_BEARS)], P1).is_ok());
}

#[test]
fn the_spear_of_bashenga_crowns_you_only_without_a_monarch() {
    let after = |monarch: Option<PlayerId>| {
        let s = white_monarchy(Scenario::new().hand(P0, &[THE_SPEAR_OF_BASHENGA]), monarch);
        let s = play(&s, P0, &THE_SPEAR_OF_BASHENGA, vec![]);
        (s.stack.len(), resolve_stack(&s).monarch)
    };
    assert_eq!(after(None), (1, Some(P0)));
    assert_eq!(after(Some(P1)), (0, Some(P1)));
}

#[test]
fn the_spear_of_bashenga_destroys_a_tapped_permanent_of_the_monarch() {
    let attacking = |monarch: Option<PlayerId>| {
        let s = white_monarchy(
            Scenario::new()
                .step(Step::DeclareAttackers)
                .battlefield(P0, &[GRIZZLY_BEARS])
                .attached(P0, &THE_SPEAR_OF_BASHENGA, P0, &GRIZZLY_BEARS)
                .battlefield_tapped(P0, &[SOL_RING])
                .battlefield(P1, &[HILL_GIANT])
                .battlefield_tapped(P1, &[SERRA_ANGEL, FOREST]),
            monarch,
        );
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        assert_eq!(pt(&s, bears), (4, 4));
        attack(&s, P0, &[bears], P1)
    };
    let s = attacking(Some(P1));
    assert!(
        !s.object(bf(&s, P0, &GRIZZLY_BEARS)).unwrap().tapped,
        "vigilance"
    );
    let choose = |id: ObjectId| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(id)],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(choose(bf(&s, P1, &HILL_GIANT)).is_err(), "untapped");
    assert!(choose(bf(&s, P1, &FOREST)).is_err(), "a land");
    assert!(choose(bf(&s, P0, &SOL_RING)).is_err(), "yours");
    let s = resolve_top(&choose(bf(&s, P1, &SERRA_ANGEL)).unwrap());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());

    for monarch in [None, Some(P0)] {
        let s = attacking(monarch);
        assert!(s.stack.is_empty() && !matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    }
}
