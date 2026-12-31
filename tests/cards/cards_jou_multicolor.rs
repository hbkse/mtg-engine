//! Behaviour tests for the multicolored Journey into Nyx (JOU) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

// ----- Shared helpers -----

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn settle(s: &GameState) -> GameState {
    resolve_stack(s)
}

fn targets(s: &GameState, t: Vec<Target>) -> GameState {
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "expected a target prompt, got {:?}",
        s.pending
    );
    choose_targets(s, P0, t)
}

fn cast_pool(s: &GameState, card: &OracleId, t: Vec<Target>) -> GameState {
    cast(s, P0, card, t, Payment::from_pool())
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn hand_size(s: &GameState, p: PlayerId) -> usize {
    s.player(p).hand.len()
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

fn token_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name && o.card.is_token)
        .map(|o| o.id)
        .collect()
}

/// `below` copies of the filler keep the God a non-creature, `at` make it
/// one (rule 700.5: the God's own mana symbols count).
fn assert_god_threshold(god: &OracleId, filler: &OracleId, below: usize, at: usize) {
    for (n, is_creature) in [(below, false), (at, true)] {
        let fill = vec![filler.clone(); n];
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(god))
            .battlefield(P0, &fill)
            .build();
        let g = bf(&s, P0, god);
        let s = act(&s, GameAction::pass(P0));
        assert_eq!(s.is_creature(g), is_creature, "with {n} filler permanents");
        assert!(s.has_keyword(g, Keyword::Indestructible));
        assert!(
            s.characteristics(g)
                .unwrap()
                .types
                .contains(&CardType::Enchantment)
        );
    }
}

// ----- Ajani, Mentor of Heroes -----

fn ajani_scenario() -> GameState {
    Scenario::new()
        .battlefield(P0, &[AJANI_MENTOR_OF_HEROES, BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[FOREST, PACIFISM, ISLAND, SWAMP, GRIZZLY_BEARS])
        .build()
}

/// Answers an "any order" prompt for the cards put on the bottom.
fn order_rest(s: &GameState) -> GameState {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => choose(s, P0, cards.clone()),
        _ => s.clone(),
    }
}

fn loyalty(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::Loyalty)
}

#[test]
fn ajani_distributes_three_counters_among_your_creatures() {
    let s = ajani_scenario();
    let a = bf(&s, P0, &AJANI_MENTOR_OF_HEROES);
    let cub = bf(&s, P0, &BEAR_CUB);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, a, "Distribute");
    assert!(activate(&s, P0, a, i, vec![obj(theirs)], Payment::default()).is_err());
    // Two on one creature, one on another.
    let s = settle(
        &activate(
            &s,
            P0,
            a,
            i,
            vec![obj(cub), obj(cub), obj(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(plus_counters(&s, cub), 2);
    assert_eq!(plus_counters(&s, bears), 1);
    assert_eq!(loyalty(&s, a), 5);
}

#[test]
fn ajani_can_put_all_three_on_one_creature() {
    let s = ajani_scenario();
    let a = bf(&s, P0, &AJANI_MENTOR_OF_HEROES);
    let cub = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, a, "Distribute");
    let s = settle(
        &activate(
            &s,
            P0,
            a,
            i,
            vec![obj(cub), obj(cub), obj(cub)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(plus_counters(&s, cub), 3);
}

#[test]
fn ajani_looks_at_four_and_takes_an_aura_creature_or_planeswalker() {
    let s = ajani_scenario();
    let a = bf(&s, P0, &AJANI_MENTOR_OF_HEROES);
    let i = ability_index(&s, a, "Look at the top four");
    let s = activate(&s, P0, a, i, vec![], Payment::default()).unwrap();
    let s = resolve_top(&s);
    let lib = |s: &GameState, name: &str| {
        s.player(P0)
            .library
            .iter()
            .copied()
            .find(|id| s.object(*id).unwrap().card.name == name)
            .unwrap()
    };
    let forest = lib(&s, "Forest");
    let bears = lib(&s, "Grizzly Bears");
    let pacifism = lib(&s, "Pacifism");
    let refuse = |objects: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects,
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    };
    assert!(
        refuse(vec![forest]),
        "a land isn't an Aura, creature or planeswalker"
    );
    assert!(refuse(vec![bears]), "the fifth card wasn't looked at");
    let s = choose(&s, P0, vec![pacifism]);
    let s = order_rest(&s);
    assert!(s.find_in_hand(P0, &PACIFISM).is_some());
    assert_eq!(s.player(P0).library.len(), 4);
    assert_eq!(loyalty(&s, a), 5);
}

#[test]
fn ajani_may_take_nothing_from_the_top_four() {
    let s = ajani_scenario();
    let a = bf(&s, P0, &AJANI_MENTOR_OF_HEROES);
    let i = ability_index(&s, a, "Look at the top four");
    let s = resolve_top(&activate(&s, P0, a, i, vec![], Payment::default()).unwrap());
    let s = choose(&s, P0, vec![]);
    let s = order_rest(&s);
    assert_eq!(hand_size(&s, P0), 0);
    assert_eq!(s.player(P0).library.len(), 5);
}

#[test]
fn ajani_minus_eight_gains_a_hundred_life_only_with_the_loyalty() {
    let s = ajani_scenario();
    let a = bf(&s, P0, &AJANI_MENTOR_OF_HEROES);
    let i = ability_index(&s, a, "gain 100 life");
    assert!(activate(&s, P0, a, i, vec![], Payment::default()).is_err());
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_MENTOR_OF_HEROES])
        .counters(P0, &AJANI_MENTOR_OF_HEROES, CounterKind::Loyalty, 4)
        .build();
    let a = bf(&s, P0, &AJANI_MENTOR_OF_HEROES);
    assert_eq!(loyalty(&s, a), 8);
    let s = settle(&activate(&s, P0, a, i, vec![], Payment::default()).unwrap());
    assert_eq!(life(&s, P0), 120);
    let s = act(&s, GameAction::pass(P0));
    assert!(s.find_on_battlefield(P0, &AJANI_MENTOR_OF_HEROES).is_none());
}

// ----- Athreos, God of Passage -----

#[test]
fn athreos_is_a_creature_only_at_seven_devotion_to_white_and_black() {
    // Athreos {1}{W}{B} = 2; Serra Angel {3}{W}{W} = 2 each.
    assert_god_threshold(&ATHREOS_GOD_OF_PASSAGE, &SERRA_ANGEL, 2, 3);
}

fn athreos_scenario() -> GameState {
    Scenario::new()
        .battlefield(P0, &[ATHREOS_GOD_OF_PASSAGE, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build()
}

fn bolt_creature(s: &GameState, victim: ObjectId) -> GameState {
    cast(
        s,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(victim)],
        Payment::from_pool(),
    )
}

#[test]
fn athreos_returns_your_creature_when_the_opponent_declines_to_pay() {
    let s = athreos_scenario();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&bolt_creature(&s, cub));
    let s = targets(&s, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let s = pay(&s, P1, None);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(life(&s, P1), 20);
}

#[test]
fn athreos_leaves_the_creature_if_the_opponent_pays_three_life() {
    let s = athreos_scenario();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&bolt_creature(&s, cub));
    let s = targets(&s, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let s = pay(&s, P1, Some(Payment::default()));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_none());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(life(&s, P1), 17);
}

#[test]
fn athreos_ignores_creatures_you_dont_own() {
    let s = athreos_scenario();
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&bolt_creature(&s, theirs));
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn athreos_returns_a_creature_you_own_that_an_opponent_controlled() {
    // Your Grizzly Bears, under the opponent's control, dies.
    let s = Scenario::new()
        .battlefield(P0, &[ATHREOS_GOD_OF_PASSAGE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let b = bf(&s, P1, &GRIZZLY_BEARS);
    // Hand its ownership to P0 by a fresh state: P0 owns, P1 controls.
    let mut s = s;
    s.object_mut(b).unwrap().owner = P0;
    let s = resolve_top(&bolt_creature(&s, b));
    let s = targets(&s, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let s = pay(&s, P1, None);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

// ----- Desperate Stand -----

#[test]
fn desperate_stand_pumps_and_gives_first_strike_and_vigilance() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[DESPERATE_STAND]),
        P0,
        "{R}{W}",
    )
    .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &DESPERATE_STAND, vec![obj(b)]));
    assert_eq!(pt(&s, b), (Some(4), Some(2)));
    assert!(s.has_keyword(b, Keyword::FirstStrike));
    assert!(s.has_keyword(b, Keyword::Vigilance));
}

#[test]
fn desperate_stand_extra_targets_cost_rw_each() {
    let base = || {
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
            .hand(P0, &[DESPERATE_STAND])
    };
    let short = pool_for(base(), P0, "{R}{W}{R}").build();
    let two: Vec<Target> = short
        .find_all_on_battlefield(P0, &BEAR_CUB)
        .iter()
        .map(|b| obj(*b))
        .collect();
    assert!(try_cast(&short, P0, &DESPERATE_STAND, two, Payment::from_pool()).is_err());
    let s = pool_for(base(), P0, "{R}{W}{R}{W}").build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let s = settle(&cast_pool(
        &s,
        &DESPERATE_STAND,
        bears.iter().map(|b| obj(*b)).collect(),
    ));
    for b in bears {
        assert_eq!(pt(&s, b), (Some(4), Some(2)));
    }
}

// ----- Disciple of Deceit -----

/// P0's untap step is next; the Disciple is tapped.
fn disciple_scenario(hand: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[DISCIPLE_OF_DECEIT])
        .hand(P0, hand)
        .library(
            P0,
            &[
                LIGHTNING_BOLT,
                CENTAUR_COURSER,
                FOREST,
                GRIZZLY_BEARS,
                FOREST,
            ],
        )
        .unknown_library(P1, 5)
        .active_player(P1)
        .step(Step::End)
        .build();
    advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    })
}

#[test]
fn disciple_of_deceit_discards_a_nonland_card_and_finds_one_with_the_same_mana_value() {
    let s = disciple_scenario(&[PRODIGAL_SORCERER]);
    let s = resolve_top(&s);
    let sorcerer = s.find_in_hand(P0, &PRODIGAL_SORCERER).unwrap();
    let s = choose(&s, P0, vec![sorcerer]);
    assert!(s.find_in_graveyard(P0, &PRODIGAL_SORCERER).is_some());
    // Mana value 3: only the Centaur Courser qualifies.
    let courser = find_in_library(&s, P0, &CENTAUR_COURSER).unwrap();
    let bolt = find_in_library(&s, P0, &LIGHTNING_BOLT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bolt]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 1"
    );
    let s = choose(&s, P0, vec![courser]);
    assert!(s.find_in_hand(P0, &CENTAUR_COURSER).is_some());
}

#[test]
fn disciple_of_deceit_may_decline_to_discard() {
    let s = disciple_scenario(&[PRODIGAL_SORCERER]);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_hand(P0, &PRODIGAL_SORCERER).is_some());
    assert!(s.find_in_hand(P0, &CENTAUR_COURSER).is_none());
}

#[test]
fn disciple_of_deceit_cannot_discard_a_land() {
    let s = disciple_scenario(&[FOREST]);
    let s = resolve_top(&s);
    if let Some(Decision::EffectChoice { .. }) = &s.pending {
        let forest = s.find_in_hand(P0, &FOREST).unwrap();
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![forest]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "a land isn't a nonland card"
        );
    }
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Fleetfeather Cockatrice -----

#[test]
fn fleetfeather_cockatrice_has_flash_flying_and_deathtouch() {
    let s = pool_for(
        Scenario::new()
            .step(Step::BeginningOfCombat)
            .hand(P0, &[FLEETFEATHER_COCKATRICE]),
        P0,
        "{3}{G}{U}",
    )
    .build();
    assert!(
        try_cast(
            &s,
            P0,
            &FLEETFEATHER_COCKATRICE,
            vec![],
            Payment::from_pool()
        )
        .is_ok()
    );
    let (s, id) = cast_creature(&FLEETFEATHER_COCKATRICE, "{3}{G}{U}");
    assert!(s.has_keyword(id, Keyword::Flying));
    assert!(s.has_keyword(id, Keyword::Deathtouch));
    assert!(s.has_keyword(id, Keyword::Flash));
}

#[test]
fn fleetfeather_cockatrice_becomes_monstrous_once() {
    let s = pool_for(
        Scenario::new().battlefield(P0, &[FLEETFEATHER_COCKATRICE]),
        P0,
        "{5}{G}{U}{5}{G}{U}",
    )
    .build();
    let c = bf(&s, P0, &FLEETFEATHER_COCKATRICE);
    let i = ability_index(&s, c, "Monstrosity 3");
    let s = resolve_top(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, c), (Some(6), Some(6)));
    assert!(is_monstrous(&s, c));
    let s = resolve_top(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus_counters(&s, c), 3);
}

// ----- Iroas, God of Victory -----

#[test]
fn iroas_is_a_creature_only_at_seven_devotion_to_red_and_white() {
    assert_god_threshold(&IROAS_GOD_OF_VICTORY, &SERRA_ANGEL, 2, 3);
}

#[test]
fn iroas_gives_your_creatures_menace_only() {
    let s = Scenario::new()
        .battlefield(P0, &[IROAS_GOD_OF_VICTORY, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    assert!(s.has_keyword(bf(&s, P0, &BEAR_CUB), Keyword::Menace));
    assert!(!s.has_keyword(bf(&s, P1, &GRIZZLY_BEARS), Keyword::Menace));
}

#[test]
fn iroas_prevents_all_damage_to_attacking_creatures_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[IROAS_GOD_OF_VICTORY, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let blockers = s.find_all_on_battlefield(P1, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[cub], P1);
    let s = to_declare_blockers(&s);
    // Menace: a single blocker is refused, two are fine.
    assert!(try_declare_blocks(&s, P1, &[(blockers[0], cub)]).is_err());
    let s = try_declare_blocks(&s, P1, &[(blockers[0], cub), (blockers[1], cub)]).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.object(cub).unwrap().damage, 0, "all damage prevented");
    assert_eq!(
        s.find_all_on_battlefield(P1, &GRIZZLY_BEARS).len(),
        1,
        "its own damage still kills one blocker"
    );
}

#[test]
fn iroas_does_not_protect_a_creature_that_isnt_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[IROAS_GOD_OF_VICTORY, BEAR_CUB])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(cub)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
}

#[test]
fn iroas_prevents_noncombat_damage_to_an_attacker_too() {
    let s = Scenario::new()
        .battlefield(P0, &[IROAS_GOD_OF_VICTORY, BEAR_CUB])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[LIGHTNING_BOLT])
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let mountain = bf(&s, P1, &MOUNTAIN);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[cub], P1);
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(cub)],
        Payment::tap(&[mountain]),
    ));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert_eq!(s.object(cub).unwrap().damage, 0);
}

// ----- Keranos, God of Storms -----

#[test]
fn keranos_is_a_creature_only_at_seven_devotion_to_blue_and_red() {
    // Keranos {3}{U}{R} = 2; Prodigal Sorcerer {2}{U} = 1 each.
    assert_god_threshold(&KERANOS_GOD_OF_STORMS, &PRODIGAL_SORCERER, 4, 5);
}

/// P1's end step: P0's turn comes next and its first draw is revealed.
fn keranos_scenario(library: &[OracleId]) -> GameState {
    Scenario::new()
        .battlefield(P0, &[KERANOS_GOD_OF_STORMS])
        .library(P0, library)
        .unknown_library(P1, 5)
        .active_player(P1)
        .step(Step::End)
        .build()
}

#[test]
fn keranos_draws_a_card_when_the_revealed_card_is_a_land() {
    let s = keranos_scenario(&[FOREST, GRIZZLY_BEARS, ISLAND]);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && !s.stack.is_empty() && s.pending.is_none()
    });
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(
        s.find_in_hand(P0, &GRIZZLY_BEARS).is_some(),
        "the extra draw is not revealed: only the first card is"
    );
    assert_eq!(hand_size(&s, P0), 2);
    assert_eq!(life(&s, P1), 20);
}

#[test]
fn keranos_deals_three_damage_when_the_revealed_card_is_not_a_land() {
    let s = keranos_scenario(&[GRIZZLY_BEARS, FOREST, ISLAND]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = targets(&s, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert_eq!(life(&s, P1), 17);
    assert_eq!(hand_size(&s, P0), 1);
}

#[test]
fn keranos_can_hit_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[KERANOS_GOD_OF_STORMS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .unknown_library(P1, 5)
        .active_player(P1)
        .step(Step::End)
        .build();
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = settle(&targets(&s, vec![obj(theirs)]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

#[test]
fn keranos_does_not_reveal_the_opponents_first_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[KERANOS_GOD_OF_STORMS])
        .library(P1, &[FOREST, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .step(Step::End)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.stack.is_empty());
    assert_eq!(hand_size(&s, P1), 1);
    assert_eq!(life(&s, P0), 20);
    assert_eq!(life(&s, P1), 20);
}

// ----- Kruphix, God of Horizons -----

#[test]
fn kruphix_is_a_creature_only_at_seven_devotion_to_green_and_blue() {
    assert_god_threshold(&KRUPHIX_GOD_OF_HORIZONS, &PRODIGAL_SORCERER, 4, 5);
}

#[test]
fn kruphix_turns_unspent_mana_colorless_instead_of_losing_it() {
    let s = Scenario::new()
        .battlefield(P0, &[KRUPHIX_GOD_OF_HORIZONS, FOREST])
        .build();
    let forest = bf(&s, P0, &FOREST);
    let s = activate(&s, P0, forest, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 0);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
}

#[test]
fn kruphix_only_changes_your_own_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[KRUPHIX_GOD_OF_HORIZONS])
        .battlefield(P1, &[MOUNTAIN])
        .active_player(P1)
        .build();
    let mountain = bf(&s, P1, &MOUNTAIN);
    let s = activate(&s, P1, mountain, 0, vec![], Payment::default()).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert_eq!(s.player(P1).mana_pool.total(), 0);
}

#[test]
fn kruphix_means_no_maximum_hand_size() {
    let hand = vec![FOREST; 9];
    let s = Scenario::new()
        .battlefield(P0, &[KRUPHIX_GOD_OF_HORIZONS])
        .hand(P0, &hand)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .step(Step::End)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert_eq!(hand_size(&s, P0), 9);
    // Without it the hand is cut to seven.
    let s = Scenario::new()
        .hand(P0, &hand)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .step(Step::End)
        .build();
    let s = advance_until(&s, |s| matches!(s.pending, Some(Decision::Discard { .. })));
    assert!(matches!(
        s.pending,
        Some(Decision::Discard { count: 2, .. })
    ));
}

// ----- Nyx Weaver -----

#[test]
fn nyx_weaver_has_reach_and_mills_two_each_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[NYX_WEAVER])
        .library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN, PLAINS])
        .unknown_library(P1, 5)
        .active_player(P1)
        .step(Step::End)
        .build();
    assert!(s.has_keyword(bf(&s, P0, &NYX_WEAVER), Keyword::Reach));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(s.player(P0).library.len(), 3);
}

#[test]
fn nyx_weaver_does_not_mill_on_the_opponents_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[NYX_WEAVER])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .step(Step::End)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 0);
}

#[test]
fn nyx_weaver_exiles_itself_to_return_a_card_from_your_graveyard() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[NYX_WEAVER])
            .graveyard(P0, &[GRIZZLY_BEARS])
            .graveyard(P1, &[PACIFISM]),
        P0,
        "{1}{B}{G}",
    )
    .build();
    let w = bf(&s, P0, &NYX_WEAVER);
    let i = ability_index(&s, w, "Exile this creature");
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let pacifism = s.find_in_graveyard(P1, &PACIFISM).unwrap();
    assert!(activate(&s, P0, w, i, vec![obj(pacifism)], Payment::from_pool()).is_err());
    let s = settle(&activate(&s, P0, w, i, vec![obj(bears)], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &NYX_WEAVER).is_none());
    assert!(
        s.find_in_graveyard(P0, &NYX_WEAVER).is_none(),
        "it was exiled"
    );
}

// ----- Pharika, God of Affliction -----

#[test]
fn pharika_is_a_creature_only_at_seven_devotion_to_black_and_green() {
    // Pharika {1}{B}{G} = 2; Grizzly Bears {1}{G} = 1 each.
    assert_god_threshold(&PHARIKA_GOD_OF_AFFLICTION, &GRIZZLY_BEARS, 4, 5);
}

#[test]
fn pharika_gives_the_graveyards_owner_a_snake() {
    for owner in [P0, P1] {
        let s = pool_for(
            Scenario::new()
                .battlefield(P0, &[PHARIKA_GOD_OF_AFFLICTION])
                .graveyard(owner, &[GRIZZLY_BEARS]),
            P0,
            "{B}{G}",
        )
        .build();
        let p = bf(&s, P0, &PHARIKA_GOD_OF_AFFLICTION);
        let card = s.find_in_graveyard(owner, &GRIZZLY_BEARS).unwrap();
        let i = ability_index(&s, p, "Exile target creature card");
        let s = settle(&activate(&s, P0, p, i, vec![obj(card)], Payment::from_pool()).unwrap());
        assert!(s.find_in_graveyard(owner, &GRIZZLY_BEARS).is_none());
        let snakes = token_named(&s, owner, "Snake Token");
        assert_eq!(snakes.len(), 1, "its owner creates the Snake");
        let snake = snakes[0];
        assert_eq!(pt(&s, snake), (Some(1), Some(1)));
        assert!(s.has_keyword(snake, Keyword::Deathtouch));
        assert!(
            s.characteristics(snake)
                .unwrap()
                .types
                .contains(&CardType::Enchantment)
        );
        assert!(token_named(&s, if owner == P0 { P1 } else { P0 }, "Snake Token").is_empty());
    }
}

#[test]
fn pharika_refuses_a_noncreature_card() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[PHARIKA_GOD_OF_AFFLICTION])
            .graveyard(P1, &[PACIFISM]),
        P0,
        "{B}{G}",
    )
    .build();
    let p = bf(&s, P0, &PHARIKA_GOD_OF_AFFLICTION);
    let card = s.find_in_graveyard(P1, &PACIFISM).unwrap();
    let i = ability_index(&s, p, "Exile target creature card");
    assert!(activate(&s, P0, p, i, vec![obj(card)], Payment::from_pool()).is_err());
}

// ----- Revel of the Fallen God -----

#[test]
fn revel_of_the_fallen_god_makes_four_hasty_satyrs() {
    let s = pool_for(
        Scenario::new().hand(P0, &[REVEL_OF_THE_FALLEN_GOD]),
        P0,
        "{3}{R}{R}{G}{G}",
    )
    .build();
    let s = settle(&cast_pool(&s, &REVEL_OF_THE_FALLEN_GOD, vec![]));
    let satyrs = token_named(&s, P0, "Satyr Token");
    assert_eq!(satyrs.len(), 4);
    for t in satyrs {
        assert_eq!(pt(&s, t), (Some(2), Some(2)));
        assert!(s.has_keyword(t, Keyword::Haste));
    }
}

// ----- Stormchaser Chimera -----

fn chimera_scenario(library: &[OracleId]) -> GameState {
    pool_for(
        Scenario::new()
            .battlefield(P0, &[STORMCHASER_CHIMERA])
            .library(P0, library),
        P0,
        "{2}{U}{R}",
    )
    .build()
}

#[test]
fn stormchaser_chimera_gets_plus_the_revealed_cards_mana_value() {
    let s = chimera_scenario(&[CENTAUR_COURSER, FOREST]);
    let c = bf(&s, P0, &STORMCHASER_CHIMERA);
    assert!(s.has_keyword(c, Keyword::Flying));
    let i = ability_index(&s, c, "Scry 1");
    let s = resolve_top(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    let s = keep_all(&s);
    let s = settle(&s);
    assert_eq!(pt(&s, c), (Some(2 + 3), Some(3)));
}

#[test]
fn stormchaser_chimera_scry_to_the_bottom_changes_the_revealed_card() {
    let s = chimera_scenario(&[CENTAUR_COURSER, FOREST]);
    let c = bf(&s, P0, &STORMCHASER_CHIMERA);
    let i = ability_index(&s, c, "Scry 1");
    let s = resolve_top(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    let courser = find_in_library(&s, P0, &CENTAUR_COURSER).unwrap();
    let s = choose(&s, P0, vec![courser]);
    let s = settle(&s);
    // The Forest (mana value 0) is revealed instead.
    assert_eq!(pt(&s, c), (Some(2), Some(3)));
}

// ----- Underworld Coinsmith -----

#[test]
fn underworld_coinsmith_gains_life_on_its_own_and_others_entering() {
    let s = pool_for(
        Scenario::new().hand(P0, &[UNDERWORLD_COINSMITH, FONT_OF_FERTILITY]),
        P0,
        "{W}{B}{G}",
    )
    .build();
    let s = settle(&cast_pool(&s, &UNDERWORLD_COINSMITH, vec![]));
    assert_eq!(life(&s, P0), 21);
    let s = settle(&cast_pool(&s, &FONT_OF_FERTILITY, vec![]));
    assert_eq!(life(&s, P0), 22);
}

#[test]
fn underworld_coinsmith_ignores_an_opponents_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[UNDERWORLD_COINSMITH])
        .hand(P1, &[FONT_OF_FERTILITY])
        .mana(P1, ManaType::Green, 1)
        .active_player(P1)
        .build();
    let s = settle(&cast(
        &s,
        P1,
        &FONT_OF_FERTILITY,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(life(&s, P0), 20);
}

#[test]
fn underworld_coinsmith_pays_life_to_ping_each_opponent_and_gain() {
    let s = pool_for(
        Scenario::new().battlefield(P0, &[UNDERWORLD_COINSMITH]),
        P0,
        "{W}{B}",
    )
    .build();
    let c = bf(&s, P0, &UNDERWORLD_COINSMITH);
    let i = ability_index(&s, c, "Each opponent loses 1 life");
    let s = settle(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(life(&s, P0), 19);
    assert_eq!(life(&s, P1), 19);
}
