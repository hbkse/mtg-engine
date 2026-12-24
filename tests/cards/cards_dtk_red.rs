//! Behaviour tests for the red Dragons of Tarkir (DTK) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Atarka Efreet: "Megamorph {2}{R}": turned face up for its megamorph cost
/// it gets a +1/+1 counter, and "when this creature is turned face up, it
/// deals 1 damage to any target".
#[test]
fn atarka_efreet_turned_face_up_gets_a_counter_and_deals_one_damage() {
    let s = Scenario::new()
        .hand(P0, &[ATARKA_EFREET])
        .mana(P0, ManaType::Red, 6)
        .build();
    let card = s.find_in_hand(P0, &ATARKA_EFREET).unwrap();
    let morph = || Payment {
        alternative: Some(AlternativeCost::Morph),
        ..Payment::from_pool()
    };
    let s = act(&s, GameAction::cast(P0, card).payment(morph()).build());
    let s = resolve_top(&s);
    let id = *s.battlefield.last().unwrap();
    assert!(s.object(id).unwrap().face_down);
    assert!(s.stack.is_empty());
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id).payment(morph()).build(),
    );
    assert_eq!(
        s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!((s.power(id), s.toughness(id)), (Some(6), Some(2)));
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    assert_eq!(s.stack.len(), 1, "the turned-face-up trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn on_bf(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_on_battlefield(p, card).is_some()
}

fn in_gy(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_in_graveyard(p, card).is_some()
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

fn stats(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn target_if_asked(s: &GameState, p: PlayerId, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, p, targets)
    } else {
        s.clone()
    }
}

fn morph() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Morph),
        ..Payment::from_pool()
    }
}

fn cast_face_down(s: &GameState, card: &OracleId) -> (GameState, ObjectId) {
    let id = s.find_in_hand(P0, card).unwrap();
    let s = act(s, GameAction::cast(P0, id).payment(morph()).build());
    let s = resolve_top(&s);
    let id = *s.battlefield.last().unwrap();
    assert!(s.object(id).unwrap().face_down);
    (s, id)
}

fn turn_up(s: &GameState, id: ObjectId) -> GameState {
    act(s, GameAction::turn_face_up(P0, id).payment(morph()).build())
}

#[test]
fn atarka_pummeler_gives_menace_only_with_total_power_eight() {
    for (extra, ok) in [(SERRA_ANGEL, true), (GRIZZLY_BEARS, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[ATARKA_PUMMELER, extra.clone()])
            .mana(P0, ManaType::Red, 5)
            .build();
        let pummeler = bf(&s, P0, &ATARKA_PUMMELER);
        let other = bf(&s, P0, &extra);
        let i = ability_index(&s, pummeler, "gain menace");
        let r = activate(&s, P0, pummeler, i, vec![], Payment::from_pool());
        assert_eq!(r.is_ok(), ok);
        if let Ok(s) = r {
            let s = resolve_top(&s);
            assert!(s.has_keyword(pummeler, Keyword::Menace));
            assert!(s.has_keyword(other, Keyword::Menace));
        }
    }
}

#[test]
fn berserkers_onslaught_gives_attackers_double_strike() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BERSERKERS_ONSLAUGHT, GRIZZLY_BEARS, BEAR_CUB])
        .build();
    let a = bf(&s, P0, &GRIZZLY_BEARS);
    let b = bf(&s, P0, &BEAR_CUB);
    assert!(!s.has_keyword(a, Keyword::DoubleStrike));
    let s = attack(&s, P0, &[a], P1);
    assert!(s.has_keyword(a, Keyword::DoubleStrike));
    assert!(!s.has_keyword(b, Keyword::DoubleStrike));
}

#[test]
fn commune_with_lava_exiles_x_cards_to_play_until_your_next_turn_ends() {
    let s = Scenario::new()
        .hand(P0, &[COMMUNE_WITH_LAVA])
        .library(P0, &[FOREST, SHOCK, ISLAND])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &COMMUNE_WITH_LAVA,
        vec![],
        2,
        Payment::from_pool(),
    ));
    assert_eq!(s.exile.len(), 2);
    assert_eq!(s.player(P0).library.len(), 1);
    let forest = exiled(&s, &FOREST);
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(on_bf(&s, P0, &FOREST));
}

#[test]
fn crater_elemental_sacrifices_for_four_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[CRATER_ELEMENTAL])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 1)
        .build();
    let me = bf(&s, P0, &CRATER_ELEMENTAL);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert_eq!(stats(&s, me), (Some(0), Some(6)));
    let i = ability_index(&s, me, "Sacrifice this creature");
    let s = resolve_top(&activate(&s, P0, me, i, vec![obj(angel)], Payment::from_pool()).unwrap());
    assert!(in_gy(&s, P0, &CRATER_ELEMENTAL));
    assert!(in_gy(&s, P1, &SERRA_ANGEL));
}

#[test]
fn crater_elemental_formidable_sets_base_power_eight() {
    let build = |others: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[CRATER_ELEMENTAL])
            .battlefield(P0, others)
            .mana(P0, ManaType::Red, 3)
            .build()
    };
    let s = build(&[GRIZZLY_BEARS]);
    let me = bf(&s, P0, &CRATER_ELEMENTAL);
    let i = ability_index(&s, me, "base power 8");
    assert!(activate(&s, P0, me, i, vec![], Payment::from_pool()).is_err());
    let s = build(&[SERRA_ANGEL, SERRA_ANGEL]);
    let me = bf(&s, P0, &CRATER_ELEMENTAL);
    let s = resolve_top(&activate(&s, P0, me, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(stats(&s, me), (Some(8), Some(6)));
}

#[test]
fn descent_of_the_dragons_gives_each_controller_a_dragon_per_creature() {
    let s = Scenario::new()
        .hand(P0, &[DESCENT_OF_THE_DRAGONS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB, HILL_GIANT, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 6)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let cub = bf(&s, P1, &BEAR_CUB);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DESCENT_OF_THE_DRAGONS,
        vec![obj(bears), obj(cub), obj(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(tokens_named(&s, P0, "Dragon Token").len(), 1);
    assert_eq!(tokens_named(&s, P1, "Dragon Token").len(), 2);
    assert!(on_bf(&s, P1, &SERRA_ANGEL), "not targeted");
    let dragon = tokens_named(&s, P1, "Dragon Token")[0];
    assert_eq!(stats(&s, dragon), (Some(4), Some(4)));
    assert!(s.has_keyword(dragon, Keyword::Flying));
}

#[test]
fn draconic_roar_hits_the_controller_with_a_dragon() {
    let base = || {
        Scenario::new()
            .hand(P0, &[DRACONIC_ROAR])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Red, 2)
    };
    let s = base().build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DRACONIC_ROAR,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert!(in_gy(&s, P1, &GRIZZLY_BEARS));
    assert_eq!(life(&s, P1), 20);
    let s = base().battlefield(P0, &[THUNDERBREAK_REGENT]).build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DRACONIC_ROAR,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(life(&s, P1), 17);
    let s = base().hand(P0, &[STORMWING_DRAGON]).build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let dragon = s.find_in_hand(P0, &STORMWING_DRAGON).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DRACONIC_ROAR,
        vec![obj(bears)],
        Payment {
            additional: vec![AdditionalCost::OptionalCost, AdditionalCost::Reveal(dragon)],
            ..Payment::from_pool()
        },
    ));
    assert_eq!(life(&s, P1), 17, "a revealed Dragon card counts");
}

#[test]
fn dragon_tempest_gives_flyers_haste_and_dragons_deal_damage() {
    let s = Scenario::new()
        .hand(P0, &[SERRA_ANGEL, STORMWING_DRAGON])
        .battlefield(P0, &[DRAGON_TEMPEST])
        .mana(P0, ManaType::White, 5)
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = resolve_top(&cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool()));
    let s = settle(&s);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    assert!(s.has_keyword(angel, Keyword::Haste), "a flyer entered");
    let s = resolve_top(&cast(
        &s,
        P0,
        &STORMWING_DRAGON,
        vec![],
        Payment::from_pool(),
    ));
    let s = target_if_asked(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    // Stormwing Dragon is the only Dragon: 1 damage; it's a flyer: haste too.
    assert_eq!(life(&s, P1), 19);
}

#[test]
fn dragon_whisperer_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[DRAGON_WHISPERER, SERRA_ANGEL, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 9)
        .build();
    let me = bf(&s, P0, &DRAGON_WHISPERER);
    let fly = ability_index(&s, me, "gains flying");
    let pump = ability_index(&s, me, "gets +1/+0");
    let make = ability_index(&s, me, "Create a 4/4");
    let s = resolve_top(&activate(&s, P0, me, fly, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(me, Keyword::Flying));
    let s = resolve_top(&activate(&s, P0, me, pump, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(me), Some(3));
    let s = resolve_top(&activate(&s, P0, me, make, vec![], Payment::from_pool()).unwrap());
    assert_eq!(tokens_named(&s, P0, "Dragon Token").len(), 1);
}

#[test]
fn dragon_whisperer_formidable_needs_total_power_eight() {
    let s = Scenario::new()
        .battlefield(P0, &[DRAGON_WHISPERER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 6)
        .build();
    let me = bf(&s, P0, &DRAGON_WHISPERER);
    let make = ability_index(&s, me, "Create a 4/4");
    assert!(activate(&s, P0, me, make, vec![], Payment::from_pool()).is_err());
}

#[test]
fn hardened_berserker_makes_the_next_spell_cheaper_when_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HARDENED_BERSERKER])
        .hand(P0, &[DOUSE_IN_GLOOM])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let id = bf(&s, P0, &HARDENED_BERSERKER);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[id], P1);
    let s = settle(&s);
    // {2}{B} costs {1}{B}: two mana is enough.
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOUSE_IN_GLOOM,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert!(in_gy(&s, P1, &GRIZZLY_BEARS));
}

#[test]
fn ire_shaman_megamorph_exiles_the_top_card_to_play() {
    let s = Scenario::new()
        .hand(P0, &[IRE_SHAMAN])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Red, 4)
        .build();
    let (s, id) = cast_face_down(&s, &IRE_SHAMAN);
    let s = turn_up(&s, id);
    let s = settle(&s);
    assert_eq!(counters(&s, id), 1);
    assert!(s.has_keyword(id, Keyword::Menace));
    let forest = exiled(&s, &FOREST);
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(on_bf(&s, P0, &FOREST));
}

#[test]
fn kolaghan_aspirant_pings_each_blocker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KOLAGHAN_ASPIRANT])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let aspirant = bf(&s, P0, &KOLAGHAN_ASPIRANT);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P0, &[aspirant], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, giant, aspirant);
    let s = settle(&s);
    assert_eq!(s.object(giant).unwrap().damage, 1);
}

#[test]
fn kolaghan_stormsinger_megamorph_gives_a_creature_haste() {
    let s = Scenario::new()
        .hand(P0, &[KOLAGHAN_STORMSINGER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let (s, id) = cast_face_down(&s, &KOLAGHAN_STORMSINGER);
    let s = turn_up(&s, id);
    let s = target_if_asked(&s, P0, vec![obj(bears)]);
    let s = settle(&s);
    assert!(s.has_keyword(bears, Keyword::Haste));
    assert_eq!(stats(&s, id), (Some(2), Some(2)));
}

#[test]
fn lose_calm_steals_untaps_and_gives_haste_and_menace() {
    let s = Scenario::new()
        .hand(P0, &[LOSE_CALM])
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 4)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LOSE_CALM,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(angel).unwrap().controller, P0);
    assert!(!s.object(angel).unwrap().tapped);
    assert!(s.has_keyword(angel, Keyword::Haste) && s.has_keyword(angel, Keyword::Menace));
}

#[test]
fn qal_sisma_behemoth_attacks_only_if_you_pay_two() {
    let build = |mana: u32| {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[QAL_SISMA_BEHEMOTH])
            .mana(P0, ManaType::Red, mana)
            .build()
    };
    let s = build(1);
    let declare = |s: &GameState, payment: Payment| {
        let id = bf(s, P0, &QAL_SISMA_BEHEMOTH);
        apply(
            s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: id,
                    target: AttackTarget::Player(P1),
                }],
            )
            .payment(payment)
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(
        declare(&s, Payment::from_pool()).is_err(),
        "one mana is short"
    );
    let s = build(2);
    assert!(declare(&s, Payment::from_pool()).is_ok());
}

#[test]
fn rending_volley_hits_white_or_blue_creatures_only() {
    let s = Scenario::new()
        .hand(P0, &[RENDING_VOLLEY])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &RENDING_VOLLEY,
            vec![obj(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &RENDING_VOLLEY,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    assert!(in_gy(&s, P1, &SERRA_ANGEL));
}

#[test]
fn roast_cant_target_flyers() {
    let s = Scenario::new()
        .hand(P0, &[ROAST])
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(try_cast(&s, P0, &ROAST, vec![obj(angel)], Payment::from_pool()).is_err());
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROAST,
        vec![obj(giant)],
        Payment::from_pool(),
    ));
    assert!(in_gy(&s, P1, &HILL_GIANT));
}

#[test]
fn sabertooth_outrider_gains_first_strike_when_formidable() {
    for (other, first) in [(GRIZZLY_BEARS, false), (SERRA_ANGEL, true)] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[SABERTOOTH_OUTRIDER, other])
            .build();
        let id = bf(&s, P0, &SABERTOOTH_OUTRIDER);
        assert!(s.has_keyword(id, Keyword::Trample));
        let s = attack(&s, P0, &[id], P1);
        let s = settle(&s);
        assert_eq!(s.has_keyword(id, Keyword::FirstStrike), first);
    }
}

#[test]
fn sarkhans_rage_hurts_you_without_a_dragon() {
    for dragon in [false, true] {
        let mut sc = Scenario::new()
            .hand(P0, &[SARKHANS_RAGE])
            .mana(P0, ManaType::Red, 5);
        if dragon {
            sc = sc.battlefield(P0, &[NOXIOUS_DRAGON]);
        }
        let s = sc.build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &SARKHANS_RAGE,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ));
        assert_eq!(life(&s, P1), 15);
        assert_eq!(life(&s, P0), if dragon { 20 } else { 18 });
    }
}

#[test]
fn sarkhans_triumph_finds_a_dragon_creature_card() {
    let s = Scenario::new()
        .hand(P0, &[SARKHANS_TRIUMPH])
        .library(P0, &[GRIZZLY_BEARS, NOXIOUS_DRAGON, SHOCK])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SARKHANS_TRIUMPH,
        vec![],
        Payment::from_pool(),
    ));
    let dragon = find_in_library(&s, P0, &NOXIOUS_DRAGON).unwrap();
    let s = choose(&s, P0, vec![dragon]);
    assert!(s.find_in_hand(P0, &NOXIOUS_DRAGON).is_some());
}

#[test]
fn stormcrag_elemental_and_stormwing_dragon_megamorph() {
    let s = Scenario::new()
        .hand(P0, &[STORMCRAG_ELEMENTAL])
        .mana(P0, ManaType::Red, 9)
        .build();
    let (s, id) = cast_face_down(&s, &STORMCRAG_ELEMENTAL);
    let s = turn_up(&s, id);
    assert_eq!(stats(&s, id), (Some(6), Some(6)));
    assert!(s.has_keyword(id, Keyword::Trample));

    let s = Scenario::new()
        .hand(P0, &[STORMWING_DRAGON])
        .battlefield(P0, &[NOXIOUS_DRAGON, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 10)
        .build();
    let other = bf(&s, P0, &NOXIOUS_DRAGON);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let (s, id) = cast_face_down(&s, &STORMWING_DRAGON);
    let s = turn_up(&s, id);
    let s = settle(&s);
    assert_eq!(stats(&s, id), (Some(4), Some(4)));
    assert!(s.has_keyword(id, Keyword::Flying) && s.has_keyword(id, Keyword::FirstStrike));
    assert_eq!(counters(&s, other), 1);
    assert_eq!(counters(&s, bears), 0);
}

#[test]
fn tail_slash_deals_damage_equal_to_power() {
    let s = Scenario::new()
        .hand(P0, &[TAIL_SLASH])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &TAIL_SLASH,
        vec![obj(giant), obj(bears)],
        Payment::from_pool(),
    ));
    assert!(in_gy(&s, P1, &GRIZZLY_BEARS));
    assert_eq!(s.object(giant).unwrap().damage, 0, "one-sided");
}

#[test]
fn thunderbreak_regent_punishes_opponents_who_target_your_dragons() {
    let s = Scenario::new()
        .battlefield(P0, &[THUNDERBREAK_REGENT, GRIZZLY_BEARS])
        .hand(P1, &[SHOCK, SHOCK])
        .mana(P1, ManaType::Red, 2)
        .active_player(P1)
        .build();
    let regent = bf(&s, P0, &THUNDERBREAK_REGENT);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    // Targeting the non-Dragon: nothing.
    let s = cast(&s, P1, &SHOCK, vec![obj(bears)], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
    let s = settle(&s);
    assert_eq!(life(&s, P1), 20);
    // Targeting the Dragon: 3 damage to its controller's opponent.
    let s = cast(&s, P1, &SHOCK, vec![obj(regent)], Payment::from_pool());
    let s = settle(&s);
    assert_eq!(life(&s, P1), 17);
}

#[test]
fn vandalize_destroys_an_artifact_a_land_or_both() {
    let id = OracleId::new("test-trinket");
    let trinket = CardDefinition::artifact(id.clone(), "Test Trinket", "{1}");
    let setup = || {
        Scenario::new()
            .hand(P0, &[VANDALIZE])
            .battlefield(P1, &[FOREST])
            .permanent(P1, trinket.clone())
            .mana(P0, ManaType::Red, 5)
            .build()
    };
    let cast_modes = |s: &GameState, modes: Vec<usize>, targets: Vec<Target>| {
        let card = s.find_in_hand(P0, &VANDALIZE).unwrap();
        resolve_top(&act(
            s,
            GameAction::cast(P0, card)
                .targets(targets)
                .payment(Payment::from_pool())
                .modes(modes)
                .build(),
        ))
    };
    let s = setup();
    let forest = bf(&s, P1, &FOREST);
    let s = cast_modes(&s, vec![1], vec![obj(forest)]);
    assert!(!on_bf(&s, P1, &FOREST));
    assert!(on_bf(&s, P1, &id));
    let s = setup();
    let forest = bf(&s, P1, &FOREST);
    let trinket = bf(&s, P1, &id);
    let s = cast_modes(&s, vec![0, 1], vec![obj(trinket), obj(forest)]);
    assert!(!on_bf(&s, P1, &FOREST));
    assert!(!on_bf(&s, P1, &id));
}

#[test]
fn volcanic_rush_pumps_attackers_only() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .hand(P0, &[VOLCANIC_RUSH])
        .mana(P0, ManaType::Red, 5)
        .build();
    let a = bf(&s, P0, &GRIZZLY_BEARS);
    let b = bf(&s, P0, &BEAR_CUB);
    let s = attack(&s, P0, &[a], P1);
    let s = resolve_top(&cast(&s, P0, &VOLCANIC_RUSH, vec![], Payment::from_pool()));
    assert_eq!(s.power(a), Some(4));
    assert!(s.has_keyword(a, Keyword::Trample));
    assert_eq!(s.power(b), Some(2));
    assert!(!s.has_keyword(b, Keyword::Trample));
}

#[test]
fn volcanic_vision_returns_a_spell_burns_their_creatures_and_exiles_itself() {
    let s = Scenario::new()
        .hand(P0, &[VOLCANIC_VISION])
        .graveyard(P0, &[SERRA_ANGEL, DOUSE_IN_GLOOM])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Red, 7)
        .build();
    let spell = s.find_in_graveyard(P0, &DOUSE_IN_GLOOM).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VOLCANIC_VISION,
        vec![obj(spell)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &DOUSE_IN_GLOOM).is_some());
    // Mana value 3: kills their 2/2 and 3/3, not mine.
    assert!(!on_bf(&s, P1, &GRIZZLY_BEARS));
    assert!(!on_bf(&s, P1, &HILL_GIANT));
    assert!(on_bf(&s, P0, &GRIZZLY_BEARS));
    assert!(!in_gy(&s, P0, &VOLCANIC_VISION), "exiled");
    assert!(
        s.exile
            .iter()
            .any(|id| { s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&VOLCANIC_VISION) })
    );
}

// ----- Rulings -------------------------------------------------------------

/// Ruling: a creature that's targeted but not destroyed doesn't count toward
/// the Dragon tokens.
#[test]
fn descent_of_the_dragons_ignores_creatures_that_survive() {
    let id = OracleId::new("test-indestructible-bear");
    let tough = CardDefinition::creature(
        id.clone(),
        "Test Indestructible Bear",
        "{1}{G}",
        &["Bear"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Indestructible]);
    let s = Scenario::new()
        .hand(P0, &[DESCENT_OF_THE_DRAGONS])
        .permanent(P1, tough)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 6)
        .build();
    let tough = bf(&s, P1, &id);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DESCENT_OF_THE_DRAGONS,
        vec![obj(tough), obj(bears)],
        Payment::from_pool(),
    ));
    assert!(on_bf(&s, P1, &id));
    assert_eq!(tokens_named(&s, P1, "Dragon Token").len(), 1);
}

/// Ruling: Hardened Berserker can't reduce a colored requirement.
#[test]
fn hardened_berserker_can_not_pay_colored_mana() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HARDENED_BERSERKER])
        .hand(P0, &[SHOCK])
        .build();
    let id = bf(&s, P0, &HARDENED_BERSERKER);
    let s = attack(&s, P0, &[id], P1);
    let s = settle(&s);
    assert!(
        try_cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Ruling: Kolaghan Aspirant's ability triggers once for each blocker.
#[test]
fn kolaghan_aspirant_pings_every_blocker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KOLAGHAN_ASPIRANT])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .build();
    let aspirant = bf(&s, P0, &KOLAGHAN_ASPIRANT);
    let giant = bf(&s, P1, &HILL_GIANT);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = attack(&s, P0, &[aspirant], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = act(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![
                BlockDeclaration {
                    blocker: giant,
                    attacker: aspirant,
                },
                BlockDeclaration {
                    blocker: angel,
                    attacker: aspirant,
                },
            ],
        )
        .build(),
    );
    let s = settle(&s);
    assert_eq!(s.object(giant).unwrap().damage, 1);
    assert_eq!(s.object(angel).unwrap().damage, 1);
}

/// Ruling: Lose Calm can target a creature you already control.
#[test]
fn lose_calm_can_target_your_own_creature() {
    let s = Scenario::new()
        .hand(P0, &[LOSE_CALM])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LOSE_CALM,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert!(!s.object(bears).unwrap().tapped);
    assert!(s.has_keyword(bears, Keyword::Menace));
}

/// Ruling: effects that modify power (counters) apply on top of base power 8.
#[test]
fn crater_elemental_counters_add_to_base_power_eight() {
    let s = Scenario::new()
        .battlefield(P0, &[CRATER_ELEMENTAL, SERRA_ANGEL, SERRA_ANGEL])
        .counters(P0, &CRATER_ELEMENTAL, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Red, 3)
        .build();
    let me = bf(&s, P0, &CRATER_ELEMENTAL);
    let i = ability_index(&s, me, "base power 8");
    let s = resolve_top(&activate(&s, P0, me, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(me), Some(9));
}

/// Rule 702.109a: casts `card` from hand for its dash cost out of `pool`; it
/// has haste and returns to its owner's hand at the beginning of the next
/// end step. Returns the state with it on the battlefield.
fn dash_check(card: &OracleId, pool: &[(ManaType, u32)]) -> GameState {
    let mut sc = Scenario::new()
        .hand(P0, std::slice::from_ref(card))
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5]);
    for (kind, n) in pool {
        sc = sc.mana(P0, *kind, *n);
    }
    let s = sc.build();
    let id = s.find_in_hand(P0, card).unwrap();
    let pay = Payment {
        alternative: Some(AlternativeCost::Dash),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, id, vec![], pay).unwrap());
    let perm = s
        .find_on_battlefield(P0, card)
        .expect("dashed onto the battlefield");
    assert!(s.has_keyword(perm, Keyword::Haste), "dashed: haste");
    let later = through_end_step(&s);
    assert!(later.find_on_battlefield(P0, card).is_none());
    assert!(later.find_in_hand(P0, card).is_some(), "returned to hand");
    s
}

/// Kolaghan Forerunners: "Trample. Its power is equal to the number of
/// creatures you control. Dash {2}{R}."
#[test]
fn kolaghan_forerunners_counts_creatures_and_dashes() {
    let s = dash_check(
        &KOLAGHAN_FORERUNNERS,
        &[(ManaType::Red, 1), (ManaType::Colorless, 2)],
    );
    let id = s.find_on_battlefield(P0, &KOLAGHAN_FORERUNNERS).unwrap();
    assert_eq!(s.power(id), Some(1));
    assert!(s.has_keyword(id, Keyword::Trample));
    let s = Scenario::new()
        .battlefield(P0, &[KOLAGHAN_FORERUNNERS, GRIZZLY_BEARS, GRIZZLY_BEARS])
        .build();
    let id = s.find_on_battlefield(P0, &KOLAGHAN_FORERUNNERS).unwrap();
    assert_eq!(s.power(id), Some(3));
    assert!(!s.has_keyword(id, Keyword::Haste), "not dashed");
}

/// Lightning Berserker: "{R}: +1/+0 until end of turn. Dash {R}."
#[test]
fn lightning_berserker_firebreathes_and_dashes() {
    let s = dash_check(&LIGHTNING_BERSERKER, &[(ManaType::Red, 1)]);
    let id = s.find_on_battlefield(P0, &LIGHTNING_BERSERKER).unwrap();
    assert_eq!(s.power(id), Some(1));
    let s = Scenario::new()
        .battlefield(P0, &[LIGHTNING_BERSERKER, MOUNTAIN])
        .build();
    let id = s.find_on_battlefield(P0, &LIGHTNING_BERSERKER).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&activate(&s, P0, id, 0, vec![], Payment::tap(&[mountain])).unwrap());
    assert_eq!(s.power(id), Some(2));
}

/// Screamreach Brawler: "Dash {1}{R}."
#[test]
fn screamreach_brawler_dashes() {
    dash_check(
        &SCREAMREACH_BRAWLER,
        &[(ManaType::Red, 1), (ManaType::Colorless, 1)],
    );
}

/// Sprinting Warbrute: "This creature attacks each combat if able. Dash
/// {3}{R}."
#[test]
fn sprinting_warbrute_must_attack_and_dashes() {
    let s = Scenario::new()
        .hand(P0, &[SPRINTING_WARBRUTE])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
        .build();
    let card = s.find_in_hand(P0, &SPRINTING_WARBRUTE).unwrap();
    let dash = Payment {
        alternative: Some(AlternativeCost::Dash),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![], dash).unwrap());
    let id = s.find_on_battlefield(P0, &SPRINTING_WARBRUTE).unwrap();
    assert!(s.has_keyword(id, Keyword::Haste));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    // Rule 508.1d: declaring no attackers breaks the requirement.
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(P0, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = attack(&s, P0, &[id], P1);
    assert!(s.object(id).unwrap().tapped);
    let s = through_end_step(&s);
    assert!(
        s.find_in_hand(P0, &SPRINTING_WARBRUTE).is_some(),
        "returned to hand"
    );
}

/// Warbringer: "Dash costs you pay cost {2} less (as long as this creature
/// is on the battlefield). Dash {2}{R}."
#[test]
fn warbringer_makes_dash_costs_cheaper() {
    dash_check(&WARBRINGER, &[(ManaType::Red, 1), (ManaType::Colorless, 2)]);
    let s = Scenario::new()
        .battlefield(P0, &[WARBRINGER])
        .hand(P0, &[SCREAMREACH_BRAWLER])
        .mana(P0, ManaType::Red, 1)
        .build();
    let card = s.find_in_hand(P0, &SCREAMREACH_BRAWLER).unwrap();
    let dash = Payment {
        alternative: Some(AlternativeCost::Dash),
        ..Payment::from_pool()
    };
    // {1}{R} less {2}: {R}.
    let s = resolve_top(&cast_from(&s, P0, card, vec![], dash).unwrap());
    assert!(s.find_on_battlefield(P0, &SCREAMREACH_BRAWLER).is_some());
    // Its mana cost isn't reduced.
    let s = Scenario::new()
        .battlefield(P0, &[WARBRINGER])
        .hand(P0, &[SCREAMREACH_BRAWLER])
        .mana(P0, ManaType::Red, 1)
        .build();
    let card = s.find_in_hand(P0, &SCREAMREACH_BRAWLER).unwrap();
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err());
}

/// Zurgo Bellstriker: "Zurgo can't block creatures with power 2 or greater.
/// Dash {1}{R}."
#[test]
fn zurgo_bellstriker_cant_block_big_creatures_and_dashes() {
    dash_check(
        &ZURGO_BELLSTRIKER,
        &[(ManaType::Red, 1), (ManaType::Colorless, 1)],
    );
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ZURGO_BELLSTRIKER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let zurgo = s.find_on_battlefield(P0, &ZURGO_BELLSTRIKER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = GameAction::declare_blockers(
        P0,
        vec![BlockDeclaration {
            blocker: zurgo,
            attacker: bears,
        }],
    )
    .build();
    assert!(apply(&s, blocks, &ApplyFlags::NONE).is_err());
}

/// "Exile Volcanic Vision" is an instruction (608.2c): countered, it's put into its
/// owner's graveyard (701.6a).
#[test]
fn volcanic_vision_countered_goes_to_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[VOLCANIC_VISION])
        .mana(P0, ManaType::Red, 7)
        .graveyard(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[COUNTERSPELL])
        .mana(P1, ManaType::Blue, 2)
        .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = cast(
        &s,
        P0,
        &VOLCANIC_VISION,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    );
    let spell = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &VOLCANIC_VISION).is_some());
}
