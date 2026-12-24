//! Behaviour tests for the green Born of the Gods (BNG) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

// ----- Noble Quarry -----

#[test]
fn noble_quarry_bestowed_enchants_a_creature() {
    let (s, bear, aura) = bestow_on_bear(&NOBLE_QUARRY, "{5}{G}", &BEAR_CUB);
    let ch = s.characteristics(aura).unwrap();
    assert!(!s.is_creature(aura), "a bestowed Aura isn't a creature");
    assert!(ch.subtypes.iter().any(|t| t == "Aura"));
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(2 + 1));
    assert_eq!(s.toughness(bear), Some(2 + 1));
}

#[test]
fn noble_quarry_cast_normally_is_a_creature() {
    let (s, id) = cast_creature(&NOBLE_QUARRY, "{2}{G}");
    assert!(s.is_creature(id));
    assert_eq!(s.power(id), Some(1));
    assert_eq!(s.toughness(id), Some(1));
}

// ----- Nyxborn Wolf -----

#[test]
fn nyxborn_wolf_bestowed_enchants_a_creature() {
    let (s, bear, aura) = bestow_on_bear(&NYXBORN_WOLF, "{4}{G}", &BEAR_CUB);
    let ch = s.characteristics(aura).unwrap();
    assert!(!s.is_creature(aura), "a bestowed Aura isn't a creature");
    assert!(ch.subtypes.iter().any(|t| t == "Aura"));
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(2 + 3));
    assert_eq!(s.toughness(bear), Some(2 + 1));
}

#[test]
fn nyxborn_wolf_cast_normally_is_a_creature() {
    let (s, id) = cast_creature(&NYXBORN_WOLF, "{2}{G}");
    assert!(s.is_creature(id));
    assert_eq!(s.power(id), Some(3));
    assert_eq!(s.toughness(id), Some(1));
}

// Noble Quarry: all creatures able to block it or the enchanted creature do so.
#[test]
fn noble_quarry_bestowed_creature_must_be_blocked_by_all() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
            .hand(P0, &[NOBLE_QUARRY]),
        P0,
        "{5}{G}",
    )
    .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let s = cast_bestowed(&s, P0, &NOBLE_QUARRY, mine);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[mine], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(theirs[0], mine)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(theirs[0], mine), (theirs[1], mine)]).is_ok());
}

#[test]
fn noble_quarry_as_a_creature_must_be_blocked_by_all() {
    let s = Scenario::new()
        .battlefield(P0, &[NOBLE_QUARRY])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .build();
    let q = s.find_on_battlefield(P0, &NOBLE_QUARRY).unwrap();
    let theirs = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[q], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(theirs[0], q)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(theirs[0], q), (theirs[1], q)]).is_ok());
}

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

/// Answers a pending trigger-target prompt with `t`.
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

fn ids_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn hand_size(s: &GameState, p: PlayerId) -> usize {
    s.player(p).hand.len()
}

// ----- Archetype of Endurance -----

#[test]
fn archetype_of_endurance_gives_your_creatures_hexproof() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCHETYPE_OF_ENDURANCE, BEAR_CUB])
        .hand(P1, &[LIGHTNING_BOLT])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(bear, Keyword::Hexproof));
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    assert!(cast_from(&s, P1, bolt, vec![obj(bear)], Payment::from_pool()).is_err());
}

#[test]
fn archetype_of_endurance_strips_hexproof_from_opponents_creatures() {
    // Without the Archetype the Tyrant can't be targeted by the opponent.
    let s = Scenario::new()
        .battlefield(P1, &[CARNAGE_TYRANT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let tyrant = bf(&s, P1, &CARNAGE_TYRANT);
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    assert!(s.has_keyword(tyrant, Keyword::Hexproof));
    assert!(cast_from(&s, P0, bolt, vec![obj(tyrant)], Payment::from_pool()).is_err());
    // With it, the Tyrant loses hexproof and can be targeted.
    let s = Scenario::new()
        .battlefield(P0, &[ARCHETYPE_OF_ENDURANCE])
        .battlefield(P1, &[CARNAGE_TYRANT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let tyrant = bf(&s, P1, &CARNAGE_TYRANT);
    assert!(!s.has_keyword(tyrant, Keyword::Hexproof));
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    assert!(cast_from(&s, P0, bolt, vec![obj(tyrant)], Payment::from_pool()).is_ok());
}

// Ruling: if you and an opponent each control the same Archetype, no creature
// has the ability.
#[test]
fn archetype_of_endurance_on_both_sides_leaves_no_hexproof() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCHETYPE_OF_ENDURANCE, BEAR_CUB])
        .battlefield(P1, &[ARCHETYPE_OF_ENDURANCE])
        .hand(P1, &[LIGHTNING_BOLT])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(!s.has_keyword(bear, Keyword::Hexproof));
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    assert!(cast_from(&s, P1, bolt, vec![obj(bear)], Payment::from_pool()).is_ok());
}

// ----- Aspect of Hydra -----

#[test]
fn aspect_of_hydra_pumps_by_devotion_to_green() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, CHARGING_BADGER, SWORDWISE_CENTAUR])
        .hand(P0, &[ASPECT_OF_HYDRA])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    // Bear Cub {1}{G} + {G} + {G}{G}: the Aspect itself isn't on the battlefield.
    let s = settle(&cast_pool(&s, &ASPECT_OF_HYDRA, vec![obj(bear)]));
    assert_eq!(pt(&s, bear), (Some(6), Some(6)));
}

#[test]
fn aspect_of_hydra_with_no_devotion_does_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_PIKER])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[ASPECT_OF_HYDRA])
        .mana(P0, ManaType::Green, 1)
        .build();
    let piker = bf(&s, P0, &GOBLIN_PIKER);
    let s = settle(&cast_pool(&s, &ASPECT_OF_HYDRA, vec![obj(piker)]));
    assert_eq!(pt(&s, piker), (Some(2), Some(1)));
}

// Ruling: X is calculated as the spell resolves and doesn't change later.
#[test]
fn aspect_of_hydra_bonus_is_fixed_on_resolution() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SWORDWISE_CENTAUR])
        .hand(P0, &[ASPECT_OF_HYDRA])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let centaur = bf(&s, P0, &SWORDWISE_CENTAUR);
    let s = settle(&cast_pool(&s, &ASPECT_OF_HYDRA, vec![obj(bear)]));
    assert_eq!(pt(&s, bear), (Some(5), Some(5)));
    let s = act(&s, GameAction::pass(P0));
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let s = settle(&cast_from(&s, P1, bolt, vec![obj(centaur)], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &SWORDWISE_CENTAUR).is_none());
    assert_eq!(pt(&s, bear), (Some(5), Some(5)));
}

// ----- Charging Badger -----

#[test]
fn charging_badger_has_trample() {
    let (s, id) = cast_creature(&CHARGING_BADGER, "{G}");
    assert!(s.has_keyword(id, Keyword::Trample));
    assert_eq!(pt(&s, id), (Some(1), Some(1)));
}

// ----- Culling Mark -----

fn culling_mark_attack() -> (GameState, ObjectId, ObjectId, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .hand(P0, &[CULLING_MARK])
        .mana(P0, ManaType::Green, 3)
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &CULLING_MARK, vec![obj(theirs[0])]));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[mine], P1);
    let s = to_declare_blockers(&s);
    (s, mine, theirs[0], theirs[1])
}

#[test]
fn culling_mark_forces_the_creature_to_block() {
    let (s, mine, marked, _) = culling_mark_attack();
    assert!(try_declare_blocks(&s, P1, &[]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(marked, mine)]).is_ok());
}

#[test]
fn culling_mark_leaves_other_creatures_free() {
    let (s, mine, marked, other) = culling_mark_attack();
    // The other creature needn't block; the marked one still does.
    assert!(try_declare_blocks(&s, P1, &[(other, mine)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(marked, mine), (other, mine)]).is_ok());
}

// Ruling: a creature that can't block (here, tapped) isn't forced to.
#[test]
fn culling_mark_doesnt_force_a_tapped_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .hand(P0, &[CULLING_MARK])
        .mana(P0, ManaType::Green, 3)
        .build();
    let mine = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &CULLING_MARK, vec![obj(theirs)]));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[mine], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[]).is_ok());
}

#[test]
fn culling_mark_refuses_a_player_target() {
    let s = Scenario::new()
        .hand(P0, &[CULLING_MARK])
        .mana(P0, ManaType::Green, 3)
        .build();
    let card = s.find_in_hand(P0, &CULLING_MARK).unwrap();
    assert!(cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).is_err());
}

// ----- Fated Intervention -----

#[test]
fn fated_intervention_makes_two_centaurs_and_scries_on_your_turn() {
    let s = Scenario::new()
        .hand(P0, &[FATED_INTERVENTION])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast_pool(&s, &FATED_INTERVENTION, vec![]));
    let centaurs = ids_named(&s, P0, "Centaur Token");
    assert_eq!(centaurs.len(), 2);
    for c in centaurs {
        assert_eq!(pt(&s, c), (Some(3), Some(3)));
        let ch = s.characteristics(c).unwrap();
        assert!(ch.types.contains(&CardType::Enchantment));
        assert!(s.is_creature(c));
    }
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let _ = keep_all(&s);
}

#[test]
fn fated_intervention_doesnt_scry_on_the_opponents_turn() {
    let s = Scenario::new()
        .hand(P0, &[FATED_INTERVENTION])
        .library(P0, &[FOREST, FOREST, FOREST])
        .active_player(P1)
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast_pool(&s, &FATED_INTERVENTION, vec![]));
    assert_eq!(ids_named(&s, P0, "Centaur Token").len(), 2);
    assert!(s.pending.is_none());
}

// ----- Graverobber Spider -----

fn spider_pump(s: &GameState, spider: ObjectId) -> Result<GameState, InvalidAction> {
    let i = ability_index(s, spider, "+X/+X");
    activate(s, P0, spider, i, vec![], Payment::from_pool())
}

#[test]
fn graverobber_spider_pumps_by_creature_cards_in_your_graveyard() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[GRAVEROBBER_SPIDER])
            .graveyard(P0, &[BEAR_CUB, BEAR_CUB, FOREST])
            .graveyard(P1, &[BEAR_CUB]),
        P0,
        "{3}{B}",
    )
    .build();
    let spider = bf(&s, P0, &GRAVEROBBER_SPIDER);
    assert!(s.has_keyword(spider, Keyword::Reach));
    let s = resolve_top(&spider_pump(&s, spider).unwrap());
    // Two creature cards in my graveyard; the opponent's and the land don't count.
    assert_eq!(pt(&s, spider), (Some(4), Some(6)));
}

#[test]
fn graverobber_spider_activates_only_once_each_turn() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[GRAVEROBBER_SPIDER])
            .graveyard(P0, &[BEAR_CUB]),
        P0,
        "{3}{B}{3}{B}",
    )
    .build();
    let spider = bf(&s, P0, &GRAVEROBBER_SPIDER);
    let s = resolve_top(&spider_pump(&s, spider).unwrap());
    assert!(spider_pump(&s, spider).is_err());
}

#[test]
fn graverobber_spider_needs_black_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAVEROBBER_SPIDER])
        .mana(P0, ManaType::Green, 4)
        .build();
    let spider = bf(&s, P0, &GRAVEROBBER_SPIDER);
    assert!(spider_pump(&s, spider).is_err());
}

// Ruling: the number of creature cards is counted as the ability resolves.
#[test]
fn graverobber_spider_counts_when_the_ability_resolves() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[GRAVEROBBER_SPIDER])
            .graveyard(P0, &[BEAR_CUB])
            .hand(P0, &[GRAVEROBBER_SPIDER]),
        P0,
        "{3}{B}",
    )
    .build();
    let spider = bf(&s, P0, &GRAVEROBBER_SPIDER);
    let s = spider_pump(&s, spider).unwrap();
    let mut s = s;
    // A creature card put into the graveyard in response counts too.
    s = Scenario::new().graveyard(P0, &[BEAR_CUB]).add_to(&s);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, spider), (Some(4), Some(6)));
}

// ----- Hero of Leina Tower -----

fn cast_surge_on_hero() -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[HERO_OF_LEINA_TOWER])
        .hand(P0, &[SAVAGE_SURGE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let hero = bf(&s, P0, &HERO_OF_LEINA_TOWER);
    let s = cast_pool(&s, &SAVAGE_SURGE, vec![obj(hero)]);
    // The heroic trigger is on top of the spell.
    let s = resolve_top(&s);
    (s, hero)
}

#[test]
fn hero_of_leina_tower_pays_x_for_counters() {
    let (s, hero) = cast_surge_on_hero();
    let s = Scenario::new().mana(P0, ManaType::Green, 3).add_to(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = settle(&s);
    assert_eq!(plus_counters(&s, hero), 3);
    // 1/1 + three counters + Savage Surge's +2/+2.
    assert_eq!(pt(&s, hero), (Some(6), Some(6)));
}

#[test]
fn hero_of_leina_tower_may_decline_to_pay() {
    let (s, hero) = cast_surge_on_hero();
    let s = Scenario::new().mana(P0, ManaType::Green, 3).add_to(&s);
    let s = pay(&s, P0, None);
    let s = settle(&s);
    assert_eq!(plus_counters(&s, hero), 0);
    assert_eq!(pt(&s, hero), (Some(3), Some(3)));
}

#[test]
fn hero_of_leina_tower_pays_nothing_with_no_mana() {
    let (s, hero) = cast_surge_on_hero();
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        pay(&s, P0, Some(Payment::from_pool()))
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(plus_counters(&s, hero), 0);
}

#[test]
fn hero_of_leina_tower_ignores_spells_that_target_others() {
    let s = Scenario::new()
        .battlefield(P0, &[HERO_OF_LEINA_TOWER, BEAR_CUB])
        .hand(P0, &[SAVAGE_SURGE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_stack(&cast_pool(&s, &SAVAGE_SURGE, vec![obj(bear)]));
    assert!(s.pending.is_none());
    assert_eq!(plus_counters(&s, bf(&s, P0, &HERO_OF_LEINA_TOWER)), 0);
}

// ----- Hunter's Prowess -----

#[test]
fn hunters_prowess_pumps_gives_trample_and_draws_for_combat_damage() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[HUNTERS_PROWESS])
            .library(P0, &[FOREST; 10]),
        P0,
        "{4}{G}",
    )
    .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &HUNTERS_PROWESS, vec![obj(bear)]));
    assert_eq!(pt(&s, bear), (Some(5), Some(5)));
    assert!(s.has_keyword(bear, Keyword::Trample));
    assert_eq!(hand_size(&s, P0), 0);
    let s = hit_unblocked(&s, bear);
    let s = settle(&s);
    assert_eq!(life(&s, P1), 15);
    assert_eq!(hand_size(&s, P0), 5);
}

#[test]
fn hunters_prowess_draws_nothing_when_blocked() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[HUNTERS_PROWESS])
            .library(P0, &[FOREST; 10]),
        P0,
        "{4}{G}",
    )
    .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let blocker = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &HUNTERS_PROWESS, vec![obj(bear)]));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bear], P1);
    let s = to_declare_blockers(&s);
    let s = block(&s, P1, blocker, bear);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    let s = settle(&s);
    // 5 damage on a 2/2 blocker: 3 tramples over, and that's combat damage
    // to a player: draw 3.
    assert_eq!(life(&s, P1), 17);
    assert_eq!(hand_size(&s, P0), 3);
}

// ----- Karametra's Favor -----

#[test]
fn karametras_favor_draws_and_gives_a_mana_ability() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[KARAMETRAS_FAVOR])
            .library(P0, &[FOREST; 3]),
        P0,
        "{1}{G}",
    )
    .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &KARAMETRAS_FAVOR, vec![obj(bear)]));
    assert_eq!(hand_size(&s, P0), 1);
    let s = activate_for_mana(&s, P0, bear, 0, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert!(s.object(bear).unwrap().tapped);
}

#[test]
fn karametras_favor_gives_nothing_to_other_creatures() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
            .hand(P0, &[KARAMETRAS_FAVOR])
            .library(P0, &[FOREST; 3]),
        P0,
        "{1}{G}",
    )
    .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &KARAMETRAS_FAVOR, vec![obj(bears[0])]));
    let s_bear = |id| s.abilities_of(id).len();
    assert_eq!(s_bear(bears[0]), 1);
    assert_eq!(s_bear(bears[1]), 0);
}

// ----- Mischief and Mayhem -----

#[test]
fn mischief_and_mayhem_pumps_up_to_two_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[MISCHIEF_AND_MAYHEM])
        .mana(P0, ManaType::Green, 5)
        .build();
    let a = bf(&s, P0, &BEAR_CUB);
    let b = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &MISCHIEF_AND_MAYHEM, vec![obj(a), obj(b)]));
    assert_eq!(pt(&s, a), (Some(6), Some(6)));
    assert_eq!(pt(&s, b), (Some(6), Some(6)));
}

#[test]
fn mischief_and_mayhem_takes_one_or_no_target() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .hand(P0, &[MISCHIEF_AND_MAYHEM])
        .mana(P0, ManaType::Green, 5)
        .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let one = settle(&cast_pool(&s, &MISCHIEF_AND_MAYHEM, vec![obj(bears[0])]));
    assert_eq!(pt(&one, bears[0]), (Some(6), Some(6)));
    assert_eq!(pt(&one, bears[1]), (Some(2), Some(2)));
    let none = settle(&cast_pool(&s, &MISCHIEF_AND_MAYHEM, vec![]));
    assert_eq!(pt(&none, bears[0]), (Some(2), Some(2)));
}

#[test]
fn mischief_and_mayhem_refuses_three_targets() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB, BEAR_CUB])
        .hand(P0, &[MISCHIEF_AND_MAYHEM])
        .mana(P0, ManaType::Green, 5)
        .build();
    let b = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let card = s.find_in_hand(P0, &MISCHIEF_AND_MAYHEM).unwrap();
    let t = vec![obj(b[0]), obj(b[1]), obj(b[2])];
    assert!(cast_from(&s, P0, card, t, Payment::from_pool()).is_err());
}

// ----- Mortal's Resolve -----

#[test]
fn mortals_resolve_pumps_and_gives_indestructible() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[MORTALS_RESOLVE])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &MORTALS_RESOLVE, vec![obj(bear)]));
    assert_eq!(pt(&s, bear), (Some(3), Some(3)));
    assert!(s.has_keyword(bear, Keyword::Indestructible));
    // Lethal-ish damage: 3 damage on a 3/3 indestructible survives.
    let s = act(&s, GameAction::pass(P0));
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let s = settle(&cast_from(&s, P1, bolt, vec![obj(bear)], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

// ----- Tribute cards -----

/// P0 casts `card` (cost `cost`) from hand with `extra` set up; the engine is
/// waiting on P1's tribute decision.
fn cast_tribute(card: &OracleId, cost: &str, setup: Scenario) -> GameState {
    let s = pool_for(setup.hand(P0, std::slice::from_ref(card)), P0, cost).build();
    resolve_top(&cast(&s, P0, card, vec![], Payment::from_pool()))
}

fn assert_tribute_asked(s: &GameState, n: u32) {
    assert!(
        matches!(
            s.pending,
            Some(Decision::EnterChoice {
                player: P1,
                kind: EnterChoiceKind::Tribute(k),
                ..
            }) if k == n
        ),
        "expected tribute {n}, got {:?}",
        s.pending
    );
}

// ----- Nessian Demolok -----

#[test]
fn nessian_demolok_tribute_paid_is_a_six_six_and_destroys_nothing() {
    let s = cast_tribute(
        &NESSIAN_DEMOLOK,
        "{3}{G}{G}",
        Scenario::new().battlefield(P1, &[FOREST]),
    );
    assert_tribute_asked(&s, 3);
    let s = settle(&option(&s, P1, 1));
    let d = bf(&s, P0, &NESSIAN_DEMOLOK);
    assert_eq!(plus_counters(&s, d), 3);
    assert_eq!(pt(&s, d), (Some(6), Some(6)));
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
}

#[test]
fn nessian_demolok_unpaid_destroys_a_noncreature_permanent() {
    let s = cast_tribute(
        &NESSIAN_DEMOLOK,
        "{3}{G}{G}",
        Scenario::new().battlefield(P1, &[FOREST, BEAR_CUB]),
    );
    let s = option(&s, P1, 0);
    let d = bf(&s, P0, &NESSIAN_DEMOLOK);
    assert_eq!(pt(&s, d), (Some(3), Some(3)));
    // A creature isn't a legal target.
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(bear)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let forest = bf(&s, P1, &FOREST);
    let s = settle(&targets(&s, vec![obj(forest)]));
    assert!(s.find_on_battlefield(P1, &FOREST).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

// ----- Nessian Wilds Ravager -----

#[test]
fn nessian_wilds_ravager_tribute_paid_is_a_twelve_twelve_without_fighting() {
    let s = cast_tribute(
        &NESSIAN_WILDS_RAVAGER,
        "{4}{G}{G}",
        Scenario::new().battlefield(P1, &[BEAR_CUB]),
    );
    assert_tribute_asked(&s, 6);
    let s = settle(&option(&s, P1, 1));
    let r = bf(&s, P0, &NESSIAN_WILDS_RAVAGER);
    assert_eq!(pt(&s, r), (Some(12), Some(12)));
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

#[test]
fn nessian_wilds_ravager_unpaid_may_fight_another_creature() {
    let s = cast_tribute(
        &NESSIAN_WILDS_RAVAGER,
        "{4}{G}{G}",
        Scenario::new().battlefield(P1, &[BEAR_CUB]),
    );
    let s = option(&s, P1, 0);
    let r = bf(&s, P0, &NESSIAN_WILDS_RAVAGER);
    // It can't fight itself: "another".
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(r)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = targets(&s, vec![obj(bear)]);
    let s = settle(&s);
    let s = if s.pending.is_some() {
        settle(&option(&s, P0, 1))
    } else {
        s
    };
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(s.object(r).unwrap().damage, 2);
}

#[test]
fn nessian_wilds_ravager_may_decline_to_fight() {
    let s = cast_tribute(
        &NESSIAN_WILDS_RAVAGER,
        "{4}{G}{G}",
        Scenario::new().battlefield(P1, &[BEAR_CUB]),
    );
    let s = option(&s, P1, 0);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = targets(&s, vec![obj(bear)]);
    let s = settle(&s);
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let s = settle(&option(&s, P0, 0));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    let r = bf(&s, P0, &NESSIAN_WILDS_RAVAGER);
    assert_eq!(s.object(r).unwrap().damage, 0);
}

// ----- Snake of the Golden Grove -----

#[test]
fn snake_of_the_golden_grove_tribute_paid_gains_no_life() {
    let s = cast_tribute(&SNAKE_OF_THE_GOLDEN_GROVE, "{4}{G}", Scenario::new());
    assert_tribute_asked(&s, 3);
    let s = settle(&option(&s, P1, 1));
    let snake = bf(&s, P0, &SNAKE_OF_THE_GOLDEN_GROVE);
    assert_eq!(pt(&s, snake), (Some(7), Some(7)));
    assert_eq!(life(&s, P0), 20);
}

#[test]
fn snake_of_the_golden_grove_tribute_unpaid_gains_four_life() {
    let s = cast_tribute(&SNAKE_OF_THE_GOLDEN_GROVE, "{4}{G}", Scenario::new());
    let s = settle(&option(&s, P1, 0));
    let snake = bf(&s, P0, &SNAKE_OF_THE_GOLDEN_GROVE);
    assert_eq!(pt(&s, snake), (Some(4), Some(4)));
    assert_eq!(life(&s, P0), 24);
}

// ----- Peregrination -----

#[test]
fn peregrination_puts_one_land_tapped_and_one_in_hand_then_scries() {
    let s = Scenario::new()
        .hand(P0, &[PEREGRINATION])
        .library(P0, &[FOREST, BEAR_CUB, ISLAND, MOUNTAIN])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast_pool(&s, &PEREGRINATION, vec![]));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![forest, island]);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let forest = bf(&s, P0, &FOREST);
    assert!(s.object(forest).unwrap().tapped);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let s = keep_all(&s);
    assert_eq!(s.player(P0).library.len(), 2);
}

// Ruling: you can find just one basic land; it goes onto the battlefield tapped.
#[test]
fn peregrination_with_one_land_puts_it_onto_the_battlefield_tapped() {
    let s = Scenario::new()
        .hand(P0, &[PEREGRINATION])
        .library(P0, &[FOREST, BEAR_CUB, MOUNTAIN])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast_pool(&s, &PEREGRINATION, vec![]));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let forest = bf(&s, P0, &FOREST);
    assert!(s.object(forest).unwrap().tapped);
    assert_eq!(hand_size(&s, P0), 0);
}

// ----- Pheres-Band Raiders -----

fn untap_with_surge(card: &OracleId, extra_mana: Option<u32>) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield_tapped(P0, std::slice::from_ref(card))
        .hand(P0, &[SAVAGE_SURGE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let c = bf(&s, P0, card);
    let s = settle(&cast_pool(&s, &SAVAGE_SURGE, vec![obj(c)]));
    let _ = extra_mana;
    (s, c)
}

#[test]
fn pheres_band_raiders_pays_for_a_centaur_when_untapped() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[PHERES_BAND_RAIDERS])
        .hand(P0, &[SAVAGE_SURGE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let c = bf(&s, P0, &PHERES_BAND_RAIDERS);
    let s = cast_pool(&s, &SAVAGE_SURGE, vec![obj(c)]);
    let s = resolve_top(&s);
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .add_to(&s);
    let s = if s.pending.is_none() {
        resolve_top(&s)
    } else {
        s
    };
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = settle(&s);
    let centaurs = ids_named(&s, P0, "Centaur Token");
    assert_eq!(centaurs.len(), 1);
    assert_eq!(pt(&s, centaurs[0]), (Some(3), Some(3)));
    assert!(
        s.characteristics(centaurs[0])
            .unwrap()
            .types
            .contains(&CardType::Enchantment)
    );
}

#[test]
fn pheres_band_raiders_may_decline_to_pay() {
    let (s, _) = untap_with_surge(&PHERES_BAND_RAIDERS, None);
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        pay(&s, P0, None)
    } else {
        s
    };
    let s = settle(&s);
    assert!(ids_named(&s, P0, "Centaur Token").is_empty());
}

#[test]
fn pheres_band_raiders_doesnt_trigger_when_it_enters() {
    let (s, _) = cast_creature(&PHERES_BAND_RAIDERS, "{5}{G}");
    assert!(s.pending.is_none());
    assert!(s.stack.is_empty());
}

// ----- Pheres-Band Tromper -----

#[test]
fn pheres_band_tromper_grows_when_untapped() {
    let (s, c) = untap_with_surge(&PHERES_BAND_TROMPER, None);
    assert_eq!(plus_counters(&s, c), 1);
    assert_eq!(pt(&s, c), (Some(3 + 1 + 2), Some(3 + 1 + 2)));
}

#[test]
fn pheres_band_tromper_ignores_an_already_untapped_creature_and_entering() {
    let s = Scenario::new()
        .battlefield(P0, &[PHERES_BAND_TROMPER])
        .hand(P0, &[SAVAGE_SURGE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let c = bf(&s, P0, &PHERES_BAND_TROMPER);
    let s = settle(&cast_pool(&s, &SAVAGE_SURGE, vec![obj(c)]));
    assert_eq!(plus_counters(&s, c), 0);
    let (s, c) = cast_creature(&PHERES_BAND_TROMPER, "{3}{G}");
    assert_eq!(plus_counters(&s, c), 0);
}

// ----- Raised by Wolves -----

#[test]
fn raised_by_wolves_makes_two_wolves_and_pumps_per_wolf() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[TIMBERPACK_WOLF])
            .hand(P0, &[RAISED_BY_WOLVES]),
        P0,
        "{3}{G}{G}",
    )
    .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &RAISED_BY_WOLVES, vec![obj(bear)]));
    assert_eq!(ids_named(&s, P0, "Wolf Token").len(), 2);
    // Only my Wolves count, not the opponent's.
    assert_eq!(pt(&s, bear), (Some(4), Some(4)));
}

#[test]
fn raised_by_wolves_counts_wolves_you_control_when_they_die() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[RAISED_BY_WOLVES])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 1),
        P0,
        "{3}{G}{G}",
    )
    .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &RAISED_BY_WOLVES, vec![obj(bear)]));
    let wolf = ids_named(&s, P0, "Wolf Token")[0];
    let s = act(&s, GameAction::pass(P0));
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let s = settle(&cast_from(&s, P1, bolt, vec![obj(wolf)], Payment::from_pool()).unwrap());
    assert_eq!(ids_named(&s, P0, "Wolf Token").len(), 1);
    assert_eq!(pt(&s, bear), (Some(3), Some(3)));
}

#[test]
fn raised_by_wolves_enchants_only_creatures() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[FOREST])
            .hand(P0, &[RAISED_BY_WOLVES]),
        P0,
        "{3}{G}{G}",
    )
    .build();
    let forest = bf(&s, P0, &FOREST);
    let card = s.find_in_hand(P0, &RAISED_BY_WOLVES).unwrap();
    assert!(cast_from(&s, P0, card, vec![obj(forest)], Payment::from_pool()).is_err());
}

// ----- Scourge of Skola Vale -----

#[test]
fn scourge_of_skola_vale_enters_with_two_counters_and_trample() {
    let (s, id) = cast_creature(&SCOURGE_OF_SKOLA_VALE, "{2}{G}");
    assert_eq!(plus_counters(&s, id), 2);
    assert_eq!(pt(&s, id), (Some(2), Some(2)));
    assert!(s.has_keyword(id, Keyword::Trample));
}

fn scourge_sacrifice(
    s: &GameState,
    scourge: ObjectId,
    victim: ObjectId,
) -> Result<GameState, InvalidAction> {
    let i = ability_index(s, scourge, "Sacrifice another creature");
    activate(
        s,
        P0,
        scourge,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(victim)],
            ..Payment::default()
        },
    )
}

#[test]
fn scourge_of_skola_vale_gets_counters_equal_to_the_sacrificed_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[SCOURGE_OF_SKOLA_VALE, BEAR_CUB])
        .counters(P0, &SCOURGE_OF_SKOLA_VALE, CounterKind::PlusOnePlusOne, 2)
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .build();
    let scourge = bf(&s, P0, &SCOURGE_OF_SKOLA_VALE);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&scourge_sacrifice(&s, scourge, bear).unwrap());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    // The bear's toughness was 4 as it last existed.
    assert_eq!(plus_counters(&s, scourge), 6);
    assert!(s.object(scourge).unwrap().tapped);
}

#[test]
fn scourge_of_skola_vale_cant_sacrifice_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[SCOURGE_OF_SKOLA_VALE])
        .counters(P0, &SCOURGE_OF_SKOLA_VALE, CounterKind::PlusOnePlusOne, 2)
        .build();
    let scourge = bf(&s, P0, &SCOURGE_OF_SKOLA_VALE);
    assert!(scourge_sacrifice(&s, scourge, scourge).is_err());
}

#[test]
fn scourge_of_skola_vale_cant_sacrifice_an_opponents_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SCOURGE_OF_SKOLA_VALE])
        .battlefield(P1, &[BEAR_CUB])
        .counters(P0, &SCOURGE_OF_SKOLA_VALE, CounterKind::PlusOnePlusOne, 2)
        .build();
    let scourge = bf(&s, P0, &SCOURGE_OF_SKOLA_VALE);
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(scourge_sacrifice(&s, scourge, bear).is_err());
}

// ----- Setessan Oathsworn -----

#[test]
fn setessan_oathsworn_gets_two_counters_when_targeted_by_your_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[SETESSAN_OATHSWORN])
        .hand(P0, &[SAVAGE_SURGE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let c = bf(&s, P0, &SETESSAN_OATHSWORN);
    let s = settle(&cast_pool(&s, &SAVAGE_SURGE, vec![obj(c)]));
    assert_eq!(plus_counters(&s, c), 2);
    assert_eq!(pt(&s, c), (Some(5), Some(5)));
}

#[test]
fn setessan_oathsworn_ignores_other_targets_and_opponents_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[SETESSAN_OATHSWORN, BEAR_CUB])
        .hand(P0, &[SAVAGE_SURGE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let c = bf(&s, P0, &SETESSAN_OATHSWORN);
    let b = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &SAVAGE_SURGE, vec![obj(b)]));
    assert_eq!(plus_counters(&s, c), 0);
    let s = Scenario::new()
        .battlefield(P0, &[SETESSAN_OATHSWORN])
        .hand(P1, &[SAVAGE_SURGE])
        .active_player(P1)
        .mana(P1, ManaType::Green, 2)
        .build();
    let c = bf(&s, P0, &SETESSAN_OATHSWORN);
    let surge = s.find_in_hand(P1, &SAVAGE_SURGE).unwrap();
    let s = settle(&cast_from(&s, P1, surge, vec![obj(c)], Payment::from_pool()).unwrap());
    assert_eq!(plus_counters(&s, c), 0);
}

// ----- Setessan Starbreaker -----

fn starbreaker_with_aura() -> GameState {
    pool_for(
        Scenario::new()
            .battlefield(P1, &[BEAR_CUB])
            .attached(P1, &PACIFISM, P1, &BEAR_CUB)
            .hand(P0, &[SETESSAN_STARBREAKER]),
        P0,
        "{3}{G}",
    )
    .build()
}

#[test]
fn setessan_starbreaker_may_destroy_an_aura() {
    let s = starbreaker_with_aura();
    let aura = bf(&s, P1, &PACIFISM);
    let s = resolve_top(&cast_pool(
        &starbreaker_with_aura(),
        &SETESSAN_STARBREAKER,
        vec![],
    ));
    let s = targets(&s, vec![obj(aura)]);
    let s = settle(&s);
    let s = settle(&option(&s, P0, 1));
    assert!(s.find_on_battlefield(P1, &PACIFISM).is_none());
}

#[test]
fn setessan_starbreaker_may_decline() {
    let s = starbreaker_with_aura();
    let aura = bf(&s, P1, &PACIFISM);
    let s = resolve_top(&cast_pool(&s, &SETESSAN_STARBREAKER, vec![]));
    let s = targets(&s, vec![obj(aura)]);
    let s = settle(&s);
    let s = settle(&option(&s, P0, 0));
    assert!(s.find_on_battlefield(P1, &PACIFISM).is_some());
}

#[test]
fn setessan_starbreaker_cant_target_a_non_aura() {
    let s = starbreaker_with_aura();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &SETESSAN_STARBREAKER, vec![]));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(bear)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

// ----- Skyreaping -----

#[test]
fn skyreaping_damages_each_flier_by_devotion_to_green() {
    let s = Scenario::new()
        .battlefield(P0, &[SWORDWISE_CENTAUR, CHARGING_BADGER, SERRA_ANGEL])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[SKYREAPING])
        .mana(P0, ManaType::Green, 2)
        .build();
    let mine = bf(&s, P0, &SERRA_ANGEL);
    let theirs = bf(&s, P1, &SERRA_ANGEL);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &SKYREAPING, vec![]));
    assert_eq!(s.object(mine).unwrap().damage, 3);
    assert_eq!(s.object(theirs).unwrap().damage, 3);
    assert_eq!(s.object(bear).unwrap().damage, 0);
}

#[test]
fn skyreaping_with_no_devotion_does_nothing() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SKYREAPING])
        .mana(P0, ManaType::Green, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = settle(&cast_pool(&s, &SKYREAPING, vec![]));
    assert_eq!(s.object(angel).unwrap().damage, 0);
}

// ----- Swordwise Centaur -----

#[test]
fn swordwise_centaur_is_a_three_two_for_two() {
    let (s, id) = cast_creature(&SWORDWISE_CENTAUR, "{G}{G}");
    assert_eq!(pt(&s, id), (Some(3), Some(2)));
}

// ----- Unravel the Aether -----

#[test]
fn unravel_the_aether_shuffles_an_enchantment_into_its_owners_library() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .attached(P1, &PACIFISM, P1, &BEAR_CUB)
        .hand(P0, &[UNRAVEL_THE_AETHER])
        .mana(P0, ManaType::Green, 2)
        .build();
    let aura = bf(&s, P1, &PACIFISM);
    let s = settle(&cast_pool(&s, &UNRAVEL_THE_AETHER, vec![obj(aura)]));
    assert!(s.find_on_battlefield(P1, &PACIFISM).is_none());
    assert!(find_in_library(&s, P1, &PACIFISM).is_some());
}

#[test]
fn unravel_the_aether_shuffles_an_artifact_into_its_owners_library() {
    let s = Scenario::new()
        .battlefield(P1, &[BLACK_LOTUS])
        .hand(P0, &[UNRAVEL_THE_AETHER])
        .mana(P0, ManaType::Green, 2)
        .build();
    let lotus = bf(&s, P1, &BLACK_LOTUS);
    let s = settle(&cast_pool(&s, &UNRAVEL_THE_AETHER, vec![obj(lotus)]));
    assert!(find_in_library(&s, P1, &BLACK_LOTUS).is_some());
}

#[test]
fn unravel_the_aether_refuses_a_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[UNRAVEL_THE_AETHER])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let card = s.find_in_hand(P0, &UNRAVEL_THE_AETHER).unwrap();
    assert!(cast_from(&s, P0, card, vec![obj(bear)], Payment::from_pool()).is_err());
}
