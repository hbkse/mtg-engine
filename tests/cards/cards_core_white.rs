//! Behaviour tests for the white cards of the core sets (Alpha to Core Set
//! 2021): each test puts the card in a position and checks it does what its
//! oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Odric, Master Tactician attacks with `others` (by card) beside it; the
/// game runs to the blockers.
fn odric_attacks(others: &[OracleId]) -> (GameState, Vec<ObjectId>) {
    let s = Scenario::new()
        .battlefield(P0, &[ODRIC_MASTER_TACTICIAN])
        .battlefield(P0, others)
        .battlefield(P1, &[HILL_GIANT, BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = to_declare_attackers(&s);
    let attackers: Vec<ObjectId> = s.creatures_controlled_by(P0).into_iter().collect();
    let s = attack(&s, P0, &attackers, P1);
    let s = to_declare_blockers(&s);
    (s, attackers)
}

/// Odric, Master Tactician: with at least three other attackers, you
/// choose which creatures block and how (rulings: you may choose that none
/// block; the blocks must be legal).
#[test]
fn odric_chooses_the_blocks_with_three_other_attackers() {
    let (s, attackers) = odric_attacks(&[GRIZZLY_BEARS, GRIZZLY_BEARS, SAVANNAH_LIONS]);
    assert_eq!(
        s.pending,
        Some(Decision::DeclareBlockers {
            player: P0,
            defending: Some(P1),
            proposed: vec![],
        })
    );
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let odric = s.find_on_battlefield(P0, &ODRIC_MASTER_TACTICIAN).unwrap();
    assert!(
        try_declare_blocks(&s, P1, &[(giant, odric)]).is_err(),
        "not P1's choice"
    );
    let none = try_declare_blocks(&s, P0, &[]).unwrap();
    assert!(none.object(giant).unwrap().blocking.is_empty());
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = try_declare_blocks(&s, P0, &[(cub, odric), (giant, lions)]).unwrap();
    assert_eq!(s.object(cub).unwrap().blocking, vec![odric]);
    assert_eq!(s.object(giant).unwrap().blocking, vec![lions]);
    assert_eq!(attackers.len(), 4);
}

/// Odric, Master Tactician: with only two other attackers, the defending
/// player blocks as usual.
#[test]
fn odric_needs_three_other_attackers() {
    let (s, _) = odric_attacks(&[GRIZZLY_BEARS, SAVANNAH_LIONS]);
    assert_eq!(s.pending, Some(Decision::declare_blockers(P1)));
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Activates the loyalty ability of `walker` whose text contains `cost`.
fn loyalty(s: &GameState, walker: &OracleId, cost: &str, targets: Vec<Target>) -> GameState {
    let id = s.find_on_battlefield(P0, walker).unwrap();
    let i = ability_index(s, id, cost);
    activate(s, P0, id, i, targets, Payment::from_pool()).unwrap()
}

/// A Basri planeswalker card.
fn test_basri() -> CardDefinition {
    CardDefinition::planeswalker(
        OracleId::new("test-basri"),
        "Test Basri",
        "{2}{W}",
        "Basri",
        3,
    )
}

/// Passes until the beginning of combat has something on the stack or a
/// decision pending (or the step is over).
fn to_beginning_of_combat(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.step == Step::BeginningOfCombat && (!s.stack.is_empty() || s.pending.is_some())
            || s.turn.step == Step::DeclareAttackers
    })
}

#[test]
fn abbey_gargoyles_has_flying_and_protection_from_red() {
    let s = Scenario::new()
        .battlefield(P1, &[ABBEY_GARGOYLES])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let gargoyles = s.find_on_battlefield(P1, &ABBEY_GARGOYLES).unwrap();
    assert!(s.has_keyword(gargoyles, Keyword::Flying));
    // Rule 702.16b: it can't be the target of red spells.
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(gargoyles)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn adherent_of_hope_grows_with_a_basri() {
    let s = Scenario::new()
        .battlefield(P0, &[ADHERENT_OF_HOPE])
        .permanent(P0, test_basri())
        .build();
    let adherent = s.find_on_battlefield(P0, &ADHERENT_OF_HOPE).unwrap();
    let s = to_beginning_of_combat(&s);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, adherent), 1);
}

#[test]
fn adherent_of_hope_needs_a_basri() {
    let s = Scenario::new().battlefield(P0, &[ADHERENT_OF_HOPE]).build();
    let adherent = s.find_on_battlefield(P0, &ADHERENT_OF_HOPE).unwrap();
    let s = to_beginning_of_combat(&s);
    assert!(s.stack.is_empty());
    assert_eq!(plus_counters(&s, adherent), 0);
}

#[test]
fn aegis_angel_grants_indestructible_while_you_control_it() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[AEGIS_ANGEL, HEROS_DOWNFALL])
        .mana(P0, ManaType::White, 6)
        .mana(P0, ManaType::Black, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &AEGIS_ANGEL, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert!(s.has_keyword(bear, Keyword::Indestructible));
    let angel = s.find_on_battlefield(P0, &AEGIS_ANGEL).unwrap();
    assert!(!s.has_keyword(angel, Keyword::Indestructible));
    // Rule 611.2b: once the Angel leaves, the Cub loses indestructible.
    let s = resolve_top(&cast(
        &s,
        P0,
        &HEROS_DOWNFALL,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &AEGIS_ANGEL).is_none());
    assert!(!s.has_keyword(bear, Keyword::Indestructible));
}

#[test]
fn aegis_of_the_heavens_gives_plus_one_plus_seven() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[AEGIS_OF_THE_HEAVENS])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AEGIS_OF_THE_HEAVENS,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(9)));
}

#[test]
fn aerial_assault_destroys_a_tapped_creature_and_gains_per_flyer() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL, SERRA_ANGEL, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .hand(P0, &[AERIAL_ASSAULT])
        .mana(P0, ManaType::White, 3)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let tapped_bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    // Only a tapped creature can be targeted.
    assert!(
        try_cast(
            &s,
            P0,
            &AERIAL_ASSAULT,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &AERIAL_ASSAULT,
        vec![Target::Object(tapped_bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    // Two creatures with flying: 2 life.
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn aethershield_artificer_protects_an_artifact_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[AETHERSHIELD_ARTIFICER, EAGER_CONSTRUCT, BEAR_CUB])
        .build();
    let construct = s.find_on_battlefield(P0, &EAGER_CONSTRUCT).unwrap();
    let s = to_beginning_of_combat(&s);
    // The only artifact creature is the target.
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(construct)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(
        (s.power(construct), s.toughness(construct)),
        (Some(4), Some(4))
    );
    assert!(s.has_keyword(construct, Keyword::Indestructible));
}

#[test]
fn aethershield_artificer_cant_target_a_creature_that_isnt_an_artifact() {
    // "Target artifact creature you control": a plain creature isn't legal.
    let s = Scenario::new()
        .battlefield(P0, &[AETHERSHIELD_ARTIFICER, EAGER_CONSTRUCT, BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = to_beginning_of_combat(&s);
    assert!(s.pending.is_some(), "the trigger asks for its target");
    let refused = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(bear)],
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err());
}

#[test]
fn ajani_goldmane_gains_two_life() {
    let s = Scenario::new().battlefield(P0, &[AJANI_GOLDMANE]).build();
    let s = resolve_top(&loyalty(&s, &AJANI_GOLDMANE, "+1:", vec![]));
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn ajani_goldmane_counters_and_vigilance_for_the_team() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_GOLDMANE, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&loyalty(&s, &AJANI_GOLDMANE, "−1:", vec![]));
    assert_eq!(plus_counters(&s, bear), 1);
    assert!(s.has_keyword(bear, Keyword::Vigilance));
    assert_eq!(plus_counters(&s, lions), 0);
    assert!(!s.has_keyword(lions, Keyword::Vigilance));
}

#[test]
fn ajani_goldmane_makes_an_avatar_as_big_as_your_life() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_GOLDMANE])
        .counters(P0, &AJANI_GOLDMANE, CounterKind::Loyalty, 2)
        .life(P0, 13)
        .build();
    let s = resolve_top(&loyalty(&s, &AJANI_GOLDMANE, "−6:", vec![]));
    let avatars = tokens_named(&s, P0, "Avatar Token");
    assert_eq!(avatars.len(), 1);
    assert_eq!(
        (s.power(avatars[0]), s.toughness(avatars[0])),
        (Some(13), Some(13))
    );
}

#[test]
fn ajanis_chosen_makes_a_cat_and_may_move_the_aura_onto_it() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANIS_CHOSEN])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[PACIFISM])
        .mana(P0, ManaType::White, 2)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PACIFISM,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    let pacifism = s.find_on_battlefield(P0, &PACIFISM).unwrap();
    assert_eq!(s.object(pacifism).unwrap().attached_to, Some(lions));
    let s = resolve_top(&s);
    // "You may attach it to the token": yes.
    let s = option(&s, P0, 1);
    let cats = tokens_named(&s, P0, "Cat Token");
    assert_eq!(cats.len(), 1);
    assert_eq!(s.object(pacifism).unwrap().attached_to, Some(cats[0]));
}

#[test]
fn ajanis_chosen_makes_a_cat_for_a_non_aura_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANIS_CHOSEN])
        .hand(P0, &[AJANIS_WELCOME])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &AJANIS_WELCOME, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    let cats = tokens_named(&s, P0, "Cat Token");
    assert_eq!(cats.len(), 1);
    assert_eq!((s.power(cats[0]), s.toughness(cats[0])), (Some(2), Some(2)));
}

#[test]
fn ajanis_influence_counters_and_a_white_card() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .library(
            P0,
            &[FOREST, SAVANNAH_LIONS, FOREST, FOREST, FOREST, ISLAND],
        )
        .hand(P0, &[AJANIS_INFLUENCE])
        .mana(P0, ManaType::White, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = find_in_library(&s, P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AJANIS_INFLUENCE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(plus_counters(&s, bear), 2);
    let s = choose(&s, P0, vec![lions]);
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
    // The four Forests went to the bottom: the Island is on top.
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.oracle_id, Some(ISLAND));
}

#[test]
fn ajanis_mantra_may_gain_life_in_your_upkeep() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[AJANIS_MANTRA])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.pending.is_some());
    assert_eq!(s.turn.step, Step::Upkeep);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn ajanis_sunstriker_has_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANIS_SUNSTRIKER])
        .build();
    let cat = s.find_on_battlefield(P0, &AJANIS_SUNSTRIKER).unwrap();
    assert!(s.has_keyword(cat, Keyword::Lifelink));
}

#[test]
fn ajanis_welcome_gains_life_when_a_creature_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANIS_WELCOME])
        .hand(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn ajani_adversary_of_tyrants_counters_on_up_to_two_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_ADVERSARY_OF_TYRANTS, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&loyalty(
        &s,
        &AJANI_ADVERSARY_OF_TYRANTS,
        "+1:",
        vec![Target::Object(bear), Target::Object(lions)],
    ));
    assert_eq!(plus_counters(&s, bear), 1);
    assert_eq!(plus_counters(&s, lions), 1);
}

#[test]
fn ajani_adversary_of_tyrants_returns_a_cheap_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_ADVERSARY_OF_TYRANTS])
        .graveyard(P0, &[LLANOWAR_ELVES, SERRA_ANGEL])
        .build();
    let elves = s.player(P0).graveyard[0];
    let angel = s.player(P0).graveyard[1];
    let ajani = s
        .find_on_battlefield(P0, &AJANI_ADVERSARY_OF_TYRANTS)
        .unwrap();
    let i = ability_index(&s, ajani, "−2:");
    // Mana value 2 or less only.
    assert!(
        activate(
            &s,
            P0,
            ajani,
            i,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            ajani,
            i,
            vec![Target::Object(elves)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());
}

#[test]
fn ajani_adversary_of_tyrants_emblem_makes_cats_each_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_ADVERSARY_OF_TYRANTS])
        .counters(P0, &AJANI_ADVERSARY_OF_TYRANTS, CounterKind::Loyalty, 3)
        .build();
    let s = resolve_top(&loyalty(&s, &AJANI_ADVERSARY_OF_TYRANTS, "−7:", vec![]));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let cats = tokens_named(&s, P0, "Cat Token");
    assert_eq!(cats.len(), 3);
    assert!(s.has_keyword(cats[0], Keyword::Lifelink));
}

#[test]
fn ajani_inspiring_leader_gains_life_and_counters_on_up_to_one() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_INSPIRING_LEADER, BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let with_target = resolve_top(&loyalty(
        &s,
        &AJANI_INSPIRING_LEADER,
        "+2:",
        vec![Target::Object(bear)],
    ));
    assert_eq!(with_target.player(P0).life, 22);
    assert_eq!(plus_counters(&with_target, bear), 2);
    let without = resolve_top(&loyalty(&s, &AJANI_INSPIRING_LEADER, "+2:", vec![]));
    assert_eq!(without.player(P0).life, 22);
    assert_eq!(plus_counters(&without, bear), 0);
}

#[test]
fn ajani_inspiring_leader_exiles_and_its_controller_gains_two() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_INSPIRING_LEADER])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&loyalty(
        &s,
        &AJANI_INSPIRING_LEADER,
        "−3:",
        vec![Target::Object(lions)],
    ));
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert_eq!(s.player(P1).life, 22);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn ajani_inspiring_leader_ultimate_grants_flying_and_double_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_INSPIRING_LEADER, BEAR_CUB])
        .counters(P0, &AJANI_INSPIRING_LEADER, CounterKind::Loyalty, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&loyalty(&s, &AJANI_INSPIRING_LEADER, "−10:", vec![]));
    assert!(s.has_keyword(bear, Keyword::Flying));
    assert!(s.has_keyword(bear, Keyword::DoubleStrike));
}

/// "+1: Until end of turn, up to one target creature gets +1/+1 and gains
/// first strike, vigilance, and lifelink."
#[test]
fn ajani_steadfast_plus_one_pumps_up_to_one_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_STEADFAST, BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let with_target = resolve_top(&loyalty(
        &s,
        &AJANI_STEADFAST,
        "+1:",
        vec![Target::Object(bear)],
    ));
    assert_eq!(
        (with_target.power(bear), with_target.toughness(bear)),
        (Some(3), Some(3))
    );
    for k in [Keyword::FirstStrike, Keyword::Vigilance, Keyword::Lifelink] {
        assert!(with_target.has_keyword(bear, k), "{k:?}");
    }
    let without = resolve_top(&loyalty(&s, &AJANI_STEADFAST, "+1:", vec![]));
    assert_eq!(without.power(bear), Some(2));
    let ajani = without.find_on_battlefield(P0, &AJANI_STEADFAST).unwrap();
    assert_eq!(
        without
            .object(ajani)
            .unwrap()
            .counter(&CounterKind::Loyalty),
        5
    );
}

/// "−2: Put a +1/+1 counter on each creature you control and a loyalty
/// counter on each other planeswalker you control."
#[test]
fn ajani_steadfast_minus_two_counters_creatures_and_other_planeswalkers() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_STEADFAST, AJANI_GOLDMANE, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let goldmane = s.find_on_battlefield(P0, &AJANI_GOLDMANE).unwrap();
    let steadfast = s.find_on_battlefield(P0, &AJANI_STEADFAST).unwrap();
    let s = resolve_top(&loyalty(&s, &AJANI_STEADFAST, "−2:", vec![]));
    assert_eq!(plus_counters(&s, bear), 1);
    assert_eq!(plus_counters(&s, lions), 0);
    let loyalty_of = |id| s.object(id).unwrap().counter(&CounterKind::Loyalty);
    assert_eq!(loyalty_of(goldmane), 5);
    assert_eq!(loyalty_of(steadfast), 2, "not on Ajani Steadfast itself");
}

/// "−7: You get an emblem with 'If a source would deal damage to you or a
/// planeswalker you control, prevent all but 1 of that damage.'"
#[test]
fn ajani_steadfast_emblem_prevents_all_but_one_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_STEADFAST, AJANI_GOLDMANE])
        .counters(P0, &AJANI_STEADFAST, CounterKind::Loyalty, 3)
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&loyalty(&s, &AJANI_STEADFAST, "−7:", vec![]));
    assert!(s.find_on_battlefield(P0, &AJANI_STEADFAST).is_none());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 19);
    let goldmane = s.find_on_battlefield(P0, &AJANI_GOLDMANE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(goldmane)],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.object(goldmane).unwrap().counter(&CounterKind::Loyalty),
        3
    );
}

#[test]
fn ajani_strength_of_the_pride_counts_creatures_and_planeswalkers() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_STRENGTH_OF_THE_PRIDE, BEAR_CUB, SAVANNAH_LIONS])
        .build();
    // Two creatures plus one planeswalker.
    let s = resolve_top(&loyalty(&s, &AJANI_STRENGTH_OF_THE_PRIDE, "+1:", vec![]));
    assert_eq!(s.player(P0).life, 23);
}

#[test]
fn ajani_strength_of_the_pride_makes_ajanis_pridemate() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_STRENGTH_OF_THE_PRIDE])
        .build();
    let s = resolve_top(&loyalty(&s, &AJANI_STRENGTH_OF_THE_PRIDE, "−2:", vec![]));
    assert_eq!(tokens_named(&s, P0, "Ajani's Pridemate").len(), 1);
}

#[test]
fn ajani_strength_of_the_pride_exiles_with_fifteen_extra_life() {
    let position = |life| {
        Scenario::new()
            .battlefield(P0, &[AJANI_STRENGTH_OF_THE_PRIDE, BEAR_CUB])
            .battlefield(P1, &[SAVANNAH_LIONS, EAGER_CONSTRUCT, FOREST])
            .life(P0, life)
            .build()
    };
    let s = resolve_top(&loyalty(
        &position(35),
        &AJANI_STRENGTH_OF_THE_PRIDE,
        "0:",
        vec![],
    ));
    assert!(
        s.find_on_battlefield(P0, &AJANI_STRENGTH_OF_THE_PRIDE)
            .is_none()
    );
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert!(s.find_on_battlefield(P1, &EAGER_CONSTRUCT).is_none());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    // 14 more than the starting life total: nothing happens.
    let s = resolve_top(&loyalty(
        &position(34),
        &AJANI_STRENGTH_OF_THE_PRIDE,
        "0:",
        vec![],
    ));
    assert!(
        s.find_on_battlefield(P0, &AJANI_STRENGTH_OF_THE_PRIDE)
            .is_some()
    );
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
}

#[test]
fn ajani_wise_counselor_gains_life_per_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_WISE_COUNSELOR, BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let s = resolve_top(&loyalty(&s, &AJANI_WISE_COUNSELOR, "+2:", vec![]));
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn ajani_wise_counselor_pumps_the_team() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_WISE_COUNSELOR, BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&loyalty(&s, &AJANI_WISE_COUNSELOR, "−3:", vec![]));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
}

#[test]
fn ajani_wise_counselor_ultimate_puts_life_total_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_WISE_COUNSELOR, BEAR_CUB])
        .counters(P0, &AJANI_WISE_COUNSELOR, CounterKind::Loyalty, 4)
        .life(P0, 17)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&loyalty(
        &s,
        &AJANI_WISE_COUNSELOR,
        "−9:",
        vec![Target::Object(bear)],
    ));
    assert_eq!(plus_counters(&s, bear), 17);
}

#[test]
fn akroan_jailer_taps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[AKROAN_JAILER])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 3)
        .build();
    let jailer = s.find_on_battlefield(P0, &AKROAN_JAILER).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let i = ability_index(&s, jailer, "Tap target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            jailer,
            i,
            vec![Target::Object(lions)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(lions).unwrap().tapped);
    assert!(s.object(jailer).unwrap().tapped);
}

#[test]
fn akron_legionnaire_stops_other_nonartifact_creatures_attacking() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                AKRON_LEGIONNAIRE,
                AKRON_LEGIONNAIRE,
                EAGER_CONSTRUCT,
                BEAR_CUB,
            ],
        )
        .build();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let construct = s.find_on_battlefield(P0, &EAGER_CONSTRUCT).unwrap();
    let legionnaires: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.oracle_id == Some(AKRON_LEGIONNAIRE))
        .map(|o| o.id)
        .collect();
    let declare = |attackers: &[ObjectId]| {
        let attackers = attackers
            .iter()
            .map(|a| AttackDeclaration {
                attacker: *a,
                target: AttackTarget::Player(P1),
            })
            .collect();
        apply(
            &s,
            GameAction::declare_attackers(P0, attackers).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(declare(&[bear]).is_err());
    assert!(declare(&[construct, legionnaires[0], legionnaires[1]]).is_ok());
}

#[test]
fn alabaster_mage_gives_your_creature_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[ALABASTER_MAGE, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 2)
        .build();
    let mage = s.find_on_battlefield(P0, &ALABASTER_MAGE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let i = ability_index(&s, mage, "gains lifelink");
    // Only a creature you control.
    assert!(
        activate(
            &s,
            P0,
            mage,
            i,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mage,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bear, Keyword::Lifelink));
}

fn cast_potion(s: &GameState, target: Target, x: u32, mode: usize) -> GameState {
    let potion = s.find_in_hand(P0, &ALABASTER_POTION).unwrap();
    act(
        s,
        GameAction::cast(P0, potion)
            .targets(vec![target])
            .x(x)
            .mode(mode)
            .payment(Payment::from_pool())
            .build(),
    )
}

#[test]
fn alabaster_potion_gains_x_life() {
    let s = Scenario::new()
        .hand(P0, &[ALABASTER_POTION])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast_potion(&s, Target::Player(P1), 3, 0));
    assert_eq!(s.player(P1).life, 23);
}

#[test]
fn alabaster_potion_prevents_the_next_x_damage() {
    let s = Scenario::new()
        .hand(P0, &[ALABASTER_POTION, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast_potion(&s, Target::Player(P0), 2, 1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    // 2 of the 3 damage prevented.
    assert_eq!(s.player(P0).life, 19);
}

#[test]
fn alpine_watchdog_has_vigilance() {
    let s = Scenario::new().battlefield(P0, &[ALPINE_WATCHDOG]).build();
    let dog = s.find_on_battlefield(P0, &ALPINE_WATCHDOG).unwrap();
    assert!(s.has_keyword(dog, Keyword::Vigilance));
}

#[test]
fn ampryn_tactician_pumps_the_team_on_entering() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[AMPRYN_TACTICIAN])
        .mana(P0, ManaType::White, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AMPRYN_TACTICIAN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let tactician = s.find_on_battlefield(P0, &AMPRYN_TACTICIAN).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert_eq!(s.power(tactician), Some(4));
    assert_eq!(s.power(lions), Some(2));
}

/// A position where P1 is active with Lightning Bolt and the mana for it.
fn p1_can_bolt(sc: Scenario) -> GameState {
    sc.active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build()
}

/// P1 casts Lightning Bolt at `target` and passes; P0 has priority.
fn p1_bolts(s: &GameState, target: Target) -> (GameState, ObjectId) {
    let s = cast(s, P1, &LIGHTNING_BOLT, vec![target], Payment::from_pool());
    let bolt = s.stack.last().unwrap().source_object();
    (act(&s, GameAction::pass(P1)), bolt)
}

/// Passes until the stack is empty.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// P0 activates `card`'s ability whose text contains `text`, and it resolves.
fn use_ability(
    s: &GameState,
    card: &OracleId,
    text: &str,
    targets: Vec<Target>,
    payment: Payment,
) -> GameState {
    let id = s.find_on_battlefield(P0, card).unwrap();
    let index = ability_index(s, id, text);
    resolve_top(&activate(s, P0, id, index, targets, payment).unwrap())
}

/// P1 attacks P0 with `attacker` from the declare attackers step; P0 has
/// priority after P1 passes.
fn p1_attacks(s: &GameState, attacker: ObjectId) -> GameState {
    let s = attack(s, P1, &[attacker], P0);
    act(&s, GameAction::pass(P1))
}

/// Hail of Arrows: X = 3 divided among two attackers as 2 + 1 (601.2d);
/// a division that doesn't add up to X is refused.
#[test]
fn hail_of_arrows_divides_x_among_attackers() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[HAIL_OF_ARROWS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = attack(&s, P1, &[bear, lions], P0);
    let s = act(&s, GameAction::pass(P1));
    let s = Scenario::new().mana(P0, ManaType::White, 4).add_to(&s);
    let hail = s.find_in_hand(P0, &HAIL_OF_ARROWS).unwrap();
    let cast_with = |targets: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::cast(P0, hail)
                .targets(targets.into_iter().map(Target::Object).collect())
                .x(3)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast_with(vec![bear, lions]).is_err(), "2 of 3");
    let s = resolve_top(&cast_with(vec![bear, bear, lions]).unwrap());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
}

#[test]
fn harms_way_redirects_two_damage_to_any_target() {
    let s = p1_can_bolt(
        Scenario::new()
            .hand(P0, &[HARMS_WAY])
            .mana(P0, ManaType::White, 1),
    );
    let (s, bolt) = p1_bolts(&s, Target::Player(P0));
    let s = resolve_top(&cast(
        &s,
        P0,
        &HARMS_WAY,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![bolt]);
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.player(P1).life, 18);
}

/// Harm's Way's ruling: against a source dealing damage to several of
/// your permanents at once (Pyroclasm), it redirects just 2 of it, and you
/// choose which: all of one creature's, or 1 of each of two.
#[test]
fn harms_way_redirects_the_two_damage_its_controller_chooses() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[PYROCLASM])
        .mana(P1, ManaType::Red, 2)
        .hand(P0, &[HARMS_WAY])
        .mana(P0, ManaType::White, 1)
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[GOBLIN_PIKER])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let piker = s.find_on_battlefield(P1, &GOBLIN_PIKER).unwrap();
    let s = cast(&s, P1, &PYROCLASM, vec![], Payment::from_pool());
    let pyroclasm = s.stack.last().unwrap().source_object();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &HARMS_WAY,
        vec![Target::Object(piker)],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![pyroclasm]);
    let s = resolve_top(&s);
    let Some(Decision::ShieldRecipientChoice {
        player,
        recipients,
        amount,
        ..
    }) = s.pending.clone()
    else {
        panic!("P0 chooses which 2 damage is redirected: {:?}", s.pending);
    };
    assert_eq!((player, amount), (P0, 2));
    assert_eq!(recipients.len(), 2);
    let choose_recipients = |targets: Vec<ObjectId>| {
        act(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: targets.into_iter().map(Target::Object).collect(),
            },
        )
    };
    let cub_saved = choose_recipients(vec![cub, cub]);
    assert!(cub_saved.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(cub_saved.find_on_battlefield(P0, &SAVANNAH_LIONS).is_none());
    assert!(cub_saved.find_on_battlefield(P1, &GOBLIN_PIKER).is_none());
    let split = choose_recipients(vec![cub, lions]);
    assert_eq!(split.object(cub).map(|o| o.damage), Some(1));
    assert!(
        split.find_on_battlefield(P0, &SAVANNAH_LIONS).is_none(),
        "1/1"
    );
}

#[test]
fn kjeldoran_royal_guard_takes_unblocked_combat_damage() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KJELDORAN_ROYAL_GUARD])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = p1_attacks(&s, bear);
    let s = use_ability(
        &s,
        &KJELDORAN_ROYAL_GUARD,
        "unblocked",
        vec![],
        Payment::default(),
    );
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    let guard = s.find_on_battlefield(P0, &KJELDORAN_ROYAL_GUARD).unwrap();
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.object(guard).unwrap().damage, 2);
}

#[test]
fn oracles_attendants_takes_the_chosen_sources_damage() {
    let s = p1_can_bolt(Scenario::new().battlefield(P0, &[ORACLES_ATTENDANTS, BEAR_CUB]));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let (s, bolt) = p1_bolts(&s, Target::Object(bear));
    let id = s.find_on_battlefield(P0, &ORACLES_ATTENDANTS).unwrap();
    let index = ability_index(&s, id, "source of your choice");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            id,
            index,
            vec![Target::Object(bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = choose(&s, P0, vec![bolt]);
    let s = settle(&s);
    assert_eq!(s.object(bear).unwrap().damage, 0);
    assert_eq!(s.object(id).unwrap().damage, 3);
}

#[test]
fn zealous_inquisitor_redirects_one_damage() {
    let s = p1_can_bolt(
        Scenario::new()
            .battlefield(P0, &[ZEALOUS_INQUISITOR])
            .battlefield(P1, &[BEAR_CUB])
            .mana(P0, ManaType::White, 2),
    );
    let me = s.find_on_battlefield(P0, &ZEALOUS_INQUISITOR).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let (s, _) = p1_bolts(&s, Target::Object(me));
    let s = use_ability(
        &s,
        &ZEALOUS_INQUISITOR,
        "next 1 damage",
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(
        s.find_in_graveyard(P0, &ZEALOUS_INQUISITOR).is_some(),
        "2 damage kills it"
    );
    assert_eq!(s.object(bear).unwrap().damage, 1);
}

#[test]
fn veteran_bodyguard_takes_unblocked_damage_while_untapped() {
    for (tapped, life) in [(false, 20), (true, 18)] {
        let sc = Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P1, &[BEAR_CUB]);
        let s = if tapped {
            sc.battlefield_tapped(P0, &[VETERAN_BODYGUARD])
        } else {
            sc.battlefield(P0, &[VETERAN_BODYGUARD])
        }
        .build();
        let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        let s = attack(&s, P1, &[bear], P0);
        let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
        assert_eq!(s.player(P0).life, life);
    }
}

/// Sacred Boon: two Shocks, 2 then 1 of their damage prevented; at the
/// next end step one trigger puts three +0/+1 counters on the creature.
#[test]
fn sacred_boon_counts_all_the_damage_it_prevented_at_the_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[SACRED_BOON, SHOCK, SHOCK])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 2)
        .unknown_library(P0, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let target = || vec![Target::Object(bear)];
    let s = resolve_top(&cast(&s, P0, &SACRED_BOON, target(), Payment::from_pool()));
    let s = resolve_top(&cast(&s, P0, &SHOCK, target(), Payment::from_pool()));
    assert_eq!(s.object(bear).unwrap().damage, 0);
    let s = resolve_top(&cast(&s, P0, &SHOCK, target(), Payment::from_pool()));
    assert_eq!(s.object(bear).unwrap().damage, 1);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    assert_eq!(s.stack.len(), 1, "one delayed trigger");
    let s = resolve_top(&s);
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::power_toughness(0, 1)),
        3
    );
    assert_eq!(s.toughness(bear), Some(5));
}

#[test]
fn sanctum_guardian_prevents_the_next_damage_to_any_target() {
    let s = p1_can_bolt(Scenario::new().battlefield(P0, &[SANCTUM_GUARDIAN, BEAR_CUB]));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let (s, _) = p1_bolts(&s, Target::Object(bear));
    // Sacrificing the Guardian leaves the Bolt the only source to choose.
    let s = use_ability(
        &s,
        &SANCTUM_GUARDIAN,
        "Sacrifice",
        vec![Target::Object(bear)],
        Payment::default(),
    );
    let s = settle(&s);
    assert_eq!(s.object(bear).unwrap().damage, 0);
}

#[test]
fn avacyn_prevents_damage_from_the_chosen_color() {
    let red = Color::ALL.iter().position(|c| *c == Color::Red).unwrap();
    let s = p1_can_bolt(
        Scenario::new()
            .battlefield(P0, &[AVACYN_GUARDIAN_ANGEL, BEAR_CUB])
            .mana(P0, ManaType::White, 2),
    );
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let (s, _) = p1_bolts(&s, Target::Object(bear));
    let s = use_ability(
        &s,
        &AVACYN_GUARDIAN_ANGEL,
        "another target creature",
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = option(&s, P0, red);
    let s = settle(&s);
    assert_eq!(s.object(bear).unwrap().damage, 0);
}

#[test]
fn avacyn_protects_a_player_from_the_chosen_color() {
    let blue = Color::ALL.iter().position(|c| *c == Color::Blue).unwrap();
    let s = p1_can_bolt(
        Scenario::new()
            .battlefield(P0, &[AVACYN_GUARDIAN_ANGEL])
            .mana(P0, ManaType::White, 7),
    );
    let (s, _) = p1_bolts(&s, Target::Player(P0));
    let s = use_ability(
        &s,
        &AVACYN_GUARDIAN_ANGEL,
        "target player or planeswalker",
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = option(&s, P0, blue);
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 17, "the Bolt isn't blue");
}

#[test]
fn eye_for_an_eye_reflects_the_damage() {
    let s = p1_can_bolt(
        Scenario::new()
            .hand(P0, &[EYE_FOR_AN_EYE])
            .mana(P0, ManaType::White, 2),
    );
    let (s, bolt) = p1_bolts(&s, Target::Player(P0));
    let s = resolve_top(&cast(&s, P0, &EYE_FOR_AN_EYE, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![bolt]);
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 17);
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn story_circle_prevents_damage_from_a_source_of_the_chosen_color() {
    let red = Color::ALL.iter().position(|c| *c == Color::Red).unwrap();
    // The color is chosen as it enters: cast it, then Bolt yourself.
    let s = Scenario::new()
        .hand(P0, &[STORY_CIRCLE, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STORY_CIRCLE,
        vec![],
        Payment::from_pool().with_pool(vec![0, 1, 2]),
    ));
    let s = option(&s, P0, red);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool().with_pool(vec![1]),
    );
    let circle = s.find_on_battlefield(P0, &STORY_CIRCLE).unwrap();
    let index = ability_index(&s, circle, "chosen color");
    let s = resolve_top(&activate(&s, P0, circle, index, vec![], Payment::from_pool()).unwrap());
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn vengeful_archon_prevents_and_strikes_back() {
    let s = p1_can_bolt(Scenario::new().battlefield(P0, &[VENGEFUL_ARCHON]).mana(
        P0,
        ManaType::Colorless,
        3,
    ));
    let (s, _) = p1_bolts(&s, Target::Player(P0));
    let archon = s.find_on_battlefield(P0, &VENGEFUL_ARCHON).unwrap();
    let index = ability_index(&s, archon, "Prevent the next X");
    let s = resolve_top(
        &activate_x(
            &s,
            P0,
            archon,
            index,
            vec![Target::Player(P1)],
            Payment::from_pool(),
            3,
        )
        .unwrap(),
    );
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn remedy_divides_its_prevention() {
    let s = p1_can_bolt(
        Scenario::new()
            .hand(P0, &[REMEDY])
            .battlefield(P0, &[BEAR_CUB])
            .mana(P0, ManaType::White, 2),
    );
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let (s, _) = p1_bolts(&s, Target::Object(bear));
    let s = resolve_top(&cast(
        &s,
        P0,
        &REMEDY,
        vec![
            Target::Object(bear),
            Target::Object(bear),
            Target::Player(P0),
            Target::Player(P0),
            Target::Player(P0),
        ],
        Payment::from_pool(),
    ));
    let s = settle(&s);
    assert_eq!(s.object(bear).unwrap().damage, 1, "2 of 3 prevented");
}

#[test]
fn guardian_seraph_prevents_one_from_opponents_sources() {
    let s = p1_can_bolt(Scenario::new().battlefield(P0, &[GUARDIAN_SERAPH]));
    let (s, _) = p1_bolts(&s, Target::Player(P0));
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 18);
}

#[test]
fn resistance_fighter_prevents_a_creatures_combat_damage() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RESISTANCE_FIGHTER])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = p1_attacks(&s, bear);
    let s = use_ability(
        &s,
        &RESISTANCE_FIGHTER,
        "Sacrifice",
        vec![Target::Object(bear)],
        Payment::default(),
    );
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn worship_keeps_you_at_one_life_while_you_control_a_creature() {
    for (creature, start, life) in [(true, 2, 1), (false, 5, 2)] {
        let sc = Scenario::new().life(P0, start).battlefield(P0, &[WORSHIP]);
        let sc = if creature {
            sc.battlefield(P0, &[BEAR_CUB])
        } else {
            sc
        };
        let (s, _) = p1_bolts(&p1_can_bolt(sc), Target::Player(P0));
        let s = settle(&s);
        assert_eq!(s.player(P0).life, life);
    }
}

/// Nomad Mythmaker: an opponent's "enchant creature you control" Aura card
/// enters under its activator's control attached to their creature (what
/// it can enchant is judged for its new controller, 303.4).
#[test]
fn nomad_mythmaker_puts_an_aura_from_a_graveyard_on_your_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[NOMAD_MYTHMAKER, BEAR_CUB])
        .graveyard(P1, &[CLOAK_OF_CONFUSION])
        .mana(P0, ManaType::White, 1)
        .build();
    let mythmaker = s.find_on_battlefield(P0, &NOMAD_MYTHMAKER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let cloak = s.find_in_graveyard(P1, &CLOAK_OF_CONFUSION).unwrap();
    let index = ability_index(&s, mythmaker, "Put target Aura card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mythmaker,
            index,
            vec![Target::Object(cloak)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = choose(&s, P0, vec![bear]);
    let aura = s.find_on_battlefield(P0, &CLOAK_OF_CONFUSION).unwrap();
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert_eq!(s.object(aura).unwrap().owner, P1);
}

#[test]
fn nine_lives_prevents_damage_and_counts_it() {
    let s = p1_can_bolt(Scenario::new().battlefield(P0, &[NINE_LIVES]));
    let (s, _) = p1_bolts(&s, Target::Player(P0));
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 20);
    let lives = s.find_on_battlefield(P0, &NINE_LIVES).unwrap();
    assert_eq!(
        s.object(lives)
            .unwrap()
            .counter(&CounterKind::Named("incarnation".into())),
        1
    );
}

#[test]
fn nine_lives_exiles_itself_at_nine_counters_and_you_lose() {
    let s = p1_can_bolt(Scenario::new().battlefield(P0, &[NINE_LIVES]).counters(
        P0,
        &NINE_LIVES,
        CounterKind::Named("incarnation".into()),
        8,
    ));
    let (s, _) = p1_bolts(&s, Target::Player(P0));
    let mut s = s;
    for _ in 0..10 {
        let Some(p) = s.priority.filter(|_| !s.is_finished()) else {
            break;
        };
        s = act(&s, GameAction::pass(p));
    }
    assert!(s.find_on_battlefield(P0, &NINE_LIVES).is_none());
    assert!(s.is_finished(), "P0 lost the game");
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn suncleanser_strips_a_creatures_counters_and_keeps_them_off() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .counters(P1, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .mana(P0, ManaType::White, 2)
        .hand(P0, &[SUNCLEANSER])
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &SUNCLEANSER, vec![], Payment::from_pool()));
    let s = option(&s, P0, 0);
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    let s = resolve_top(&s);
    assert!(s.object(cub).unwrap().counters.is_empty());
    assert_eq!(s.power(cub), Some(2));
}

/// Suncleanser's second mode: the opponent can't get counters for as long
/// as it remains on the battlefield, past the end of this turn (611.2b).
#[test]
fn suncleanser_keeps_counters_off_the_opponent_while_it_remains() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .hand(P0, &[SUNCLEANSER])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &SUNCLEANSER, vec![], Payment::from_pool()));
    let s = option(&s, P0, 1);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let has_it = |s: &GameState| {
        s.continuous_effects
            .iter()
            .any(|e| matches!(e.kind, ContinuousEffectKind::PlayerAbilities { .. }))
    };
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(has_it(&s), "still in effect on the next turn");
}

/// Tariff: each player's creature with the greatest mana value is
/// sacrificed unless they pay its mana cost; P0 pays for their Bear Cub,
/// P1 breaks a tie between two Savannah Lions and declines.
#[test]
fn tariff_taxes_each_players_biggest_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[SAVANNAH_LIONS, SAVANNAH_LIONS])
        .hand(P0, &[TARIFF])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let lions = s.find_all_on_battlefield(P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &TARIFF,
        vec![],
        Payment::from_pool().with_pool(vec![0, 1]),
    ));
    // P0's only greatest is the Bear Cub: no choice, then the cost.
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    let s = choose(&s, P1, vec![lions[1]]);
    let s = pay(&s, P1, None);
    assert!(s.object(lions[0]).is_some());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.find_all_on_battlefield(P0, &SAVANNAH_LIONS).len(), 1);
}

/// Declares `attackers` for `player` against `defender`, returning the result.
fn try_attack(
    s: &GameState,
    player: PlayerId,
    attackers: &[ObjectId],
    defender: PlayerId,
) -> Result<GameState, InvalidAction> {
    let attackers = attackers
        .iter()
        .map(|a| AttackDeclaration {
            attacker: *a,
            target: AttackTarget::Player(defender),
        })
        .collect();
    apply(
        s,
        GameAction::declare_attackers(player, attackers).build(),
        &ApplyFlags::NONE,
    )
}

/// Passes to the active player's declaration of attackers.
fn to_declare_attackers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

/// Passes to the defending player's declaration of blockers.
fn to_declare_blockers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

#[test]
fn amrou_kithkin_cant_be_blocked_by_power_three_or_greater() {
    let s = Scenario::new()
        .battlefield(P0, &[AMROU_KITHKIN])
        .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .build();
    let kithkin = s.find_on_battlefield(P0, &AMROU_KITHKIN).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[kithkin], P1));
    let declare = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: kithkin,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(declare(angel).is_err());
    assert!(declare(lions).is_ok());
}

#[test]
fn ancestors_chosen_gains_a_life_per_card_in_your_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[BEAR_CUB, SAVANNAH_LIONS, PLAINS])
        .graveyard(P1, &[BEAR_CUB])
        .hand(P0, &[ANCESTORS_CHOSEN])
        .mana(P0, ManaType::White, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANCESTORS_CHOSEN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // Three cards in its controller's graveyard; the opponent's don't count.
    assert_eq!(s.player(P0).life, 23);
    let chosen = s.find_on_battlefield(P0, &ANCESTORS_CHOSEN).unwrap();
    assert!(s.has_keyword(chosen, Keyword::FirstStrike));
}

#[test]
fn ancestral_blade_makes_a_soldier_and_equips_it() {
    let s = Scenario::new()
        .hand(P0, &[ANCESTRAL_BLADE])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANCESTRAL_BLADE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let soldiers = tokens_named(&s, P0, "Soldier Token");
    assert_eq!(soldiers.len(), 1);
    let blade = s.find_on_battlefield(P0, &ANCESTRAL_BLADE).unwrap();
    assert_eq!(s.object(blade).unwrap().attached_to, Some(soldiers[0]));
    assert_eq!(
        (s.power(soldiers[0]), s.toughness(soldiers[0])),
        (Some(2), Some(2))
    );
}

#[test]
fn angel_of_mercy_gains_three_life() {
    let s = Scenario::new()
        .hand(P0, &[ANGEL_OF_MERCY])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &ANGEL_OF_MERCY, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
    let angel = s.find_on_battlefield(P0, &ANGEL_OF_MERCY).unwrap();
    assert!(s.has_keyword(angel, Keyword::Flying));
}

#[test]
fn angel_of_the_dawn_pumps_the_team_and_grants_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[ANGEL_OF_THE_DAWN])
        .mana(P0, ManaType::White, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANGEL_OF_THE_DAWN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let angel = s.find_on_battlefield(P0, &ANGEL_OF_THE_DAWN).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert!(s.has_keyword(bear, Keyword::Vigilance));
    assert_eq!(s.power(angel), Some(4));
    assert!(s.has_keyword(angel, Keyword::Vigilance));
    assert_eq!(s.power(lions), Some(2));
    assert!(!s.has_keyword(lions, Keyword::Vigilance));
}

#[test]
fn angels_mercy_gains_seven_life() {
    let s = Scenario::new()
        .hand(P0, &[ANGELS_MERCY])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &ANGELS_MERCY, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 27);
}

#[test]
fn angelic_accord_makes_an_angel_after_four_life() {
    let s = Scenario::new()
        .battlefield(P0, &[ANGELIC_ACCORD])
        .hand(P0, &[ANGELS_MERCY])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &ANGELS_MERCY, vec![], Payment::from_pool()));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let angels = tokens_named(&s, P0, "Angel Token");
    assert_eq!(angels.len(), 1);
    assert_eq!(
        (s.power(angels[0]), s.toughness(angels[0])),
        (Some(4), Some(4))
    );
    assert!(s.has_keyword(angels[0], Keyword::Flying));
}

#[test]
fn angelic_accord_does_nothing_without_four_life_gained() {
    let s = Scenario::new()
        .battlefield(P0, &[ANGELIC_ACCORD])
        .hand(P0, &[ANGEL_OF_MERCY])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &ANGEL_OF_MERCY, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty());
    assert!(tokens_named(&s, P0, "Angel Token").is_empty());
}

#[test]
fn angelic_arbiter_stops_an_opponent_who_cast_a_spell_from_attacking() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ANGELIC_ARBITER])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    // Without a spell cast, the Lions could attack.
    let before = to_declare_attackers(&s);
    assert!(try_attack(&before, P1, &[lions], P0).is_ok());
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    let s = to_declare_attackers(&s);
    assert!(try_attack(&s, P1, &[lions], P0).is_err());
}

#[test]
fn angelic_arbiter_stops_an_opponent_who_attacked_from_casting() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ANGELIC_ARBITER])
        .battlefield(P1, &[SAVANNAH_LIONS, MOUNTAIN])
        .hand(P1, &[LIGHTNING_BOLT])
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let bolt = |s: &GameState| {
        try_cast(
            s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::tap(&[mountain]),
        )
    };
    assert!(bolt(&s).is_ok());
    let s = attack(&to_declare_attackers(&s), P1, &[lions], P0);
    assert_eq!(s.priority, Some(P1));
    assert!(bolt(&s).is_err());
}

#[test]
fn angelic_ascension_exiles_and_gives_its_controller_an_angel() {
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[ANGELIC_ASCENSION])
        .mana(P0, ManaType::White, 2)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANGELIC_ASCENSION,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert_eq!(s.exile.len(), 1);
    assert_eq!(tokens_named(&s, P1, "Angel Token").len(), 1);
    assert!(tokens_named(&s, P0, "Angel Token").is_empty());
}

#[test]
fn angelic_blessing_gives_plus_three_and_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[ANGELIC_BLESSING])
        .mana(P0, ManaType::White, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANGELIC_BLESSING,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(5), Some(5)));
    assert!(s.has_keyword(bear, Keyword::Flying));
}

#[test]
fn angelic_chorus_gains_life_equal_to_an_entering_creatures_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[ANGELIC_CHORUS])
        .hand(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 24);
}

#[test]
fn angelic_chorus_ignores_opponents_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ANGELIC_CHORUS])
        .hand(P1, &[SERRA_ANGEL])
        .mana(P1, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(&s, P1, &SERRA_ANGEL, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn angelic_gift_draws_and_grants_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[ANGELIC_GIFT])
        .library(P0, &[PLAINS])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANGELIC_GIFT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.has_keyword(bear, Keyword::Flying));
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
}

#[test]
fn angelic_page_pumps_an_attacking_or_blocking_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[ANGELIC_PAGE, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let page = s.find_on_battlefield(P0, &ANGELIC_PAGE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = attack(&to_declare_attackers(&s), P0, &[bear], P1);
    let i = ability_index(&s, page, "attacking or blocking");
    // The Lions aren't in combat.
    assert!(
        activate(
            &s,
            P0,
            page,
            i,
            vec![Target::Object(lions)],
            Payment::default()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            page,
            i,
            vec![Target::Object(bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert!(s.object(page).unwrap().tapped);
}

#[test]
fn angelic_wall_has_defender_and_flying() {
    let s = Scenario::new().battlefield(P0, &[ANGELIC_WALL]).build();
    let wall = s.find_on_battlefield(P0, &ANGELIC_WALL).unwrap();
    assert!(s.has_keyword(wall, Keyword::Defender));
    assert!(s.has_keyword(wall, Keyword::Flying));
}

#[test]
fn angry_mob_counts_opponents_swamps_during_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[ANGRY_MOB, SWAMP])
        .battlefield(P1, &[SWAMP, SWAMP])
        .build();
    let mob = s.find_on_battlefield(P0, &ANGRY_MOB).unwrap();
    assert_eq!((s.power(mob), s.toughness(mob)), (Some(4), Some(4)));
    assert!(s.has_keyword(mob, Keyword::Trample));
}

#[test]
fn angry_mob_is_two_two_on_other_turns() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ANGRY_MOB])
        .battlefield(P1, &[SWAMP, SWAMP])
        .build();
    let mob = s.find_on_battlefield(P0, &ANGRY_MOB).unwrap();
    assert_eq!((s.power(mob), s.toughness(mob)), (Some(2), Some(2)));
}

#[test]
fn animate_wall_lets_a_wall_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[ANGELIC_WALL, BEAR_CUB])
        .hand(P0, &[ANIMATE_WALL])
        .mana(P0, ManaType::White, 1)
        .build();
    let wall = s.find_on_battlefield(P0, &ANGELIC_WALL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // Enchant Wall: not a Bear.
    assert!(
        try_cast(
            &s,
            P0,
            &ANIMATE_WALL,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(try_attack(&to_declare_attackers(&s), P0, &[wall], P1).is_err());
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANIMATE_WALL,
        vec![Target::Object(wall)],
        Payment::from_pool(),
    ));
    assert!(try_attack(&to_declare_attackers(&s), P0, &[wall], P1).is_ok());
}

#[test]
fn anointed_chorister_pumps_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[ANOINTED_CHORISTER])
        .mana(P0, ManaType::White, 5)
        .build();
    let chorister = s.find_on_battlefield(P0, &ANOINTED_CHORISTER).unwrap();
    assert!(s.has_keyword(chorister, Keyword::Lifelink));
    let i = ability_index(&s, chorister, "+3/+3");
    let s = resolve_top(&activate(&s, P0, chorister, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        (s.power(chorister), s.toughness(chorister)),
        (Some(4), Some(4))
    );
}

#[test]
fn anointer_of_champions_pumps_an_attacking_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[ANOINTER_OF_CHAMPIONS, BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let anointer = s.find_on_battlefield(P0, &ANOINTER_OF_CHAMPIONS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = attack(&to_declare_attackers(&s), P0, &[bear], P1);
    let i = ability_index(&s, anointer, "attacking creature");
    assert!(
        activate(
            &s,
            P0,
            anointer,
            i,
            vec![Target::Object(lions)],
            Payment::default()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            anointer,
            i,
            vec![Target::Object(bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
}

#[test]
fn apostle_of_purifying_light_exiles_a_graveyard_card() {
    let s = Scenario::new()
        .battlefield(P0, &[APOSTLE_OF_PURIFYING_LIGHT])
        .graveyard(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .build();
    let apostle = s
        .find_on_battlefield(P0, &APOSTLE_OF_PURIFYING_LIGHT)
        .unwrap();
    let card = s.player(P1).graveyard[0];
    let i = ability_index(&s, apostle, "Exile target card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            apostle,
            i,
            vec![Target::Object(card)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(s.exile.len(), 1);
}

#[test]
fn apostle_of_purifying_light_has_protection_from_black() {
    let s = Scenario::new()
        .battlefield(P1, &[APOSTLE_OF_PURIFYING_LIGHT])
        .hand(P0, &[HEROS_DOWNFALL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let apostle = s
        .find_on_battlefield(P1, &APOSTLE_OF_PURIFYING_LIGHT)
        .unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &HEROS_DOWNFALL,
            vec![Target::Object(apostle)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn archangel_has_flying_and_vigilance() {
    let s = Scenario::new().battlefield(P0, &[ARCHANGEL]).build();
    let angel = s.find_on_battlefield(P0, &ARCHANGEL).unwrap();
    assert!(s.has_keyword(angel, Keyword::Flying));
    assert!(s.has_keyword(angel, Keyword::Vigilance));
}

#[test]
fn archangel_of_thune_grows_the_team_when_you_gain_life() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCHANGEL_OF_THUNE, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[ANGELS_MERCY])
        .mana(P0, ManaType::White, 4)
        .build();
    let thune = s.find_on_battlefield(P0, &ARCHANGEL_OF_THUNE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(s.has_keyword(thune, Keyword::Lifelink));
    let s = resolve_top(&cast(&s, P0, &ANGELS_MERCY, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, bear), 1);
    assert_eq!(plus_counters(&s, thune), 1);
    assert_eq!(plus_counters(&s, lions), 0);
}

#[test]
fn fiendslayer_paladin_resists_only_opponents_black_or_red_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[FIENDSLAYER_PALADIN])
        .hand(P0, &[SHOCK])
        .hand(P1, &[SHOCK, HEARTLESS_ACT, UNSUMMON])
        .build();
    let paladin = Target::Object(s.find_on_battlefield(P0, &FIENDSLAYER_PALADIN).unwrap());
    let spec = TargetSpec::creature();
    let legal = |p: PlayerId, card: &OracleId| {
        let spell = s.find_in_hand(p, card).unwrap();
        s.legal_targets(&spec, p, Some(spell)).contains(&paladin)
    };
    assert!(!legal(P1, &SHOCK));
    assert!(!legal(P1, &HEARTLESS_ACT));
    assert!(legal(P1, &UNSUMMON));
    assert!(legal(P0, &SHOCK), "its controller's red spell");
}

#[test]
fn ajanis_last_stand_discarded_by_an_opponent_makes_an_avatar() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 3)
        .battlefield(P1, &[PLAINS])
        .hand(P0, &[SEEKERS_FOLLY])
        .hand(P1, &[AJANIS_LAST_STAND, FOREST])
        .build();
    let s = cast_mode(
        &s,
        P0,
        &SEEKERS_FOLLY,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(0),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(tokens_named(&s, P1, "Avatar Token").len(), 1);
}

#[test]
fn ajanis_last_stand_sacrificed_as_a_creature_dies() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P1, &[AJANIS_LAST_STAND, BEAR_CUB])
        .hand(P0, &[SHOCK])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let stand = s.find_on_battlefield(P1, &AJANIS_LAST_STAND).unwrap();
    let s = choose(&s, P1, vec![stand]);
    assert_eq!(tokens_named(&s, P1, "Avatar Token").len(), 1);
    assert!(s.find_on_battlefield(P1, &AJANIS_LAST_STAND).is_none());
}

/// Arbalest Elite: 3 damage to an attacking creature, and the Elite stays
/// tapped through its controller's next untap step.
#[test]
fn arbalest_elite_shoots_and_skips_its_next_untap() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .mana(P0, ManaType::White, 3)
        .battlefield(P0, &[ARBALEST_ELITE])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let elite = s.find_on_battlefield(P0, &ARBALEST_ELITE).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P1, &[bear], P0);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(
        &activate(
            &s,
            P0,
            elite,
            0,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(s.object(elite).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.number == 4 && s.turn.step == Step::Upkeep);
    assert!(!s.object(elite).unwrap().tapped);
}

// ----- Combat -----

#[test]
fn stonehorn_dignitary_makes_the_opponent_skip_their_next_combat_phase() {
    let s = Scenario::new()
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .hand(P0, &[STONEHORN_DIGNITARY])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &STONEHORN_DIGNITARY,
        vec![],
        Payment::tap(&plains),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).combat_phases_to_skip, 1);
    // P1's turn: straight from the precombat main phase to the postcombat one.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1
            && (matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
                || s.turn.step == Step::PostcombatMain)
    });
    assert_eq!(s.turn.step, Step::PostcombatMain);
}

#[test]
fn loyal_pegasus_cant_attack_alone() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LOYAL_PEGASUS, BEAR_CUB])
        .build();
    let pegasus = s.find_on_battlefield(P0, &LOYAL_PEGASUS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let alone = apply(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: pegasus,
                target: AttackTarget::Player(P1),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(alone.is_err());
    let s = attack(&s, P0, &[pegasus, bear], P1);
    assert!(s.object(pegasus).unwrap().is_attacking());
}

#[test]
fn hipparion_pays_to_block_a_creature_with_power_3_or_more() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MOGG_FLUNKIES, BEAR_CUB])
        .battlefield(P1, &[HIPPARION, PLAINS])
        .build();
    let flunkies = s.find_on_battlefield(P0, &MOGG_FLUNKIES).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let hipparion = s.find_on_battlefield(P1, &HIPPARION).unwrap();
    let plains = s.find_on_battlefield(P1, &PLAINS).unwrap();
    let s = attack(&s, P0, &[flunkies, bear], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = |attacker, payment: Payment| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: hipparion,
                    attacker,
                }],
            )
            .payment(payment)
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blocks(bear, Payment::default()).is_ok());
    assert!(blocks(flunkies, Payment::default()).is_err());
    assert!(blocks(flunkies, Payment::tap(&[plains])).is_ok());
}

fn attack_with(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    attack(&s, P0, attackers, P1)
}

// ----- Aven Squire ------------------------------------------------------------

/// "Flying. Exalted."
#[test]
fn aven_squire_exalts_a_lone_attacker() {
    let s = Scenario::new().battlefield(P0, &[AVEN_SQUIRE]).build();
    let squire = s.find_on_battlefield(P0, &AVEN_SQUIRE).unwrap();
    assert!(s.has_keyword(squire, Keyword::Flying));
    let s = resolve_top(&attack_with(&s, &[squire]));
    assert_eq!(s.power(squire), Some(2));
    assert_eq!(s.toughness(squire), Some(2));
}

// ----- Sublime Archangel --------------------------------------------------------

/// "Other creatures you control have exalted": the opponent's creatures
/// don't.
#[test]
fn sublime_archangel_gives_exalted_to_your_other_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SUBLIME_ARCHANGEL, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let angel = s.find_on_battlefield(P0, &SUBLIME_ARCHANGEL).unwrap();
    let s = attack_with(&s, &[angel]);
    // The Archangel's exalted and the Bear Cub's; not the Lions'.
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.power(angel), Some(6));
}

// ----- Guardians of Akrasa, Knight of Glory ----------------------------------------

/// "Defender. Exalted." / "Protection from black. Exalted."
#[test]
fn white_exalted_creatures_exalt_a_lone_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[GUARDIANS_OF_AKRASA, KNIGHT_OF_GLORY])
        .build();
    let guardians = s.find_on_battlefield(P0, &GUARDIANS_OF_AKRASA).unwrap();
    let knight = s.find_on_battlefield(P0, &KNIGHT_OF_GLORY).unwrap();
    assert!(s.has_keyword(guardians, Keyword::Defender));
    let s = attack_with(&s, &[knight]);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.power(knight), Some(4));
}

// ----- Angelic Benediction -----------------------------------------------------------

/// "Exalted. Whenever a creature you control attacks alone, you may tap
/// target creature."
#[test]
fn angelic_benediction_exalts_and_may_tap_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[ANGELIC_BENEDICTION, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = attack_with(&s, &[bear]);
    let s = choose_targets(&s, P0, vec![Target::Object(lions)]);
    assert_eq!(s.stack.len(), 2, "exalted and the tap trigger");
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Optional { .. },
            ..
        })
    ));
    // "You may": answered one way or the other; then exalted resolves.
    let tapped = resolve_top(&option(&s, P0, 1));
    assert!(tapped.object(lions).unwrap().tapped);
    assert_eq!(tapped.power(bear), Some(3));
    let declined = resolve_top(&option(&s, P0, 0));
    assert!(!declined.object(lions).unwrap().tapped);
    assert_eq!(declined.power(bear), Some(3));
}

// ----- Renown 1 creatures ------------------------------------------------------------

/// "Renown 1": after combat damage to a player, a +1/+1 counter and
/// renowned; each keeps its other keyword.
#[test]
fn white_renown_creatures() {
    for (card, keyword) in [
        (KNIGHT_OF_THE_PILGRIMS_ROAD, None),
        (STALWART_AVEN, Some(Keyword::Flying)),
        (TOPAN_FREEBLADE, Some(Keyword::Vigilance)),
        (WAR_ORACLE, Some(Keyword::Lifelink)),
        (KYTHEONS_IRREGULARS, None),
        (RELIC_SEEKER, None),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .build();
        let id = s.find_on_battlefield(P0, &card).unwrap();
        if let Some(k) = keyword {
            assert!(s.has_keyword(id, k), "{card}");
        }
        let s = resolve_top(&hit_unblocked(&s, id));
        assert!(is_renowned(&s, id), "{card}");
        let counters = s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne);
        assert_eq!(counters, 1, "{card}");
    }
}

// ----- Kytheon's Irregulars ----------------------------------------------------------

/// "{W}{W}: Tap target creature."
#[test]
fn kytheons_irregulars_taps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[KYTHEONS_IRREGULARS])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .build();
    let irregulars = s.find_on_battlefield(P0, &KYTHEONS_IRREGULARS).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let index = ability_index(&s, irregulars, "Tap target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            irregulars,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(bear).unwrap().tapped);
}

// ----- Relic Seeker --------------------------------------------------------------

/// "When this creature becomes renowned, you may search your library for
/// an Equipment card, reveal it, put it into your hand, then shuffle."
#[test]
fn relic_seeker_finds_equipment_when_renowned() {
    let s = Scenario::new()
        .battlefield(P0, &[RELIC_SEEKER])
        .library(P0, &[BEAR_CUB, BLACKBLADE_REFORGED])
        .build();
    let seeker = s.find_on_battlefield(P0, &RELIC_SEEKER).unwrap();
    let s = resolve_top(&hit_unblocked(&s, seeker));
    assert_eq!(s.stack.len(), 1, "the becomes-renowned trigger");
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let blade = find_in_library(&s, P0, &BLACKBLADE_REFORGED).unwrap();
    let s = choose(&s, P0, vec![blade]);
    assert!(s.find_in_hand(P0, &BLACKBLADE_REFORGED).is_some());
}

// ----- Consul's Lieutenant ----------------------------------------------------------

/// "Whenever this creature attacks, if it's renowned, other attacking
/// creatures you control get +1/+1 until end of turn": nothing before it's
/// renowned.
#[test]
fn consuls_lieutenant_pumps_other_attackers_once_renowned() {
    let s = Scenario::new()
        .battlefield(P0, &[CONSULS_LIEUTENANT, BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let lieutenant = s.find_on_battlefield(P0, &CONSULS_LIEUTENANT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(lieutenant, Keyword::FirstStrike));
    let s1 = attack_with(&s, &[lieutenant, bear]);
    assert!(s1.stack.is_empty(), "not renowned yet");
    let s = resolve_top(&hit_unblocked(&s, lieutenant));
    assert!(is_renowned(&s, lieutenant));
    let turn = s.turn.number;
    let s = advance_until(&s, |s| {
        s.turn.number == turn + 2 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[lieutenant, bear], P1));
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.power(lieutenant), Some(3), "only other attackers");
}

// ----- Enshrouding Mist ------------------------------------------------------------

/// "Target creature gets +1/+1 until end of turn. Prevent all damage that
/// would be dealt to it this turn. If it's renowned, untap it."
#[test]
fn enshrouding_mist_shields_and_untaps_a_renowned_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[KNIGHT_OF_THE_PILGRIMS_ROAD])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .hand(P0, &[ENSHROUDING_MIST, ENSHROUDING_MIST, LIGHTNING_BOLT])
        .build();
    let knight = s
        .find_on_battlefield(P0, &KNIGHT_OF_THE_PILGRIMS_ROAD)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&hit_unblocked(&s, knight));
    assert!(is_renowned(&s, knight));
    assert!(s.object(knight).unwrap().tapped, "it attacked");
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 1)
        .add_to(&s);
    let mist = |s: &GameState, target| {
        resolve_top(&cast(
            s,
            P0,
            &ENSHROUDING_MIST,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ))
    };
    let s = mist(&mist(&s, knight), bear);
    assert!(!s.object(knight).unwrap().tapped, "renowned: untapped");
    assert!(s.object(bear).unwrap().tapped, "not renowned: stays tapped");
    assert_eq!(s.power(bear), Some(3));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(bear).unwrap().damage, 0, "damage prevented");
}

/// Every permanent `p` controls with this oracle id.
fn all_on_battlefield(s: &GameState, p: PlayerId, card: &OracleId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.oracle_id.as_ref() == Some(card))
        .map(|o| o.id)
        .collect()
}

#[test]
fn archon_of_justice_exiles_a_permanent_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCHON_OF_JUSTICE])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[HEROS_DOWNFALL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let archon = s.find_on_battlefield(P0, &ARCHON_OF_JUSTICE).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(s.has_keyword(archon, Keyword::Flying));
    let s = resolve_top(&cast(
        &s,
        P0,
        &HEROS_DOWNFALL,
        vec![Target::Object(archon)],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(lions)]));
    exiled(&s, &SAVANNAH_LIONS);
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
}

#[test]
fn ardent_militia_has_vigilance() {
    let s = Scenario::new().battlefield(P0, &[ARDENT_MILITIA]).build();
    let militia = s.find_on_battlefield(P0, &ARDENT_MILITIA).unwrap();
    assert!(s.has_keyword(militia, Keyword::Vigilance));
    assert_eq!((s.power(militia), s.toughness(militia)), (Some(2), Some(5)));
}

#[test]
fn arensons_aura_sacrifices_an_enchantment_to_destroy_one() {
    let s = Scenario::new()
        .battlefield(P0, &[ARENSONS_AURA, RENT_IS_DUE])
        .battlefield(P1, &[ANGELIC_CHORUS])
        .mana(P0, ManaType::White, 1)
        .build();
    let aura = s.find_on_battlefield(P0, &ARENSONS_AURA).unwrap();
    let rent = s.find_on_battlefield(P0, &RENT_IS_DUE).unwrap();
    let chorus = s.find_on_battlefield(P1, &ANGELIC_CHORUS).unwrap();
    let i = ability_index(&s, aura, "Destroy target enchantment");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            aura,
            i,
            vec![Target::Object(chorus)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(rent)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &RENT_IS_DUE).is_some());
    assert!(s.find_in_graveyard(P1, &ANGELIC_CHORUS).is_some());
    assert!(s.find_on_battlefield(P0, &ARENSONS_AURA).is_some());
}

#[test]
fn arensons_aura_counters_an_enchantment_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[ARENSONS_AURA])
        .hand(P0, &[RENT_IS_DUE])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let aura = s.find_on_battlefield(P0, &ARENSONS_AURA).unwrap();
    let s = cast(&s, P0, &RENT_IS_DUE, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let i = ability_index(&s, aura, "Counter target enchantment spell");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            aura,
            i,
            vec![Target::Object(spell)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.stack.is_empty());
    assert!(s.find_in_graveyard(P0, &RENT_IS_DUE).is_some());
}

#[test]
fn armageddon_destroys_all_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS, BEAR_CUB])
        .battlefield(P1, &[FOREST])
        .hand(P0, &[ARMAGEDDON])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &ARMAGEDDON, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &PLAINS).is_none());
    assert!(s.find_on_battlefield(P1, &FOREST).is_none());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

#[test]
fn armor_of_faith_gives_plus_one_and_more_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &ARMOR_OF_FAITH, P0, &BEAR_CUB)
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    let s = use_ability(&s, &ARMOR_OF_FAITH, "+0/+1", vec![], Payment::from_pool());
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(4)));
}

#[test]
fn armored_ascension_counts_your_plains_and_gives_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, PLAINS, PLAINS, PLAINS, FOREST])
        .battlefield(P1, &[PLAINS])
        .attached(P0, &ARMORED_ASCENSION, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(5), Some(5)));
    assert!(s.has_keyword(bear, Keyword::Flying));
}

#[test]
fn armored_vanilla_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[ARMORED_PEGASUS, ARMORED_WARHORSE, ASSAULT_GRIFFIN])
        .build();
    let pegasus = s.find_on_battlefield(P0, &ARMORED_PEGASUS).unwrap();
    let horse = s.find_on_battlefield(P0, &ARMORED_WARHORSE).unwrap();
    let griffin = s.find_on_battlefield(P0, &ASSAULT_GRIFFIN).unwrap();
    assert!(s.has_keyword(pegasus, Keyword::Flying));
    assert!(s.has_keyword(griffin, Keyword::Flying));
    assert!(!s.has_keyword(horse, Keyword::Flying));
    assert_eq!((s.power(horse), s.toughness(horse)), (Some(2), Some(3)));
    assert_eq!((s.power(griffin), s.toughness(griffin)), (Some(3), Some(2)));
}

#[test]
fn attended_knight_brings_a_soldier() {
    let s = Scenario::new()
        .hand(P0, &[ATTENDED_KNIGHT])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &ATTENDED_KNIGHT,
        vec![],
        Payment::from_pool(),
    )));
    let knight = s.find_on_battlefield(P0, &ATTENDED_KNIGHT).unwrap();
    assert!(s.has_keyword(knight, Keyword::FirstStrike));
    assert_eq!(tokens_named(&s, P0, "Soldier Token").len(), 1);
}

#[test]
fn aura_of_silence_taxes_opponents_artifact_and_enchantment_spells() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[AURA_OF_SILENCE])
        .hand(P1, &[GRAFDIGGERS_CAGE])
        .mana(P1, ManaType::Green, 2)
        .build();
    assert!(try_cast(&s, P1, &GRAFDIGGERS_CAGE, vec![], Payment::from_pool()).is_err());
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[AURA_OF_SILENCE])
        .hand(P1, &[GRAFDIGGERS_CAGE])
        .mana(P1, ManaType::Green, 3)
        .build();
    assert!(try_cast(&s, P1, &GRAFDIGGERS_CAGE, vec![], Payment::from_pool()).is_ok());
}

#[test]
fn aura_of_silence_doesnt_tax_its_controller() {
    let s = Scenario::new()
        .battlefield(P0, &[AURA_OF_SILENCE])
        .hand(P0, &[GRAFDIGGERS_CAGE])
        .mana(P0, ManaType::White, 1)
        .build();
    assert!(try_cast(&s, P0, &GRAFDIGGERS_CAGE, vec![], Payment::from_pool()).is_ok());
}

#[test]
fn aura_of_silence_sacrifices_to_destroy_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[AURA_OF_SILENCE])
        .battlefield(P1, &[GRAFDIGGERS_CAGE])
        .build();
    let cage = s.find_on_battlefield(P1, &GRAFDIGGERS_CAGE).unwrap();
    let s = use_ability(
        &s,
        &AURA_OF_SILENCE,
        "Destroy target artifact",
        vec![Target::Object(cage)],
        Payment::default(),
    );
    assert!(s.find_in_graveyard(P0, &AURA_OF_SILENCE).is_some());
    assert!(s.find_in_graveyard(P1, &GRAFDIGGERS_CAGE).is_some());
}

#[test]
fn auramancer_may_return_an_enchantment_card() {
    let s = Scenario::new()
        .hand(P0, &[AURAMANCER])
        .graveyard(P0, &[PACIFISM, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 3)
        .build();
    let pacifism = s.find_in_graveyard(P0, &PACIFISM).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(&cast(&s, P0, &AURAMANCER, vec![], Payment::from_pool()));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bolt)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(pacifism)]));
    let yes = option(&s, P0, 1);
    assert!(yes.find_in_hand(P0, &PACIFISM).is_some());
    let no = option(&s, P0, 0);
    assert!(no.find_in_graveyard(P0, &PACIFISM).is_some());
}

#[test]
fn avatar_of_hope_costs_six_less_at_three_life() {
    let at = |life| {
        Scenario::new()
            .life(P0, life)
            .hand(P0, &[AVATAR_OF_HOPE])
            .mana(P0, ManaType::White, 2)
            .build()
    };
    assert!(try_cast(&at(4), P0, &AVATAR_OF_HOPE, vec![], Payment::from_pool()).is_err());
    assert!(try_cast(&at(3), P0, &AVATAR_OF_HOPE, vec![], Payment::from_pool()).is_ok());
}

#[test]
fn avatar_of_hope_blocks_any_number_of_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AVATAR_OF_HOPE])
        .battlefield(P1, &[SAVANNAH_LIONS, BEAR_CUB, SERRA_ANGEL])
        .build();
    let avatar = s.find_on_battlefield(P0, &AVATAR_OF_HOPE).unwrap();
    assert!(s.has_keyword(avatar, Keyword::Flying));
    let attackers = [
        s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap(),
        s.find_on_battlefield(P1, &BEAR_CUB).unwrap(),
        s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap(),
    ];
    let s = to_declare_blockers(&attack(&s, P1, &attackers, P0));
    let blocks = attackers
        .iter()
        .map(|a| BlockDeclaration {
            blocker: avatar,
            attacker: *a,
        })
        .collect();
    let s = act(&s, GameAction::declare_blockers(P0, blocks).build());
    assert_eq!(s.object(avatar).unwrap().blocking.len(), 3);
}

#[test]
fn aven_battle_priest_gains_three_life() {
    let s = Scenario::new()
        .hand(P0, &[AVEN_BATTLE_PRIEST])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &AVEN_BATTLE_PRIEST,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).life, 23);
    let priest = s.find_on_battlefield(P0, &AVEN_BATTLE_PRIEST).unwrap();
    assert!(s.has_keyword(priest, Keyword::Flying));
}

#[test]
fn aven_cloudchaser_destroys_an_enchantment() {
    let s = Scenario::new()
        .hand(P0, &[AVEN_CLOUDCHASER])
        .battlefield(P1, &[ANGELIC_CHORUS, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 4)
        .build();
    let chorus = s.find_on_battlefield(P1, &ANGELIC_CHORUS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AVEN_CLOUDCHASER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(lions)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(chorus)]));
    assert!(s.find_in_graveyard(P1, &ANGELIC_CHORUS).is_some());
}

#[test]
fn aven_flock_gains_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[AVEN_FLOCK])
        .mana(P0, ManaType::White, 2)
        .build();
    let flock = s.find_on_battlefield(P0, &AVEN_FLOCK).unwrap();
    assert!(s.has_keyword(flock, Keyword::Flying));
    let s = use_ability(&s, &AVEN_FLOCK, "+0/+1", vec![], Payment::from_pool());
    let s = use_ability(&s, &AVEN_FLOCK, "+0/+1", vec![], Payment::from_pool());
    assert_eq!((s.power(flock), s.toughness(flock)), (Some(2), Some(5)));
}

#[test]
fn aven_gagglemaster_gains_two_per_flyer_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[AVEN_GAGGLEMASTER])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &AVEN_GAGGLEMASTER,
        vec![],
        Payment::from_pool(),
    )));
    // The Gagglemaster and the Angel: 2 × 2.
    assert_eq!(s.player(P0).life, 24);
}

#[test]
fn aysen_bureaucrats_taps_a_small_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[AYSEN_BUREAUCRATS])
        .battlefield(P1, &[SAVANNAH_LIONS, SERRA_ANGEL])
        .build();
    let bureaucrats = s.find_on_battlefield(P0, &AYSEN_BUREAUCRATS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        activate(
            &s,
            P0,
            bureaucrats,
            0,
            vec![Target::Object(angel)],
            Payment::default()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bureaucrats,
            0,
            vec![Target::Object(lions)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.object(lions).unwrap().tapped);
    assert!(s.object(bureaucrats).unwrap().tapped);
}

#[test]
fn balance_evens_out_lands_hands_and_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, BEAR_CUB])
        .battlefield(P1, &[FOREST, FOREST, SAVANNAH_LIONS, SERRA_ANGEL])
        .hand(P0, &[BALANCE, GIANT_GROWTH])
        .hand(P1, &[LIGHTNING_BOLT, GIANT_GROWTH, OPT])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &BALANCE, vec![], Payment::from_pool()));
    // Lands: you have 3, they have 2: you keep two Plains.
    let plains = all_on_battlefield(&s, P0, &PLAINS);
    let s = choose(&s, P0, plains[..2].to_vec());
    // Cards: you have 1, they have 3: they keep one.
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let s = choose(&s, P1, vec![bolt]);
    // Creatures: you have 1, they have 2: they keep one.
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P1, vec![angel]);
    assert!(s.pending.is_none());
    assert_eq!(all_on_battlefield(&s, P0, &PLAINS).len(), 2);
    assert_eq!(all_on_battlefield(&s, P1, &FOREST).len(), 2);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).hand, vec![bolt]);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
}

#[test]
fn ballista_squad_shoots_an_attacking_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BALLISTA_SQUAD])
        .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 5)
        .build();
    let squad = s.find_on_battlefield(P0, &BALLISTA_SQUAD).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = p1_attacks(&s, angel);
    // The Lions aren't attacking.
    assert!(
        activate_x(
            &s,
            P0,
            squad,
            0,
            vec![Target::Object(lions)],
            Payment::from_pool(),
            4
        )
        .is_err()
    );
    let s = resolve_top(
        &activate_x(
            &s,
            P0,
            squad,
            0,
            vec![Target::Object(angel)],
            Payment::from_pool(),
            4,
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.object(squad).unwrap().tapped);
}

#[test]
fn bandage_prevents_one_damage_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[BANDAGE, LIGHTNING_BOLT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BANDAGE,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 18);
}

#[test]
fn baneslayer_angel_has_protection_from_dragons() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BANESLAYER_ANGEL])
        .battlefield(P1, &[SHIVAN_DRAGON, SERRA_ANGEL])
        .build();
    let baneslayer = s.find_on_battlefield(P0, &BANESLAYER_ANGEL).unwrap();
    for kw in [Keyword::Flying, Keyword::FirstStrike, Keyword::Lifelink] {
        assert!(s.has_keyword(baneslayer, kw));
    }
    let dragon = s.find_on_battlefield(P1, &SHIVAN_DRAGON).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = to_declare_blockers(&attack(&s, P0, &[baneslayer], P1));
    let block = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: baneslayer,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    // Rule 702.16e: it can't be blocked by Dragons.
    assert!(block(dragon).is_err());
    assert!(block(angel).is_ok());
}

/// Oppressive Rays: "Activated abilities of enchanted creature cost {3}
/// more to activate."
#[test]
fn oppressive_rays_taxes_the_enchanted_creatures_abilities() {
    let board = |forests: usize| {
        Scenario::new()
            .battlefield(P0, &[LLANOWAR_ELVES])
            .attached(P1, &OPPRESSIVE_RAYS, P0, &LLANOWAR_ELVES)
            .battlefield(P0, &vec![FOREST; forests])
            .build()
    };
    let s = board(2);
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    assert!(
        activate_for_mana(&s, P0, elves, 0, Payment::tap(&forests), ManaType::Green).is_err(),
        "{{T}} plus {{3}}"
    );
    let s = board(3);
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = apply(
        &s,
        GameAction::activate(P0, elves, 0)
            .payment(Payment::tap(&forests))
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(
        s.player(P0).mana_pool.total(),
        1,
        "the three Forests paid; {{G}} added"
    );
}

/// Suppression Bonds: "Enchanted permanent can't attack or block, and its
/// activated abilities can't be activated." Mana abilities included.
#[test]
fn suppression_bonds_stops_mana_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[LLANOWAR_ELVES])
        .attached(P1, &SUPPRESSION_BONDS, P0, &LLANOWAR_ELVES)
        .build();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    assert!(activate(&s, P0, elves, 0, vec![], Payment::from_pool()).is_err());
}

/// Serra Bestiary: "its activated abilities with {T} in their costs can't
/// be activated"; "at the beginning of your upkeep, sacrifice this Aura
/// unless you pay {W}{W}".
#[test]
fn serra_bestiary_stops_tap_abilities_and_asks_for_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[LLANOWAR_ELVES])
        .attached(P1, &SERRA_BESTIARY, P0, &LLANOWAR_ELVES)
        .library(P0, &[FOREST; 3])
        .library(P1, &[FOREST; 3])
        .build();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    assert!(activate(&s, P0, elves, 0, vec![], Payment::from_pool()).is_err());
    // P1's upkeep: the trigger asks for {W}{W}; declining sacrifices it.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.pending.is_some() || !s.stack.is_empty()
    });
    let s = if s.pending.is_none() {
        resolve_top(&s)
    } else {
        s
    };
    let s = pay(&s, P1, None);
    assert!(s.find_on_battlefield(P1, &SERRA_BESTIARY).is_none());
}

/// Grand Abolisher:"During your turn, your opponents can't cast spells or
/// activate abilities of artifacts, creatures, or enchantments."
#[test]
fn grand_abolisher_silences_opponents_during_your_turn() {
    let board = |active| {
        Scenario::new()
            .active_player(active)
            .battlefield(P0, &[GRAND_ABOLISHER])
            .battlefield(P1, &[LLANOWAR_ELVES, FOREST])
            .hand(P1, &[GIANT_GROWTH])
            .build()
    };
    // P1 has priority during P0's turn.
    let s = act(&board(P0), GameAction::pass(P0));
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(activate(&s, P1, elves, 0, vec![], Payment::from_pool()).is_err());
    assert!(
        activate(&s, P1, forest, 0, vec![], Payment::from_pool()).is_ok(),
        "lands are fine"
    );
    let growth = s.find_in_hand(P1, &GIANT_GROWTH).unwrap();
    assert!(
        cast_from(
            &s,
            P1,
            growth,
            vec![Target::Object(elves)],
            Payment::tap(&[forest])
        )
        .is_err(),
        "no spells either"
    );
    let s = board(P1);
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    assert!(activate(&s, P1, elves, 0, vec![], Payment::from_pool()).is_ok());
}

/// Sephara, Sky's Blade: "You may pay {W} and tap four untapped creatures
/// you control with flying rather than pay this spell's mana cost."
#[test]
fn sephara_is_cast_by_tapping_four_flyers() {
    let s = Scenario::new()
        .hand(P0, &[SEPHARA_SKYS_BLADE])
        .battlefield(P0, &[SERRA_ANGEL; 4])
        .battlefield(P0, &[PLAINS])
        .build();
    let angels = s.find_all_on_battlefield(P0, &SERRA_ANGEL);
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let card = s.find_in_hand(P0, &SEPHARA_SKYS_BLADE).unwrap();
    let payment = Payment {
        alternative: Some(AlternativeCost::Printed),
        additional: vec![AdditionalCost::Tap(angels.clone())],
        ..Payment::tap(&[plains])
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![], payment).unwrap());
    assert!(s.find_on_battlefield(P0, &SEPHARA_SKYS_BLADE).is_some());
    assert!(angels.iter().all(|a| s.object(*a).unwrap().tapped));
    assert!(s.has_keyword(angels[0], Keyword::Indestructible));
}

/// Personal Incarnation: "{0}: The next 1 damage that would be dealt to
/// this creature this turn is dealt to its owner instead. Only this
/// creature's owner may activate this ability."
#[test]
fn personal_incarnation_is_activated_only_by_its_owner() {
    let s = Scenario::new()
        .battlefield(P0, &[PERSONAL_INCARNATION])
        .build();
    let avatar = s.find_on_battlefield(P0, &PERSONAL_INCARNATION).unwrap();
    assert!(activate(&s, P0, avatar, 0, vec![], Payment::from_pool()).is_ok());
    // Another player controlling it can't.
    let mut stolen = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[PERSONAL_INCARNATION])
        .build();
    let avatar = stolen
        .find_on_battlefield(P0, &PERSONAL_INCARNATION)
        .unwrap();
    stolen.object_mut(avatar).unwrap().controller = P1;
    assert!(activate(&stolen, P1, avatar, 0, vec![], Payment::from_pool()).is_err());
}

// ----- Basri Ket … Blue Ward -----------------------------------------

/// The cards `player` has in their library with the oracle id `card`.
fn all_in_library(s: &GameState, player: PlayerId, card: &OracleId) -> Vec<ObjectId> {
    s.player(player)
        .library
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(card))
        .collect()
}

#[test]
fn basri_ket_counter_and_indestructible_on_up_to_one() {
    let s = Scenario::new()
        .battlefield(P0, &[BASRI_KET, BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&loyalty(&s, &BASRI_KET, "+1:", vec![Target::Object(bear)]));
    assert_eq!(plus_counters(&s, bear), 1);
    assert!(s.has_keyword(bear, Keyword::Indestructible));
}

#[test]
fn basri_ket_makes_a_soldier_for_each_nontoken_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[BASRI_KET, BEAR_CUB, BEAR_CUB])
        .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let s = resolve_top(&loyalty(&s, &BASRI_KET, "−2:", vec![]));
    let s = attack_with(&s, &bears);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let soldiers = tokens_named(&s, P0, "Soldier Token");
    assert_eq!(soldiers.len(), 2);
    for soldier in soldiers {
        let o = s.object(soldier).unwrap();
        assert!(o.tapped);
        assert!(o.is_attacking());
    }
}

#[test]
fn basri_ket_emblem_makes_a_soldier_and_grows_the_team() {
    let s = Scenario::new()
        .battlefield(P0, &[BASRI_KET, BEAR_CUB])
        .counters(P0, &BASRI_KET, CounterKind::Loyalty, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&loyalty(&s, &BASRI_KET, "−6:", vec![]));
    let s = to_beginning_of_combat(&s);
    let s = resolve_top(&s);
    let soldiers = tokens_named(&s, P0, "Soldier Token");
    assert_eq!(soldiers.len(), 1);
    assert_eq!(plus_counters(&s, soldiers[0]), 1);
    assert_eq!(plus_counters(&s, bear), 1);
}

#[test]
fn basris_acolyte_counters_on_up_to_two_other_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[BASRIS_ACOLYTE])
        .mana(P0, ManaType::White, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(&s, P0, &BASRIS_ACOLYTE, vec![], Payment::from_pool()));
    let acolyte = s.find_on_battlefield(P0, &BASRIS_ACOLYTE).unwrap();
    assert!(s.has_keyword(acolyte, Keyword::Lifelink));
    let s = choose_targets(&s, P0, vec![Target::Object(bear), Target::Object(lions)]);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, bear), 1);
    assert_eq!(plus_counters(&s, lions), 1);
    assert_eq!(plus_counters(&s, acolyte), 0);
}

#[test]
fn basris_aegis_counters_and_finds_basri_devoted_paladin() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .library(P0, &[PLAINS, BASRI_DEVOTED_PALADIN, PLAINS])
        .hand(P0, &[BASRIS_AEGIS])
        .mana(P0, ManaType::White, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BASRIS_AEGIS,
        vec![Target::Object(bear), Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert_eq!(plus_counters(&s, bear), 1);
    assert_eq!(plus_counters(&s, lions), 1);
    // "You may search": yes, the library only.
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 0);
    let paladin = find_in_library(&s, P0, &BASRI_DEVOTED_PALADIN).unwrap();
    let s = choose(&s, P0, vec![paladin]);
    assert!(s.find_in_hand(P0, &BASRI_DEVOTED_PALADIN).is_some());
    assert!(s.stack.is_empty());
}

#[test]
fn basris_lieutenant_counters_a_creature_and_has_protection_from_multicolored() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[BASRIS_LIEUTENANT])
        .mana(P0, ManaType::White, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BASRIS_LIEUTENANT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(plus_counters(&s, bear), 1);
    let lieutenant = s.find_on_battlefield(P0, &BASRIS_LIEUTENANT).unwrap();
    assert!(s.has_keyword(lieutenant, Keyword::Vigilance));

    // A multicolored creature can't block it (rule 702.16b).
    let gold = CardDefinition::creature(
        OracleId::new("test-gold"),
        "Gold",
        "{W}{U}",
        &["Bear"],
        2,
        2,
    );
    let s = Scenario::new()
        .battlefield(P0, &[BASRIS_LIEUTENANT])
        .permanent(P1, gold)
        .build();
    let lieutenant = s.find_on_battlefield(P0, &BASRIS_LIEUTENANT).unwrap();
    let gold = s
        .permanents()
        .find(|o| o.card.name == "Gold")
        .map(|o| o.id)
        .unwrap();
    let s = to_declare_blockers(&attack_with(&s, &[lieutenant]));
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: gold,
                    attacker: lieutenant
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

#[test]
fn basris_lieutenant_makes_a_knight_when_a_creature_with_a_counter_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[BASRIS_LIEUTENANT, BEAR_CUB, SAVANNAH_LIONS])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[HEROS_DOWNFALL, HEROS_DOWNFALL])
        .mana(P0, ManaType::Black, 6)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    // No counter: nothing.
    let s = resolve_top(&cast(
        &s,
        P0,
        &HEROS_DOWNFALL,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    let s = resolve_top(&cast(
        &s,
        P0,
        &HEROS_DOWNFALL,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let knights = tokens_named(&s, P0, "Knight Token");
    assert_eq!(knights.len(), 1);
    assert!(s.has_keyword(knights[0], Keyword::Vigilance));
}

#[test]
fn basris_solidarity_counters_on_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[BASRIS_SOLIDARITY])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BASRIS_SOLIDARITY,
        vec![],
        Payment::from_pool(),
    ));
    for id in [
        s.find_on_battlefield(P0, &BEAR_CUB).unwrap(),
        s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap(),
    ] {
        assert_eq!(plus_counters(&s, id), 1);
    }
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!(plus_counters(&s, theirs), 0);
}

#[test]
fn basri_devoted_paladin_counter_and_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[BASRI_DEVOTED_PALADIN, BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&loyalty(
        &s,
        &BASRI_DEVOTED_PALADIN,
        "+1:",
        vec![Target::Object(bear)],
    ));
    assert_eq!(plus_counters(&s, bear), 1);
    assert!(s.has_keyword(bear, Keyword::Vigilance));
}

#[test]
fn basri_devoted_paladin_counters_each_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[BASRI_DEVOTED_PALADIN, BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&loyalty(&s, &BASRI_DEVOTED_PALADIN, "−1:", vec![]));
    let s = attack_with(&s, &[bear, lions]);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(plus_counters(&s, bear), 1);
    assert_eq!(plus_counters(&s, lions), 1);
}

#[test]
fn basri_devoted_paladin_ultimate_pumps_and_grants_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[BASRI_DEVOTED_PALADIN, BEAR_CUB])
        .counters(P0, &BASRI_DEVOTED_PALADIN, CounterKind::Loyalty, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&loyalty(&s, &BASRI_DEVOTED_PALADIN, "−6:", vec![]));
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.toughness(bear), Some(4));
    assert!(s.has_keyword(bear, Keyword::Flying));
}

#[test]
fn bastion_enforcer_and_benalish_knight() {
    let s = Scenario::new()
        .battlefield(P0, &[BASTION_ENFORCER, BENALISH_KNIGHT])
        .build();
    let enforcer = s.find_on_battlefield(P0, &BASTION_ENFORCER).unwrap();
    assert_eq!(s.power(enforcer), Some(3));
    assert_eq!(s.toughness(enforcer), Some(2));
    let knight = s.find_on_battlefield(P0, &BENALISH_KNIGHT).unwrap();
    assert!(s.has_keyword(knight, Keyword::Flash));
    assert!(s.has_keyword(knight, Keyword::FirstStrike));
}

#[test]
fn benalish_knight_can_be_cast_on_the_opponents_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[BENALISH_KNIGHT])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &BENALISH_KNIGHT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &BENALISH_KNIGHT).is_some());
}

#[test]
fn battalion_foot_soldier_fetches_every_copy() {
    let s = Scenario::new()
        .library(
            P0,
            &[BATTALION_FOOT_SOLDIER, PLAINS, BATTALION_FOOT_SOLDIER],
        )
        .hand(P0, &[BATTALION_FOOT_SOLDIER])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BATTALION_FOOT_SOLDIER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let copies = all_in_library(&s, P0, &BATTALION_FOOT_SOLDIER);
    assert_eq!(copies.len(), 2);
    let s = choose(&s, P0, copies);
    assert_eq!(
        s.player(P0)
            .hand
            .iter()
            .filter(|id| s.object(**id).unwrap().card.oracle_id.as_ref()
                == Some(&BATTALION_FOOT_SOLDIER))
            .count(),
        2
    );
    assert_eq!(s.player(P0).library.len(), 1);
}

#[test]
fn battle_mastery_grants_double_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &BATTLE_MASTERY, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(bear, Keyword::DoubleStrike));
}

#[test]
fn battleflight_eagle_pumps_and_grants_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[BATTLEFLIGHT_EAGLE])
        .mana(P0, ManaType::White, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BATTLEFLIGHT_EAGLE,
        vec![],
        Payment::from_pool(),
    ));
    let eagle = s.find_on_battlefield(P0, &BATTLEFLIGHT_EAGLE).unwrap();
    assert!(s.has_keyword(eagle, Keyword::Flying));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.toughness(bear), Some(4));
    assert!(s.has_keyword(bear, Keyword::Flying));
}

#[test]
fn benalish_veteran_grows_when_it_attacks() {
    let s = Scenario::new().battlefield(P0, &[BENALISH_VETERAN]).build();
    let veteran = s.find_on_battlefield(P0, &BENALISH_VETERAN).unwrap();
    let s = resolve_top(&attack_with(&s, &[veteran]));
    assert_eq!(s.power(veteran), Some(3));
    assert_eq!(s.toughness(veteran), Some(3));
}

#[test]
fn bishop_of_wings_gains_four_when_an_angel_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[BISHOP_OF_WINGS])
        .hand(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 24);
}

#[test]
fn bishop_of_wings_makes_a_spirit_when_an_angel_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[BISHOP_OF_WINGS, SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[HEROS_DOWNFALL, HEROS_DOWNFALL])
        .mana(P0, ManaType::Black, 6)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    // A non-Angel dying does nothing.
    let s = resolve_top(&cast(
        &s,
        P0,
        &HEROS_DOWNFALL,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    let s = resolve_top(&cast(
        &s,
        P0,
        &HEROS_DOWNFALL,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let spirits = tokens_named(&s, P0, "Spirit Token");
    assert_eq!(spirits.len(), 1);
    assert!(s.has_keyword(spirits[0], Keyword::Flying));
}

#[test]
fn black_ward_gives_protection_from_black() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &BLACK_WARD, P0, &BEAR_CUB)
        .hand(P0, &[HEROS_DOWNFALL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &HEROS_DOWNFALL,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn blue_ward_gives_protection_from_blue_and_stays_attached() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &BLUE_WARD, P0, &BEAR_CUB)
        .hand(P0, &[UNSUMMON, LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .life(P1, 20)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &UNSUMMON,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    // After an action (state-based actions run), the Ward is still there.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let ward = s.find_on_battlefield(P0, &BLUE_WARD).unwrap();
    assert_eq!(s.object(ward).unwrap().attached_to, Some(bear));
}

#[test]
fn blaze_of_glory_makes_a_creature_block_every_attacker() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P0, &[SERRA_ANGEL, PLAINS])
        .hand(P0, &[BLAZE_OF_GLORY])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = act(&attack(&s, P1, &[bear, lions], P0), GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLAZE_OF_GLORY,
        vec![Target::Object(angel)],
        Payment::tap(&[plains]),
    ));
    let s = to_declare_blockers(&s);
    let block = |pairs: &[(ObjectId, ObjectId)]| {
        apply(
            &s,
            GameAction::declare_blockers(
                P0,
                pairs
                    .iter()
                    .map(|(blocker, attacker)| BlockDeclaration {
                        blocker: *blocker,
                        attacker: *attacker,
                    })
                    .collect(),
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    // It must block both attackers, and it can.
    assert!(block(&[(angel, bear)]).is_err());
    let s = block(&[(angel, bear), (angel, lions)]).unwrap();
    assert_eq!(s.object(angel).unwrap().blocking.len(), 2);
}

#[test]
fn blaze_of_glory_is_cast_only_during_combat_before_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .hand(P0, &[BLAZE_OF_GLORY])
        .mana(P0, ManaType::White, 1)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &BLAZE_OF_GLORY,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn blessed_orator_gives_other_creatures_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[BLESSED_ORATOR, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let orator = s.find_on_battlefield(P0, &BLESSED_ORATOR).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert_eq!(s.toughness(orator), Some(4));
    assert_eq!(s.power(bear), Some(2));
    assert_eq!(s.toughness(bear), Some(3));
    assert_eq!(s.toughness(lions), Some(1));
}

#[test]
fn blessed_reversal_gains_three_per_attacker() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P0, &[PLAINS, PLAINS])
        .hand(P0, &[BLESSED_REVERSAL])
        .build();
    let attackers = vec![
        s.find_on_battlefield(P1, &BEAR_CUB).unwrap(),
        s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap(),
    ];
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = act(&attack(&s, P1, &attackers, P0), GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLESSED_REVERSAL,
        vec![],
        Payment::tap(&plains),
    ));
    assert_eq!(s.player(P0).life, 26);
}

#[test]
fn blessed_spirits_grows_when_you_cast_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[BLESSED_SPIRITS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[PACIFISM, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let spirits = s.find_on_battlefield(P0, &BLESSED_SPIRITS).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(spirits, Keyword::Flying));
    // Not for a non-enchantment spell.
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &PACIFISM,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, spirits), 1);
}

#[test]
fn blessed_wine_gains_one_and_draws_next_upkeep() {
    let s = Scenario::new()
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .hand(P0, &[BLESSED_WINE])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &BLESSED_WINE, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(s.player(P0).hand.len(), 0);
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn blessing_pumps_the_enchanted_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &BLESSING, P0, &BEAR_CUB)
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = use_ability(&s, &BLESSING, "{W}:", vec![], Payment::from_pool());
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.toughness(bear), Some(3));
}

#[test]
fn blinding_angel_makes_the_damaged_player_skip_their_next_combat() {
    let s = Scenario::new().battlefield(P0, &[BLINDING_ANGEL]).build();
    let angel = s.find_on_battlefield(P0, &BLINDING_ANGEL).unwrap();
    assert!(s.has_keyword(angel, Keyword::Flying));
    let s = hit_unblocked(&s, angel);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).combat_phases_to_skip, 1);
    assert_eq!(s.player(P0).combat_phases_to_skip, 0);
}

#[test]
fn blinding_mage_taps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BLINDING_MAGE])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = use_ability(
        &s,
        &BLINDING_MAGE,
        "{W}, {T}:",
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    assert!(s.object(bear).unwrap().tapped);
    let mage = s.find_on_battlefield(P0, &BLINDING_MAGE).unwrap();
    assert!(s.object(mage).unwrap().tapped);
}

#[test]
fn blinking_spirit_returns_to_its_owners_hand() {
    let s = Scenario::new().battlefield(P0, &[BLINKING_SPIRIT]).build();
    let s = use_ability(&s, &BLINKING_SPIRIT, "{0}:", vec![], Payment::from_pool());
    assert!(s.find_on_battlefield(P0, &BLINKING_SPIRIT).is_none());
    assert!(s.find_in_hand(P0, &BLINKING_SPIRIT).is_some());
}

#[test]
fn bonescythe_sliver_gives_slivers_you_control_double_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[BONESCYTHE_SLIVER, BLUR_SLIVER, BEAR_CUB])
        .battlefield(P1, &[BLUR_SLIVER])
        .build();
    let bonescythe = s.find_on_battlefield(P0, &BONESCYTHE_SLIVER).unwrap();
    let blur = s.find_on_battlefield(P0, &BLUR_SLIVER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BLUR_SLIVER).unwrap();
    assert!(s.has_keyword(bonescythe, Keyword::DoubleStrike));
    assert!(s.has_keyword(blur, Keyword::DoubleStrike));
    assert!(!s.has_keyword(bear, Keyword::DoubleStrike));
    assert!(!s.has_keyword(theirs, Keyword::DoubleStrike));
}

/// Answers Boonweaver Giant's "you may search" (yes), the zones (option
/// `zones`) and the Aura to put onto it.
fn boonweaver_search(s: &GameState, zones: usize, aura: ObjectId) -> GameState {
    let s = option(s, P0, 1);
    let s = option(&s, P0, zones);
    choose(&s, P0, vec![aura])
}

#[test]
fn boonweaver_giant_puts_an_aura_from_the_graveyard_on_itself() {
    let s = Scenario::new()
        .hand(P0, &[BOONWEAVER_GIANT])
        .graveyard(P0, &[PACIFISM])
        .mana(P0, ManaType::White, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOONWEAVER_GIANT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // The graveyard alone is the first option.
    let pacifism = s.find_in_graveyard(P0, &PACIFISM).unwrap();
    let s = boonweaver_search(&s, 0, pacifism);
    let giant = s.find_on_battlefield(P0, &BOONWEAVER_GIANT).unwrap();
    let aura = s.find_on_battlefield(P0, &PACIFISM).unwrap();
    assert_eq!(s.object(aura).unwrap().attached_to, Some(giant));
}

#[test]
fn boonweaver_giant_may_take_an_aura_from_the_hand() {
    let s = Scenario::new()
        .hand(P0, &[BOONWEAVER_GIANT, PACIFISM])
        .mana(P0, ManaType::White, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOONWEAVER_GIANT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // Graveyard, hand, library: the hand alone is the second option.
    let pacifism = s.find_in_hand(P0, &PACIFISM).unwrap();
    let s = boonweaver_search(&s, 1, pacifism);
    let giant = s.find_on_battlefield(P0, &BOONWEAVER_GIANT).unwrap();
    let aura = s.find_on_battlefield(P0, &PACIFISM).unwrap();
    assert_eq!(s.object(aura).unwrap().attached_to, Some(giant));
}

#[test]
fn boonweaver_giant_need_not_search() {
    let s = Scenario::new()
        .hand(P0, &[BOONWEAVER_GIANT])
        .graveyard(P0, &[PACIFISM])
        .mana(P0, ManaType::White, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOONWEAVER_GIANT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P0, &PACIFISM).is_some());
}

#[test]
fn brainwash_makes_attacking_cost_three() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, PLAINS, PLAINS, PLAINS])
        .attached(P1, &BRAINWASH, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let declare = |payment: Payment| {
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: bear,
                    target: AttackTarget::Player(P1),
                }],
            )
            .payment(payment)
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(declare(Payment::tap(&plains[..2])).is_err());
    let s = declare(Payment::tap(&plains)).unwrap();
    assert!(s.object(bear).unwrap().is_attacking());
}

#[test]
fn brave_the_elements_protects_white_creatures_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[BRAVE_THE_ELEMENTS, SHOCK, SHOCK, SHOCK])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 3)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let their_lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BRAVE_THE_ELEMENTS,
        vec![],
        Payment::from_pool(),
    ));
    let red = Color::ALL.iter().position(|c| *c == Color::Red).unwrap();
    let s = option(&s, P0, red);
    let shock = |t: ObjectId| {
        try_cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Object(t)],
            Payment::from_pool(),
        )
    };
    assert!(shock(lions).is_err(), "white and yours: protected");
    assert!(shock(bear).is_ok(), "not white");
    assert!(shock(their_lions).is_ok(), "not yours");
}

#[test]
fn breath_of_life_returns_a_creature_card() {
    let s = Scenario::new()
        .graveyard(P0, &[SERRA_ANGEL])
        .hand(P0, &[BREATH_OF_LIFE])
        .mana(P0, ManaType::White, 4)
        .build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BREATH_OF_LIFE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

#[test]
fn brought_back_returns_permanents_that_died_this_turn_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .graveyard(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[LIGHTNING_BOLT, BROUGHT_BACK])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &BROUGHT_BACK,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err(),
        "not put there from the battlefield this turn"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &BROUGHT_BACK,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.object(bear).unwrap().tapped);
}

#[test]
fn capashen_knight_has_first_strike_and_pumps_its_power() {
    let s = Scenario::new()
        .battlefield(P0, &[CAPASHEN_KNIGHT])
        .mana(P0, ManaType::White, 2)
        .build();
    let knight = s.find_on_battlefield(P0, &CAPASHEN_KNIGHT).unwrap();
    assert!(s.has_keyword(knight, Keyword::FirstStrike));
    let s = use_ability(
        &s,
        &CAPASHEN_KNIGHT,
        "{1}{W}:",
        vec![],
        Payment::from_pool(),
    );
    assert_eq!(s.power(knight), Some(2));
    assert_eq!(s.toughness(knight), Some(1));
}

#[test]
fn captain_of_the_watch_makes_three_soldiers_and_pumps_other_soldiers() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[CAPTAIN_OF_THE_WATCH])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &CAPTAIN_OF_THE_WATCH,
        vec![],
        Payment::from_pool(),
    )));
    let captain = s.find_on_battlefield(P0, &CAPTAIN_OF_THE_WATCH).unwrap();
    assert!(s.has_keyword(captain, Keyword::Vigilance));
    assert_eq!(s.power(captain), Some(3), "only other Soldiers");
    let soldiers = tokens_named(&s, P0, "Soldier Token");
    assert_eq!(soldiers.len(), 3);
    for soldier in soldiers {
        assert_eq!((s.power(soldier), s.toughness(soldier)), (Some(2), Some(2)));
        assert!(s.has_keyword(soldier, Keyword::Vigilance));
    }
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(bear), Some(2), "not a Soldier");
}

#[test]
fn captains_call_makes_three_soldiers() {
    let s = Scenario::new()
        .hand(P0, &[CAPTAINS_CALL])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &CAPTAINS_CALL, vec![], Payment::from_pool()));
    assert_eq!(tokens_named(&s, P0, "Soldier Token").len(), 3);
}

#[test]
fn caribou_range_makes_caribou_and_sacrifices_them_for_life() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS])
        .attached(P0, &CARIBOU_RANGE, P0, &PLAINS)
        .mana(P0, ManaType::White, 2)
        .build();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let i = ability_index(&s, plains, "Caribou creature token");
    let s = resolve_top(&activate(&s, P0, plains, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.object(plains).unwrap().tapped);
    let caribou = tokens_named(&s, P0, "Caribou Token");
    assert_eq!(caribou.len(), 1);
    let c = s.characteristics(caribou[0]).unwrap();
    assert_eq!((c.power, c.toughness), (Some(0), Some(1)));
    assert_eq!(c.colors, vec![Color::White]);
    let range = s.find_on_battlefield(P0, &CARIBOU_RANGE).unwrap();
    let i = ability_index(&s, range, "Sacrifice a Caribou");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            range,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(caribou[0])],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(tokens_named(&s, P0, "Caribou Token").is_empty());
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn caribou_range_enchants_only_a_land_you_control() {
    let s = Scenario::new()
        .battlefield(P1, &[PLAINS])
        .hand(P0, &[CARIBOU_RANGE])
        .mana(P0, ManaType::White, 4)
        .build();
    let plains = s.find_on_battlefield(P1, &PLAINS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &CARIBOU_RANGE,
            vec![Target::Object(plains)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn castle_gives_untapped_creatures_you_control_plus_zero_plus_two() {
    let s = Scenario::new()
        .battlefield(P0, &[CASTLE, BEAR_CUB])
        .battlefield_tapped(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(2), Some(4)));
    assert_eq!(s.toughness(lions), Some(1), "tapped");
    assert_eq!(s.toughness(theirs), Some(2), "not yours");
}

#[test]
fn cavalier_of_dawn_destroys_a_permanent_and_its_controller_gets_a_golem() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[CAVALIER_OF_DAWN])
        .mana(P0, ManaType::White, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CAVALIER_OF_DAWN,
        vec![],
        Payment::from_pool(),
    ));
    let cavalier = s.find_on_battlefield(P0, &CAVALIER_OF_DAWN).unwrap();
    assert!(s.has_keyword(cavalier, Keyword::Vigilance));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    let golems = tokens_named(&s, P1, "Golem Token");
    assert_eq!(golems.len(), 1);
    assert_eq!(s.power(golems[0]), Some(3));
    assert!(tokens_named(&s, P0, "Golem Token").is_empty());
}

#[test]
fn cavalier_of_dawn_with_no_target_makes_no_golem() {
    let s = Scenario::new()
        .hand(P0, &[CAVALIER_OF_DAWN])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CAVALIER_OF_DAWN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(tokens_named(&s, P0, "Golem Token").is_empty());
    assert!(tokens_named(&s, P1, "Golem Token").is_empty());
}

#[test]
fn cavalier_of_dawn_returns_an_artifact_or_enchantment_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[CAVALIER_OF_DAWN])
        .graveyard(P0, &[PACIFISM, BEAR_CUB])
        .hand(P0, &[WRATH_OF_GOD])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &WRATH_OF_GOD, vec![], Payment::from_pool()));
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bear)],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "not an artifact or enchantment"
    );
    let pacifism = s.find_in_graveyard(P0, &PACIFISM).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(pacifism)]));
    assert!(s.find_in_hand(P0, &PACIFISM).is_some());
}

#[test]
fn cavalry_drillmaster_gives_a_creature_two_power_and_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[CAVALRY_DRILLMASTER])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CAVALRY_DRILLMASTER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(2)));
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
}

#[test]
fn celestial_enforcer_taps_a_creature_only_with_a_flyer() {
    let without = Scenario::new()
        .battlefield(P0, &[CELESTIAL_ENFORCER])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .build();
    let enforcer = without
        .find_on_battlefield(P0, &CELESTIAL_ENFORCER)
        .unwrap();
    let bear = without.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&without, enforcer, "Tap target creature");
    assert!(
        activate(
            &without,
            P0,
            enforcer,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = Scenario::new()
        .battlefield(P0, &[CELESTIAL_ENFORCER, SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = use_ability(
        &s,
        &CELESTIAL_ENFORCER,
        "Tap target creature",
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    assert!(s.object(bear).unwrap().tapped);
}

/// P1 attacks P0 with a Serra Angel (keeping a Bear Cub home); P0 has
/// priority with `card` in hand and white mana.
fn p1_attacks_with_an_angel(card: OracleId) -> GameState {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[card])
        .mana(P0, ManaType::White, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    p1_attacks(&s, angel)
}

#[test]
fn celestial_flare_makes_a_player_sacrifice_an_attacker() {
    let s = p1_attacks_with_an_angel(CELESTIAL_FLARE);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CELESTIAL_FLARE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(
        s.find_on_battlefield(P1, &BEAR_CUB).is_some(),
        "not in combat"
    );
}

#[test]
fn celestial_purge_exiles_a_black_or_red_permanent() {
    let s = Scenario::new()
        .battlefield(P1, &[DRUDGE_SKELETONS, SHIVAN_DRAGON, BEAR_CUB])
        .hand(P0, &[CELESTIAL_PURGE])
        .mana(P0, ManaType::White, 2)
        .build();
    let skeletons = s.find_on_battlefield(P1, &DRUDGE_SKELETONS).unwrap();
    let dragon = s.find_on_battlefield(P1, &SHIVAN_DRAGON).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let purge = |t: ObjectId| {
        try_cast(
            &s,
            P0,
            &CELESTIAL_PURGE,
            vec![Target::Object(t)],
            Payment::from_pool(),
        )
    };
    assert!(purge(bear).is_err(), "green");
    assert!(purge(dragon).is_ok(), "red");
    let s = resolve_top(&purge(skeletons).unwrap());
    assert!(s.find_on_battlefield(P1, &DRUDGE_SKELETONS).is_none());
    assert_eq!(s.exile.len(), 1);
}

#[test]
fn charging_griffin_gets_plus_one_plus_one_when_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CHARGING_GRIFFIN])
        .build();
    let griffin = s.find_on_battlefield(P0, &CHARGING_GRIFFIN).unwrap();
    assert!(s.has_keyword(griffin, Keyword::Flying));
    let s = resolve_top(&attack(&s, P0, &[griffin], P1));
    assert_eq!((s.power(griffin), s.toughness(griffin)), (Some(3), Some(3)));
}

#[test]
fn chastise_destroys_an_attacker_and_gains_life_equal_to_its_power() {
    let s = p1_attacks_with_an_angel(CHASTISE);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &CHASTISE,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "not attacking"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHASTISE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(s.player(P0).life, 24);
}

#[test]
fn cho_manno_prevents_all_damage_to_itself() {
    let s = Scenario::new()
        .battlefield(P1, &[CHO_MANNO_REVOLUTIONARY])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let cho = s.find_on_battlefield(P1, &CHO_MANNO_REVOLUTIONARY).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cho)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(cho).unwrap().damage, 0);
    assert!(
        s.find_on_battlefield(P1, &CHO_MANNO_REVOLUTIONARY)
            .is_some()
    );
}

/// A 3-damage instant of the colour its cost `cost` gives it.
fn blast(cost: &str) -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-blast"), "Test Blast", cost)
        .spell(vec![TargetSpec::any_target()], Effect::damage(3, 0))
}

/// P1 casts `spell` (from their hand) at P0 and passes; P0 activates
/// `circle`, then everything resolves. P0's life.
fn circle_against(circle: OracleId, spell: CardDefinition) -> i32 {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, std::slice::from_ref(&circle))
        .card_in_hand(P1, spell)
        .mana(P1, ManaType::Black, 1)
        .mana(P1, ManaType::Blue, 1)
        .mana(P1, ManaType::Green, 1)
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::White, 1)
        .mana(P0, ManaType::White, 2)
        .build();
    let card = s.player(P1).hand[0];
    let s = cast_from(&s, P1, card, vec![Target::Player(P0)], Payment::from_pool()).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let circle = s.find_on_battlefield(P0, &circle).unwrap();
    let s = resolve_top(&activate(&s, P0, circle, 0, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    s.player(P0).life
}

#[test]
fn circle_of_protection_black_blue_green_prevent_their_colour() {
    for (circle, cost) in [
        (CIRCLE_OF_PROTECTION_BLACK, "{B}"),
        (CIRCLE_OF_PROTECTION_BLUE, "{U}"),
        (CIRCLE_OF_PROTECTION_GREEN, "{G}"),
    ] {
        assert_eq!(
            circle_against(circle.clone(), blast(cost)),
            20,
            "{circle} against {cost}"
        );
        assert_eq!(
            circle_against(circle.clone(), blast("{R}")),
            17,
            "{circle} against red"
        );
    }
}

#[test]
fn circle_of_protection_artifacts_prevents_an_artifacts_damage() {
    let rod = || {
        CardDefinition::artifact(OracleId::new("test-rod"), "Test Rod", "{0}").with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::any_target()],
                Effect::damage(3, 0),
            )
            .with_text("{T}: Test Rod deals 3 damage to any target."),
        )
    };
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CIRCLE_OF_PROTECTION_ARTIFACTS])
        .permanent(P1, rod())
        .mana(P0, ManaType::White, 2)
        .build();
    let rod = s.find_on_battlefield_named(P1, "Test Rod").unwrap();
    let s = activate(&s, P1, rod, 0, vec![Target::Player(P0)], Payment::default()).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let circle = s
        .find_on_battlefield(P0, &CIRCLE_OF_PROTECTION_ARTIFACTS)
        .unwrap();
    let s = resolve_top(&activate(&s, P0, circle, 0, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 20);
    // A nonartifact source isn't prevented.
    assert_eq!(
        circle_against(CIRCLE_OF_PROTECTION_ARTIFACTS, blast("{R}")),
        17
    );
}

#[test]
fn circle_of_protection_white_prevents_a_white_source() {
    assert_eq!(circle_against(CIRCLE_OF_PROTECTION_WHITE, blast("{R}")), 17);
    // The Circle is a white source too, so P0 picks the white spell.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CIRCLE_OF_PROTECTION_WHITE])
        .card_in_hand(P1, blast("{W}"))
        .mana(P1, ManaType::White, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let card = s.player(P1).hand[0];
    let s = cast_from(&s, P1, card, vec![Target::Player(P0)], Payment::from_pool()).unwrap();
    let spell = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P1));
    let circle = s
        .find_on_battlefield(P0, &CIRCLE_OF_PROTECTION_WHITE)
        .unwrap();
    let s = resolve_top(&activate(&s, P0, circle, 0, vec![], Payment::from_pool()).unwrap());
    let s = choose(&s, P0, vec![spell]);
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).life, 20);
}

/// A `{0}` instant: "Destroy target creature."
fn test_destroy() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-destroy"), "Test Destroy", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    )
}

#[test]
fn cleansing_nova_destroys_creatures_or_artifacts_and_enchantments() {
    let relic = || CardDefinition::artifact(OracleId::new("test-relic"), "Test Relic", "{1}");
    let board = || {
        Scenario::new()
            .battlefield(P0, &[SAVANNAH_LIONS])
            .battlefield(P1, &[BEAR_CUB, ANGELIC_CHORUS])
            .permanent(P1, relic())
            .hand(P0, &[CLEANSING_NOVA])
            .mana(P0, ManaType::White, 5)
            .build()
    };
    let s = resolve_top(&cast_mode(
        &board(),
        P0,
        &CLEANSING_NOVA,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &ANGELIC_CHORUS).is_some());
    assert!(s.find_on_battlefield_named(P1, "Test Relic").is_some());

    let s = resolve_top(&cast_mode(
        &board(),
        P0,
        &CLEANSING_NOVA,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &ANGELIC_CHORUS).is_none());
    assert!(s.find_on_battlefield_named(P1, "Test Relic").is_none());
}

#[test]
fn cleric_of_the_forward_order_counts_every_cleric_of_the_forward_order() {
    let s = Scenario::new()
        .battlefield(P0, &[CLERIC_OF_THE_FORWARD_ORDER, SAVANNAH_LIONS])
        .hand(P0, &[CLERIC_OF_THE_FORWARD_ORDER])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLERIC_OF_THE_FORWARD_ORDER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // Two named Clerics: 2 life for each.
    assert_eq!(s.player(P0).life, 24);
}

#[test]
fn keyword_creatures_of_the_c_and_d_white_cards() {
    for (card, keywords, pt) in [
        (
            CLOUD_CRUSADER,
            vec![Keyword::Flying, Keyword::FirstStrike],
            (2, 3),
        ),
        (CONCORDIA_PEGASUS, vec![Keyword::Flying], (1, 3)),
        (
            DAWNSTRIKE_PALADIN,
            vec![Keyword::Vigilance, Keyword::Lifelink],
            (2, 4),
        ),
        (DAYBREAK_CHAPLAIN, vec![Keyword::Lifelink], (1, 3)),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .build();
        let id = s.find_on_battlefield(P0, &card).unwrap();
        for k in keywords {
            assert!(s.has_keyword(id, k), "{card} has {k:?}");
        }
        assert_eq!((s.power(id), s.toughness(id)), (Some(pt.0), Some(pt.1)));
    }
}

#[test]
fn cloudchaser_eagle_destroys_an_enchantment_as_it_enters() {
    let s = Scenario::new()
        .battlefield(P1, &[ANGELIC_CHORUS])
        .hand(P0, &[CLOUDCHASER_EAGLE])
        .mana(P0, ManaType::White, 4)
        .build();
    let chorus = s.find_on_battlefield(P1, &ANGELIC_CHORUS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLOUDCHASER_EAGLE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(chorus)]));
    assert!(s.find_on_battlefield(P1, &ANGELIC_CHORUS).is_none());
    let eagle = s.find_on_battlefield(P0, &CLOUDCHASER_EAGLE).unwrap();
    assert!(s.has_keyword(eagle, Keyword::Flying));
}

/// P1 attacks P0 with Savannah Lions and passes: P0 has priority in the
/// declare attackers step.
fn lions_attack_p0(s: Scenario) -> (GameState, ObjectId) {
    let s = s
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[SAVANNAH_LIONS])
        .unknown_library(P1, 3)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = attack(&s, P1, &[lions], P0);
    (act(&s, GameAction::pass(P1)), lions)
}

#[test]
fn condemn_puts_an_attacker_on_the_bottom_and_its_controller_gains_life() {
    let (s, lions) = lions_attack_p0(Scenario::new().hand(P0, &[CONDEMN]).mana(
        P0,
        ManaType::White,
        1,
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONDEMN,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    let bottom = *s.player(P1).library.last().unwrap();
    assert_eq!(
        s.object(bottom).unwrap().card.oracle_id.as_ref(),
        Some(&SAVANNAH_LIONS)
    );
    assert_eq!(s.player(P1).library.len(), 4);
    // Savannah Lions' toughness is 1.
    assert_eq!(s.player(P1).life, 21);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn condemn_needs_an_attacking_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[CONDEMN])
        .mana(P0, ManaType::White, 1)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &CONDEMN,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn congregate_gains_two_life_per_creature_on_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, BEAR_CUB])
        .battlefield(P1, &[DRUDGE_SKELETONS])
        .hand(P0, &[CONGREGATE])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONGREGATE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 26);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn constricting_sliver_exiles_until_the_sliver_leaves() {
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[CONSTRICTING_SLIVER])
        .card_in_hand(P0, test_destroy())
        .mana(P0, ManaType::White, 6)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONSTRICTING_SLIVER,
        vec![],
        Payment::from_pool(),
    ));
    // The Sliver has the ability it grants to Slivers you control.
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(lions)]));
    let s = option(&s, P0, 1);
    exiled(&s, &SAVANNAH_LIONS);
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());

    let sliver = s.find_on_battlefield(P0, &CONSTRICTING_SLIVER).unwrap();
    let destroy = s
        .player(P0)
        .hand
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Test Destroy")
        .unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            destroy,
            vec![Target::Object(sliver)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
}

#[test]
fn conversion_makes_mountains_plains_and_asks_for_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[CONVERSION, MOUNTAIN])
        .battlefield(P1, &[MOUNTAIN])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    for p in [P0, P1] {
        let mountain = s.find_on_battlefield(p, &MOUNTAIN).unwrap();
        let c = s.characteristics(mountain).unwrap();
        assert!(c.has_subtype("Plains"));
        assert!(!c.has_subtype("Mountain"));
    }
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let tapped = activate(&s, P0, mountain, 0, vec![], Payment::default()).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::White), 1);
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::Red), 0);

    // P0's next upkeep: declining the {W}{W} sacrifices it.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0
            && s.turn.number > 1
            && (s.pending.is_some() || !s.stack.is_empty())
    });
    let s = if s.pending.is_none() {
        resolve_top(&s)
    } else {
        s
    };
    let s = pay(&s, P0, None);
    assert!(s.find_on_battlefield(P0, &CONVERSION).is_none());
}

#[test]
fn court_cleric_gets_bigger_with_an_ajani() {
    let s = Scenario::new().battlefield(P0, &[COURT_CLERIC]).build();
    let cleric = s.find_on_battlefield(P0, &COURT_CLERIC).unwrap();
    assert!(s.has_keyword(cleric, Keyword::Lifelink));
    assert_eq!((s.power(cleric), s.toughness(cleric)), (Some(1), Some(1)));
    let s = Scenario::new()
        .battlefield(P0, &[COURT_CLERIC, AJANI_WISE_COUNSELOR])
        .build();
    let cleric = s.find_on_battlefield(P0, &COURT_CLERIC).unwrap();
    assert_eq!((s.power(cleric), s.toughness(cleric)), (Some(2), Some(2)));
}

#[test]
fn crossbow_infantry_and_davenant_archer_shoot_attackers() {
    for archer in [CROSSBOW_INFANTRY, DAVENANT_ARCHER] {
        let (s, lions) =
            lions_attack_p0(Scenario::new().battlefield(P0, std::slice::from_ref(&archer)));
        let id = s.find_on_battlefield(P0, &archer).unwrap();
        // Only an attacking or blocking creature can be targeted.
        assert!(activate(&s, P0, id, 0, vec![Target::Object(id)], Payment::default()).is_err());
        let s = resolve_top(
            &activate(
                &s,
                P0,
                id,
                0,
                vec![Target::Object(lions)],
                Payment::default(),
            )
            .unwrap(),
        );
        assert!(
            s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none(),
            "{archer}"
        );
    }
}

#[test]
fn crusade_pumps_every_white_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[CRUSADE, SAVANNAH_LIONS])
        .battlefield(P1, &[SAVANNAH_LIONS, BEAR_CUB])
        .build();
    for p in [P0, P1] {
        let lions = s.find_on_battlefield(p, &SAVANNAH_LIONS).unwrap();
        assert_eq!((s.power(lions), s.toughness(lions)), (Some(3), Some(2)));
    }
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(2), Some(2)));
}

#[test]
fn daraja_griffin_sacrifices_to_destroy_a_black_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[DARAJA_GRIFFIN])
        .battlefield(P1, &[DRUDGE_SKELETONS, BEAR_CUB])
        .build();
    let griffin = s.find_on_battlefield(P0, &DARAJA_GRIFFIN).unwrap();
    assert!(s.has_keyword(griffin, Keyword::Flying));
    let skeletons = s.find_on_battlefield(P1, &DRUDGE_SKELETONS).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, griffin, "Sacrifice");
    assert!(
        activate(
            &s,
            P0,
            griffin,
            i,
            vec![Target::Object(bear)],
            Payment::default()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            griffin,
            i,
            vec![Target::Object(skeletons)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &DARAJA_GRIFFIN).is_none());
    assert!(s.find_on_battlefield(P1, &DRUDGE_SKELETONS).is_none());
}

#[test]
fn dauntless_river_marshal_grows_with_an_island_and_taps() {
    let s = Scenario::new()
        .battlefield(P0, &[DAUNTLESS_RIVER_MARSHAL])
        .build();
    let marshal = s.find_on_battlefield(P0, &DAUNTLESS_RIVER_MARSHAL).unwrap();
    assert_eq!((s.power(marshal), s.toughness(marshal)), (Some(2), Some(1)));
    let s = Scenario::new()
        .battlefield(P0, &[DAUNTLESS_RIVER_MARSHAL, ISLAND])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::White, 3)
        .build();
    let marshal = s.find_on_battlefield(P0, &DAUNTLESS_RIVER_MARSHAL).unwrap();
    assert_eq!((s.power(marshal), s.toughness(marshal)), (Some(3), Some(2)));
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let i = ability_index(&s, marshal, "Tap target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            marshal,
            i,
            vec![Target::Object(lions)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(lions).unwrap().tapped);
}

#[test]
fn dawning_angel_gains_four_life_as_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[DAWNING_ANGEL])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &DAWNING_ANGEL, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 24);
    let angel = s.find_on_battlefield(P0, &DAWNING_ANGEL).unwrap();
    assert!(s.has_keyword(angel, Keyword::Flying));
}

#[test]
fn daybreak_charger_pumps_a_creature_as_it_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[DAYBREAK_CHARGER])
        .mana(P0, ManaType::White, 2)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DAYBREAK_CHARGER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(lions)]));
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(4), Some(1)));
}

#[test]
fn death_speakers_has_protection_from_black() {
    let s = Scenario::new()
        .battlefield(P1, &[DEATH_SPEAKERS])
        .hand(P0, &[HEROS_DOWNFALL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let speakers = s.find_on_battlefield(P1, &DEATH_SPEAKERS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &HEROS_DOWNFALL,
            vec![Target::Object(speakers)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Death Ward … Ephemeral Shields -------------------------------

fn test_relic(cost: &str) -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-relic"), "Test Relic", cost)
}

#[test]
fn death_ward_regenerates_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[DEATH_WARD])
        .card_in_hand(P0, test_destroy())
        .mana(P0, ManaType::White, 1)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEATH_WARD,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    let destroy = s.find_in_hand(P0, &OracleId::new("test-destroy")).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            destroy,
            vec![Target::Object(lions)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.object(lions).unwrap().tapped, "regenerated: tapped");
    assert_eq!(s.find_on_battlefield(P0, &SAVANNAH_LIONS), Some(lions));
}

#[test]
fn defiant_strike_pumps_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[DEFIANT_STRIKE])
        .library(P0, &[PLAINS])
        .mana(P0, ManaType::White, 1)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEFIANT_STRIKE,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(3), Some(1)));
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
}

#[test]
fn demystify_destroys_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P1, &[ANGELIC_CHORUS, SAVANNAH_LIONS])
        .hand(P0, &[DEMYSTIFY])
        .mana(P0, ManaType::White, 1)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DEMYSTIFY,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err(),
        "only an enchantment"
    );
    let chorus = s.find_on_battlefield(P1, &ANGELIC_CHORUS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEMYSTIFY,
        vec![Target::Object(chorus)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &ANGELIC_CHORUS).is_none());
}

#[test]
fn devouring_light_convokes_and_exiles_an_attacker() {
    let (s, lions) = lions_attack_p0(
        Scenario::new()
            .battlefield(P0, &[ELITE_VANGUARD, EAGER_CADET])
            .hand(P0, &[DEVOURING_LIGHT])
            .mana(P0, ManaType::White, 1),
    );
    let convoked = Payment {
        additional: vec![AdditionalCost::Convoke(vec![
            s.find_on_battlefield(P0, &ELITE_VANGUARD).unwrap(),
            s.find_on_battlefield(P0, &EAGER_CADET).unwrap(),
        ])],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEVOURING_LIGHT,
        vec![Target::Object(lions)],
        convoked,
    ));
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&SAVANNAH_LIONS))
    );
}

#[test]
fn devouring_light_needs_an_attacking_or_blocking_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[DEVOURING_LIGHT])
        .mana(P0, ManaType::White, 3)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DEVOURING_LIGHT,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn devout_invocation_makes_an_angel_per_creature_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, ELITE_VANGUARD, EAGER_CADET])
        .hand(P0, &[DEVOUT_INVOCATION])
        .mana(P0, ManaType::White, 7)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let vanguard = s.find_on_battlefield(P0, &ELITE_VANGUARD).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEVOUT_INVOCATION,
        vec![],
        Payment::from_pool(),
    ));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::TapAnyNumber { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a tap choice, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 3);
    let s = choose(&s, P0, vec![lions, vanguard]);
    assert!(s.object(lions).unwrap().tapped);
    let angels = tokens_named(&s, P0, "Angel Token");
    assert_eq!(angels.len(), 2);
    assert!(s.has_keyword(angels[0], Keyword::Flying));
    assert_eq!(
        (s.power(angels[0]), s.toughness(angels[0])),
        (Some(4), Some(4))
    );
}

#[test]
fn divine_favor_gains_three_life_and_gives_plus_one_plus_three() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[DIVINE_FAVOR])
        .mana(P0, ManaType::White, 2)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIVINE_FAVOR,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(3), Some(4)));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
}

#[test]
fn divine_offering_destroys_an_artifact_and_gains_its_mana_value() {
    let s = Scenario::new()
        .permanent(P1, test_relic("{3}"))
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[DIVINE_OFFERING])
        .mana(P0, ManaType::White, 2)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DIVINE_OFFERING,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err(),
        "only an artifact"
    );
    let relic = s
        .find_on_battlefield(P1, &OracleId::new("test-relic"))
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIVINE_OFFERING,
        vec![Target::Object(relic)],
        Payment::from_pool(),
    ));
    assert!(!s.permanents().any(|o| o.id == relic));
    assert_eq!(s.player(P0).life, 23);
}

#[test]
fn divine_transformation_gives_plus_three_plus_three() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[DIVINE_TRANSFORMATION])
        .mana(P0, ManaType::White, 4)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIVINE_TRANSFORMATION,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(5), Some(4)));
}

#[test]
fn divine_verdict_destroys_an_attacker() {
    let (s, lions) = lions_attack_p0(Scenario::new().hand(P0, &[DIVINE_VERDICT]).mana(
        P0,
        ManaType::White,
        4,
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIVINE_VERDICT,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
}

#[test]
fn keyword_creatures_of_the_d_and_e_white_cards() {
    for (card, keywords, pt) in [
        (
            DIVING_GRIFFIN,
            vec![Keyword::Flying, Keyword::Vigilance],
            (2, 2),
        ),
        (EAGER_CADET, vec![], (1, 1)),
        (
            EAGLE_OF_THE_WATCH,
            vec![Keyword::Flying, Keyword::Vigilance],
            (2, 1),
        ),
        (
            EKUNDU_GRIFFIN,
            vec![Keyword::Flying, Keyword::FirstStrike],
            (2, 2),
        ),
        (ELITE_VANGUARD, vec![], (2, 1)),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .build();
        let id = s.find_on_battlefield(P0, &card).unwrap();
        for k in keywords {
            assert!(s.has_keyword(id, k), "{card} has {k:?}");
        }
        assert_eq!((s.power(id), s.toughness(id)), (Some(pt.0), Some(pt.1)));
    }
}

#[test]
fn dub_makes_a_first_striking_knight() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[DUB])
        .mana(P0, ManaType::White, 3)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DUB,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(4), Some(3)));
    assert!(s.has_keyword(lions, Keyword::FirstStrike));
    let c = s.characteristics(lions).unwrap();
    assert!(c.has_subtype("Knight") && c.has_subtype("Cat"));
}

#[test]
fn dust_to_dust_exiles_two_artifacts() {
    let s = Scenario::new()
        .permanent(P1, test_relic("{1}"))
        .permanent(P1, test_relic("{2}"))
        .battlefield(P1, &[RAVENOUS_AMULET])
        .hand(P0, &[DUST_TO_DUST])
        .mana(P0, ManaType::White, 3)
        .build();
    let relics: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Test Relic")
        .map(|o| o.id)
        .collect();
    let one = vec![Target::Object(relics[0])];
    assert!(
        try_cast(&s, P0, &DUST_TO_DUST, one, Payment::from_pool()).is_err(),
        "exactly two targets"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &DUST_TO_DUST,
        relics.iter().map(|r| Target::Object(*r)).collect(),
        Payment::from_pool(),
    ));
    assert_eq!(s.exile.len(), 2);
    assert!(s.find_on_battlefield(P1, &RAVENOUS_AMULET).is_some());
}

#[test]
fn dwarven_priest_gains_a_life_per_creature_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, ELITE_VANGUARD])
        .battlefield(P1, &[EAGER_CADET])
        .hand(P0, &[DWARVEN_PRIEST])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &DWARVEN_PRIEST, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    // The two creatures and the priest itself.
    assert_eq!(s.player(P0).life, 23);
}

/// P1 attacks P0 with Savannah Lions and P0 blocks with `blocker`; returns
/// the state after the block with its triggers waiting.
fn p0_blocks_lions(sc: Scenario, blocker: &OracleId) -> (GameState, ObjectId, ObjectId) {
    let (s, lions) = lions_attack_p0(sc);
    let s = to_declare_blockers(&s);
    let b = s.find_on_battlefield(P0, blocker).unwrap();
    (block(&s, P0, b, lions), b, lions)
}

#[test]
fn elder_land_wurm_loses_defender_when_it_blocks() {
    let s = Scenario::new().battlefield(P0, &[ELDER_LAND_WURM]).build();
    let wurm = s.find_on_battlefield(P0, &ELDER_LAND_WURM).unwrap();
    assert!(s.has_keyword(wurm, Keyword::Defender));
    assert!(s.has_keyword(wurm, Keyword::Trample));
    let (s, wurm, _) = p0_blocks_lions(
        Scenario::new().battlefield(P0, &[ELDER_LAND_WURM]),
        &ELDER_LAND_WURM,
    );
    let s = resolve_top(&s);
    assert!(!s.has_keyword(wurm, Keyword::Defender));
    assert!(s.has_keyword(wurm, Keyword::Trample));
    // For as long as it stays: still gone on a later turn.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(!s.has_keyword(wurm, Keyword::Defender));
}

#[test]
fn elite_archers_shoot_an_attacker_for_three() {
    let (s, lions) = lions_attack_p0(Scenario::new().battlefield(P0, &[ELITE_ARCHERS]));
    let archers = s.find_on_battlefield(P0, &ELITE_ARCHERS).unwrap();
    assert!(
        activate(
            &s,
            P0,
            archers,
            0,
            vec![Target::Object(archers)],
            Payment::default()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            archers,
            0,
            vec![Target::Object(lions)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert!(s.object(archers).unwrap().tapped);
}

#[test]
fn elite_javelineer_deals_one_damage_to_an_attacker_when_it_blocks() {
    let (s, _, lions) = p0_blocks_lions(
        Scenario::new().battlefield(P0, &[ELITE_JAVELINEER]),
        &ELITE_JAVELINEER,
    );
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(lions)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
}

#[test]
fn enlightened_ascetic_may_destroy_an_enchantment() {
    for (answer, destroyed) in [(1, true), (0, false)] {
        let s = Scenario::new()
            .battlefield(P1, &[ANGELIC_CHORUS])
            .hand(P0, &[ENLIGHTENED_ASCETIC])
            .mana(P0, ManaType::White, 2)
            .build();
        let chorus = s.find_on_battlefield(P1, &ANGELIC_CHORUS).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &ENLIGHTENED_ASCETIC,
            vec![],
            Payment::from_pool(),
        ));
        let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            choose_targets(&s, P0, vec![Target::Object(chorus)])
        } else {
            s
        };
        let s = option(&resolve_top(&s), P0, answer);
        assert_eq!(
            s.find_on_battlefield(P1, &ANGELIC_CHORUS).is_none(),
            destroyed
        );
    }
}

#[test]
fn enlightened_tutor_puts_an_artifact_or_enchantment_on_top() {
    let s = Scenario::new()
        .hand(P0, &[ENLIGHTENED_TUTOR])
        .library(
            P0,
            &[SAVANNAH_LIONS, RAVENOUS_AMULET, PLAINS, ANGELIC_CHORUS],
        )
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ENLIGHTENED_TUTOR,
        vec![],
        Payment::from_pool(),
    ));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a search, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 2, "the artifact and the enchantment");
    let chorus = find_in_library(&s, P0, &ANGELIC_CHORUS).unwrap();
    let s = choose(&s, P0, vec![chorus]);
    let top = s.player(P0).library[0];
    assert_eq!(
        s.object(top).unwrap().card.oracle_id.as_ref(),
        Some(&ANGELIC_CHORUS)
    );
    assert_eq!(s.player(P0).library.len(), 4);
}

#[test]
fn ephemeral_shields_makes_a_creature_indestructible() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, EAGER_CADET])
        .hand(P0, &[EPHEMERAL_SHIELDS])
        .card_in_hand(P0, test_destroy())
        .mana(P0, ManaType::White, 1)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let cadet = s.find_on_battlefield(P0, &EAGER_CADET).unwrap();
    let convoked = Payment {
        additional: vec![AdditionalCost::Convoke(vec![cadet])],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(
        &s,
        P0,
        &EPHEMERAL_SHIELDS,
        vec![Target::Object(lions)],
        convoked,
    ));
    assert!(s.object(cadet).unwrap().tapped);
    assert!(s.has_keyword(lions, Keyword::Indestructible));
    let destroy = s.find_in_hand(P0, &OracleId::new("test-destroy")).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            destroy,
            vec![Target::Object(lions)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.find_on_battlefield(P0, &SAVANNAH_LIONS), Some(lions));
}

// ----- Erase … Gideon Jura ------------------------------------------

#[test]
fn erase_exiles_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P1, &[ANGELIC_CHORUS, SAVANNAH_LIONS])
        .hand(P0, &[ERASE])
        .mana(P0, ManaType::White, 1)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ERASE,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
    let chorus = s.find_on_battlefield(P1, &ANGELIC_CHORUS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ERASE,
        vec![Target::Object(chorus)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &ANGELIC_CHORUS).is_none());
    assert_eq!(s.exile.len(), 1);
}

#[test]
fn eternal_isolation_bottoms_a_creature_with_power_four_or_greater() {
    let s = Scenario::new()
        .battlefield(P1, &[ELDER_LAND_WURM, SAVANNAH_LIONS])
        .unknown_library(P1, 2)
        .hand(P0, &[ETERNAL_ISOLATION])
        .mana(P0, ManaType::White, 2)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ETERNAL_ISOLATION,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err(),
        "power 2"
    );
    let wurm = s.find_on_battlefield(P1, &ELDER_LAND_WURM).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ETERNAL_ISOLATION,
        vec![Target::Object(wurm)],
        Payment::from_pool(),
    ));
    let bottom = *s.player(P1).library.last().unwrap();
    assert_eq!(
        s.object(bottom).unwrap().card.oracle_id.as_ref(),
        Some(&ELDER_LAND_WURM)
    );
}

#[test]
fn ethereal_champion_pays_life_to_prevent_damage_to_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[ETHEREAL_CHAMPION])
        .card_in_hand(P0, blast("{0}"))
        .build();
    let champion = s.find_on_battlefield(P0, &ETHEREAL_CHAMPION).unwrap();
    let shield = |s: &GameState| {
        resolve_top(&activate(s, P0, champion, 0, vec![], Payment::default()).unwrap())
    };
    let s = shield(&shield(&s));
    assert_eq!(s.player(P0).life, 18);
    let blast = s.player(P0).hand[0];
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            blast,
            vec![Target::Object(champion)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(champion).unwrap().damage, 1);
}

#[test]
fn excommunicate_puts_a_creature_on_top_of_its_owners_library() {
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS])
        .unknown_library(P1, 2)
        .hand(P0, &[EXCOMMUNICATE])
        .mana(P0, ManaType::White, 3)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EXCOMMUNICATE,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    let top = s.player(P1).library[0];
    assert_eq!(
        s.object(top).unwrap().card.oracle_id.as_ref(),
        Some(&SAVANNAH_LIONS)
    );
}

#[test]
fn exile_exiles_a_nonwhite_attacker_and_gains_its_toughness() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[DWARVEN_PRIEST, SAVANNAH_LIONS])
        .permanent(
            P1,
            CardDefinition::creature(
                OracleId::new("test-ogre"),
                "Test Ogre",
                "{2}{R}",
                &["Ogre"],
                3,
                3,
            ),
        )
        .unknown_library(P1, 3)
        .hand(P0, &[EXILE])
        .mana(P0, ManaType::White, 3)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let ogre = s
        .find_on_battlefield(P1, &OracleId::new("test-ogre"))
        .unwrap();
    let priest = s.find_on_battlefield(P1, &DWARVEN_PRIEST).unwrap();
    let s = attack(&s, P1, &[lions, ogre], P0);
    let s = act(&s, GameAction::pass(P1));
    for (bad, why) in [(lions, "white"), (priest, "not attacking")] {
        assert!(
            try_cast(
                &s,
                P0,
                &EXILE,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err(),
            "{why}"
        );
    }
    let s = resolve_top(&cast(
        &s,
        P0,
        &EXILE,
        vec![Target::Object(ogre)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P1, &OracleId::new("test-ogre"))
            .is_none()
    );
    assert_eq!(s.player(P0).life, 23);
}

#[test]
fn faiths_fetters_gains_four_life_as_it_enters() {
    let s = Scenario::new()
        .battlefield(P1, &[ELITE_ARCHERS])
        .hand(P0, &[FAITHS_FETTERS])
        .mana(P0, ManaType::White, 4)
        .build();
    let archers = s.find_on_battlefield(P1, &ELITE_ARCHERS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FAITHS_FETTERS,
        vec![Target::Object(archers)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 24);
}

#[test]
fn faiths_fetters_stops_attacks_blocks_and_non_mana_abilities() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[ELITE_ARCHERS, PLAINS])
        .attached(P0, &FAITHS_FETTERS, P1, &ELITE_ARCHERS)
        .attached(P0, &FAITHS_FETTERS, P1, &PLAINS)
        .build();
    let archers = s.find_on_battlefield(P1, &ELITE_ARCHERS).unwrap();
    assert!(try_attack(&s, P1, &[archers], P0).is_err());
    let s = attack(&s, P1, &[], P0);
    assert!(
        activate(
            &s,
            P1,
            archers,
            0,
            vec![Target::Object(archers)],
            Payment::default()
        )
        .is_err()
    );
    // A mana ability still works.
    let plains = s.find_on_battlefield(P1, &PLAINS).unwrap();
    let s = activate(&s, P1, plains, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P1).mana_pool.total(), 1);
}

#[test]
fn faiths_reward_returns_permanents_that_died_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .graveyard(P0, &[ELITE_VANGUARD])
        .card_in_hand(P0, test_destroy())
        .hand(P0, &[FAITHS_REWARD])
        .mana(P0, ManaType::White, 4)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let destroy = s.find_in_hand(P0, &OracleId::new("test-destroy")).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            destroy,
            vec![Target::Object(lions)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_none());
    let s = resolve_top(&cast(&s, P0, &FAITHS_REWARD, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield(P0, &ELITE_VANGUARD).is_none());
    assert!(s.find_in_graveyard(P0, &ELITE_VANGUARD).is_some());
}

#[test]
fn falconer_adept_makes_an_attacking_bird() {
    let s = Scenario::new().battlefield(P0, &[FALCONER_ADEPT]).build();
    let adept = s.find_on_battlefield(P0, &FALCONER_ADEPT).unwrap();
    let s = resolve_top(&attack_with(&s, &[adept]));
    let birds = tokens_named(&s, P0, "Bird Token");
    assert_eq!(birds.len(), 1);
    let bird = s.object(birds[0]).unwrap();
    assert!(bird.tapped && bird.is_attacking());
    assert!(s.has_keyword(birds[0], Keyword::Flying));
}

#[test]
fn farmstead_lets_the_lands_controller_pay_for_a_life() {
    let start = || {
        Scenario::new()
            .battlefield(P0, &[PLAINS, PLAINS, PLAINS])
            .attached(P0, &FARMSTEAD, P0, &PLAINS)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .active_player(P1)
            .turn(2)
            .step(Step::End)
            .build()
    };
    let at_upkeep = |s: &GameState| {
        advance_until(s, |s| {
            matches!(
                s.pending,
                Some(Decision::EffectChoice {
                    choice: EffectChoice::PayCost { .. },
                    ..
                })
            )
        })
    };
    let s = at_upkeep(&start());
    assert_eq!(s.turn.active_player, P0);
    let enchanted = s
        .object(s.find_on_battlefield(P0, &FARMSTEAD).unwrap())
        .unwrap()
        .attached_to;
    let plains: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.oracle_id.as_ref() == Some(&PLAINS) && Some(o.id) != enchanted)
        .map(|o| o.id)
        .collect();
    let paid = pay(&s, P0, Some(Payment::tap(&plains)));
    assert_eq!(paid.player(P0).life, 21);
    let declined = pay(&at_upkeep(&start()), P0, None);
    assert_eq!(declined.player(P0).life, 20);
}

#[test]
fn feat_of_resistance_adds_a_counter_and_protection_from_a_color() {
    let red = Color::ALL.iter().position(|c| *c == Color::Red).unwrap();
    let s = p1_can_bolt(
        Scenario::new()
            .battlefield(P0, &[SAVANNAH_LIONS])
            .hand(P0, &[FEAT_OF_RESISTANCE])
            .mana(P0, ManaType::White, 2),
    );
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let (s, _) = p1_bolts(&s, Target::Object(lions));
    let s = cast(
        &s,
        P0,
        &FEAT_OF_RESISTANCE,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    );
    let s = option(&resolve_top(&s), P0, red);
    assert_eq!(plus_counters(&s, lions), 1);
    let s = settle(&s);
    // The bolt's target became illegal: it does nothing.
    assert_eq!(s.find_on_battlefield(P0, &SAVANNAH_LIONS), Some(lions));
    assert_eq!(s.object(lions).unwrap().damage, 0);
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(3), Some(2)));
}

#[test]
fn fencing_ace_has_double_strike() {
    let s = Scenario::new().battlefield(P0, &[FENCING_ACE]).build();
    let ace = s.find_on_battlefield(P0, &FENCING_ACE).unwrap();
    assert!(s.has_keyword(ace, Keyword::DoubleStrike));
}

#[test]
fn field_marshal_pumps_every_other_soldier() {
    let s = Scenario::new()
        .battlefield(P0, &[FIELD_MARSHAL, ELITE_VANGUARD, SAVANNAH_LIONS])
        .battlefield(P1, &[EAGER_CADET])
        .build();
    let marshal = s.find_on_battlefield(P0, &FIELD_MARSHAL).unwrap();
    let vanguard = s.find_on_battlefield(P0, &ELITE_VANGUARD).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let cadet = s.find_on_battlefield(P1, &EAGER_CADET).unwrap();
    assert_eq!(
        (s.power(vanguard), s.toughness(vanguard)),
        (Some(3), Some(2))
    );
    assert!(s.has_keyword(vanguard, Keyword::FirstStrike));
    assert_eq!((s.power(cadet), s.toughness(cadet)), (Some(2), Some(2)));
    assert!(s.has_keyword(cadet, Keyword::FirstStrike), "any Soldier");
    assert_eq!(s.power(lions), Some(2));
    assert!(!s.has_keyword(lions, Keyword::FirstStrike));
    assert_eq!(s.power(marshal), Some(2), "other");
    assert!(!s.has_keyword(marshal, Keyword::FirstStrike));
}

#[test]
fn first_response_makes_a_soldier_if_you_lost_life_last_turn() {
    for lost_life in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[FIRST_RESPONSE])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 1)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .active_player(P1)
            .turn(2)
            .step(Step::End)
            .build();
        let s = if lost_life {
            resolve_top(&cast(
                &s,
                P1,
                &LIGHTNING_BOLT,
                vec![Target::Player(P0)],
                Payment::from_pool(),
            ))
        } else {
            s
        };
        let s = advance_until(&s, |s| {
            s.turn.number == 3 && s.turn.step == Step::Upkeep && s.priority.is_some()
        });
        assert_eq!(
            s.stack.len(),
            usize::from(lost_life),
            "lost life: {lost_life}"
        );
        let s = settle(&s);
        assert_eq!(
            tokens_named(&s, P0, "Soldier Token").len(),
            usize::from(lost_life)
        );
    }
}

#[test]
fn fortify_pumps_your_creatures_power_or_toughness() {
    for (mode, pt) in [(0, (4, 1)), (1, (2, 3))] {
        let s = Scenario::new()
            .battlefield(P0, &[SAVANNAH_LIONS])
            .battlefield(P1, &[EAGER_CADET])
            .hand(P0, &[FORTIFY])
            .mana(P0, ManaType::White, 3)
            .build();
        let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
        let cadet = s.find_on_battlefield(P1, &EAGER_CADET).unwrap();
        let s = resolve_top(&cast_mode(
            &s,
            P0,
            &FORTIFY,
            vec![],
            Payment::from_pool(),
            Some(mode),
        ));
        assert_eq!(
            (s.power(lions), s.toughness(lions)),
            (Some(pt.0), Some(pt.1))
        );
        assert_eq!((s.power(cadet), s.toughness(cadet)), (Some(1), Some(1)));
    }
}

#[test]
fn gale_swooper_gives_a_creature_flying_as_it_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[GALE_SWOOPER])
        .mana(P0, ManaType::White, 4)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(&s, P0, &GALE_SWOOPER, vec![], Payment::from_pool()));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(lions)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert!(s.has_keyword(lions, Keyword::Flying));
    let swooper = s.find_on_battlefield(P0, &GALE_SWOOPER).unwrap();
    assert!(s.has_keyword(swooper, Keyword::Flying));
}

#[test]
fn gallant_cavalry_makes_a_knight() {
    let s = Scenario::new()
        .hand(P0, &[GALLANT_CAVALRY])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &GALLANT_CAVALRY,
        vec![],
        Payment::from_pool(),
    )));
    let cavalry = s.find_on_battlefield(P0, &GALLANT_CAVALRY).unwrap();
    assert!(s.has_keyword(cavalry, Keyword::Vigilance));
    let knights = tokens_named(&s, P0, "Knight Token");
    assert_eq!(knights.len(), 1);
    assert!(s.has_keyword(knights[0], Keyword::Vigilance));
    assert_eq!(
        (s.power(knights[0]), s.toughness(knights[0])),
        (Some(2), Some(2))
    );
}

#[test]
fn gauntlets_of_light_assigns_damage_by_toughness_and_untaps() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, PLAINS, PLAINS, PLAINS])
        .attached(P0, &GAUNTLETS_OF_LIGHT, P0, &SAVANNAH_LIONS)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(2), Some(3)));
    let s = hit_unblocked(&s, lions);
    assert_eq!(s.player(P1).life, 17);
    assert!(s.object(lions).unwrap().tapped);
    let plains: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.oracle_id.as_ref() == Some(&PLAINS))
        .map(|o| o.id)
        .collect();
    let i = ability_index(&s, lions, "Untap this creature");
    let s = resolve_top(&activate(&s, P0, lions, i, vec![], Payment::tap(&plains)).unwrap());
    assert!(!s.object(lions).unwrap().tapped);
}

#[test]
fn gerrards_wisdom_gains_two_life_per_card_in_hand() {
    let s = Scenario::new()
        .hand(P0, &[GERRARDS_WISDOM, PLAINS, PLAINS, SAVANNAH_LIONS])
        .hand(P1, &[PLAINS])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GERRARDS_WISDOM,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 26);
}

/// Gideon Jura +2: during the opponent's next turn their creatures,
/// including one they got after it resolved (611.2c), must attack him.
#[test]
fn gideon_jura_draws_every_attack_on_the_opponents_next_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[GIDEON_JURA])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let gideon = s.find_on_battlefield(P0, &GIDEON_JURA).unwrap();
    let plus = ability_index(&s, gideon, "attack Gideon Jura if able");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            gideon,
            plus,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS])
        .add_to(&s);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let declare = |attackers: &[(ObjectId, AttackTarget)]| {
        apply(
            &s,
            GameAction::declare_attackers(
                P1,
                attackers
                    .iter()
                    .map(|(attacker, target)| AttackDeclaration {
                        attacker: *attacker,
                        target: *target,
                    })
                    .collect(),
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    let at_gideon = AttackTarget::Planeswalker(gideon);
    assert!(declare(&[]).is_err(), "they must attack");
    assert!(declare(&[(bear, at_gideon)]).is_err(), "the Lions too");
    assert!(declare(&[(bear, at_gideon), (lions, AttackTarget::Player(P0))]).is_err());
    assert!(declare(&[(bear, at_gideon), (lions, at_gideon)]).is_ok());
}

/// Gideon Jura −2 destroys a tapped creature; 0 makes him a 6/6 creature
/// that's still a planeswalker, and damage to him is prevented.
#[test]
fn gideon_jura_destroys_tapped_creatures_and_becomes_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GIDEON_JURA])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let gideon = s.find_on_battlefield(P0, &GIDEON_JURA).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let minus = ability_index(&s, gideon, "Destroy target tapped creature");
    let destroyed = resolve_top(
        &activate(
            &s,
            P0,
            gideon,
            minus,
            vec![Target::Object(bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(destroyed.find_on_battlefield(P1, &BEAR_CUB).is_none());
    let zero = ability_index(&s, gideon, "becomes a 6/6");
    let s = resolve_top(&activate(&s, P0, gideon, zero, vec![], Payment::default()).unwrap());
    assert!(s.is_creature(gideon));
    assert_eq!((s.power(gideon), s.toughness(gideon)), (Some(6), Some(6)));
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(gideon)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(gideon).unwrap().counter(&CounterKind::Loyalty), 6);
    assert_eq!(s.object(gideon).unwrap().damage, 0);
}

#[test]
fn ghost_warden_pumps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GHOST_WARDEN])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let warden = s.find_on_battlefield(P0, &GHOST_WARDEN).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            warden,
            0,
            vec![Target::Object(lions)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(3), Some(2)));
    assert!(s.object(warden).unwrap().tapped);
}

#[test]
fn keyword_creatures_of_the_f_and_g_white_cards() {
    for (card, keywords, pt) in [
        (FOOT_SOLDIERS, vec![], (2, 4)),
        (GEIST_OF_THE_MOORS, vec![Keyword::Flying], (3, 1)),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .build();
        let id = s.find_on_battlefield(P0, &card).unwrap();
        for k in keywords {
            assert!(s.has_keyword(id, k), "{card} has {k:?}");
        }
        assert_eq!((s.power(id), s.toughness(id)), (Some(pt.0), Some(pt.1)));
    }
}

// ----- Gideon's Avenger … Haazda Officer ---------------------------

#[test]
fn gideons_lawkeeper_taps_a_creature_and_gideons_avenger_grows() {
    let s = Scenario::new()
        .battlefield(P0, &[GIDEONS_AVENGER, GIDEONS_LAWKEEPER])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .build();
    let avenger = s.find_on_battlefield(P0, &GIDEONS_AVENGER).unwrap();
    let lawkeeper = s.find_on_battlefield(P0, &GIDEONS_LAWKEEPER).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = activate(
        &s,
        P0,
        lawkeeper,
        0,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    )
    .unwrap();
    // The Lawkeeper tapping itself (a creature you control) triggers nothing.
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.object(bear).unwrap().tapped);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, avenger), 1);
}

#[test]
fn gideons_phalanx_makes_four_knights_indestructible_with_spell_mastery() {
    for (graveyard, indestructible) in [(vec![SHOCK, LIGHTNING_BOLT], true), (vec![SHOCK], false)] {
        let s = Scenario::new()
            .battlefield(P0, &[SAVANNAH_LIONS])
            .graveyard(P0, &graveyard)
            .hand(P0, &[GIDEONS_PHALANX])
            .mana(P0, ManaType::White, 7)
            .build();
        let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &GIDEONS_PHALANX,
            vec![],
            Payment::from_pool(),
        ));
        let knights = tokens_named(&s, P0, "Knight Token");
        assert_eq!(knights.len(), 4);
        assert!(s.has_keyword(knights[0], Keyword::Vigilance));
        assert_eq!(
            s.has_keyword(knights[0], Keyword::Indestructible),
            indestructible
        );
        assert_eq!(
            s.has_keyword(lions, Keyword::Indestructible),
            indestructible
        );
    }
}

#[test]
fn gift_of_estates_fetches_three_plains_when_behind_on_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS])
        .battlefield(P1, &[PLAINS, PLAINS])
        .library(P0, &[PLAINS, BEAR_CUB, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[GIFT_OF_ESTATES])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIFT_OF_ESTATES,
        vec![],
        Payment::from_pool(),
    ));
    let plains = all_in_library(&s, P0, &PLAINS);
    let s = choose(&s, P0, plains[..3].to_vec());
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P0).library.len(), 2);
}

#[test]
fn gift_of_estates_does_nothing_when_not_behind() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS])
        .battlefield(P1, &[PLAINS])
        .library(P0, &[PLAINS, PLAINS])
        .hand(P0, &[GIFT_OF_ESTATES])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIFT_OF_ESTATES,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).library.len(), 2);
}

#[test]
fn glaring_aegis_taps_an_opponents_creature_and_gives_plus_one_plus_three() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[GLARING_AEGIS])
        .mana(P0, ManaType::White, 1)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLARING_AEGIS,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.object(bear).unwrap().tapped);
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(3), Some(4)));
}

#[test]
fn glorious_anthem_pumps_only_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GLORIOUS_ANTHEM, SAVANNAH_LIONS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let mine = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let theirs = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert_eq!((s.power(mine), s.toughness(mine)), (Some(3), Some(2)));
    assert_eq!((s.power(theirs), s.toughness(theirs)), (Some(2), Some(1)));
}

#[test]
fn glorious_charge_pumps_your_creatures_until_end_of_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[GLORIOUS_CHARGE])
        .mana(P0, ManaType::White, 2)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLORIOUS_CHARGE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(3), Some(2)));
    assert_eq!(s.power(bear), Some(2));
}

#[test]
fn guardians_pledge_pumps_only_white_creatures_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[GUARDIANS_PLEDGE])
        .mana(P0, ManaType::White, 3)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GUARDIANS_PLEDGE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(4), Some(3)));
    assert_eq!(s.power(bear), Some(2));
    assert_eq!(s.power(theirs), Some(2));
}

#[test]
fn gods_willing_protects_from_the_chosen_color_and_scries() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .library(P0, &[PLAINS])
        .hand(P0, &[GODS_WILLING, SHOCK])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GODS_WILLING,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    let red = Color::ALL.iter().position(|c| *c == Color::Red).unwrap();
    let s = option(&s, P0, red);
    let plains = s.player(P0).library[0];
    let s = choose(&s, P0, vec![plains]);
    assert!(s.pending.is_none());
    assert!(
        try_cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn goldenglow_moth_may_gain_four_life_when_it_blocks() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GOLDENGLOW_MOTH])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let moth = s.find_on_battlefield(P0, &GOLDENGLOW_MOTH).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(s.has_keyword(moth, Keyword::Flying));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &[lions], P0);
    let s = to_declare_blockers(&s);
    let s = block(&s, P0, moth, lions);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let declined = option(&s, P0, 0);
    assert_eq!(declined.player(P0).life, 20);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).life, 24);
}

#[test]
fn goldmane_griffin_may_fetch_ajani_inspiring_leader() {
    let s = Scenario::new()
        .graveyard(P0, &[AJANI_INSPIRING_LEADER, SAVANNAH_LIONS])
        .hand(P0, &[GOLDMANE_GRIFFIN])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GOLDMANE_GRIFFIN,
        vec![],
        Payment::from_pool(),
    ));
    let griffin = s.find_on_battlefield(P0, &GOLDMANE_GRIFFIN).unwrap();
    assert!(s.has_keyword(griffin, Keyword::Flying));
    assert!(s.has_keyword(griffin, Keyword::Vigilance));
    let s = resolve_top(&s);
    let declined = option(&s, P0, 0);
    assert!(declined.player(P0).hand.is_empty());
    let s = option(&option(&s, P0, 1), P0, 1); // yes; the graveyard
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![lions],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "only the named card"
    );
    let ajani = s.find_in_graveyard(P0, &AJANI_INSPIRING_LEADER).unwrap();
    let s = choose(&s, P0, vec![ajani]);
    assert!(
        s.find_in_hand_named(P0, "Ajani, Inspiring Leader")
            .is_some()
    );
}

#[test]
fn grasp_of_the_hieromancer_pumps_and_taps_a_defenders_creature_on_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .attached(P0, &GRASP_OF_THE_HIEROMANCER, P0, &SAVANNAH_LIONS)
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(3), Some(2)));
    let s = attack_with(&s, &[lions]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.object(bear).unwrap().tapped);
}

#[test]
fn greater_realm_of_preservation_prevents_a_black_or_red_source() {
    assert_eq!(
        circle_against(GREATER_REALM_OF_PRESERVATION, blast("{R}")),
        20
    );
    assert_eq!(
        circle_against(GREATER_REALM_OF_PRESERVATION, blast("{B}")),
        20
    );
    assert_eq!(
        circle_against(GREATER_REALM_OF_PRESERVATION, blast("{G}")),
        17
    );
}

#[test]
fn green_ward_gives_protection_from_green() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .attached(P0, &GREEN_WARD, P0, &SAVANNAH_LIONS)
        .card_in_hand(P0, blast("{G}"))
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let green = s.player(P0).hand[0];
    assert!(
        cast_from(
            &s,
            P0,
            green,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .attached(P0, &GREEN_WARD, P0, &SAVANNAH_LIONS)
        .card_in_hand(P0, blast("{R}"))
        .mana(P0, ManaType::Red, 1)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let red = s.player(P0).hand[0];
    assert!(
        cast_from(
            &s,
            P0,
            red,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

#[test]
fn griffin_aerie_makes_a_griffin_after_three_life() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIFFIN_AERIE])
        .hand(P0, &[ANGELS_MERCY])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &ANGELS_MERCY, vec![], Payment::from_pool()));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let griffins = tokens_named(&s, P0, "Griffin Token");
    assert_eq!(griffins.len(), 1);
    assert_eq!(
        (s.power(griffins[0]), s.toughness(griffins[0])),
        (Some(2), Some(2))
    );
    assert!(s.has_keyword(griffins[0], Keyword::Flying));
}

#[test]
fn griffin_aerie_does_nothing_without_life_gained() {
    let s = Scenario::new().battlefield(P0, &[GRIFFIN_AERIE]).build();
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty());
    assert!(tokens_named(&s, P0, "Griffin Token").is_empty());
}

#[test]
fn griffin_protector_grows_when_another_creature_you_control_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIFFIN_PROTECTOR])
        .hand(P0, &[GLORY_SEEKER])
        .mana(P0, ManaType::White, 2)
        .build();
    let protector = s.find_on_battlefield(P0, &GRIFFIN_PROTECTOR).unwrap();
    assert!(s.has_keyword(protector, Keyword::Flying));
    let s = resolve_top(&cast(&s, P0, &GLORY_SEEKER, vec![], Payment::from_pool()));
    let seeker = s.find_on_battlefield(P0, &GLORY_SEEKER).unwrap();
    assert_eq!((s.power(seeker), s.toughness(seeker)), (Some(2), Some(2)));
    let s = resolve_top(&s);
    assert_eq!(
        (s.power(protector), s.toughness(protector)),
        (Some(3), Some(4))
    );
}

#[test]
fn griffin_rider_is_big_and_flies_with_a_griffin() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIFFIN_RIDER, GRIFFIN_SENTINEL])
        .build();
    let rider = s.find_on_battlefield(P0, &GRIFFIN_RIDER).unwrap();
    assert_eq!((s.power(rider), s.toughness(rider)), (Some(4), Some(4)));
    assert!(s.has_keyword(rider, Keyword::Flying));
    let s = Scenario::new().battlefield(P0, &[GRIFFIN_RIDER]).build();
    let rider = s.find_on_battlefield(P0, &GRIFFIN_RIDER).unwrap();
    assert_eq!((s.power(rider), s.toughness(rider)), (Some(1), Some(1)));
    assert!(!s.has_keyword(rider, Keyword::Flying));
}

#[test]
fn griffin_sentinel_guardian_lions_and_glory_seeker() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIFFIN_SENTINEL, GUARDIAN_LIONS, GLORY_SEEKER])
        .build();
    let sentinel = s.find_on_battlefield(P0, &GRIFFIN_SENTINEL).unwrap();
    let lions = s.find_on_battlefield(P0, &GUARDIAN_LIONS).unwrap();
    assert!(s.has_keyword(sentinel, Keyword::Flying));
    assert!(s.has_keyword(sentinel, Keyword::Vigilance));
    assert!(s.has_keyword(lions, Keyword::Vigilance));
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(1), Some(6)));
}

#[test]
fn haazda_officer_pumps_a_creature_you_control_as_it_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[HAAZDA_OFFICER])
        .mana(P0, ManaType::White, 3)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(&s, P0, &HAAZDA_OFFICER, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(lions)]));
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(3), Some(2)));
}

// ----- Hail of Arrows … Honor of the Pure ---------------------------

#[test]
fn hanged_executioner_makes_a_spirit_and_exiles_a_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[HANGED_EXECUTIONER])
        .mana(P0, ManaType::White, 7)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HANGED_EXECUTIONER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let spirits = tokens_named(&s, P0, "Spirit Token");
    assert_eq!(spirits.len(), 1);
    assert!(s.has_keyword(spirits[0], Keyword::Flying));
    let executioner = s.find_on_battlefield(P0, &HANGED_EXECUTIONER).unwrap();
    assert!(s.has_keyword(executioner, Keyword::Flying));
    let i = ability_index(&s, executioner, "Exile target creature");
    let s = activate(
        &s,
        P0,
        executioner,
        i,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(s.find_on_battlefield(P0, &HANGED_EXECUTIONER).is_none());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    exiled(&s, &BEAR_CUB);
}

#[test]
fn heal_prevents_one_damage_and_draws_next_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[HEAL, SHOCK])
        .library(P0, &[PLAINS])
        .unknown_library(P1, 2)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HEAL,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(bear).unwrap().damage, 1);
    assert!(s.player(P0).hand.is_empty());
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    assert_eq!(s.turn.active_player, P1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn healer_of_the_pride_gains_two_when_another_creature_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[HEALER_OF_THE_PRIDE])
        .hand(P0, &[GLORY_SEEKER])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &GLORY_SEEKER, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn healing_hands_gains_four_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[HEALING_HANDS])
        .library(P0, &[PLAINS])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HEALING_HANDS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 24);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn healing_salve_gains_three_or_prevents_three() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[HEALING_SALVE, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let gained = resolve_top(&cast_mode(
        &s,
        P0,
        &HEALING_SALVE,
        vec![Target::Player(P0)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(gained.player(P0).life, 23);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &HEALING_SALVE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
        Some(1),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert_eq!(s.object(bear).unwrap().damage, 0);
}

#[test]
fn heart_of_light_prevents_damage_to_and_by_the_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .attached(P0, &HEART_OF_LIGHT, P0, &SAVANNAH_LIONS)
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(lions).unwrap().damage, 0);
    let s = hit_unblocked(&s, lions);
    assert_eq!(s.player(P1).life, 20);
}

#[test]
fn heavy_ballista_shoots_an_attacking_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[HEAVY_BALLISTA, GLORY_SEEKER])
        .build();
    let ballista = s.find_on_battlefield(P0, &HEAVY_BALLISTA).unwrap();
    let seeker = s.find_on_battlefield(P0, &GLORY_SEEKER).unwrap();
    assert!(
        activate(
            &s,
            P0,
            ballista,
            0,
            vec![Target::Object(seeker)],
            Payment::default()
        )
        .is_err(),
        "not in combat"
    );
    let s = attack_with(&s, &[seeker]);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            ballista,
            0,
            vec![Target::Object(seeker)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &GLORY_SEEKER).is_none());
}

#[test]
fn heavy_infantry_taps_an_opponents_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[HEAVY_INFANTRY])
        .mana(P0, ManaType::White, 5)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &HEAVY_INFANTRY, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.object(bear).unwrap().tapped);
}

#[test]
fn heliods_pilgrim_may_fetch_an_aura() {
    let s = Scenario::new()
        .library(P0, &[PLAINS, HOLY_STRENGTH, GLORY_SEEKER])
        .hand(P0, &[HELIODS_PILGRIM])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HELIODS_PILGRIM,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let declined = option(&s, P0, 0);
    assert!(declined.player(P0).hand.is_empty());
    let s = option(&s, P0, 1);
    let strength = find_in_library(&s, P0, &HOLY_STRENGTH).unwrap();
    let seeker = find_in_library(&s, P0, &GLORY_SEEKER).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![seeker],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "only an Aura"
    );
    let s = choose(&s, P0, vec![strength]);
    assert!(s.find_in_hand(P0, &HOLY_STRENGTH).is_some());
}

#[test]
fn herald_of_the_sun_counters_another_flyer() {
    let s = Scenario::new()
        .battlefield(P0, &[HERALD_OF_THE_SUN, GRIFFIN_SENTINEL, BEAR_CUB])
        .mana(P0, ManaType::White, 4)
        .build();
    let herald = s.find_on_battlefield(P0, &HERALD_OF_THE_SUN).unwrap();
    let sentinel = s.find_on_battlefield(P0, &GRIFFIN_SENTINEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, herald, "+1/+1 counter");
    for bad in [herald, bear] {
        assert!(
            activate(
                &s,
                P0,
                herald,
                i,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = resolve_top(
        &activate(
            &s,
            P0,
            herald,
            i,
            vec![Target::Object(sentinel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(plus_counters(&s, sentinel), 1);
}

#[test]
fn heros_resolve_and_holy_strength_pump_the_enchanted_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, BEAR_CUB])
        .attached(P0, &HEROS_RESOLVE, P0, &SAVANNAH_LIONS)
        .attached(P0, &HOLY_STRENGTH, P0, &BEAR_CUB)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(3), Some(6)));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(4)));
}

#[test]
fn hieromancers_cage_exiles_until_it_leaves() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[HIEROMANCERS_CAGE, DISENCHANT])
        .mana(P0, ManaType::White, 6)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HIEROMANCERS_CAGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    let cage = s.find_on_battlefield(P0, &HIEROMANCERS_CAGE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(cage)],
        Payment::from_pool(),
    ));
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

#[test]
fn high_ground_lets_each_creature_block_an_additional_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[HIGH_GROUND, GUARDIAN_LIONS])
        .battlefield(P1, &[SAVANNAH_LIONS, BEAR_CUB])
        .build();
    let guard = s.find_on_battlefield(P0, &GUARDIAN_LIONS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &[lions, bear], P0);
    let s = to_declare_blockers(&s);
    let blocks = vec![
        BlockDeclaration {
            blocker: guard,
            attacker: lions,
        },
        BlockDeclaration {
            blocker: guard,
            attacker: bear,
        },
    ];
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(P0, blocks).build(),
            &ApplyFlags::NONE
        )
        .is_ok()
    );
}

#[test]
fn hive_stirrings_makes_two_slivers() {
    let s = Scenario::new()
        .hand(P0, &[HIVE_STIRRINGS])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &HIVE_STIRRINGS, vec![], Payment::from_pool()));
    let slivers = tokens_named(&s, P0, "Sliver Token");
    assert_eq!(slivers.len(), 2);
    assert_eq!(
        (s.power(slivers[0]), s.toughness(slivers[0])),
        (Some(1), Some(1))
    );
}

/// P1 attacks P0 with Savannah Lions; nobody blocks; the game runs to the
/// combat damage step's first priority.
fn p1_lions_hit_p0(s: &GameState, lions: ObjectId) -> GameState {
    let s = to_declare_attackers(s);
    let s = attack(&s, P1, &[lions], P0);
    advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    })
}

#[test]
fn hixus_exiles_a_creature_that_hit_you_the_turn_it_entered() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[HIXUS_PRISON_WARDEN])
        .mana(P0, ManaType::White, 5)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &HIXUS_PRISON_WARDEN,
        vec![],
        Payment::from_pool(),
    ));
    let hixus = s.find_on_battlefield(P0, &HIXUS_PRISON_WARDEN).unwrap();
    let s = p1_lions_hit_p0(&s, lions);
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    exiled(&s, &SAVANNAH_LIONS);
    assert!(s.object(hixus).is_some());
}

#[test]
fn hixus_does_nothing_on_a_later_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[HIXUS_PRISON_WARDEN])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = p1_lions_hit_p0(&s, lions);
    assert_eq!(s.player(P0).life, 18);
    assert!(s.stack.is_empty());
}

#[test]
fn holy_armor_gives_toughness_and_pumps_for_white() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .attached(P0, &HOLY_ARMOR, P0, &SAVANNAH_LIONS)
        .mana(P0, ManaType::White, 1)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let armor = s.find_on_battlefield(P0, &HOLY_ARMOR).unwrap();
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(2), Some(3)));
    let i = ability_index(&s, armor, "+0/+1");
    let s = resolve_top(&activate(&s, P0, armor, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(2), Some(4)));
}

#[test]
fn holy_day_prevents_all_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[HOLY_DAY])
        .mana(P0, ManaType::White, 1)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(&s, P0, &HOLY_DAY, vec![], Payment::from_pool()));
    let s = hit_unblocked(&s, lions);
    assert_eq!(s.player(P1).life, 20);
}

#[test]
fn honor_guard_pumps_its_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[HONOR_GUARD])
        .mana(P0, ManaType::White, 2)
        .build();
    let guard = s.find_on_battlefield(P0, &HONOR_GUARD).unwrap();
    let s = resolve_top(&activate(&s, P0, guard, 0, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&activate(&s, P0, guard, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(guard), s.toughness(guard)), (Some(1), Some(3)));
}

#[test]
fn honor_of_the_pure_pumps_white_creatures_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[HONOR_OF_THE_PURE, SAVANNAH_LIONS, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(3), Some(2)));
    assert_eq!(s.power(bear), Some(2));
    assert_eq!(s.power(theirs), Some(2));
}

#[test]
fn hushwing_gryff_stops_enter_triggers_of_creatures() {
    for gryff in [false, true] {
        let mut sc = Scenario::new()
            .battlefield(P0, &[IMPASSIONED_ORATOR])
            .hand(P0, &[SAVANNAH_LIONS])
            .mana(P0, ManaType::White, 1);
        if gryff {
            sc = sc.battlefield(P1, &[HUSHWING_GRYFF]);
        }
        let s = sc.build();
        let s = settle(&resolve_top(&cast(
            &s,
            P0,
            &SAVANNAH_LIONS,
            vec![],
            Payment::from_pool(),
        )));
        // Impassioned Orator gains 1 life unless the Gryff stops it.
        assert_eq!(s.player(P0).life, if gryff { 20 } else { 21 });
        if gryff {
            let g = s.find_on_battlefield(P1, &HUSHWING_GRYFF).unwrap();
            assert!(s.has_keyword(g, Keyword::Flash));
            assert!(s.has_keyword(g, Keyword::Flying));
        }
    }
}

#[test]
fn icatian_priest_pumps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[ICATIAN_PRIEST, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 3)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = use_ability(
        &s,
        &ICATIAN_PRIEST,
        "+1/+1",
        vec![Target::Object(lions)],
        Payment::from_pool(),
    );
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(3), Some(2)));
}

#[test]
fn icatian_scout_gives_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[ICATIAN_SCOUT, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 1)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = use_ability(
        &s,
        &ICATIAN_SCOUT,
        "first strike",
        vec![Target::Object(lions)],
        Payment::from_pool(),
    );
    assert!(s.has_keyword(lions, Keyword::FirstStrike));
    let scout = s.find_on_battlefield(P0, &ICATIAN_SCOUT).unwrap();
    assert!(s.object(scout).unwrap().tapped);
}

#[test]
fn icatian_town_makes_four_citizens() {
    let s = Scenario::new()
        .hand(P0, &[ICATIAN_TOWN])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = resolve_top(&cast(&s, P0, &ICATIAN_TOWN, vec![], Payment::from_pool()));
    let citizens = tokens_named(&s, P0, "Citizen Token");
    assert_eq!(citizens.len(), 4);
    assert_eq!(
        (s.power(citizens[0]), s.toughness(citizens[0])),
        (Some(1), Some(1))
    );
}

#[test]
fn idol_of_endurance_exiles_cheap_creatures_and_lets_you_cast_one_free() {
    let s = Scenario::new()
        .hand(P0, &[IDOL_OF_ENDURANCE])
        .graveyard(P0, &[SAVANNAH_LIONS, BEAR_CUB, AIR_ELEMENTAL])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &IDOL_OF_ENDURANCE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // Mana value 3 or less: the Lions and the Cub, not the Air Elemental.
    assert_eq!(s.exile.len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    let idol = s.find_on_battlefield(P0, &IDOL_OF_ENDURANCE).unwrap();
    let i = ability_index(&s, idol, "Until end of turn");
    let s = resolve_top(&activate(&s, P0, idol, i, vec![], Payment::from_pool()).unwrap());
    let lions = exiled(&s, &SAVANNAH_LIONS);
    let s = resolve_top(&cast_from(&s, P0, lions, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    // One spell only.
    let cub = exiled(&s, &BEAR_CUB);
    assert!(cast_from(&s, P0, cub, vec![], free()).is_err());
}

#[test]
fn idol_of_endurance_returns_the_cards_as_it_leaves() {
    let s = Scenario::new()
        .hand(P0, &[IDOL_OF_ENDURANCE])
        .hand(P1, &[DISENCHANT])
        .graveyard(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 3)
        .mana(P1, ManaType::White, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &IDOL_OF_ENDURANCE,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.exile.len(), 1);
    let idol = s.find_on_battlefield(P0, &IDOL_OF_ENDURANCE).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&cast(
        &s,
        P1,
        &DISENCHANT,
        vec![Target::Object(idol)],
        Payment::from_pool(),
    ));
    assert!(s.exile.is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

#[test]
fn impassioned_orator_gains_life_only_for_another_creature_you_control() {
    let s = Scenario::new()
        .hand(P0, &[IMPASSIONED_ORATOR, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &IMPASSIONED_ORATOR,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20, "not itself");
    let s = settle(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn imposing_sovereign_makes_opponents_creatures_enter_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[IMPOSING_SOVEREIGN])
        .hand(P1, &[SAVANNAH_LIONS])
        .mana(P1, ManaType::White, 1)
        .active_player(P1)
        .build();
    let s = resolve_top(&cast(&s, P1, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    let theirs = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(s.object(theirs).unwrap().tapped);
    let s = Scenario::new()
        .battlefield(P0, &[IMPOSING_SOVEREIGN])
        .hand(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    let ours = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert!(!s.object(ours).unwrap().tapped);
}

#[test]
fn indestructibility_makes_the_enchanted_permanent_indestructible() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS])
        .attached(P0, &INDESTRUCTIBILITY, P0, &PLAINS)
        .build();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    assert!(s.has_keyword(plains, Keyword::Indestructible));
}

#[test]
fn infantry_veteran_pumps_an_attacking_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[INFANTRY_VETERAN, SAVANNAH_LIONS, BEAR_CUB])
        .step(Step::DeclareAttackers)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let veteran = s.find_on_battlefield(P0, &INFANTRY_VETERAN).unwrap();
    let s = attack(&s, P0, &[lions], P1);
    let i = ability_index(&s, veteran, "attacking creature");
    assert!(
        activate(
            &s,
            P0,
            veteran,
            i,
            vec![Target::Object(cub)],
            Payment::default()
        )
        .is_err(),
        "not attacking"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            veteran,
            i,
            vec![Target::Object(lions)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(3), Some(2)));
}

#[test]
fn inspired_charge_pumps_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[INSPIRED_CHARGE])
        .mana(P0, ManaType::White, 4)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INSPIRED_CHARGE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(4), Some(2)));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(2), Some(2)));
}

#[test]
fn inspiring_captain_pumps_the_team_on_entering() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[INSPIRING_CAPTAIN])
        .mana(P0, ManaType::White, 4)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &INSPIRING_CAPTAIN,
        vec![],
        Payment::from_pool(),
    ));
    let captain = s.find_on_battlefield(P0, &INSPIRING_CAPTAIN).unwrap();
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(3), Some(2)));
    assert_eq!((s.power(captain), s.toughness(captain)), (Some(4), Some(4)));
}

#[test]
fn inspirit_untaps_and_pumps() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[INSPIRIT])
        .mana(P0, ManaType::White, 3)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INSPIRIT,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(!s.object(lions).unwrap().tapped);
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(4), Some(5)));
}

#[test]
fn intrepid_hero_destroys_a_creature_with_power_four_or_more() {
    let s = Scenario::new()
        .battlefield(P0, &[INTREPID_HERO])
        .battlefield(P1, &[AIR_ELEMENTAL, BEAR_CUB])
        .build();
    let hero = s.find_on_battlefield(P0, &INTREPID_HERO).unwrap();
    let elemental = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        activate(
            &s,
            P0,
            hero,
            0,
            vec![Target::Object(cub)],
            Payment::default()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            hero,
            0,
            vec![Target::Object(elemental)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &AIR_ELEMENTAL).is_none());
}

#[test]
fn invoke_the_divine_destroys_an_enchantment_and_gains_four() {
    let s = Scenario::new()
        .battlefield(P1, &[KARMA])
        .hand(P0, &[INVOKE_THE_DIVINE])
        .mana(P0, ManaType::White, 3)
        .build();
    let karma = s.find_on_battlefield(P1, &KARMA).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVOKE_THE_DIVINE,
        vec![Target::Object(karma)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &KARMA).is_none());
    assert_eq!(s.player(P0).life, 24);
}

/// P0's draw step from its upkeep, with Island Sanctuary out.
fn island_sanctuary_draw(sc: Scenario) -> GameState {
    let s = sc
        .battlefield(P0, &[ISLAND_SANCTUARY])
        .library(P0, &[PLAINS, PLAINS])
        .turn(3)
        .step(Step::Upkeep)
        .build();
    advance_until(&s, |s| {
        s.pending.is_some() || s.turn.step == Step::PrecombatMain
    })
}

#[test]
fn island_sanctuary_skips_the_draw_to_stop_ground_attackers() {
    let s = island_sanctuary_draw(
        Scenario::new()
            .battlefield(P1, &[SAVANNAH_LIONS, AIR_ELEMENTAL])
            .unknown_library(P1, 3),
    );
    assert!(s.pending.is_some(), "the draw asks");
    let s = option(&s, P0, 1);
    assert!(s.player(P0).hand.is_empty(), "the draw was skipped");
    assert_eq!(s.player(P0).library.len(), 2);
    let s = advance_until(&s, |s| {
        matches!(
            s.pending,
            Some(Decision::DeclareAttackers { player: P1, .. })
        )
    });
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let elemental = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let declare = |attacker: ObjectId| {
        apply(
            &s,
            GameAction::declare_attackers(
                P1,
                vec![AttackDeclaration {
                    attacker,
                    target: AttackTarget::Player(P0),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(declare(lions).is_err());
    assert!(declare(elemental).is_ok());
}

#[test]
fn island_sanctuary_may_be_declined() {
    let s = island_sanctuary_draw(Scenario::new());
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn isolate_exiles_a_permanent_with_mana_value_one() {
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS, BEAR_CUB])
        .hand(P0, &[ISOLATE])
        .mana(P0, ManaType::White, 1)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ISOLATE,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &ISOLATE,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    exiled(&s, &SAVANNAH_LIONS);
}

#[test]
fn ivory_guardians_grow_while_an_opponent_controls_a_nontoken_red_permanent() {
    for red in [false, true] {
        let mut sc = Scenario::new()
            .battlefield(P0, &[IVORY_GUARDIANS])
            .battlefield(P1, &[IVORY_GUARDIANS]);
        if red {
            sc = sc.battlefield(P1, &[ALI_BABA]);
        }
        let s = sc.build();
        let ours = s.find_on_battlefield(P0, &IVORY_GUARDIANS).unwrap();
        let theirs = s.find_on_battlefield(P1, &IVORY_GUARDIANS).unwrap();
        let pt = if red { 4 } else { 3 };
        assert_eq!((s.power(ours), s.toughness(ours)), (Some(pt), Some(pt)));
        // Every creature with that name gets it from P0's Guardians (P1's
        // own see no red permanent of P0's).
        assert_eq!(s.power(theirs), Some(pt));
    }
}

#[test]
fn justice_punishes_red_damage() {
    let s = p1_can_bolt(
        Scenario::new()
            .battlefield(P0, &[JUSTICE])
            .unknown_library(P0, 2),
    );
    let (s, _) = p1_bolts(&s, Target::Player(P0));
    let s = settle(&act(&s, GameAction::pass(P0)));
    assert_eq!(s.player(P0).life, 17);
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn karma_hits_each_player_for_their_swamps() {
    let s = Scenario::new()
        .battlefield(P0, &[KARMA, SWAMP])
        .battlefield(P1, &[SWAMP, SWAMP])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 19);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn kinsbaile_skirmisher_pumps_a_creature_on_entering() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[KINSBAILE_SKIRMISHER])
        .mana(P0, ManaType::White, 2)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KINSBAILE_SKIRMISHER,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(lions)]);
    let s = resolve_top(&s);
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(3), Some(2)));
}

#[test]
fn vanilla_creatures_of_the_i_and_k_white_cards() {
    for (card, pt) in [
        (IMPERIAL_OUTRIDER, (1, 5)),
        (IRONCLAD_KROVOD, (2, 5)),
        (KAMI_OF_OLD_STONE, (1, 7)),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .build();
        let id = s.find_on_battlefield(P0, &card).unwrap();
        assert_eq!((s.power(id), s.toughness(id)), (Some(pt.0), Some(pt.1)));
    }
}

#[test]
fn kismet_makes_opponents_artifacts_creatures_and_lands_enter_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[KISMET])
        .hand(P1, &[SAVANNAH_LIONS, PLAINS])
        .mana(P1, ManaType::White, 1)
        .active_player(P1)
        .build();
    let s = resolve_top(&cast(&s, P1, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(s.object(lions).unwrap().tapped);
    let s = play_land(&s, P1, &PLAINS);
    let plains = s.find_on_battlefield(P1, &PLAINS).unwrap();
    assert!(s.object(plains).unwrap().tapped);
    // Its controller's own enter untapped.
    let s = Scenario::new()
        .battlefield(P0, &[KISMET])
        .hand(P0, &[PLAINS])
        .build();
    let s = play_land(&s, P0, &PLAINS);
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    assert!(!s.object(plains).unwrap().tapped);
}

#[test]
fn knight_exemplar_pumps_other_knights_and_makes_them_indestructible() {
    let s = Scenario::new()
        .battlefield(P0, &[KNIGHT_EXEMPLAR, KNIGHT_ERRANT, SAVANNAH_LIONS])
        .battlefield(P1, &[KNIGHT_ERRANT])
        .build();
    let exemplar = s.find_on_battlefield(P0, &KNIGHT_EXEMPLAR).unwrap();
    let errant = s.find_on_battlefield(P0, &KNIGHT_ERRANT).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let theirs = s.find_on_battlefield(P1, &KNIGHT_ERRANT).unwrap();
    assert!(s.has_keyword(exemplar, Keyword::FirstStrike));
    assert_eq!((s.power(errant), s.toughness(errant)), (Some(3), Some(3)));
    assert!(s.has_keyword(errant, Keyword::Indestructible));
    assert_eq!(s.power(exemplar), Some(2), "other");
    assert!(!s.has_keyword(exemplar, Keyword::Indestructible));
    assert_eq!(s.power(lions), Some(2));
    assert_eq!(s.power(theirs), Some(2), "you control");
}

#[test]
fn knight_of_the_white_orchid_fetches_a_plains_when_behind_on_lands() {
    for behind in [true, false] {
        let mut sc = Scenario::new()
            .battlefield(P0, &[PLAINS])
            .hand(P0, &[KNIGHT_OF_THE_WHITE_ORCHID])
            .library(P0, &[SWAMP, PLAINS])
            .mana(P0, ManaType::White, 2)
            .battlefield(P1, &[SWAMP]);
        if behind {
            sc = sc.battlefield(P1, &[SWAMP]);
        }
        let s = sc.build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &KNIGHT_OF_THE_WHITE_ORCHID,
            vec![],
            Payment::from_pool(),
        ));
        let knight = s
            .find_on_battlefield(P0, &KNIGHT_OF_THE_WHITE_ORCHID)
            .unwrap();
        assert!(s.has_keyword(knight, Keyword::FirstStrike));
        assert_eq!(s.stack.len(), usize::from(behind), "behind: {behind}");
        if !behind {
            continue;
        }
        let s = option(&resolve_top(&s), P0, 1);
        let plains = find_in_library(&s, P0, &PLAINS).unwrap();
        let s = choose(&s, P0, vec![plains]);
        let lands = s
            .permanents()
            .filter(|o| o.controller == P0 && o.card.oracle_id.as_ref() == Some(&PLAINS))
            .count();
        assert_eq!(lands, 2);
        assert_eq!(s.player(P0).library.len(), 1);
    }
}

#[test]
fn knight_of_the_tusk_and_knight_errant() {
    let s = Scenario::new()
        .battlefield(P0, &[KNIGHT_OF_THE_TUSK, KNIGHT_ERRANT])
        .build();
    let tusk = s.find_on_battlefield(P0, &KNIGHT_OF_THE_TUSK).unwrap();
    let errant = s.find_on_battlefield(P0, &KNIGHT_ERRANT).unwrap();
    assert!(s.has_keyword(tusk, Keyword::Vigilance));
    assert_eq!((s.power(tusk), s.toughness(tusk)), (Some(3), Some(7)));
    assert_eq!((s.power(errant), s.toughness(errant)), (Some(2), Some(2)));
}

#[test]
fn keyword_auras_and_anthems_of_the_k_and_l_white_cards() {
    for (aura, keyword, pt) in [
        (KNIGHTS_PLEDGE, None, (4, 3)),
        (LANCE, Some(Keyword::FirstStrike), (2, 1)),
        (LIFELINK, Some(Keyword::Lifelink), (2, 1)),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[SAVANNAH_LIONS])
            .attached(P0, &aura, P0, &SAVANNAH_LIONS)
            .build();
        let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
        if let Some(k) = keyword {
            assert!(s.has_keyword(lions, k), "{aura}");
        }
        assert_eq!(
            (s.power(lions), s.toughness(lions)),
            (Some(pt.0), Some(pt.1))
        );
    }
    let s = Scenario::new()
        .battlefield(P0, &[KNIGHTHOOD, SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(lions, Keyword::FirstStrike));
    assert!(!s.has_keyword(cub, Keyword::FirstStrike));
}

#[test]
fn knightly_valor_makes_a_knight_and_pumps_the_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[KNIGHTLY_VALOR])
        .mana(P0, ManaType::White, 5)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &KNIGHTLY_VALOR,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(4), Some(3)));
    assert!(s.has_keyword(lions, Keyword::Vigilance));
    let knights = tokens_named(&s, P0, "Knight Token");
    assert_eq!(knights.len(), 1);
    assert!(s.has_keyword(knights[0], Keyword::Vigilance));
}

#[test]
fn kytheons_tactics_pumps_and_with_spell_mastery_gives_vigilance() {
    for mastery in [false, true] {
        let mut sc = Scenario::new()
            .battlefield(P0, &[SAVANNAH_LIONS])
            .hand(P0, &[KYTHEONS_TACTICS])
            .mana(P0, ManaType::White, 3);
        if mastery {
            sc = sc.graveyard(P0, &[INSPIRIT, ISOLATE]);
        }
        let s = sc.build();
        let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &KYTHEONS_TACTICS,
            vec![],
            Payment::from_pool(),
        ));
        assert_eq!((s.power(lions), s.toughness(lions)), (Some(4), Some(2)));
        assert_eq!(s.has_keyword(lions, Keyword::Vigilance), mastery);
    }
}

#[test]
fn kytheon_transforms_after_attacking_with_two_others() {
    for others in [1, 2] {
        let mut sc = Scenario::new()
            .battlefield(
                P0,
                &[KYTHEON_HERO_OF_AKROS_GIDEON_BATTLE_FORGED, SAVANNAH_LIONS],
            )
            .unknown_library(P0, 3)
            .step(Step::DeclareAttackers);
        if others == 2 {
            sc = sc.battlefield(P0, &[BEAR_CUB]);
        }
        let s = sc.build();
        let attackers: Vec<ObjectId> = s
            .permanents()
            .filter(|o| o.controller == P0)
            .map(|o| o.id)
            .collect();
        let s = attack(&s, P0, &attackers, P1);
        let s = advance_until(&s, |s| {
            s.turn.step == Step::EndOfCombat && s.priority.is_some()
        });
        assert_eq!(s.stack.len(), usize::from(others == 2), "others: {others}");
        let s = settle(&s);
        let id = s
            .find_on_battlefield(P0, &KYTHEON_HERO_OF_AKROS_GIDEON_BATTLE_FORGED)
            .unwrap();
        let name = face_name(&s, id);
        if others == 2 {
            assert_eq!(name, "Gideon, Battle-Forged");
            assert!(
                s.characteristics(id)
                    .unwrap()
                    .has_type(CardType::Planeswalker)
            );
        } else {
            assert_eq!(name, "Kytheon, Hero of Akros");
        }
    }
}

#[test]
fn kytheon_gains_indestructible() {
    let s = Scenario::new()
        .battlefield(P0, &[KYTHEON_HERO_OF_AKROS_GIDEON_BATTLE_FORGED])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = use_ability(
        &s,
        &KYTHEON_HERO_OF_AKROS_GIDEON_BATTLE_FORGED,
        "indestructible",
        vec![],
        Payment::from_pool(),
    );
    let id = s
        .find_on_battlefield(P0, &KYTHEON_HERO_OF_AKROS_GIDEON_BATTLE_FORGED)
        .unwrap();
    assert!(s.has_keyword(id, Keyword::Indestructible));
}

#[test]
fn gideon_battle_forged_untaps_a_creature_and_makes_it_indestructible() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[KYTHEON_HERO_OF_AKROS_GIDEON_BATTLE_FORGED])
        .battlefield_tapped(P0, &[SAVANNAH_LIONS])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&loyalty(
        &s,
        &KYTHEON_HERO_OF_AKROS_GIDEON_BATTLE_FORGED,
        "+1:",
        vec![Target::Object(lions)],
    ));
    assert!(!s.object(lions).unwrap().tapped);
    assert!(s.has_keyword(lions, Keyword::Indestructible));
    // Still during the opponent's turn.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(s.has_keyword(lions, Keyword::Indestructible));
}

#[test]
fn gideon_battle_forged_becomes_an_indestructible_creature_taking_no_damage() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[KYTHEON_HERO_OF_AKROS_GIDEON_BATTLE_FORGED])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&loyalty(
        &s,
        &KYTHEON_HERO_OF_AKROS_GIDEON_BATTLE_FORGED,
        "0:",
        vec![],
    ));
    let gideon = s
        .find_on_battlefield(P0, &KYTHEON_HERO_OF_AKROS_GIDEON_BATTLE_FORGED)
        .unwrap();
    assert!(s.characteristics(gideon).unwrap().is_creature());
    assert!(
        s.characteristics(gideon)
            .unwrap()
            .has_type(CardType::Planeswalker)
    );
    assert_eq!((s.power(gideon), s.toughness(gideon)), (Some(4), Some(4)));
    assert!(s.has_keyword(gideon, Keyword::Indestructible));
    assert!(s.characteristics(gideon).unwrap().has_subtype("Soldier"));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(gideon)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(gideon).unwrap().damage, 0);
    assert_eq!(s.object(gideon).unwrap().counter(&CounterKind::Loyalty), 3);
}

#[test]
fn gideon_battle_forged_makes_a_creature_attack_him_next_turn() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[KYTHEON_HERO_OF_AKROS_GIDEON_BATTLE_FORGED])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let gideon = s
        .find_on_battlefield(P0, &KYTHEON_HERO_OF_AKROS_GIDEON_BATTLE_FORGED)
        .unwrap();
    let s = resolve_top(&loyalty(
        &s,
        &KYTHEON_HERO_OF_AKROS_GIDEON_BATTLE_FORGED,
        "+2:",
        vec![Target::Object(lions)],
    ));
    let s = advance_until(&s, |s| {
        matches!(
            s.pending,
            Some(Decision::DeclareAttackers { player: P1, .. })
        )
    });
    let declare = |target: Option<AttackTarget>| {
        apply(
            &s,
            GameAction::declare_attackers(
                P1,
                target
                    .into_iter()
                    .map(|target| AttackDeclaration {
                        attacker: lions,
                        target,
                    })
                    .collect(),
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    // Rule 508.1d: it must attack Gideon.
    assert!(declare(None).is_err());
    assert!(declare(Some(AttackTarget::Player(P0))).is_err());
    assert!(declare(Some(AttackTarget::Planeswalker(gideon))).is_ok());
}

#[test]
fn land_tax_fetches_basic_lands_when_behind() {
    let s = Scenario::new()
        .battlefield(P0, &[LAND_TAX, PLAINS])
        .battlefield(P1, &[SWAMP, SWAMP])
        .library(P0, &[PLAINS, SWAMP, ISLAND, PLAINS, SERRA_ANGEL])
        .unknown_library(P1, 3)
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = option(&resolve_top(&s), P0, 1);
    let library = s.player(P0).library.clone();
    let lands: Vec<ObjectId> = library
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.oracle_id != Some(SERRA_ANGEL))
        .take(3)
        .collect();
    let s = choose(&s, P0, lands);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P0).library.len(), 2);
}

#[test]
fn land_tax_does_nothing_when_not_behind() {
    let s = Scenario::new()
        .battlefield(P0, &[LAND_TAX, PLAINS, PLAINS])
        .battlefield(P1, &[SWAMP, SWAMP])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Draw
    });
    assert!(s.stack.is_empty());
}

#[test]
fn legions_judgment_destroys_a_creature_with_power_four_or_more() {
    let s = Scenario::new()
        .battlefield(P1, &[AIR_ELEMENTAL, BEAR_CUB])
        .hand(P0, &[LEGIONS_JUDGMENT])
        .mana(P0, ManaType::White, 3)
        .build();
    let elemental = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &LEGIONS_JUDGMENT,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LEGIONS_JUDGMENT,
        vec![Target::Object(elemental)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &AIR_ELEMENTAL).is_none());
}

#[test]
fn lena_makes_soldiers_and_protects_smaller_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, CENTAUR_COURSER])
        .hand(P0, &[LENA_SELFLESS_CHAMPION])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &LENA_SELFLESS_CHAMPION,
        vec![],
        Payment::from_pool(),
    ));
    // Lena, the Lions and the Courser.
    let soldiers = tokens_named(&s, P0, "Soldier Token");
    assert_eq!(soldiers.len(), 3);
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let courser = s.find_on_battlefield(P0, &CENTAUR_COURSER).unwrap();
    let s = use_ability(
        &s,
        &LENA_SELFLESS_CHAMPION,
        "Sacrifice Lena",
        vec![],
        Payment::default(),
    );
    assert!(s.find_on_battlefield(P0, &LENA_SELFLESS_CHAMPION).is_none());
    assert!(s.has_keyword(lions, Keyword::Indestructible));
    assert!(s.has_keyword(soldiers[0], Keyword::Indestructible));
    // Power 3 isn't less than Lena's 3.
    assert!(!s.has_keyword(courser, Keyword::Indestructible));
}

#[test]
fn leonin_warleader_attacks_with_two_lifelink_cats() {
    let s = Scenario::new()
        .battlefield(P0, &[LEONIN_WARLEADER])
        .unknown_library(P0, 3)
        .step(Step::DeclareAttackers)
        .build();
    let warleader = s.find_on_battlefield(P0, &LEONIN_WARLEADER).unwrap();
    let s = attack(&s, P0, &[warleader], P1);
    let s = settle(&s);
    let cats = tokens_named(&s, P0, "Cat Token");
    assert_eq!(cats.len(), 2);
    for cat in &cats {
        assert!(s.object(*cat).unwrap().tapped);
        assert!(s.has_keyword(*cat, Keyword::Lifelink));
    }
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 14);
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn leyline_of_sanctity_gives_you_hexproof() {
    let s = p1_can_bolt(
        Scenario::new()
            .battlefield(P0, &[LEYLINE_OF_SANCTITY])
            .battlefield(P0, &[SAVANNAH_LIONS]),
    );
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

#[test]
fn light_of_day_stops_black_creatures_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[LIGHT_OF_DAY])
        .battlefield(P1, &[DRUDGE_SKELETONS, SAVANNAH_LIONS])
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .build();
    let skeletons = s.find_on_battlefield(P1, &DRUDGE_SKELETONS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let declare = |attacker: ObjectId| {
        apply(
            &s,
            GameAction::declare_attackers(
                P1,
                vec![AttackDeclaration {
                    attacker,
                    target: AttackTarget::Player(P0),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(declare(skeletons).is_err());
    assert!(declare(lions).is_ok());
}

#[test]
fn light_of_promise_puts_counters_as_you_gain_life() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .attached(P0, &LIGHT_OF_PROMISE, P0, &SAVANNAH_LIONS)
        .hand(P0, &[ANGELS_MERCY])
        .mana(P0, ManaType::White, 4)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = settle(&cast(&s, P0, &ANGELS_MERCY, vec![], Payment::from_pool()));
    assert_eq!(plus_counters(&s, lions), 7);
}

#[test]
fn lightwielder_paladin_may_exile_a_black_or_red_permanent() {
    for exile in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[LIGHTWIELDER_PALADIN])
            .battlefield(P1, &[DRUDGE_SKELETONS, SAVANNAH_LIONS])
            .unknown_library(P0, 3)
            .step(Step::DeclareAttackers)
            .build();
        let paladin = s.find_on_battlefield(P0, &LIGHTWIELDER_PALADIN).unwrap();
        assert!(s.has_keyword(paladin, Keyword::FirstStrike));
        let skeletons = s.find_on_battlefield(P1, &DRUDGE_SKELETONS).unwrap();
        let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
        let s = attack(&s, P0, &[paladin], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::TriggerTargets { .. }))
        });
        assert_eq!(s.player(P1).life, 16);
        // A white permanent isn't a legal target.
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(lions)],
                },
                &ApplyFlags::NONE,
            )
            .is_err()
        );
        let s = choose_targets(&s, P0, vec![Target::Object(skeletons)]);
        let s = option(&resolve_top(&s), P0, usize::from(exile));
        assert_eq!(
            s.find_on_battlefield(P1, &DRUDGE_SKELETONS).is_none(),
            exile
        );
    }
}

#[test]
fn keyword_creatures_of_the_l_and_m_white_cards() {
    for (card, keywords, pt) in [
        (
            LONGBOW_ARCHER,
            vec![Keyword::Reach, Keyword::FirstStrike],
            (2, 2),
        ),
        (LOXODON_LINE_BREAKER, vec![], (3, 2)),
        (MANGARA_THE_DIPLOMAT, vec![Keyword::Lifelink], (2, 4)),
        (MESA_FALCON, vec![Keyword::Flying], (1, 1)),
        (MILITIA_BUGLER, vec![Keyword::Vigilance], (2, 3)),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .build();
        let id = s.find_on_battlefield(P0, &card).unwrap();
        for k in keywords {
            assert!(s.has_keyword(id, k), "{card} has {k:?}");
        }
        assert_eq!((s.power(id), s.toughness(id)), (Some(pt.0), Some(pt.1)));
    }
}

#[test]
fn loxodon_lifechanter_may_set_your_life_to_your_creatures_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[LOXODON_LIFECHANTER])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LOXODON_LIFECHANTER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let declined = option(&s, P0, 0);
    assert_eq!(declined.player(P0).life, 20);
    // 1 (Lions) + 6 (Lifechanter).
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).life, 7);
}

#[test]
fn loxodon_lifechanter_pumps_by_your_life_total() {
    let s = Scenario::new()
        .battlefield(P0, &[LOXODON_LIFECHANTER])
        .life(P0, 5)
        .mana(P0, ManaType::White, 6)
        .build();
    let elephant = s.find_on_battlefield(P0, &LOXODON_LIFECHANTER).unwrap();
    let i = ability_index(&s, elephant, "+X/+X");
    let s = resolve_top(&activate(&s, P0, elephant, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        (s.power(elephant), s.toughness(elephant)),
        (Some(9), Some(11))
    );
}

#[test]
fn loxodon_mystic_and_master_decoy_tap_a_creature() {
    for card in [LOXODON_MYSTIC, MASTER_DECOY] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .battlefield(P1, &[SAVANNAH_LIONS])
            .mana(P0, ManaType::White, 1)
            .build();
        let tapper = s.find_on_battlefield(P0, &card).unwrap();
        let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
        let i = ability_index(&s, tapper, "Tap target creature");
        let s = resolve_top(
            &activate(
                &s,
                P0,
                tapper,
                i,
                vec![Target::Object(lions)],
                Payment::from_pool(),
            )
            .unwrap(),
        );
        assert!(s.object(lions).unwrap().tapped, "{card}");
        assert!(s.object(tapper).unwrap().tapped, "{card}");
    }
}

#[test]
fn loyal_sentry_destroys_the_creature_it_blocks_and_itself() {
    let (s, _, _) = p0_blocks_lions(
        Scenario::new().battlefield(P0, &[LOYAL_SENTRY]),
        &LOYAL_SENTRY,
    );
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert!(s.find_on_battlefield(P0, &LOYAL_SENTRY).is_none());
}

#[test]
fn loyal_sentry_dies_together_with_the_attacker() {
    // Rule 603.10a: both are destroyed at once, so the attacker sees the
    // Sentry die ("whenever another creature dies").
    let s = Scenario::new()
        .battlefield(P0, &[LOYAL_SENTRY])
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[SYR_KONRAD_THE_GRIM])
        .unknown_library(P1, 3)
        .build();
    let konrad = s.find_on_battlefield(P1, &SYR_KONRAD_THE_GRIM).unwrap();
    let s = attack(&s, P1, &[konrad], P0);
    let s = act(&s, GameAction::pass(P1));
    let s = to_declare_blockers(&s);
    let b = s.find_on_battlefield(P0, &LOYAL_SENTRY).unwrap();
    let s = block(&s, P0, b, konrad);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &SYR_KONRAD_THE_GRIM).is_none());
    assert!(s.find_on_battlefield(P0, &LOYAL_SENTRY).is_none());
    // Konrad's own trigger for the Sentry.
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 19);
}

/// P0's life after casting Luminesce and then a 3-damage spell at
/// themselves.
fn luminesce_against(spell: CardDefinition) -> i32 {
    let s = Scenario::new()
        .hand(P0, &[LUMINESCE])
        .card_in_hand(P0, spell)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &LUMINESCE, vec![], Payment::from_pool()));
    let blast = s.player(P0).hand[0];
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            blast,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    s.player(P0).life
}

#[test]
fn luminesce_prevents_damage_from_black_and_red_sources() {
    assert_eq!(luminesce_against(blast("{B}")), 20);
    assert_eq!(luminesce_against(blast("{R}")), 20);
    assert_eq!(luminesce_against(blast("{G}")), 17);
}

#[test]
fn luminous_bonds_stops_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, BEAR_CUB])
        .attached(P1, &LUMINOUS_BONDS, P0, &SAVANNAH_LIONS)
        .step(Step::DeclareAttackers)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(try_attack(&s, P0, &[lions], P1).is_err());
    assert!(try_attack(&s, P0, &[bear], P1).is_ok());
}

#[test]
fn luminous_bonds_stops_blocking() {
    let (s, lions) = lions_attack_p0(Scenario::new().battlefield(P0, &[BEAR_CUB]).attached(
        P1,
        &LUMINOUS_BONDS,
        P0,
        &BEAR_CUB,
    ));
    let s = to_declare_blockers(&s);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P0,
                vec![BlockDeclaration {
                    blocker: bear,
                    attacker: lions,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
}

#[test]
fn makeshift_battalion_grows_when_attacking_with_two_others() {
    let s = Scenario::new()
        .battlefield(P0, &[MAKESHIFT_BATTALION, SAVANNAH_LIONS, BEAR_CUB])
        .build();
    let battalion = s.find_on_battlefield(P0, &MAKESHIFT_BATTALION).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let one_other = attack_with(&s, &[battalion, lions]);
    assert!(one_other.stack.is_empty());
    let s = attack_with(&s, &[battalion, lions, bear]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, battalion), 1);
}

#[test]
fn mangara_draws_when_two_creatures_attack_you() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MANGARA_THE_DIPLOMAT])
        .battlefield(P1, &[SAVANNAH_LIONS, BEAR_CUB])
        .library(P0, &[FOREST])
        .unknown_library(P1, 3)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let alone = attack(&s, P1, &[lions], P0);
    assert!(alone.stack.is_empty());
    let s = attack(&s, P1, &[lions, bear], P0);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn mangara_draws_on_an_opponents_second_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MANGARA_THE_DIPLOMAT])
        .hand(P1, &[LIGHTNING_BOLT, SHOCK])
        .mana(P1, ManaType::Red, 2)
        .library(P0, &[FOREST])
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn marble_titan_keeps_power_three_creatures_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[MARBLE_TITAN])
        .battlefield_tapped(P1, &[HILL_GIANT, SAVANNAH_LIONS])
        .unknown_library(P1, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(s.object(giant).unwrap().tapped);
    assert!(!s.object(lions).unwrap().tapped);
}

#[test]
fn marked_by_honor_gives_plus_two_and_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .attached(P0, &MARKED_BY_HONOR, P0, &SAVANNAH_LIONS)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(4), Some(3)));
    assert!(s.has_keyword(lions, Keyword::Vigilance));
}

#[test]
fn mass_calcify_destroys_only_nonwhite_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[DRUDGE_SKELETONS, BEAR_CUB])
        .hand(P0, &[MASS_CALCIFY])
        .mana(P0, ManaType::White, 7)
        .build();
    let s = resolve_top(&cast(&s, P0, &MASS_CALCIFY, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield(P1, &DRUDGE_SKELETONS).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

#[test]
fn master_healer_prevents_the_next_four_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[MASTER_HEALER])
        .hand(P0, &[LIGHTNING_BOLT, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let healer = s.find_on_battlefield(P0, &MASTER_HEALER).unwrap();
    let i = ability_index(&s, healer, "Prevent the next 4");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            healer,
            i,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20);
    // One of the four is left for the Shock.
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 19);
}

#[test]
fn mending_hands_prevents_the_next_four_damage_to_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GLORY_SEEKER])
        .hand(P0, &[MENDING_HANDS, LIGHTNING_BOLT, SHOCK])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let seeker = s.find_on_battlefield(P0, &GLORY_SEEKER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MENDING_HANDS,
        vec![Target::Object(seeker)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(seeker)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(seeker).unwrap().damage, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(seeker)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(seeker).unwrap().damage, 1);
}

#[test]
fn master_splicer_makes_a_golem_and_pumps_golems() {
    let s = Scenario::new()
        .hand(P0, &[MASTER_SPLICER])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &MASTER_SPLICER, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let golems = tokens_named(&s, P0, "Phyrexian Golem Token");
    assert_eq!(golems.len(), 1);
    assert_eq!(
        (s.power(golems[0]), s.toughness(golems[0])),
        (Some(4), Some(4))
    );
    let splicer = s.find_on_battlefield(P0, &MASTER_SPLICER).unwrap();
    assert_eq!(s.power(splicer), Some(1));
}

#[test]
fn master_of_diversion_taps_a_defenders_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[MASTER_OF_DIVERSION])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let master = s.find_on_battlefield(P0, &MASTER_OF_DIVERSION).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack_with(&s, &[master]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.object(bear).unwrap().tapped);
}

#[test]
fn meditation_puzzle_convokes_and_gains_eight() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, BEAR_CUB])
        .hand(P0, &[MEDITATION_PUZZLE])
        .mana(P0, ManaType::White, 3)
        .build();
    let convoked = Payment {
        additional: vec![AdditionalCost::Convoke(vec![
            s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap(),
            s.find_on_battlefield(P0, &BEAR_CUB).unwrap(),
        ])],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &MEDITATION_PUZZLE, vec![], convoked));
    assert_eq!(s.player(P0).life, 28);
}

#[test]
fn mesa_enchantress_may_draw_when_you_cast_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[MESA_ENCHANTRESS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[PACIFISM])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &PACIFISM,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let declined = option(&s, P0, 0);
    assert!(declined.find_in_hand(P0, &FOREST).is_none());
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn mesa_falcon_pumps_its_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[MESA_FALCON])
        .mana(P0, ManaType::White, 2)
        .build();
    let falcon = s.find_on_battlefield(P0, &MESA_FALCON).unwrap();
    let i = ability_index(&s, falcon, "+0/+1");
    let s = resolve_top(&activate(&s, P0, falcon, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(falcon), s.toughness(falcon)), (Some(1), Some(2)));
}

#[test]
fn midnight_guard_untaps_when_another_creature_enters() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[MIDNIGHT_GUARD])
        .hand(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 1)
        .build();
    let guard = s.find_on_battlefield(P0, &MIDNIGHT_GUARD).unwrap();
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(!s.object(guard).unwrap().tapped);
}

#[test]
fn mighty_leap_gives_plus_two_and_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[MIGHTY_LEAP])
        .mana(P0, ManaType::White, 2)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MIGHTY_LEAP,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(4), Some(3)));
    assert!(s.has_keyword(lions, Keyword::Flying));
}

#[test]
fn militia_bugler_finds_a_small_creature() {
    let s = Scenario::new()
        .library(
            P0,
            &[HILL_GIANT, SAVANNAH_LIONS, FOREST, PLAINS, GLORY_SEEKER],
        )
        .hand(P0, &[MILITIA_BUGLER])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &MILITIA_BUGLER, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![giant],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "power 3"
    );
    let lions = find_in_library(&s, P0, &SAVANNAH_LIONS).unwrap();
    let s = choose(&s, P0, vec![lions]);
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
    // The fifth card wasn't looked at: it's on top now.
    let top = *s.player(P0).library.first().unwrap();
    assert_eq!(
        s.object(top).unwrap().card.oracle_id.as_ref(),
        Some(&GLORY_SEEKER)
    );
}

#[test]
fn keyword_creatures_of_the_o_and_p_white_cards() {
    for (card, keywords, pt) in [
        (ORESKOS_SWIFTCLAW, vec![], (3, 1)),
        (PALADIN_EN_VEC, vec![Keyword::FirstStrike], (2, 2)),
        (NOVICE_KNIGHT, vec![Keyword::Defender], (2, 3)),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .build();
        let id = s.find_on_battlefield(P0, &card).unwrap();
        for k in keywords {
            assert!(s.has_keyword(id, k), "{card} has {k:?}");
        }
        assert_eq!((s.power(id), s.toughness(id)), (Some(pt.0), Some(pt.1)));
    }
}

#[test]
fn mobilization_gives_soldiers_vigilance_and_makes_soldiers() {
    let s = Scenario::new()
        .battlefield(P0, &[MOBILIZATION, GLORY_SEEKER, BEAR_CUB])
        .mana(P0, ManaType::White, 3)
        .build();
    let seeker = s.find_on_battlefield(P0, &GLORY_SEEKER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(seeker, Keyword::Vigilance));
    assert!(!s.has_keyword(bear, Keyword::Vigilance));
    let mobilization = s.find_on_battlefield(P0, &MOBILIZATION).unwrap();
    let i = ability_index(&s, mobilization, "Create");
    let s = resolve_top(&activate(&s, P0, mobilization, i, vec![], Payment::from_pool()).unwrap());
    let soldiers = tokens_named(&s, P0, "Soldier Token");
    assert_eq!(soldiers.len(), 1);
    assert!(s.has_keyword(soldiers[0], Keyword::Vigilance));
}

#[test]
fn moment_of_heroism_gives_plus_two_and_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[MOMENT_OF_HEROISM])
        .mana(P0, ManaType::White, 2)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MOMENT_OF_HEROISM,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(4), Some(3)));
    assert!(s.has_keyword(lions, Keyword::Lifelink));
}

#[test]
fn moorland_inquisitor_and_order_of_the_white_shield_gain_first_strike() {
    for card in [MOORLAND_INQUISITOR, ORDER_OF_THE_WHITE_SHIELD] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .mana(P0, ManaType::White, 3)
            .build();
        let id = s.find_on_battlefield(P0, &card).unwrap();
        assert!(!s.has_keyword(id, Keyword::FirstStrike));
        let i = ability_index(&s, id, "gains first strike");
        let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
        assert!(s.has_keyword(id, Keyword::FirstStrike), "{card}");
    }
}

#[test]
fn order_of_the_white_shield_pumps_its_power_and_resists_black() {
    let s = Scenario::new()
        .battlefield(P0, &[ORDER_OF_THE_WHITE_SHIELD])
        .mana(P0, ManaType::White, 2)
        .build();
    let order = s
        .find_on_battlefield(P0, &ORDER_OF_THE_WHITE_SHIELD)
        .unwrap();
    let i = ability_index(&s, order, "+1/+0");
    let s = resolve_top(&activate(&s, P0, order, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(order), s.toughness(order)), (Some(3), Some(1)));
    // Rule 702.16b: black spells can't target it.
    let s = Scenario::new()
        .battlefield(P1, &[ORDER_OF_THE_WHITE_SHIELD])
        .card_in_hand(P0, blast("{B}"))
        .mana(P0, ManaType::Black, 1)
        .build();
    let order = s
        .find_on_battlefield(P1, &ORDER_OF_THE_WHITE_SHIELD)
        .unwrap();
    let blast = s.player(P0).hand[0];
    assert!(
        cast_from(
            &s,
            P0,
            blast,
            vec![Target::Object(order)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn paladin_en_vec_resists_black_and_red_but_not_green() {
    for (cost, mana, protected) in [
        ("{B}", ManaType::Black, true),
        ("{R}", ManaType::Red, true),
        ("{G}", ManaType::Green, false),
    ] {
        let s = Scenario::new()
            .battlefield(P1, &[PALADIN_EN_VEC])
            .card_in_hand(P0, blast(cost))
            .mana(P0, mana, 1)
            .build();
        let paladin = s.find_on_battlefield(P1, &PALADIN_EN_VEC).unwrap();
        let blast = s.player(P0).hand[0];
        let result = cast_from(
            &s,
            P0,
            blast,
            vec![Target::Object(paladin)],
            Payment::from_pool(),
        );
        assert_eq!(result.is_err(), protected, "{cost}");
    }
}

#[test]
fn morale_pumps_only_attacking_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, BEAR_CUB, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[MORALE])
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let plains = all_on_battlefield(&s, P0, &PLAINS);
    let s = attack_with(&s, &[lions]);
    let s = resolve_top(&cast(&s, P0, &MORALE, vec![], Payment::tap(&plains)));
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(3), Some(2)));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(2), Some(2)));
}

#[test]
fn murder_investigation_makes_soldiers_equal_to_the_creatures_power() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .attached(P0, &MURDER_INVESTIGATION, P0, &HILL_GIANT)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(tokens_named(&s, P0, "Soldier Token").len(), 3);
}

#[test]
fn murder_investigation_enchants_only_a_creature_you_control() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[MURDER_INVESTIGATION])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &MURDER_INVESTIGATION,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn noble_purpose_gains_life_from_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[NOBLE_PURPOSE, SAVANNAH_LIONS])
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = hit_unblocked(&s, lions);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn noble_purpose_ignores_noncombat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[NOBLE_PURPOSE])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn northern_paladin_destroys_a_black_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[NORTHERN_PALADIN])
        .battlefield(P1, &[DRUDGE_SKELETONS, BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .build();
    let paladin = s.find_on_battlefield(P0, &NORTHERN_PALADIN).unwrap();
    let skeletons = s.find_on_battlefield(P1, &DRUDGE_SKELETONS).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, paladin, "Destroy");
    assert!(
        activate(
            &s,
            P0,
            paladin,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            paladin,
            i,
            vec![Target::Object(skeletons)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &DRUDGE_SKELETONS).is_none());
}

#[test]
fn novice_knight_attacks_only_while_enchanted_or_equipped() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[NOVICE_KNIGHT])
        .build();
    let knight = s.find_on_battlefield(P0, &NOVICE_KNIGHT).unwrap();
    assert!(try_attack(&s, P0, &[knight], P1).is_err());
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[NOVICE_KNIGHT])
        .attached(P0, &MARKED_BY_HONOR, P0, &NOVICE_KNIGHT)
        .build();
    let knight = s.find_on_battlefield(P0, &NOVICE_KNIGHT).unwrap();
    assert!(try_attack(&s, P0, &[knight], P1).is_ok());
}

#[test]
fn oblivion_ring_exiles_until_it_leaves() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[OBLIVION_RING, DEMYSTIFY])
        .mana(P0, ManaType::White, 4)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &OBLIVION_RING, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    let ring = s.find_on_battlefield(P0, &OBLIVION_RING).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEMYSTIFY,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

#[test]
fn open_the_vaults_returns_artifacts_and_enchantments_from_every_graveyard() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .graveyard(P0, &[GLORIOUS_ANTHEM, PACIFISM, SAVANNAH_LIONS])
        .graveyard(P1, &[BRASS_MAN])
        .hand(P0, &[OPEN_THE_VAULTS])
        .mana(P0, ManaType::White, 6)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OPEN_THE_VAULTS,
        vec![],
        Payment::from_pool(),
    ));
    // Rule 303.4f: the Aura's owner chooses what it enchants as it enters,
    // so not Brass Man, returned at the same time (the card's ruling): the
    // Bear Cub is the only choice.
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.find_on_battlefield(P0, &GLORIOUS_ANTHEM).is_some());
    let pacifism = s.find_on_battlefield(P0, &PACIFISM).unwrap();
    assert_eq!(s.object(pacifism).unwrap().attached_to, Some(bear));
    assert!(s.find_on_battlefield(P1, &BRASS_MAN).is_some());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_none());
}

#[test]
fn order_of_the_sacred_torch_counters_a_black_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ORDER_OF_THE_SACRED_TORCH])
        .card_in_hand(P1, blast("{B}"))
        .mana(P1, ManaType::Black, 1)
        .build();
    let blast = s.player(P1).hand[0];
    let s = cast_from(
        &s,
        P1,
        blast,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = act(&s, GameAction::pass(P1));
    let spell = s.stack.last().unwrap().source_object();
    let order = s
        .find_on_battlefield(P0, &ORDER_OF_THE_SACRED_TORCH)
        .unwrap();
    let i = ability_index(&s, order, "Counter target black spell");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            order,
            i,
            vec![Target::Object(spell)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.stack.is_empty());
    // 1 life paid, no damage taken.
    assert_eq!(s.player(P0).life, 19);
}

#[test]
fn order_of_the_sacred_torch_cant_counter_a_red_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ORDER_OF_THE_SACRED_TORCH])
        .card_in_hand(P1, blast("{R}"))
        .mana(P1, ManaType::Red, 1)
        .build();
    let blast = s.player(P1).hand[0];
    let s = cast_from(
        &s,
        P1,
        blast,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = act(&s, GameAction::pass(P1));
    let spell = s.stack.last().unwrap().source_object();
    let order = s
        .find_on_battlefield(P0, &ORDER_OF_THE_SACRED_TORCH)
        .unwrap();
    let i = ability_index(&s, order, "Counter target black spell");
    assert!(
        activate(
            &s,
            P0,
            order,
            i,
            vec![Target::Object(spell)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn osai_vultures_gets_a_carrion_counter_if_a_creature_died() {
    for (died, counters) in [(true, 1), (false, 0)] {
        let s = Scenario::new()
            .battlefield(P0, &[OSAI_VULTURES])
            .creature_died_this_turn(died)
            .build();
        let vultures = s.find_on_battlefield(P0, &OSAI_VULTURES).unwrap();
        let s = advance_until(&s, |s| s.turn.step == Step::End);
        let s = settle(&s);
        assert_eq!(
            s.object(vultures)
                .unwrap()
                .counter(&CounterKind::Named("carrion".into())),
            counters
        );
    }
}

#[test]
fn osai_vultures_removes_two_carrion_counters_to_pump() {
    let s = Scenario::new()
        .battlefield(P0, &[OSAI_VULTURES])
        .counters(P0, &OSAI_VULTURES, CounterKind::Named("carrion".into()), 2)
        .build();
    let vultures = s.find_on_battlefield(P0, &OSAI_VULTURES).unwrap();
    assert!(s.has_keyword(vultures, Keyword::Flying));
    let i = ability_index(&s, vultures, "Remove two carrion");
    let s = resolve_top(&activate(&s, P0, vultures, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        (s.power(vultures), s.toughness(vultures)),
        (Some(2), Some(2))
    );
    assert!(activate(&s, P0, vultures, i, vec![], Payment::from_pool()).is_err());
}

#[test]
fn pack_leader_pumps_other_dogs_and_shields_them_in_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[PACK_LEADER, ALPINE_WATCHDOG])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let leader = s.find_on_battlefield(P0, &PACK_LEADER).unwrap();
    let watchdog = s.find_on_battlefield(P0, &ALPINE_WATCHDOG).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert_eq!((s.power(leader), s.toughness(leader)), (Some(2), Some(2)));
    assert_eq!(
        (s.power(watchdog), s.toughness(watchdog)),
        (Some(3), Some(3))
    );
    let s = attack_with(&s, &[leader]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, giant, leader);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(s.find_on_battlefield(P0, &PACK_LEADER).is_some());
    assert_eq!(s.object(giant).unwrap().damage, 2);
}

#[test]
fn palace_guard_blocks_any_number_of_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PALACE_GUARD])
        .battlefield(P1, &[SAVANNAH_LIONS, BEAR_CUB])
        .unknown_library(P1, 3)
        .build();
    let guard = s.find_on_battlefield(P0, &PALACE_GUARD).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P1, &[lions, bear], P0);
    let s = to_declare_blockers(&s);
    let s = act(
        &s,
        GameAction::declare_blockers(
            P0,
            vec![
                BlockDeclaration {
                    blocker: guard,
                    attacker: lions,
                },
                BlockDeclaration {
                    blocker: guard,
                    attacker: bear,
                },
            ],
        )
        .build(),
    );
    assert_eq!(s.object(guard).unwrap().blocking, vec![lions, bear]);
}

#[test]
fn paragon_of_new_dawns_pumps_white_creatures_and_grants_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[PARAGON_OF_NEW_DAWNS, SAVANNAH_LIONS, BEAR_CUB])
        .battlefield(P1, &[GLORY_SEEKER])
        .mana(P0, ManaType::White, 1)
        .build();
    let paragon = s.find_on_battlefield(P0, &PARAGON_OF_NEW_DAWNS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let seeker = s.find_on_battlefield(P1, &GLORY_SEEKER).unwrap();
    assert_eq!(s.power(paragon), Some(2));
    assert_eq!(s.power(lions), Some(3));
    assert_eq!(s.power(bear), Some(2));
    assert_eq!(s.power(seeker), Some(2));
    let i = ability_index(&s, paragon, "gains vigilance");
    for not_legal in [paragon, bear, seeker] {
        assert!(
            activate(
                &s,
                P0,
                paragon,
                i,
                vec![Target::Object(not_legal)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = resolve_top(
        &activate(
            &s,
            P0,
            paragon,
            i,
            vec![Target::Object(lions)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(lions, Keyword::Vigilance));
}

#[test]
fn path_of_bravery_pumps_at_starting_life_or_more() {
    for (life, power) in [(20, 3), (25, 3), (19, 2)] {
        let s = Scenario::new()
            .battlefield(P0, &[PATH_OF_BRAVERY, SAVANNAH_LIONS])
            .life(P0, life)
            .build();
        let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
        assert_eq!(s.power(lions), Some(power), "at {life} life");
    }
}

#[test]
fn path_of_bravery_gains_life_per_attacking_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[PATH_OF_BRAVERY, SAVANNAH_LIONS, BEAR_CUB])
        .life(P0, 10)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack_with(&s, &[lions, bear]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 12);
}

#[test]
fn patron_of_the_valiant_adds_a_counter_to_creatures_with_one() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[PATRON_OF_THE_VALIANT])
        .mana(P0, ManaType::White, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PATRON_OF_THE_VALIANT,
        vec![],
        Payment::from_pool(),
    ));
    let patron = s.find_on_battlefield(P0, &PATRON_OF_THE_VALIANT).unwrap();
    assert!(s.has_keyword(patron, Keyword::Flying));
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, bear), 2);
    assert_eq!(plus_counters(&s, lions), 0);
    assert_eq!(plus_counters(&s, patron), 0);
}

#[test]
fn pay_no_heed_prevents_all_damage_from_the_chosen_source() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, PAY_NO_HEED])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = resolve_top(&cast(&s, P0, &PAY_NO_HEED, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![bolt]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 20);
}

#[test]
fn peace_of_mind_discards_for_three_life() {
    let s = Scenario::new()
        .battlefield(P0, &[PEACE_OF_MIND])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .build();
    let peace = s.find_on_battlefield(P0, &PEACE_OF_MIND).unwrap();
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, peace, "You gain 3 life");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            peace,
            index,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(bear)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).life, 23);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

#[test]
fn peach_garden_oath_gains_two_per_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS, PLAINS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[PEACH_GARDEN_OATH])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PEACH_GARDEN_OATH,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 24);
}

#[test]
fn pearl_dragon_gains_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[PEARL_DRAGON])
        .mana(P0, ManaType::White, 2)
        .build();
    let dragon = s.find_on_battlefield(P0, &PEARL_DRAGON).unwrap();
    assert!(s.has_keyword(dragon, Keyword::Flying));
    let s = use_ability(&s, &PEARL_DRAGON, "+0/+1", vec![], Payment::from_pool());
    assert_eq!((s.power(dragon), s.toughness(dragon)), (Some(4), Some(5)));
}

#[test]
fn keyword_and_vanilla_creatures_of_the_p_white_cards() {
    for (card, pt, keywords) in [
        (PEARLED_UNICORN, (2, 2), vec![]),
        (PILLARFIELD_OX, (2, 4), vec![]),
        (PROWLING_CARACAL, (3, 1), vec![]),
        (
            PEGASUS_CHARGER,
            (2, 1),
            vec![Keyword::Flying, Keyword::FirstStrike],
        ),
        (
            PEREGRINE_GRIFFIN,
            (2, 4),
            vec![Keyword::Flying, Keyword::FirstStrike],
        ),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .build();
        let id = s.find_on_battlefield(P0, &card).unwrap();
        assert_eq!((s.power(id), s.toughness(id)), (Some(pt.0), Some(pt.1)));
        for k in keywords {
            assert!(s.has_keyword(id, k));
        }
    }
}

#[test]
fn pegasus_courser_gives_another_attacker_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[PEGASUS_COURSER, BEAR_CUB])
        .build();
    let courser = s.find_on_battlefield(P0, &PEGASUS_COURSER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack_with(&s, &[courser, bear]);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(bear)])
    } else {
        s
    };
    assert!(!s.has_keyword(bear, Keyword::Flying));
    let s = resolve_top(&s);
    assert!(s.has_keyword(bear, Keyword::Flying));
}

#[test]
fn personal_sanctuary_prevents_damage_to_you_during_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[PERSONAL_SANCTUARY])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20);
    // On the opponent's turn it doesn't.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[PERSONAL_SANCTUARY])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 17);
}

#[test]
fn piety_pumps_blocking_creatures_only() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BEAR_CUB, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[PIETY])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &[lions], P0);
    let s = to_declare_blockers(&s);
    let s = block(&s, P0, bear, lions);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(&s, P0, &PIETY, vec![], Payment::tap(&plains)));
    assert_eq!(s.toughness(bear), Some(5));
    assert_eq!(s.toughness(lions), Some(1));
}

#[test]
fn pillar_of_light_exiles_a_creature_with_toughness_four_or_more() {
    let s = Scenario::new()
        .battlefield(P1, &[CRAW_WURM, BEAR_CUB])
        .hand(P0, &[PILLAR_OF_LIGHT])
        .mana(P0, ManaType::White, 3)
        .build();
    let wurm = s.find_on_battlefield(P1, &CRAW_WURM).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &PILLAR_OF_LIGHT,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &PILLAR_OF_LIGHT,
        vec![Target::Object(wurm)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &CRAW_WURM).is_none());
    assert!(s.exile.iter().any(|&id| s.object(id).unwrap().owner == P1));
}

#[test]
fn planar_cleansing_destroys_all_nonland_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, PLAINS, GLORIOUS_ANTHEM])
        .battlefield(P1, &[ALADDINS_RING, AJANI_GOLDMANE, FOREST])
        .hand(P0, &[PLANAR_CLEANSING])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PLANAR_CLEANSING,
        vec![],
        Payment::from_pool(),
    ));
    let left: Vec<_> = s.permanents().map(|o| o.card.name.clone()).collect();
    assert_eq!(left.len(), 2, "{left:?}");
    assert!(s.find_on_battlefield(P0, &PLAINS).is_some());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
}

#[test]
fn preeminent_captain_puts_a_soldier_in_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[PREEMINENT_CAPTAIN])
        .hand(P0, &[ELITE_VANGUARD, BEAR_CUB])
        .build();
    let captain = s.find_on_battlefield(P0, &PREEMINENT_CAPTAIN).unwrap();
    assert!(s.has_keyword(captain, Keyword::FirstStrike));
    let s = resolve_top(&attack_with(&s, &[captain]));
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bear],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not a Soldier"
    );
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_in_hand(P0, &ELITE_VANGUARD).is_some());
    let vanguard = s.find_in_hand(P0, &ELITE_VANGUARD).unwrap();
    let s = choose(&s, P0, vec![vanguard]);
    let vanguard = s.find_on_battlefield(P0, &ELITE_VANGUARD).unwrap();
    let vanguard = s.object(vanguard).unwrap();
    assert!(vanguard.tapped && vanguard.is_attacking());
}

#[test]
fn pride_guardian_gains_three_life_when_it_blocks() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[PRIDE_GUARDIAN])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let guardian = s.find_on_battlefield(P0, &PRIDE_GUARDIAN).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(s.has_keyword(guardian, Keyword::Defender));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &[lions], P0);
    let s = to_declare_blockers(&s);
    let s = block(&s, P0, guardian, lions);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
}

#[test]
fn prismatic_ward_prevents_damage_from_the_chosen_color() {
    // Bolts the warded Bear Cub after choosing the color at `color`.
    let bolted = |color: usize| {
        let s = Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[PRISMATIC_WARD, LIGHTNING_BOLT])
            .mana(P0, ManaType::White, 2)
            .build();
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &PRISMATIC_WARD,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        ));
        enter_choice_for(&s, &PRISMATIC_WARD);
        let s = option(&s, P0, color);
        let s = Scenario::new().mana(P0, ManaType::Red, 1).add_to(&s);
        resolve_top(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        ))
    };
    let s = bolted(3); // red
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    let s = bolted(GREEN);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
}

#[test]
fn prized_elephant_grows_with_a_forest_and_gains_trample() {
    let s = Scenario::new().battlefield(P0, &[PRIZED_ELEPHANT]).build();
    let elephant = s.find_on_battlefield(P0, &PRIZED_ELEPHANT).unwrap();
    assert_eq!(s.power(elephant), Some(3));
    let s = Scenario::new()
        .battlefield(P0, &[PRIZED_ELEPHANT, FOREST])
        .mana(P0, ManaType::Green, 1)
        .build();
    let elephant = s.find_on_battlefield(P0, &PRIZED_ELEPHANT).unwrap();
    assert_eq!(
        (s.power(elephant), s.toughness(elephant)),
        (Some(4), Some(4))
    );
    let s = use_ability(
        &s,
        &PRIZED_ELEPHANT,
        "trample",
        vec![],
        Payment::from_pool(),
    );
    assert!(s.has_keyword(elephant, Keyword::Trample));
}

#[test]
fn purelace_makes_a_permanent_white() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[PURELACE])
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PURELACE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.characteristics(bear).unwrap().colors, vec![Color::White]);
}

#[test]
fn purify_destroys_all_artifacts_and_enchantments() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, GLORIOUS_ANTHEM])
        .battlefield(P1, &[ALADDINS_RING])
        .hand(P0, &[PURIFY])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &PURIFY, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &GLORIOUS_ANTHEM).is_none());
    assert!(s.find_on_battlefield(P1, &ALADDINS_RING).is_none());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

#[test]
fn rain_of_blades_hits_each_attacking_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SAVANNAH_LIONS, PLAINS])
        .battlefield(P1, &[BEAR_CUB, LLANOWAR_ELVES])
        .hand(P0, &[RAIN_OF_BLADES])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = to_declare_attackers(&s);
    let s = p1_attacks(&s, bear);
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAIN_OF_BLADES,
        vec![],
        Payment::tap(&plains),
    ));
    assert_eq!(s.object(bear).unwrap().damage, 1);
    assert!(s.find_on_battlefield(P1, &LLANOWAR_ELVES).is_some());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
}

#[test]
fn raise_the_alarm_makes_two_soldiers() {
    let s = Scenario::new()
        .hand(P0, &[RAISE_THE_ALARM])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAISE_THE_ALARM,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(tokens_named(&s, P0, "Soldier Token").len(), 2);
}

#[test]
fn rambunctious_mutt_destroys_an_opponents_artifact_or_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[GLORIOUS_ANTHEM])
        .battlefield(P1, &[ALADDINS_RING])
        .hand(P0, &[RAMBUNCTIOUS_MUTT])
        .mana(P0, ManaType::White, 5)
        .build();
    let own = s.find_on_battlefield(P0, &GLORIOUS_ANTHEM).unwrap();
    let ring = s.find_on_battlefield(P1, &ALADDINS_RING).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAMBUNCTIOUS_MUTT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(own)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only an opponent's"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(ring)]));
    assert!(s.find_on_battlefield(P1, &ALADDINS_RING).is_none());
    assert!(s.find_on_battlefield(P0, &GLORIOUS_ANTHEM).is_some());
}

#[test]
fn keyword_and_vanilla_creatures_of_the_r_white_cards() {
    for (card, pt, keywords) in [
        (REGAL_UNICORN, (2, 3), vec![]),
        (
            RAZORFOOT_GRIFFIN,
            (2, 2),
            vec![Keyword::Flying, Keyword::FirstStrike],
        ),
        (REPENTANT_BLACKSMITH, (1, 2), vec![]),
        (REMORSEFUL_CLERIC, (2, 1), vec![Keyword::Flying]),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .build();
        let id = s.find_on_battlefield(P0, &card).unwrap();
        assert_eq!((s.power(id), s.toughness(id)), (Some(pt.0), Some(pt.1)));
        for k in keywords {
            assert!(s.has_keyword(id, k));
        }
    }
}

#[test]
fn repentant_blacksmith_has_protection_from_red() {
    let s = Scenario::new()
        .battlefield(P1, &[REPENTANT_BLACKSMITH])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let smith = s.find_on_battlefield(P1, &REPENTANT_BLACKSMITH).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(smith)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn red_ward_gives_protection_from_red_and_stays_attached() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &RED_WARD, P0, &BEAR_CUB)
        .hand(P0, &[LIGHTNING_BOLT, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .life(P1, 20)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let ward = s.find_on_battlefield(P0, &RED_WARD).unwrap();
    assert_eq!(s.object(ward).unwrap().attached_to, Some(bear));
}

#[test]
fn redeem_protects_up_to_two_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS, LLANOWAR_ELVES])
        .hand(P0, &[REDEEM, INFERNO])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 8)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REDEEM,
        vec![Target::Object(bear), Target::Object(lions)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(&s, P0, &INFERNO, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_none());
    assert_eq!(s.player(P0).life, 14);
}

#[test]
fn remorseful_cleric_exiles_a_players_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[REMORSEFUL_CLERIC])
        .graveyard(P0, &[SAVANNAH_LIONS])
        .graveyard(P1, &[BEAR_CUB, LIGHTNING_BOLT])
        .build();
    let s = use_ability(
        &s,
        &REMORSEFUL_CLERIC,
        "Exile target player's graveyard",
        vec![Target::Player(P1)],
        Payment::default(),
    );
    assert!(s.player(P1).graveyard.is_empty());
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_in_graveyard(P0, &REMORSEFUL_CLERIC).is_some());
}

#[test]
fn reprisal_destroys_a_creature_with_power_four_or_more() {
    let s = Scenario::new()
        .battlefield(P1, &[CRAW_WURM, BEAR_CUB])
        .hand(P0, &[REPRISAL])
        .mana(P0, ManaType::White, 2)
        .build();
    let wurm = s.find_on_battlefield(P1, &CRAW_WURM).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &REPRISAL,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &REPRISAL,
        vec![Target::Object(wurm)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &CRAW_WURM).is_some());
}

#[test]
fn resolute_archangel_restores_your_starting_life_total() {
    let archangel_at = |life: i32| {
        let s = Scenario::new()
            .hand(P0, &[RESOLUTE_ARCHANGEL])
            .mana(P0, ManaType::White, 7)
            .life(P0, life)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &RESOLUTE_ARCHANGEL,
            vec![],
            Payment::from_pool(),
        ));
        let angel = s.find_on_battlefield(P0, &RESOLUTE_ARCHANGEL).unwrap();
        assert!(s.has_keyword(angel, Keyword::Flying));
        s
    };
    let s = resolve_top(&archangel_at(7));
    assert_eq!(s.player(P0).life, 20);
    // Not below the starting life total: no trigger.
    let s = archangel_at(25);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).life, 25);
}

/// Casts the lifegain instants in P0's hand, then passes to the end step.
fn resplendent_end_step(gains: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[RESPLENDENT_ANGEL])
        .hand(P0, gains)
        .mana(P0, ManaType::White, 6)
        .unknown_library(P0, 5)
        .build();
    let mut s = s;
    for card in gains {
        s = resolve_top(&cast(&s, P0, card, vec![], Payment::from_pool()));
    }
    advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty())
}

#[test]
fn resplendent_angel_makes_an_angel_after_five_life() {
    let s = resplendent_end_step(&[REVITALIZE, REVIVING_DOSE]);
    assert_eq!(s.player(P0).life, 26);
    let s = resolve_top(&s);
    let angels = tokens_named(&s, P0, "Angel Token");
    assert_eq!(angels.len(), 1);
    assert!(s.has_keyword(angels[0], Keyword::Flying));
    assert!(s.has_keyword(angels[0], Keyword::Vigilance));
    // Three life isn't enough.
    let s = Scenario::new()
        .battlefield(P0, &[RESPLENDENT_ANGEL])
        .hand(P0, &[REVITALIZE])
        .mana(P0, ManaType::White, 2)
        .unknown_library(P0, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &REVITALIZE, vec![], Payment::from_pool()));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty());
}

#[test]
fn resplendent_angel_pumps_and_gains_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[RESPLENDENT_ANGEL])
        .mana(P0, ManaType::White, 6)
        .build();
    let angel = s.find_on_battlefield(P0, &RESPLENDENT_ANGEL).unwrap();
    assert!(s.has_keyword(angel, Keyword::Flying));
    let s = use_ability(
        &s,
        &RESPLENDENT_ANGEL,
        "+2/+2",
        vec![],
        Payment::from_pool(),
    );
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(5), Some(5)));
    assert!(s.has_keyword(angel, Keyword::Lifelink));
}

#[test]
fn resurrection_returns_a_creature_card() {
    let s = Scenario::new()
        .graveyard(P0, &[SERRA_ANGEL])
        .hand(P0, &[RESURRECTION])
        .mana(P0, ManaType::White, 4)
        .build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RESURRECTION,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

#[test]
fn return_to_the_ranks_returns_x_cheap_creatures() {
    let s = Scenario::new()
        .graveyard(P0, &[SAVANNAH_LIONS, LLANOWAR_ELVES, SERRA_ANGEL])
        .hand(P0, &[RETURN_TO_THE_RANKS])
        .mana(P0, ManaType::White, 4)
        .build();
    let card = s.find_in_hand(P0, &RETURN_TO_THE_RANKS).unwrap();
    assert!(
        s.object(card)
            .unwrap()
            .card
            .has_printed_keyword(Keyword::Convoke)
    );
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let elves = s.find_in_graveyard(P0, &LLANOWAR_ELVES).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let try_x = |targets: Vec<ObjectId>, x: u32| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(targets.into_iter().map(Target::Object).collect())
                .x(x)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(try_x(vec![angel], 1).is_err(), "mana value 5");
    assert!(try_x(vec![lions], 2).is_err(), "exactly X targets");
    let s = resolve_top(&try_x(vec![lions, elves], 2).unwrap());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
}

/// An artifact with "{0}: This artifact deals 2 damage to target player."
fn test_rod() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-rod"), "Test Rod", "{0}").with_ability(
        Ability::activated(vec![], vec![TargetSpec::player()], Effect::damage(2, 0))
            .with_text("{0}: This artifact deals 2 damage to target player."),
    )
}

#[test]
fn reverse_polarity_gains_twice_the_damage_from_artifacts() {
    let s = Scenario::new()
        .permanent(P0, test_rod())
        .hand(P0, &[REVERSE_POLARITY, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let rod = s.find_on_battlefield_named(P0, "Test Rod").unwrap();
    let index = ability_index(&s, rod, "2 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            rod,
            index,
            vec![Target::Player(P0)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 15);
    let s = resolve_top(&cast(
        &s,
        P0,
        &REVERSE_POLARITY,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 19);
}

#[test]
fn revitalize_and_reviving_dose_gain_three_and_draw() {
    for card in [REVITALIZE, REVIVING_DOSE] {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&card))
            .mana(P0, ManaType::White, 3)
            .library(P0, &[PLAINS])
            .build();
        let s = resolve_top(&cast(&s, P0, &card, vec![], Payment::from_pool()));
        assert_eq!(s.player(P0).life, 23);
        assert!(s.find_in_hand(P0, &PLAINS).is_some());
    }
}

#[test]
fn reya_dawnbringer_may_return_a_creature_each_upkeep() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[REYA_DAWNBRINGER])
        .graveyard(P0, &[SERRA_ANGEL])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let reya = s.find_on_battlefield(P0, &REYA_DAWNBRINGER).unwrap();
    assert!(s.has_keyword(reya, Keyword::Flying));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && (!s.stack.is_empty() || s.pending.is_some())
    });
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
        choose_targets(&s, P0, vec![Target::Object(angel)])
    } else {
        s
    };
    assert_eq!(s.turn.step, Step::Upkeep);
    let s = resolve_top(&s);
    let declined = option(&s, P0, 0);
    assert!(declined.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

#[test]
fn rhox_faithmender_doubles_life_gained() {
    let s = Scenario::new()
        .battlefield(P0, &[RHOX_FAITHMENDER])
        .hand(P0, &[REVITALIZE])
        .mana(P0, ManaType::White, 2)
        .unknown_library(P0, 2)
        .build();
    let rhox = s.find_on_battlefield(P0, &RHOX_FAITHMENDER).unwrap();
    assert!(s.has_keyword(rhox, Keyword::Lifelink));
    let s = resolve_top(&cast(&s, P0, &REVITALIZE, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 26);
}

#[test]
fn rhox_pikemaster_gives_other_soldiers_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[RHOX_PIKEMASTER, ELITE_VANGUARD, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let pikemaster = s.find_on_battlefield(P0, &RHOX_PIKEMASTER).unwrap();
    let vanguard = s.find_on_battlefield(P0, &ELITE_VANGUARD).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(pikemaster, Keyword::FirstStrike));
    assert!(s.has_keyword(vanguard, Keyword::FirstStrike));
    assert!(!s.has_keyword(bear, Keyword::FirstStrike));
}

#[test]
fn righteousness_pumps_a_blocking_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BEAR_CUB, PLAINS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[RIGHTEOUSNESS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &[lions], P0);
    let s = to_declare_blockers(&s);
    let s = block(&s, P0, bear, lions);
    let s = act(&s, GameAction::pass(P1));
    assert!(
        try_cast(
            &s,
            P0,
            &RIGHTEOUSNESS,
            vec![Target::Object(lions)],
            Payment::tap(&plains)
        )
        .is_err(),
        "an attacker"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &RIGHTEOUSNESS,
        vec![Target::Object(bear)],
        Payment::tap(&plains),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(9), Some(9)));
}

#[test]
fn roc_egg_hatches_a_bird_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[ROC_EGG])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let egg = s.find_on_battlefield(P0, &ROC_EGG).unwrap();
    assert!(s.has_keyword(egg, Keyword::Defender));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(egg)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let birds = tokens_named(&s, P0, "Bird Token");
    assert_eq!(birds.len(), 1);
    assert_eq!(
        (s.power(birds[0]), s.toughness(birds[0])),
        (Some(3), Some(3))
    );
    assert!(s.has_keyword(birds[0], Keyword::Flying));
}

#[test]
fn rolling_stones_lets_walls_attack() {
    let s = Scenario::new().battlefield(P0, &[ANGELIC_WALL]).build();
    let wall = s.find_on_battlefield(P0, &ANGELIC_WALL).unwrap();
    assert!(try_attack(&to_declare_attackers(&s), P0, &[wall], P1).is_err());
    let s = Scenario::new()
        .battlefield(P0, &[ANGELIC_WALL, ROLLING_STONES])
        .build();
    let wall = s.find_on_battlefield(P0, &ANGELIC_WALL).unwrap();
    assert!(try_attack(&to_declare_attackers(&s), P0, &[wall], P1).is_ok());
}

// ----- Rule of Law – Seraph of the Masses ------------------------------------

#[test]
fn rule_of_law_allows_one_spell_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[RULE_OF_LAW])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn rustwing_falcon_has_flying() {
    let s = Scenario::new().battlefield(P0, &[RUSTWING_FALCON]).build();
    let falcon = s.find_on_battlefield(P0, &RUSTWING_FALCON).unwrap();
    assert!(s.has_keyword(falcon, Keyword::Flying));
    assert_eq!((s.power(falcon), s.toughness(falcon)), (Some(1), Some(2)));
}

#[test]
fn sacred_nectar_gains_four_life() {
    let s = Scenario::new()
        .hand(P0, &[SACRED_NECTAR])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &SACRED_NECTAR, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 24);
}

#[test]
fn safe_passage_prevents_damage_to_you_and_your_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[SAFE_PASSAGE])
        .mana(P0, ManaType::White, 3)
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let bolt = |s: &GameState, t| cast(s, P1, &LIGHTNING_BOLT, vec![t], Payment::from_pool());
    let s = bolt(&s, Target::Player(P0));
    let s = bolt(&s, Target::Object(bear));
    let s = bolt(&s, Target::Object(lions));
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast(&s, P0, &SAFE_PASSAGE, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.object(bear).unwrap().damage, 0);
    // An opponent's creature isn't protected.
    assert!(s.object(lions).is_none_or(|o| o.zone != Zone::Battlefield));
}

#[test]
fn samite_healer_prevents_the_next_one_damage() {
    let s = p1_can_bolt(Scenario::new().battlefield(P0, &[SAMITE_HEALER]));
    let (s, _) = p1_bolts(&s, Target::Player(P0));
    let healer = s.find_on_battlefield(P0, &SAMITE_HEALER).unwrap();
    let s = activate(
        &s,
        P0,
        healer,
        ability_index(&s, healer, "Prevent the next 1"),
        vec![Target::Player(P0)],
        Payment::default(),
    )
    .unwrap();
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 18);
}

#[test]
fn sanctified_charge_pumps_and_gives_white_creatures_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, BEAR_CUB])
        .hand(P0, &[SANCTIFIED_CHARGE])
        .mana(P0, ManaType::White, 5)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SANCTIFIED_CHARGE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(4), Some(2)));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(3)));
    assert!(s.has_keyword(lions, Keyword::FirstStrike));
    assert!(!s.has_keyword(bear, Keyword::FirstStrike));
}

#[test]
fn sanctimony_may_gain_life_when_an_opponent_taps_a_mountain() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SANCTIMONY])
        .battlefield(P1, &[MOUNTAIN])
        .build();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let s = activate(&s, P1, mountain, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P1).mana_pool.get(ManaType::Red), 1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn sanctimony_ignores_your_own_mountains() {
    let s = Scenario::new()
        .battlefield(P0, &[SANCTIMONY, MOUNTAIN])
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = activate(&s, P0, mountain, 0, vec![], Payment::default()).unwrap();
    assert!(s.stack.is_empty());
}

#[test]
fn sanctum_of_tranquil_light_taps_for_less_per_shrine() {
    let s = Scenario::new()
        .battlefield(P0, &[SANCTUM_OF_TRANQUIL_LIGHT])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    // It is a Shrine itself: {4}{W}.
    let s = use_ability(
        &s,
        &SANCTUM_OF_TRANQUIL_LIGHT,
        "Tap target creature",
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    assert!(s.object(angel).unwrap().tapped);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

#[test]
fn savannah_sage_gains_two_life_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[SAVANNAH_SAGE])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_SAGE, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn seasoned_hallowblade_discards_to_tap_and_become_indestructible() {
    let s = Scenario::new()
        .battlefield(P0, &[SEASONED_HALLOWBLADE])
        .hand(P0, &[BEAR_CUB])
        .build();
    let blade = s.find_on_battlefield(P0, &SEASONED_HALLOWBLADE).unwrap();
    let card = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = activate(
        &s,
        P0,
        blade,
        ability_index(&s, blade, "Discard a card"),
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(card)],
            ..Payment::default()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.object(blade).unwrap().tapped);
    assert!(s.has_keyword(blade, Keyword::Indestructible));
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

#[test]
fn seasoned_marshal_may_tap_a_creature_when_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[SEASONED_MARSHAL])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let marshal = s.find_on_battlefield(P0, &SEASONED_MARSHAL).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack_with(&s, &[marshal]);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(angel)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.object(angel).unwrap().tapped);
}

#[test]
fn secure_the_scene_exiles_and_gives_its_controller_a_soldier() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SECURE_THE_SCENE])
        .mana(P0, ManaType::White, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SECURE_THE_SCENE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(s.exile.len(), 1);
    assert_eq!(tokens_named(&s, P1, "Soldier Token").len(), 1);
    assert!(tokens_named(&s, P0, "Soldier Token").is_empty());
}

#[test]
fn seeker_lets_only_artifact_or_white_creatures_block() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &SEEKER, P0, &BEAR_CUB)
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS, ORNITHOPTER])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let grizzly = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let thopter = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let s = to_declare_blockers(&attack_with(&s, &[bear]));
    let can_block = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: bear,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    assert!(!can_block(grizzly));
    assert!(can_block(lions));
    assert!(can_block(thopter));
}

#[test]
fn selfless_cathar_sacrifices_to_pump_the_team() {
    let s = Scenario::new()
        .battlefield(P0, &[SELFLESS_CATHAR, BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = use_ability(
        &s,
        &SELFLESS_CATHAR,
        "Creatures you control get",
        vec![],
        Payment::from_pool(),
    );
    assert!(s.find_on_battlefield(P0, &SELFLESS_CATHAR).is_none());
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
}

#[test]
fn selfless_savior_makes_another_creature_indestructible() {
    let s = Scenario::new()
        .battlefield(P0, &[SELFLESS_SAVIOR, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let savior = s.find_on_battlefield(P0, &SELFLESS_SAVIOR).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let i = ability_index(&s, savior, "Sacrifice this creature");
    for illegal in [savior, lions] {
        assert!(
            activate(
                &s,
                P0,
                savior,
                i,
                vec![Target::Object(illegal)],
                Payment::default()
            )
            .is_err()
        );
    }
    let s = resolve_top(
        &activate(
            &s,
            P0,
            savior,
            i,
            vec![Target::Object(bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &SELFLESS_SAVIOR).is_none());
    assert!(s.has_keyword(bear, Keyword::Indestructible));
}

#[test]
fn sentinel_sliver_gives_slivers_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[SENTINEL_SLIVER, BLUR_SLIVER, BEAR_CUB])
        .battlefield(P1, &[BLUR_SLIVER])
        .build();
    let sentinel = s.find_on_battlefield(P0, &SENTINEL_SLIVER).unwrap();
    let blur = s.find_on_battlefield(P0, &BLUR_SLIVER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BLUR_SLIVER).unwrap();
    assert!(s.has_keyword(sentinel, Keyword::Vigilance));
    assert!(s.has_keyword(blur, Keyword::Vigilance));
    assert!(!s.has_keyword(bear, Keyword::Vigilance));
    assert!(!s.has_keyword(theirs, Keyword::Vigilance));
}

#[test]
fn sentinel_of_the_eternal_watch_taps_a_creature_on_each_opponents_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SENTINEL_OF_THE_ETERNAL_WATCH, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let sentinel = s
        .find_on_battlefield(P0, &SENTINEL_OF_THE_ETERNAL_WATCH)
        .unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(sentinel, Keyword::Vigilance));
    let s = to_beginning_of_combat(&s);
    let s = match s.pending {
        Some(Decision::TriggerTargets { .. }) => {
            // Only that player's creatures are legal.
            assert!(
                apply(
                    &s,
                    GameAction::ChooseTargets {
                        player: P0,
                        targets: vec![Target::Object(bear)]
                    },
                    &ApplyFlags::NONE
                )
                .is_err()
            );
            choose_targets(&s, P0, vec![Target::Object(angel)])
        }
        _ => s,
    };
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.object(angel).unwrap().tapped);
}

#[test]
fn sentinel_of_the_eternal_watch_doesnt_trigger_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[SENTINEL_OF_THE_ETERNAL_WATCH])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let s = to_beginning_of_combat(&s);
    assert!(s.stack.is_empty());
    assert_eq!(s.turn.step, Step::DeclareAttackers);
}

#[test]
fn seraph_of_the_masses_counts_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SERAPH_OF_THE_MASSES, BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let seraph = s.find_on_battlefield(P0, &SERAPH_OF_THE_MASSES).unwrap();
    assert_eq!((s.power(seraph), s.toughness(seraph)), (Some(3), Some(3)));
    assert!(s.has_keyword(seraph, Keyword::Flying));
    assert!(s.has_keyword(seraph, Keyword::Convoke));
}

// ----- Seraph of the Sword – Skyhunter Skirmisher ------------------------------

#[test]
fn seraph_of_the_sword_prevents_combat_damage_to_itself() {
    let (s, seraph, lions) = p0_blocks_lions(
        Scenario::new().battlefield(P0, &[SERAPH_OF_THE_SWORD]),
        &SERAPH_OF_THE_SWORD,
    );
    assert!(s.has_keyword(seraph, Keyword::Flying));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.object(seraph).unwrap().damage, 0);
    assert!(s.object(lions).is_none_or(|o| o.zone != Zone::Battlefield));
}

#[test]
fn seraph_of_the_sword_takes_noncombat_damage() {
    let s = p1_can_bolt(Scenario::new().battlefield(P0, &[SERAPH_OF_THE_SWORD]));
    let seraph = s.find_on_battlefield(P0, &SERAPH_OF_THE_SWORD).unwrap();
    let (s, _) = p1_bolts(&s, Target::Object(seraph));
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &SERAPH_OF_THE_SWORD).is_none());
}

#[test]
fn serenity_destroys_artifacts_and_enchantments_in_your_upkeep() {
    let s = Scenario::new()
        .step(Step::End)
        .active_player(P1)
        .battlefield(P0, &[SERENITY, BEAR_CUB])
        .battlefield(P1, &[ORNITHOPTER, RULE_OF_LAW])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SERENITY).is_none());
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_none());
    assert!(s.find_on_battlefield(P1, &RULE_OF_LAW).is_none());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

#[test]
fn serra_advocate_pumps_an_attacking_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ADVOCATE, BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let advocate = s.find_on_battlefield(P0, &SERRA_ADVOCATE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert!(s.has_keyword(advocate, Keyword::Flying));
    let i = ability_index(&s, advocate, "Target attacking or blocking");
    assert!(
        activate(
            &s,
            P0,
            advocate,
            i,
            vec![Target::Object(bear)],
            Payment::default()
        )
        .is_err()
    );
    let s = attack_with(&s, &[bear]);
    assert!(
        activate(
            &s,
            P0,
            advocate,
            i,
            vec![Target::Object(lions)],
            Payment::default()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            advocate,
            i,
            vec![Target::Object(bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
}

#[test]
fn serra_ascendant_grows_at_thirty_life() {
    let s = Scenario::new()
        .life(P0, 30)
        .battlefield(P0, &[SERRA_ASCENDANT])
        .build();
    let ascendant = s.find_on_battlefield(P0, &SERRA_ASCENDANT).unwrap();
    assert_eq!(
        (s.power(ascendant), s.toughness(ascendant)),
        (Some(6), Some(6))
    );
    assert!(s.has_keyword(ascendant, Keyword::Flying));
    assert!(s.has_keyword(ascendant, Keyword::Lifelink));
    let s = Scenario::new()
        .life(P0, 29)
        .battlefield(P0, &[SERRA_ASCENDANT])
        .build();
    let ascendant = s.find_on_battlefield(P0, &SERRA_ASCENDANT).unwrap();
    assert_eq!(
        (s.power(ascendant), s.toughness(ascendant)),
        (Some(1), Some(1))
    );
    assert!(!s.has_keyword(ascendant, Keyword::Flying));
}

#[test]
fn serra_avatar_is_as_big_as_your_life_and_shuffles_back_when_it_dies() {
    let s = p1_can_bolt(Scenario::new().life(P0, 3).battlefield(P0, &[SERRA_AVATAR]));
    let avatar = s.find_on_battlefield(P0, &SERRA_AVATAR).unwrap();
    assert_eq!((s.power(avatar), s.toughness(avatar)), (Some(3), Some(3)));
    let (s, _) = p1_bolts(&s, Target::Object(avatar));
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &SERRA_AVATAR).is_none());
    assert!(s.player(P0).graveyard.is_empty());
    assert!(find_in_library(&s, P0, &SERRA_AVATAR).is_some());
}

#[test]
fn serra_avatar_shuffles_back_when_discarded() {
    let s = Scenario::new()
        .permanent(P0, discarder())
        .hand(P0, &[SERRA_AVATAR])
        .build();
    let card = s.find_in_hand(P0, &SERRA_AVATAR).unwrap();
    let s = discard_for_life(&s, card);
    let s = settle(&s);
    assert!(s.player(P0).graveyard.is_empty());
    assert!(find_in_library(&s, P0, &SERRA_AVATAR).is_some());
}

#[test]
fn serra_avenger_cant_be_cast_in_your_first_three_turns() {
    let early = Scenario::new()
        .turns_taken(P0, 3)
        .hand(P0, &[SERRA_AVENGER])
        .mana(P0, ManaType::White, 2)
        .build();
    assert!(try_cast(&early, P0, &SERRA_AVENGER, vec![], Payment::from_pool()).is_err());
    let later = Scenario::new()
        .turns_taken(P0, 4)
        .hand(P0, &[SERRA_AVENGER])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(
        &later,
        P0,
        &SERRA_AVENGER,
        vec![],
        Payment::from_pool(),
    ));
    let avenger = s.find_on_battlefield(P0, &SERRA_AVENGER).unwrap();
    assert!(s.has_keyword(avenger, Keyword::Flying));
    assert!(s.has_keyword(avenger, Keyword::Vigilance));
}

#[test]
fn serra_paladin_prevents_one_damage() {
    let s = p1_can_bolt(Scenario::new().battlefield(P0, &[SERRA_PALADIN]));
    let (s, _) = p1_bolts(&s, Target::Player(P0));
    let paladin = s.find_on_battlefield(P0, &SERRA_PALADIN).unwrap();
    let s = activate(
        &s,
        P0,
        paladin,
        ability_index(&s, paladin, "Prevent the next 1"),
        vec![Target::Player(P0)],
        Payment::default(),
    )
    .unwrap();
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 18);
}

#[test]
fn serra_paladin_gives_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_PALADIN, BEAR_CUB])
        .mana(P0, ManaType::White, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = use_ability(
        &s,
        &SERRA_PALADIN,
        "gains vigilance",
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    assert!(s.has_keyword(bear, Keyword::Vigilance));
}

#[test]
fn serras_blessing_gives_your_creatures_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRAS_BLESSING, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(s.has_keyword(bear, Keyword::Vigilance));
    assert!(!s.has_keyword(lions, Keyword::Vigilance));
}

#[test]
fn serras_embrace_gives_plus_two_flying_and_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &SERRAS_EMBRACE, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    assert!(s.has_keyword(bear, Keyword::Flying));
    assert!(s.has_keyword(bear, Keyword::Vigilance));
}

#[test]
fn serras_guardian_gives_other_creatures_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRAS_GUARDIAN, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let guardian = s.find_on_battlefield(P0, &SERRAS_GUARDIAN).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(s.has_keyword(guardian, Keyword::Flying));
    assert!(s.has_keyword(guardian, Keyword::Vigilance));
    assert!(s.has_keyword(bear, Keyword::Vigilance));
    assert!(!s.has_keyword(lions, Keyword::Vigilance));
}

#[test]
fn shield_mare_gains_life_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[SHIELD_MARE])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &SHIELD_MARE, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
}

#[test]
fn shield_mare_gains_life_when_an_opponent_targets_it() {
    let s = p1_can_bolt(Scenario::new().battlefield(P0, &[SHIELD_MARE]));
    let mare = s.find_on_battlefield(P0, &SHIELD_MARE).unwrap();
    let (s, _) = p1_bolts(&s, Target::Object(mare));
    assert_eq!(s.stack.len(), 2);
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 23);
    assert!(s.find_on_battlefield(P0, &SHIELD_MARE).is_none());
}

#[test]
fn shield_mare_cant_be_blocked_by_red_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SHIELD_MARE])
        .battlefield(P1, &[HILL_GIANT, BEAR_CUB])
        .build();
    let mare = s.find_on_battlefield(P0, &SHIELD_MARE).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = to_declare_blockers(&attack_with(&s, &[mare]));
    let can_block = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: mare,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    assert!(!can_block(giant));
    assert!(can_block(bear));
}

#[test]
fn shield_wall_gives_your_creatures_plus_zero_plus_two() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[SHIELD_WALL])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(&s, P0, &SHIELD_WALL, vec![], Payment::from_pool()));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(2), Some(4)));
    assert_eq!(s.toughness(lions), Some(1));
}

#[test]
fn show_of_valor_gives_plus_two_plus_four() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[SHOW_OF_VALOR])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOW_OF_VALOR,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(6)));
}

#[test]
fn siege_striker_grows_for_each_creature_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[SIEGE_STRIKER, BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let striker = s.find_on_battlefield(P0, &SIEGE_STRIKER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert!(s.has_keyword(striker, Keyword::DoubleStrike));
    let s = resolve_top(&attack_with(&s, &[striker]));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::TapAnyNumber { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a tap choice, got {:?}", s.pending);
    };
    // The attacking Siege Striker is tapped already.
    assert_eq!(candidates.len(), 2);
    let s = choose(&s, P0, vec![bear, lions]);
    assert!(s.object(bear).unwrap().tapped);
    assert!(s.object(lions).unwrap().tapped);
    assert_eq!((s.power(striker), s.toughness(striker)), (Some(3), Some(3)));
}

#[test]
fn sigil_of_the_empty_throne_makes_an_angel_per_enchantment_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[SIGIL_OF_THE_EMPTY_THRONE])
        .hand(P0, &[SERRAS_BLESSING, SHOW_OF_VALOR])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::White, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(&s, P0, &SERRAS_BLESSING, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let angels = tokens_named(&s, P0, "Angel Token");
    assert_eq!(angels.len(), 1);
    assert!(s.has_keyword(angels[0], Keyword::Flying));
    assert_eq!(
        (s.power(angels[0]), s.toughness(angels[0])),
        (Some(4), Some(4))
    );
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &SHOW_OF_VALOR,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn sigiled_contender_has_lifelink_with_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[SIGILED_CONTENDER])
        .build();
    let contender = s.find_on_battlefield(P0, &SIGILED_CONTENDER).unwrap();
    assert!(!s.has_keyword(contender, Keyword::Lifelink));
    let s = Scenario::new()
        .battlefield(P0, &[SIGILED_CONTENDER])
        .counters(P0, &SIGILED_CONTENDER, CounterKind::PlusOnePlusOne, 1)
        .build();
    let contender = s.find_on_battlefield(P0, &SIGILED_CONTENDER).unwrap();
    assert!(s.has_keyword(contender, Keyword::Lifelink));
}

#[test]
fn silence_stops_opponents_casting_this_turn() {
    let s = p1_can_bolt(
        Scenario::new()
            .hand(P0, &[SILENCE])
            .mana(P0, ManaType::White, 1),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(&s, P0, &SILENCE, vec![], Payment::from_pool()));
    assert_eq!(s.priority, Some(P1));
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn white_vanilla_and_keyword_creatures_of_seraph_to_skyhunter() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                SIEGE_MASTODON,
                SILVERBEAK_GRIFFIN,
                SILVERCOAT_LION,
                SKYHUNTER_PATROL,
                SKYHUNTER_PROWLER,
                SKYHUNTER_SKIRMISHER,
            ],
        )
        .build();
    let id = |c: &OracleId| s.find_on_battlefield(P0, c).unwrap();
    let pt = |c: &OracleId| (s.power(id(c)), s.toughness(id(c)));
    assert_eq!(pt(&SIEGE_MASTODON), (Some(3), Some(5)));
    assert_eq!(pt(&SILVERCOAT_LION), (Some(2), Some(2)));
    assert!(s.has_keyword(id(&SILVERBEAK_GRIFFIN), Keyword::Flying));
    for (card, kw) in [
        (&SKYHUNTER_PATROL, Keyword::FirstStrike),
        (&SKYHUNTER_PROWLER, Keyword::Vigilance),
        (&SKYHUNTER_SKIRMISHER, Keyword::DoubleStrike),
    ] {
        assert!(s.has_keyword(id(card), Keyword::Flying));
        assert!(s.has_keyword(id(card), kw));
    }
}

#[test]
fn white_vanilla_and_keyword_creatures_of_skyshroud_to_staunch() {
    let s = Scenario::new()
        .battlefield(P0, &[SKYSHROUD_FALCON, STANDING_TROOPS, STAUNCH_SHIELDMATE])
        .build();
    let id = |c: &OracleId| s.find_on_battlefield(P0, c).unwrap();
    let pt = |c: &OracleId| (s.power(id(c)), s.toughness(id(c)));
    assert_eq!(pt(&SKYSHROUD_FALCON), (Some(1), Some(1)));
    assert!(s.has_keyword(id(&SKYSHROUD_FALCON), Keyword::Flying));
    assert!(s.has_keyword(id(&SKYSHROUD_FALCON), Keyword::Vigilance));
    assert_eq!(pt(&STANDING_TROOPS), (Some(1), Some(4)));
    assert!(s.has_keyword(id(&STANDING_TROOPS), Keyword::Vigilance));
    assert_eq!(pt(&STAUNCH_SHIELDMATE), (Some(1), Some(3)));
}

#[test]
fn solemn_offering_destroys_an_artifact_and_gains_four() {
    let s = Scenario::new()
        .battlefield(P1, &[ORNITHOPTER])
        .hand(P0, &[SOLEMN_OFFERING])
        .mana(P0, ManaType::White, 3)
        .build();
    let thopter = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOLEMN_OFFERING,
        vec![Target::Object(thopter)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &ORNITHOPTER).is_some());
    assert_eq!(s.player(P0).life, 24);
}

#[test]
fn solidarity_gives_your_creatures_plus_zero_plus_five() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[SOLIDARITY])
        .mana(P0, ManaType::White, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(&s, P0, &SOLIDARITY, vec![], Payment::from_pool()));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(2), Some(7)));
    assert_eq!(s.toughness(lions), Some(1));
}

#[test]
fn soul_warden_gains_a_life_for_each_other_creature_entering() {
    let s = Scenario::new()
        .battlefield(P0, &[SOUL_WARDEN])
        .hand(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn soul_warden_counts_opponents_creatures_too() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SOUL_WARDEN])
        .hand(P1, &[SAVANNAH_LIONS])
        .mana(P1, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(&s, P1, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn soul_of_theros_rallies_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SOUL_OF_THEROS, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 6)
        .build();
    let soul = s.find_on_battlefield(P0, &SOUL_OF_THEROS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(s.has_keyword(soul, Keyword::Vigilance));
    let s = use_ability(
        &s,
        &SOUL_OF_THEROS,
        "{4}{W}{W}: ",
        vec![],
        Payment::from_pool(),
    );
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    assert_eq!(s.power(soul), Some(8));
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
    assert!(s.has_keyword(bear, Keyword::Lifelink));
    assert_eq!(s.power(lions), Some(2));
    assert!(!s.has_keyword(lions, Keyword::FirstStrike));
}

#[test]
fn soul_of_theros_works_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .graveyard(P0, &[SOUL_OF_THEROS])
        .mana(P0, ManaType::White, 6)
        .build();
    let soul = s.find_in_graveyard(P0, &SOUL_OF_THEROS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, soul, "Exile this card");
    let s = resolve_top(&activate(&s, P0, soul, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(bear), Some(4));
    assert!(s.has_keyword(bear, Keyword::Lifelink));
    assert!(s.find_in_graveyard(P0, &SOUL_OF_THEROS).is_none());
    assert!(!s.exile.is_empty());
}

#[test]
fn soulmender_taps_to_gain_one_life() {
    let s = Scenario::new().battlefield(P0, &[SOULMENDER]).build();
    let s = use_ability(&s, &SOULMENDER, "{T}", vec![], Payment::default());
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn southern_paladin_destroys_a_red_permanent_only() {
    let s = Scenario::new()
        .battlefield(P0, &[SOUTHERN_PALADIN])
        .battlefield(P1, &[HILL_GIANT, BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .build();
    let paladin = s.find_on_battlefield(P0, &SOUTHERN_PALADIN).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, paladin, "Destroy");
    assert!(
        activate(
            &s,
            P0,
            paladin,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            paladin,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

#[test]
fn speaker_of_the_heavens_makes_an_angel_only_at_starting_life_plus_seven() {
    let s = Scenario::new().battlefield(P0, &[SPEAKER_OF_THE_HEAVENS]);
    let low = s.build();
    let speaker = low
        .find_on_battlefield(P0, &SPEAKER_OF_THE_HEAVENS)
        .unwrap();
    assert!(low.has_keyword(speaker, Keyword::Vigilance));
    assert!(low.has_keyword(speaker, Keyword::Lifelink));
    let i = ability_index(&low, speaker, "Create a 4/4");
    assert!(activate(&low, P0, speaker, i, vec![], Payment::default()).is_err());
    let s = Scenario::new()
        .battlefield(P0, &[SPEAKER_OF_THE_HEAVENS])
        .life(P0, 27)
        .build();
    let speaker = s.find_on_battlefield(P0, &SPEAKER_OF_THE_HEAVENS).unwrap();
    let s = resolve_top(&activate(&s, P0, speaker, i, vec![], Payment::default()).unwrap());
    let angels = tokens_named(&s, P0, "Angel Token");
    assert_eq!(angels.len(), 1);
    assert!(s.has_keyword(angels[0], Keyword::Flying));
    assert_eq!(s.power(angels[0]), Some(4));
}

#[test]
fn speaker_of_the_heavens_is_sorcery_speed() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SPEAKER_OF_THE_HEAVENS])
        .life(P0, 30)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let speaker = s.find_on_battlefield(P0, &SPEAKER_OF_THE_HEAVENS).unwrap();
    let i = ability_index(&s, speaker, "Create a 4/4");
    assert!(activate(&s, P0, speaker, i, vec![], Payment::default()).is_err());
}

#[test]
fn spirit_bonds_may_pay_for_a_spirit_when_a_nontoken_creature_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[SPIRIT_BONDS])
        .hand(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let declined = pay(&s, P0, None);
    assert!(tokens_named(&declined, P0, "Spirit Token").is_empty());
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let spirits = tokens_named(&s, P0, "Spirit Token");
    assert_eq!(spirits.len(), 1);
    assert!(s.has_keyword(spirits[0], Keyword::Flying));
    // The Spirit token entering doesn't trigger it (nontoken only).
    assert!(s.stack.is_empty());
}

#[test]
fn spirit_bonds_sacrifices_a_spirit_to_make_a_non_spirit_indestructible() {
    let s = Scenario::new()
        .battlefield(P0, &[SPIRIT_BONDS, BEAR_CUB])
        .hand(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    let s = pay(&resolve_top(&s), P0, Some(Payment::from_pool()));
    let spirit = tokens_named(&s, P0, "Spirit Token")[0];
    let bonds = s.find_on_battlefield(P0, &SPIRIT_BONDS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, bonds, "Sacrifice a Spirit");
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(spirit)],
        ..Payment::from_pool()
    };
    assert!(
        activate(
            &s,
            P0,
            bonds,
            i,
            vec![Target::Object(spirit)],
            payment.clone()
        )
        .is_err(),
        "a Spirit isn't a legal target"
    );
    let s = resolve_top(&activate(&s, P0, bonds, i, vec![Target::Object(bear)], payment).unwrap());
    assert!(s.has_keyword(bear, Keyword::Indestructible));
    assert!(tokens_named(&s, P0, "Spirit Token").is_empty());
}

#[test]
fn spirit_link_gains_life_equal_to_the_damage_dealt() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .attached(P0, &SPIRIT_LINK, P0, &HILL_GIANT)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = hit_unblocked(&s, giant);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23);
}

#[test]
fn spirit_link_on_an_opponents_creature_gains_you_the_life() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &SPIRIT_LINK, P1, &HILL_GIANT)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    // A creature that deals no damage doesn't trigger it.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn spirit_mantle_gives_plus_one_and_protection_from_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &SPIRIT_MANTLE, P0, &BEAR_CUB)
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    let s = to_declare_blockers(&attack_with(&s, &[bear]));
    // Rule 702.16e: it can't be blocked by creatures.
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: giant,
                    attacker: bear,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
}

#[test]
fn spirit_weaver_pumps_a_green_or_blue_creature_only() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                SPIRIT_WEAVER,
                BEAR_CUB,
                MERFOLK_OF_THE_PEARL_TRIDENT,
                SAVANNAH_LIONS,
            ],
        )
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let weaver = s.find_on_battlefield(P0, &SPIRIT_WEAVER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let merfolk = s
        .find_on_battlefield(P0, &MERFOLK_OF_THE_PEARL_TRIDENT)
        .unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert!(
        activate(
            &s,
            P0,
            weaver,
            0,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            weaver,
            0,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            weaver,
            0,
            vec![Target::Object(merfolk)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(2), Some(3)));
    assert_eq!(s.toughness(merfolk), Some(2));
}

#[test]
fn squad_captain_enters_with_a_counter_per_other_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SQUAD_CAPTAIN])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &SQUAD_CAPTAIN, vec![], Payment::from_pool()));
    let captain = s.find_on_battlefield(P0, &SQUAD_CAPTAIN).unwrap();
    assert_eq!(plus_counters(&s, captain), 2);
    assert_eq!(s.power(captain), Some(4));
    assert!(s.has_keyword(captain, Keyword::Vigilance));
}

#[test]
fn squadron_hawk_may_fetch_up_to_three_hawks() {
    let s = Scenario::new()
        .library(P0, &[SQUADRON_HAWK, PLAINS, SQUADRON_HAWK, SQUADRON_HAWK])
        .hand(P0, &[SQUADRON_HAWK])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &SQUADRON_HAWK, vec![], Payment::from_pool()));
    let hawk = s.find_on_battlefield(P0, &SQUADRON_HAWK).unwrap();
    assert!(s.has_keyword(hawk, Keyword::Flying));
    let s = resolve_top(&s);
    let declined = option(&s, P0, 0);
    assert_eq!(declined.player(P0).hand.len(), 0);
    let s = option(&s, P0, 1);
    let hawks = all_in_library(&s, P0, &SQUADRON_HAWK);
    assert_eq!(hawks.len(), 3);
    let s = choose(&s, P0, hawks);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P0).library.len(), 1);
}

#[test]
fn star_crowned_stag_taps_a_defenders_creature_when_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[STAR_CROWNED_STAG])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let stag = s.find_on_battlefield(P0, &STAR_CROWNED_STAG).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack_with(&s, &[stag]);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(giant)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert!(s.object(giant).unwrap().tapped);
}

#[test]
fn starfield_mystic_discounts_enchantments_and_grows_when_one_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[STARFIELD_MYSTIC, HONOR_OF_THE_PURE])
        .battlefield(P1, &[ORNITHOPTER])
        .hand(P0, &[SPIRIT_BONDS, SOLEMN_OFFERING])
        .mana(P0, ManaType::White, 4)
        .build();
    let mystic = s.find_on_battlefield(P0, &STARFIELD_MYSTIC).unwrap();
    let honor = s.find_on_battlefield(P0, &HONOR_OF_THE_PURE).unwrap();
    // Spirit Bonds costs {W}: 3 white left.
    let s = resolve_top(&cast(&s, P0, &SPIRIT_BONDS, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &SPIRIT_BONDS).is_some());
    assert_eq!(s.player(P0).mana_pool.total(), 3);
    // An artifact put into a graveyard doesn't count.
    let thopter = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let t = resolve_top(&cast(
        &s,
        P0,
        &SOLEMN_OFFERING,
        vec![Target::Object(thopter)],
        Payment::from_pool(),
    ));
    assert!(t.stack.is_empty());
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOLEMN_OFFERING,
        vec![Target::Object(honor)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, mystic), 1);
}

#[test]
fn starfield_of_nyx_animates_other_non_aura_enchantments_at_five() {
    let base = || {
        Scenario::new()
            .battlefield(
                P0,
                &[
                    STARFIELD_OF_NYX,
                    CIRCLE_OF_PROTECTION_RED,
                    CIRCLE_OF_PROTECTION_BLACK,
                ],
            )
            .battlefield(P1, &[HILL_GIANT])
            .attached(P0, &PACIFISM, P1, &HILL_GIANT)
    };
    let four = base().build();
    let cop = four
        .find_on_battlefield(P0, &CIRCLE_OF_PROTECTION_RED)
        .unwrap();
    assert_eq!(four.power(cop), None);
    let s = base().battlefield(P0, &[SPIRIT_BONDS]).build();
    let cop = s
        .find_on_battlefield(P0, &CIRCLE_OF_PROTECTION_RED)
        .unwrap();
    let bonds = s.find_on_battlefield(P0, &SPIRIT_BONDS).unwrap();
    let starfield = s.find_on_battlefield(P0, &STARFIELD_OF_NYX).unwrap();
    let pacifism = s.find_on_battlefield(P0, &PACIFISM).unwrap();
    assert_eq!((s.power(cop), s.toughness(cop)), (Some(2), Some(2)));
    assert_eq!((s.power(bonds), s.toughness(bonds)), (Some(2), Some(2)));
    assert_eq!(s.power(starfield), None);
    assert_eq!(s.power(pacifism), None);
}

#[test]
fn starfield_of_nyx_may_return_an_enchantment_in_your_upkeep() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .unknown_library(P0, 3)
        .battlefield(P0, &[STARFIELD_OF_NYX])
        .graveyard(P0, &[SPIRIT_BONDS])
        .build();
    let bonds = s.find_in_graveyard(P0, &SPIRIT_BONDS).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0
            && s.turn.step == Step::Upkeep
            && (!s.stack.is_empty() || s.pending.is_some())
    });
    let s = if s.stack.is_empty() {
        choose_targets(&s, P0, vec![Target::Object(bonds)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let declined = option(&s, P0, 0);
    assert!(declined.find_on_battlefield(P0, &SPIRIT_BONDS).is_none());
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P0, &SPIRIT_BONDS).is_some());
}

#[test]
fn starlight_gains_three_for_each_black_creature_of_the_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[DRUDGE_SKELETONS])
        .battlefield(P1, &[DRUDGE_SKELETONS, DRUDGE_SKELETONS, HILL_GIANT])
        .hand(P0, &[STARLIGHT])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STARLIGHT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 26);
}

#[test]
fn starlight_invoker_gains_five_life() {
    let s = Scenario::new()
        .battlefield(P0, &[STARLIGHT_INVOKER])
        .mana(P0, ManaType::White, 8)
        .build();
    let s = use_ability(
        &s,
        &STARLIGHT_INVOKER,
        "{7}{W}",
        vec![],
        Payment::from_pool(),
    );
    assert_eq!(s.player(P0).life, 25);
}

#[test]
fn staunch_defenders_gains_four_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[STAUNCH_DEFENDERS])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STAUNCH_DEFENDERS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 24);
}

#[test]
fn stave_off_protects_from_the_chosen_color() {
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[STAVE_OFF, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STAVE_OFF,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    let red = Color::ALL.iter().position(|c| *c == Color::Red).unwrap();
    let s = option(&s, P0, red);
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn white_vanilla_and_keyword_creatures_of_steadfast_to_suntail() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                STEADFAST_GUARD,
                STORMFRONT_PEGASUS,
                SUN_SENTINEL,
                SUNGRACE_PEGASUS,
                SUNTAIL_HAWK,
            ],
        )
        .build();
    let id = |c: &OracleId| s.find_on_battlefield(P0, c).unwrap();
    let pt = |c: &OracleId| (s.power(id(c)), s.toughness(id(c)));
    assert_eq!(pt(&STEADFAST_GUARD), (Some(2), Some(2)));
    assert!(s.has_keyword(id(&STEADFAST_GUARD), Keyword::Vigilance));
    assert_eq!(pt(&STORMFRONT_PEGASUS), (Some(2), Some(1)));
    assert!(s.has_keyword(id(&STORMFRONT_PEGASUS), Keyword::Flying));
    assert_eq!(pt(&SUN_SENTINEL), (Some(2), Some(2)));
    assert!(s.has_keyword(id(&SUN_SENTINEL), Keyword::Vigilance));
    assert_eq!(pt(&SUNGRACE_PEGASUS), (Some(1), Some(2)));
    assert!(s.has_keyword(id(&SUNGRACE_PEGASUS), Keyword::Flying));
    assert!(s.has_keyword(id(&SUNGRACE_PEGASUS), Keyword::Lifelink));
    assert_eq!(pt(&SUNTAIL_HAWK), (Some(1), Some(1)));
    assert!(s.has_keyword(id(&SUNTAIL_HAWK), Keyword::Flying));
}

#[test]
fn steadfast_sentry_leaves_a_counter_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[STEADFAST_SENTRY, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let sentry = s.find_on_battlefield(P0, &STEADFAST_SENTRY).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(sentry, Keyword::Vigilance));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(sentry)],
        Payment::from_pool(),
    ));
    // The only creature P0 controls is the target.
    let s = if s.stack.is_empty() {
        choose_targets(&s, P0, vec![Target::Object(bear)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, bear), 1);
}

#[test]
fn steelform_sliver_gives_slivers_you_control_plus_zero_plus_one() {
    let s = Scenario::new()
        .battlefield(P0, &[STEELFORM_SLIVER, BLUR_SLIVER, BEAR_CUB])
        .battlefield(P1, &[BLUR_SLIVER])
        .build();
    let steelform = s.find_on_battlefield(P0, &STEELFORM_SLIVER).unwrap();
    let blur = s.find_on_battlefield(P0, &BLUR_SLIVER).unwrap();
    let theirs = s.find_on_battlefield(P1, &BLUR_SLIVER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.toughness(steelform), Some(3));
    assert_eq!(s.toughness(blur), Some(3));
    assert_eq!(s.toughness(theirs), Some(2));
    assert_eq!(s.toughness(bear), Some(2));
}

#[test]
fn stonehorn_chanter_gains_vigilance_and_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[STONEHORN_CHANTER])
        .mana(P0, ManaType::White, 6)
        .build();
    let chanter = s.find_on_battlefield(P0, &STONEHORN_CHANTER).unwrap();
    assert!(!s.has_keyword(chanter, Keyword::Vigilance));
    let s = use_ability(
        &s,
        &STONEHORN_CHANTER,
        "{5}{W}",
        vec![],
        Payment::from_pool(),
    );
    assert!(s.has_keyword(chanter, Keyword::Vigilance));
    assert!(s.has_keyword(chanter, Keyword::Lifelink));
}

#[test]
fn sun_titan_may_return_a_small_permanent_card_when_it_enters() {
    let s = Scenario::new()
        .graveyard(P0, &[SPIRIT_BONDS, SOUL_OF_THEROS])
        .hand(P0, &[SUN_TITAN])
        .mana(P0, ManaType::White, 6)
        .build();
    let bonds = s.find_in_graveyard(P0, &SPIRIT_BONDS).unwrap();
    let soul = s.find_in_graveyard(P0, &SOUL_OF_THEROS).unwrap();
    let s = resolve_top(&cast(&s, P0, &SUN_TITAN, vec![], Payment::from_pool()));
    let titan = s.find_on_battlefield(P0, &SUN_TITAN).unwrap();
    assert!(s.has_keyword(titan, Keyword::Vigilance));
    let s = if s.stack.is_empty() {
        // Soul of Theros has mana value 6: only Spirit Bonds is a target.
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(soul)],
                },
                &ApplyFlags::NONE,
            )
            .is_err()
        );
        choose_targets(&s, P0, vec![Target::Object(bonds)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let declined = option(&s, P0, 0);
    assert!(declined.find_on_battlefield(P0, &SPIRIT_BONDS).is_none());
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P0, &SPIRIT_BONDS).is_some());
    assert!(s.find_in_graveyard(P0, &SOUL_OF_THEROS).is_some());
}

#[test]
fn sun_titan_returns_a_card_when_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[SUN_TITAN])
        .graveyard(P0, &[BEAR_CUB])
        .build();
    let titan = s.find_on_battlefield(P0, &SUN_TITAN).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = attack_with(&s, &[titan]);
    let s = if s.stack.is_empty() {
        choose_targets(&s, P0, vec![Target::Object(bear)])
    } else {
        s
    };
    let s = option(&resolve_top(&s), P0, 1);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(!s.object(titan).unwrap().tapped);
}

#[test]
fn sunweb_cant_block_creatures_with_power_two_or_less() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SUNWEB])
        .battlefield(P1, &[SAVANNAH_LIONS, HILL_GIANT])
        .build();
    let sunweb = s.find_on_battlefield(P0, &SUNWEB).unwrap();
    assert!(s.has_keyword(sunweb, Keyword::Defender));
    assert!(s.has_keyword(sunweb, Keyword::Flying));
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack(&s, P1, &[lions, giant], P0);
    let s = to_declare_blockers(&s);
    let blocks = |attacker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P0,
                vec![BlockDeclaration {
                    blocker: sunweb,
                    attacker,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    assert!(!blocks(lions));
    assert!(blocks(giant));
}

#[test]
fn sustainer_of_the_realm_gets_plus_zero_plus_two_when_blocking() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SUSTAINER_OF_THE_REALM])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let sustainer = s.find_on_battlefield(P0, &SUSTAINER_OF_THE_REALM).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(s.has_keyword(sustainer, Keyword::Flying));
    let s = to_declare_blockers(&attack(&s, P1, &[giant], P0));
    let s = block(&s, P0, sustainer, giant);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(
        (s.power(sustainer), s.toughness(sustainer)),
        (Some(2), Some(5))
    );
}

#[test]
fn swift_reckoning_has_flash_with_spell_mastery() {
    let position = |graveyard: &[OracleId]| {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield_tapped(P1, &[HILL_GIANT])
            .graveyard(P0, graveyard)
            .hand(P0, &[SWIFT_RECKONING])
            .mana(P0, ManaType::White, 2)
            .build();
        act(&s, GameAction::pass(P1))
    };
    let s = position(&[LIGHTNING_BOLT]);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SWIFT_RECKONING,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = position(&[LIGHTNING_BOLT, SHOCK]);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SWIFT_RECKONING,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

#[test]
fn swift_response_and_take_vengeance_destroy_tapped_creatures_only() {
    for spell in [&SWIFT_RESPONSE, &TAKE_VENGEANCE] {
        let s = Scenario::new()
            .battlefield_tapped(P1, &[HILL_GIANT])
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, std::slice::from_ref(spell))
            .mana(P0, ManaType::White, 2)
            .build();
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        assert!(
            try_cast(
                &s,
                P0,
                spell,
                vec![Target::Object(bear)],
                Payment::from_pool()
            )
            .is_err()
        );
        let s = resolve_top(&cast(
            &s,
            P0,
            spell,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        ));
        assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    }
}

#[test]
fn sword_dancer_weakens_an_attacking_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SWORD_DANCER])
        .battlefield(P1, &[HILL_GIANT, BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let dancer = s.find_on_battlefield(P0, &SWORD_DANCER).unwrap();
    let s = p1_attacks(&s, giant);
    assert!(
        activate(
            &s,
            P0,
            dancer,
            0,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = use_ability(
        &s,
        &SWORD_DANCER,
        "{W}{W}",
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(2), Some(3)));
}

#[test]
fn swords_to_plowshares_exiles_and_its_controller_gains_its_power() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SWORDS_TO_PLOWSHARES])
        .mana(P0, ManaType::White, 1)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SWORDS_TO_PLOWSHARES,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_none());
    assert_eq!(s.player(P1).life, 23);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn tempered_veteran_grows_creatures_with_counters_cheaply() {
    let s = Scenario::new()
        .battlefield(P0, &[TEMPERED_VETERAN, BEAR_CUB, SAVANNAH_LIONS])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let veteran = s.find_on_battlefield(P0, &TEMPERED_VETERAN).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let i = ability_index(&s, veteran, "{W}, {T}");
    assert!(
        activate(
            &s,
            P0,
            veteran,
            i,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            veteran,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(plus_counters(&s, bear), 2);
}

#[test]
fn tempered_veteran_grows_any_creature_for_six() {
    let s = Scenario::new()
        .battlefield(P0, &[TEMPERED_VETERAN, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 6)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = use_ability(
        &s,
        &TEMPERED_VETERAN,
        "{4}{W}{W}",
        vec![Target::Object(lions)],
        Payment::from_pool(),
    );
    assert_eq!(plus_counters(&s, lions), 1);
}

#[test]
fn tempest_of_light_destroys_all_enchantments() {
    let s = Scenario::new()
        .battlefield(P0, &[HONOR_OF_THE_PURE, BEAR_CUB])
        .battlefield(P1, &[CRUSADE, ORNITHOPTER])
        .hand(P0, &[TEMPEST_OF_LIGHT])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TEMPEST_OF_LIGHT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &HONOR_OF_THE_PURE).is_some());
    assert!(s.find_in_graveyard(P1, &CRUSADE).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_some());
}

#[test]
fn timely_reinforcements_gains_life_and_makes_soldiers_when_behind() {
    let behind = Scenario::new()
        .life(P0, 10)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GLORY_SEEKER, SAVANNAH_LIONS])
        .hand(P0, &[TIMELY_REINFORCEMENTS])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(
        &behind,
        P0,
        &TIMELY_REINFORCEMENTS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 16);
    assert_eq!(tokens_named(&s, P0, "Soldier Token").len(), 3);
    // Level on both counts: nothing.
    let level = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GLORY_SEEKER])
        .hand(P0, &[TIMELY_REINFORCEMENTS])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(
        &level,
        P0,
        &TIMELY_REINFORCEMENTS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20);
    assert!(tokens_named(&s, P0, "Soldier Token").is_empty());
}

#[test]
fn tireless_missionaries_gain_three_life() {
    let s = Scenario::new()
        .hand(P0, &[TIRELESS_MISSIONARIES])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TIRELESS_MISSIONARIES,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
}

#[test]
fn totem_guide_hartebeest_may_fetch_an_aura() {
    let s = Scenario::new()
        .library(P0, &[PLAINS, HOLY_STRENGTH, GLORY_SEEKER])
        .hand(P0, &[TOTEM_GUIDE_HARTEBEEST])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TOTEM_GUIDE_HARTEBEEST,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let declined = option(&s, P0, 0);
    assert!(declined.player(P0).hand.is_empty());
    let s = option(&s, P0, 1);
    let strength = find_in_library(&s, P0, &HOLY_STRENGTH).unwrap();
    let seeker = find_in_library(&s, P0, &GLORY_SEEKER).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![seeker],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "only an Aura"
    );
    let s = choose(&s, P0, vec![strength]);
    assert!(s.find_in_hand(P0, &HOLY_STRENGTH).is_some());
}

#[test]
fn touch_of_the_eternal_sets_life_to_permanents_you_control() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[TOUCH_OF_THE_ETERNAL, BEAR_CUB, PLAINS])
        .battlefield(P1, &[GLORY_SEEKER])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::Upkeep);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 3);
}

#[test]
fn tragic_arrogance_keeps_one_of_each_chosen_type_per_player() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS, IMPACT_TREMORS, PLAINS])
        .battlefield(P1, &[ORNITHOPTER, GLORY_SEEKER, FECUNDITY, IMPACT_TREMORS])
        .permanent(P1, test_basri())
        .hand(P0, &[TRAGIC_ARROGANCE])
        .mana(P0, ManaType::White, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let thopter = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let seeker = s.find_on_battlefield(P1, &GLORY_SEEKER).unwrap();
    let fecundity = s.find_on_battlefield(P1, &FECUNDITY).unwrap();
    let their_tremors = s.find_on_battlefield(P1, &IMPACT_TREMORS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TRAGIC_ARROGANCE,
        vec![],
        Payment::from_pool(),
    ));
    // P0's creatures: two to choose from (their one enchantment is forced).
    let s = choose(&s, P0, vec![bear]);
    // P1's artifact is forced (Ornithopter); P0 then chooses the creature,
    // and may choose Ornithopter again for it.
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the creature choice, got {:?}", s.pending);
    };
    assert!(candidates.contains(&thopter) && candidates.contains(&seeker));
    let s = choose(&s, P0, vec![thopter]);
    let s = choose(&s, P0, vec![fecundity]);
    assert!(s.pending.is_none());
    assert!(s.object(bear).is_some());
    assert!(s.object(lions).is_none());
    assert!(s.find_on_battlefield(P0, &IMPACT_TREMORS).is_some());
    assert!(s.find_on_battlefield(P0, &PLAINS).is_some());
    assert!(s.object(thopter).is_some());
    assert!(s.object(seeker).is_none());
    assert!(s.object(fecundity).is_some());
    assert!(s.object(their_tremors).is_none());
    assert!(
        s.permanents()
            .any(|o| o.controller == P1 && o.card.name == "Test Basri")
    );
}

#[test]
fn treasure_hunter_may_return_an_artifact_card() {
    let s = Scenario::new()
        .hand(P0, &[TREASURE_HUNTER])
        .graveyard(P0, &[ORNITHOPTER, BEAR_CUB])
        .mana(P0, ManaType::White, 3)
        .build();
    let thopter = s.find_in_graveyard(P0, &ORNITHOPTER).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TREASURE_HUNTER,
        vec![],
        Payment::from_pool(),
    ));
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
        "only an artifact card"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(thopter)]));
    let yes = option(&s, P0, 1);
    assert!(yes.find_in_hand(P0, &ORNITHOPTER).is_some());
    let no = option(&s, P0, 0);
    assert!(no.find_in_graveyard(P0, &ORNITHOPTER).is_some());
}

#[test]
fn trusty_packbeast_returns_an_artifact_card() {
    let s = Scenario::new()
        .hand(P0, &[TRUSTY_PACKBEAST])
        .graveyard(P0, &[ORNITHOPTER])
        .mana(P0, ManaType::White, 3)
        .build();
    let thopter = s.find_in_graveyard(P0, &ORNITHOPTER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TRUSTY_PACKBEAST,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(thopter)]));
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P0, &ORNITHOPTER).is_some());
}

#[test]
fn triplicate_spirits_convokes_three_flying_spirits() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, GLORY_SEEKER])
        .hand(P0, &[TRIPLICATE_SPIRITS])
        .mana(P0, ManaType::White, 4)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let seeker = s.find_on_battlefield(P0, &GLORY_SEEKER).unwrap();
    let convoke = Payment {
        additional: vec![AdditionalCost::Convoke(vec![lions, seeker])],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &TRIPLICATE_SPIRITS, vec![], convoke));
    assert!(s.object(lions).unwrap().tapped);
    let spirits = tokens_named(&s, P0, "Spirit Token");
    assert_eq!(spirits.len(), 3);
    for spirit in spirits {
        assert!(s.has_keyword(spirit, Keyword::Flying));
        assert_eq!((s.power(spirit), s.toughness(spirit)), (Some(1), Some(1)));
    }
}

#[test]
fn truce_lets_each_player_trade_draws_for_life() {
    let s = Scenario::new()
        .hand(P0, &[TRUCE])
        .mana(P0, ManaType::White, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &TRUCE, vec![], Payment::from_pool()));
    // P0 first (APNAP): two cards; P1: one card and 2 life.
    let s = option(&s, P0, 0);
    let s = option(&s, P1, 1);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P1).life, 22);
}

#[test]
fn trusted_pegasus_gives_an_attacker_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[TRUSTED_PEGASUS, BEAR_CUB])
        .build();
    let pegasus = s.find_on_battlefield(P0, &TRUSTED_PEGASUS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(pegasus, Keyword::Flying));
    let s = attack_with(&s, &[pegasus, bear]);
    // The Pegasus already flies: not a legal target.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(pegasus)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.has_keyword(bear, Keyword::Flying));
}

#[test]
fn tundra_wolves_have_first_strike() {
    let s = Scenario::new().battlefield(P0, &[TUNDRA_WOLVES]).build();
    let wolves = s.find_on_battlefield(P0, &TUNDRA_WOLVES).unwrap();
    assert!(s.has_keyword(wolves, Keyword::FirstStrike));
    assert_eq!((s.power(wolves), s.toughness(wolves)), (Some(1), Some(1)));
}

#[test]
fn undead_slayer_exiles_skeletons_vampires_and_zombies() {
    let s = Scenario::new()
        .battlefield(P0, &[UNDEAD_SLAYER])
        .battlefield(P1, &[GRAVEDIGGER, BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .build();
    let slayer = s.find_on_battlefield(P0, &UNDEAD_SLAYER).unwrap();
    let zombie = s.find_on_battlefield(P1, &GRAVEDIGGER).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, slayer, "Exile target");
    assert!(
        activate(
            &s,
            P0,
            slayer,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            slayer,
            i,
            vec![Target::Object(zombie)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(slayer).unwrap().tapped);
    assert!(s.object(zombie).is_none());
    assert_eq!(s.exile.len(), 1);
}

#[test]
fn unyaro_griffin_counters_a_red_instant() {
    let s = p1_can_bolt(Scenario::new().battlefield(P0, &[UNYARO_GRIFFIN]));
    let griffin = s.find_on_battlefield(P0, &UNYARO_GRIFFIN).unwrap();
    assert!(s.has_keyword(griffin, Keyword::Flying));
    let (s, bolt) = p1_bolts(&s, Target::Player(P0));
    let i = ability_index(&s, griffin, "Counter target");
    let s = activate(
        &s,
        P0,
        griffin,
        i,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(s.object(griffin).is_none());
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 20);
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
}

#[test]
fn valiant_knight_pumps_other_knights_and_gives_double_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[VALIANT_KNIGHT, VETERAN_CAVALIER, BEAR_CUB])
        .mana(P0, ManaType::White, 5)
        .build();
    let valiant = s.find_on_battlefield(P0, &VALIANT_KNIGHT).unwrap();
    let cavalier = s.find_on_battlefield(P0, &VETERAN_CAVALIER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(valiant), s.toughness(valiant)), (Some(3), Some(4)));
    assert_eq!(
        (s.power(cavalier), s.toughness(cavalier)),
        (Some(3), Some(3))
    );
    assert_eq!(s.power(bear), Some(2));
    let i = ability_index(&s, valiant, "double strike");
    let s = resolve_top(&activate(&s, P0, valiant, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(valiant, Keyword::DoubleStrike));
    assert!(s.has_keyword(cavalier, Keyword::DoubleStrike));
    assert!(!s.has_keyword(bear, Keyword::DoubleStrike));
}

#[test]
fn valor_in_akros_pumps_the_team_when_a_creature_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[VALOR_IN_AKROS, BEAR_CUB])
        .hand(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(3), Some(2)));
}

#[test]
fn valorous_steed_makes_a_vigilant_knight() {
    let s = Scenario::new()
        .hand(P0, &[VALOROUS_STEED])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &VALOROUS_STEED, vec![], Payment::from_pool()));
    let steed = s.find_on_battlefield(P0, &VALOROUS_STEED).unwrap();
    assert!(s.has_keyword(steed, Keyword::Vigilance));
    let s = resolve_top(&s);
    let knights = tokens_named(&s, P0, "Knight Token");
    assert_eq!(knights.len(), 1);
    assert!(s.has_keyword(knights[0], Keyword::Vigilance));
    assert_eq!(
        (s.power(knights[0]), s.toughness(knights[0])),
        (Some(2), Some(2))
    );
}

#[test]
fn venerable_monk_gains_two_life() {
    let s = Scenario::new()
        .hand(P0, &[VENERABLE_MONK])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &VENERABLE_MONK, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn vengeance_destroys_only_a_tapped_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .battlefield_tapped(P1, &[GLORY_SEEKER])
        .hand(P0, &[VENGEANCE])
        .mana(P0, ManaType::White, 4)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let seeker = s.find_on_battlefield(P1, &GLORY_SEEKER).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &VENGEANCE,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &VENGEANCE,
        vec![Target::Object(seeker)],
        Payment::from_pool(),
    ));
    assert!(s.object(seeker).is_none());
}

#[test]
fn veteran_armorsmith_toughens_other_soldiers() {
    let s = Scenario::new()
        .battlefield(P0, &[VETERAN_ARMORSMITH, GLORY_SEEKER, BEAR_CUB])
        .battlefield(P1, &[VETERAN_ARMORSMITH])
        .build();
    let smith = s.find_on_battlefield(P0, &VETERAN_ARMORSMITH).unwrap();
    let seeker = s.find_on_battlefield(P0, &GLORY_SEEKER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // Only one of the two Armorsmiths is P0's.
    assert_eq!((s.power(smith), s.toughness(smith)), (Some(2), Some(3)));
    assert_eq!((s.power(seeker), s.toughness(seeker)), (Some(2), Some(3)));
    assert_eq!(s.toughness(bear), Some(2));
}

#[test]
fn veteran_cavalier_has_vigilance() {
    let s = Scenario::new().battlefield(P0, &[VETERAN_CAVALIER]).build();
    let cavalier = s.find_on_battlefield(P0, &VETERAN_CAVALIER).unwrap();
    assert!(s.has_keyword(cavalier, Keyword::Vigilance));
}

#[test]
fn veteran_swordsmith_sharpens_other_soldiers() {
    let s = Scenario::new()
        .battlefield(P0, &[VETERAN_SWORDSMITH, GLORY_SEEKER, BEAR_CUB])
        .build();
    let smith = s.find_on_battlefield(P0, &VETERAN_SWORDSMITH).unwrap();
    let seeker = s.find_on_battlefield(P0, &GLORY_SEEKER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(smith), s.toughness(smith)), (Some(3), Some(2)));
    assert_eq!((s.power(seeker), s.toughness(seeker)), (Some(3), Some(2)));
    assert_eq!(s.power(bear), Some(2));
}

#[test]
fn visions_looks_at_five_and_may_shuffle() {
    let deck = [
        FOREST, ISLAND, MOUNTAIN, SWAMP, PLAINS, FOREST, ISLAND, MOUNTAIN, SWAMP, PLAINS, FOREST,
        ISLAND,
    ];
    let s = Scenario::new()
        .library(P1, &deck)
        .hand(P0, &[VISIONS])
        .mana(P0, ManaType::White, 1)
        .build();
    let order = |s: &GameState| -> Vec<String> {
        s.player(P1)
            .library
            .iter()
            .map(|id| s.object(*id).unwrap().card.name.clone())
            .collect()
    };
    let before = order(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &VISIONS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(
        s.log
            .iter()
            .map(|l| l.render())
            .any(|l| l.contains("looks at 5 cards"))
    );
    let kept = option(&s, P0, 0);
    assert_eq!(order(&kept), before);
    let shuffled = option(&s, P0, 1);
    assert_ne!(order(&shuffled), before);
    assert_eq!(shuffled.player(P1).library.len(), 12);
}

#[test]
fn voice_of_all_has_protection_from_the_chosen_color() {
    let red = Color::ALL.iter().position(|c| *c == Color::Red).unwrap();
    let s = Scenario::new()
        .hand(P0, &[VOICE_OF_ALL, LIGHTNING_BOLT])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VOICE_OF_ALL,
        vec![],
        Payment::from_pool().with_pool(vec![0, 1, 2, 3]),
    ));
    let s = option(&s, P0, red);
    let voice = s.find_on_battlefield(P0, &VOICE_OF_ALL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(voice, Keyword::Flying));
    let bolt_at = |target| {
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(target)],
            Payment::from_pool(),
        )
    };
    assert!(bolt_at(voice).is_err(), "protection from red");
    assert!(bolt_at(bear).is_ok());
}

#[test]
fn vryn_wingmare_taxes_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[VRYN_WINGMARE])
        .hand(P0, &[LIGHTNING_BOLT, RAGING_GOBLIN])
        .mana(P0, ManaType::Red, 1)
        .build();
    let wingmare = s.find_on_battlefield(P0, &VRYN_WINGMARE).unwrap();
    assert!(s.has_keyword(wingmare, Keyword::Flying));
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(try_cast(&s, P0, &RAGING_GOBLIN, vec![], Payment::from_pool()).is_ok());
}

#[test]
fn wall_of_essence_gains_life_from_combat_damage() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[BEAR_CUB])
        .battlefield(P0, &[WALL_OF_ESSENCE])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let wall = s.find_on_battlefield(P0, &WALL_OF_ESSENCE).unwrap();
    assert!(s.has_keyword(wall, Keyword::Defender));
    let s = p1_attacks(&s, bear);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, wall, bear);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn wall_of_faith_grows_its_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[WALL_OF_FAITH])
        .mana(P0, ManaType::White, 1)
        .build();
    let wall = s.find_on_battlefield(P0, &WALL_OF_FAITH).unwrap();
    assert!(s.has_keyword(wall, Keyword::Defender));
    let i = ability_index(&s, wall, "+0/+1");
    let s = resolve_top(&activate(&s, P0, wall, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(wall), s.toughness(wall)), (Some(0), Some(6)));
}

#[test]
fn wall_of_swords_flies_but_cant_attack() {
    let s = Scenario::new().battlefield(P0, &[WALL_OF_SWORDS]).build();
    let wall = s.find_on_battlefield(P0, &WALL_OF_SWORDS).unwrap();
    assert!(s.has_keyword(wall, Keyword::Defender));
    assert!(s.has_keyword(wall, Keyword::Flying));
    assert_eq!((s.power(wall), s.toughness(wall)), (Some(3), Some(5)));
}

#[test]
fn war_falcon_attacks_only_with_a_knight_or_soldier() {
    let declare = |s: &GameState| {
        let falcon = s.find_on_battlefield(P0, &WAR_FALCON).unwrap();
        apply(
            s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: falcon,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    let alone = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WAR_FALCON, BEAR_CUB])
        .build();
    assert!(declare(&alone).is_err());
    let with_soldier = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WAR_FALCON, GLORY_SEEKER])
        .build();
    assert!(declare(&with_soldier).is_ok());
}

#[test]
fn war_priest_of_thune_may_destroy_an_enchantment() {
    let s = Scenario::new()
        .hand(P0, &[WAR_PRIEST_OF_THUNE])
        .battlefield(P1, &[FECUNDITY])
        .mana(P0, ManaType::White, 2)
        .build();
    let fecundity = s.find_on_battlefield(P1, &FECUNDITY).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WAR_PRIEST_OF_THUNE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(fecundity)]));
    let no = option(&s, P0, 0);
    assert!(no.object(fecundity).is_some());
    let yes = option(&s, P0, 1);
    assert!(yes.object(fecundity).is_none());
}

#[test]
fn white_vanilla_and_keyword_creatures_of_warclamp_to_youthful() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[WARCLAMP_MASTIFF, WILD_GRIFFIN, YOKED_OX, YOUTHFUL_KNIGHT],
        )
        .build();
    let id = |c: &OracleId| s.find_on_battlefield(P0, c).unwrap();
    let pt = |c: &OracleId| (s.power(id(c)), s.toughness(id(c)));
    assert_eq!(pt(&WARCLAMP_MASTIFF), (Some(1), Some(1)));
    assert_eq!(pt(&WILD_GRIFFIN), (Some(2), Some(2)));
    assert_eq!(pt(&YOKED_OX), (Some(0), Some(4)));
    assert_eq!(pt(&YOUTHFUL_KNIGHT), (Some(2), Some(1)));
    assert!(s.has_keyword(id(&WARCLAMP_MASTIFF), Keyword::FirstStrike));
    assert!(s.has_keyword(id(&WILD_GRIFFIN), Keyword::Flying));
    assert!(s.has_keyword(id(&YOUTHFUL_KNIGHT), Keyword::FirstStrike));
}

#[test]
fn warded_battlements_pumps_attackers() {
    let s = Scenario::new()
        .battlefield(P0, &[WARDED_BATTLEMENTS, BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let walls = s.find_on_battlefield(P0, &WARDED_BATTLEMENTS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert!(s.has_keyword(walls, Keyword::Defender));
    assert_eq!(s.power(bear), Some(2));
    let s = attack_with(&s, &[bear]);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(2)));
    assert_eq!(s.power(lions), Some(2));
}

#[test]
fn warden_of_the_beyond_grows_while_an_opponent_owns_an_exiled_card() {
    let s = Scenario::new()
        .battlefield(P0, &[WARDEN_OF_THE_BEYOND])
        .exile(P0, &[BEAR_CUB])
        .build();
    let warden = s.find_on_battlefield(P0, &WARDEN_OF_THE_BEYOND).unwrap();
    assert!(s.has_keyword(warden, Keyword::Vigilance));
    assert_eq!(s.power(warden), Some(2), "only your own card in exile");
    let s = Scenario::new()
        .battlefield(P0, &[WARDEN_OF_THE_BEYOND])
        .exile(P1, &[BEAR_CUB])
        .build();
    let warden = s.find_on_battlefield(P0, &WARDEN_OF_THE_BEYOND).unwrap();
    assert_eq!((s.power(warden), s.toughness(warden)), (Some(4), Some(4)));
}

#[test]
fn warmth_gains_life_when_an_opponent_casts_a_red_spell() {
    let s = p1_can_bolt(Scenario::new().battlefield(P0, &[WARMTH]));
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 19);
}

#[test]
fn warriors_honor_pumps_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[WARRIORS_HONOR])
        .mana(P0, ManaType::White, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(&s, P0, &WARRIORS_HONOR, vec![], Payment::from_pool()));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert_eq!(s.power(lions), Some(2));
}

#[test]
fn weathered_wayfarer_finds_a_land_only_when_behind_on_lands() {
    let behind = Scenario::new()
        .battlefield(P0, &[WEATHERED_WAYFARER, PLAINS])
        .battlefield(P1, &[FOREST, FOREST])
        .library(P0, &[BEAR_CUB, ISLAND])
        .mana(P0, ManaType::White, 1)
        .build();
    let wayfarer = behind.find_on_battlefield(P0, &WEATHERED_WAYFARER).unwrap();
    let i = ability_index(&behind, wayfarer, "Search your library");
    let s = resolve_top(&activate(&behind, P0, wayfarer, i, vec![], Payment::from_pool()).unwrap());
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let bear = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bear],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "only a land"
    );
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    let level = Scenario::new()
        .battlefield(P0, &[WEATHERED_WAYFARER, PLAINS])
        .battlefield(P1, &[FOREST])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::White, 1)
        .build();
    let wayfarer = level.find_on_battlefield(P0, &WEATHERED_WAYFARER).unwrap();
    assert!(activate(&level, P0, wayfarer, i, vec![], Payment::from_pool()).is_err());
}

#[test]
fn white_knight_has_first_strike_and_protection_from_black() {
    let s = Scenario::new()
        .battlefield(P0, &[WHITE_KNIGHT])
        .battlefield(P1, &[GRAVEDIGGER])
        .build();
    let knight = s.find_on_battlefield(P0, &WHITE_KNIGHT).unwrap();
    let zombie = s.find_on_battlefield(P1, &GRAVEDIGGER).unwrap();
    assert!(s.has_keyword(knight, Keyword::FirstStrike));
    // Rule 702.16e: can't be blocked by black creatures.
    let s = attack_with(&s, &[knight]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: zombie,
                    attacker: knight
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

#[test]
fn white_ward_gives_protection_from_white_and_stays_attached() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[BEAR_CUB])
        .attached(P0, &WHITE_WARD, P0, &BEAR_CUB)
        .hand(P0, &[VENGEANCE, WARRIORS_HONOR])
        .mana(P0, ManaType::White, 7)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &VENGEANCE,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    // After an action (state-based actions run), the Ward is still there.
    let s = resolve_top(&cast(&s, P0, &WARRIORS_HONOR, vec![], Payment::from_pool()));
    let ward = s.find_on_battlefield(P0, &WHITE_WARD).unwrap();
    assert_eq!(s.object(ward).unwrap().attached_to, Some(bear));
}

/// White Ward keeps only itself (702.16n): another white Aura falls off, and
/// a second White Ward and the first remove each other.
#[test]
fn white_ward_removes_other_white_auras() {
    for (other, wards) in [(HOLY_STRENGTH, 1), (WHITE_WARD, 0)] {
        let s = Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .attached(P0, &other, P0, &BEAR_CUB)
            .attached(P0, &WHITE_WARD, P0, &BEAR_CUB)
            .build();
        let s = act(&s, GameAction::pass(P0));
        assert_eq!(s.find_all_on_battlefield(P0, &WHITE_WARD).len(), wards);
        assert_eq!(s.find_all_on_battlefield(P0, &HOLY_STRENGTH).len(), 0);
    }
}

#[test]
fn windborn_muse_taxes_attacks_on_you() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, FOREST, FOREST])
        .battlefield(P1, &[WINDBORN_MUSE])
        .build();
    let muse = s.find_on_battlefield(P1, &WINDBORN_MUSE).unwrap();
    assert!(s.has_keyword(muse, Keyword::Flying));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let declare = |payment: Payment| {
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: bear,
                    target: AttackTarget::Player(P1),
                }],
            )
            .payment(payment)
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(declare(Payment::default()).is_err());
    let s = declare(Payment::tap(&forests)).unwrap();
    assert!(s.object(bear).unwrap().is_attacking());
}

// ----- Rulings ----------------------------------------------------------------

#[test]
fn kjeldoran_royal_guard_leaving_before_damage_redirects_nothing() {
    // Ruling: the damage is dealt to you as normal.
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KJELDORAN_ROYAL_GUARD])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[UNSUMMON])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let guard = s.find_on_battlefield(P0, &KJELDORAN_ROYAL_GUARD).unwrap();
    let s = p1_attacks(&s, bear);
    let s = use_ability(
        &s,
        &KJELDORAN_ROYAL_GUARD,
        "unblocked",
        vec![],
        Payment::default(),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(guard)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &KJELDORAN_ROYAL_GUARD).is_none());
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 18);
}

#[test]
fn nomad_mythmaker_leaves_the_aura_when_no_creature_can_be_enchanted() {
    // Ruling: with no creature the Aura can enchant, it stays in the graveyard.
    let s = Scenario::new()
        .battlefield(P0, &[NOMAD_MYTHMAKER])
        .graveyard(P1, &[ANIMATE_WALL])
        .mana(P0, ManaType::White, 1)
        .build();
    let mythmaker = s.find_on_battlefield(P0, &NOMAD_MYTHMAKER).unwrap();
    let wall = s.find_in_graveyard(P1, &ANIMATE_WALL).unwrap();
    let index = ability_index(&s, mythmaker, "Put target Aura card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mythmaker,
            index,
            vec![Target::Object(wall)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &ANIMATE_WALL).is_none());
    assert!(s.find_in_graveyard(P1, &ANIMATE_WALL).is_some());
}

#[test]
fn hail_of_arrows_keeps_its_division_when_a_target_becomes_illegal() {
    // Ruling: the damage to the remaining creatures doesn't change.
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[HAIL_OF_ARROWS, UNSUMMON])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Blue, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = attack(&s, P1, &[bear, lions], P0);
    let s = act(&s, GameAction::pass(P1));
    let hail = s.find_in_hand(P0, &HAIL_OF_ARROWS).unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, hail)
            .targets(vec![
                Target::Object(bear),
                Target::Object(lions),
                Target::Object(lions),
            ])
            .x(3)
            .payment(Payment::from_pool().with_pool(vec![0, 1, 2, 3]))
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!(s.object(bear).unwrap().damage, 1);
}

#[test]
fn story_circle_does_not_prevent_damage_from_another_color() {
    let red = Color::ALL.iter().position(|c| *c == Color::Red).unwrap();
    let s = Scenario::new()
        .hand(P0, &[STORY_CIRCLE])
        .card_in_hand(P0, blast("{B}"))
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STORY_CIRCLE,
        vec![],
        Payment::from_pool().with_pool(vec![0, 1, 2]),
    ));
    let s = option(&s, P0, red);
    let spell = s.player(P0).hand[0];
    let s = cast_from(
        &s,
        P0,
        spell,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    )
    .unwrap();
    let circle = s.find_on_battlefield(P0, &STORY_CIRCLE).unwrap();
    let index = ability_index(&s, circle, "chosen color");
    let s = resolve_top(&activate(&s, P0, circle, index, vec![], Payment::from_pool()).unwrap());
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 17);
}

#[test]
fn rule_of_law_counts_spells_cast_before_it_entered() {
    // Ruling: Rule of Law itself is the first spell that turn.
    let s = Scenario::new()
        .hand(P0, &[RULE_OF_LAW, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RULE_OF_LAW,
        vec![],
        Payment::from_pool().with_pool(vec![0, 1, 2]),
    ));
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn rule_of_law_counts_a_countered_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[RULE_OF_LAW])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .hand(P1, &[COUNTERSPELL])
        .mana(P0, ManaType::Red, 2)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let bolt = s.stack.last().unwrap().source_object();
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 20);
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn warriors_honor_does_not_pump_a_creature_that_arrives_later() {
    // Ruling: only creatures on the battlefield as it resolves.
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[WARRIORS_HONOR, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WARRIORS_HONOR,
        vec![],
        Payment::from_pool().with_pool(vec![0, 1, 2]),
    ));
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(2), Some(1)));
}

#[test]
fn windborn_muse_does_not_tax_attacks_on_planeswalkers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[WINDBORN_MUSE, GIDEON_JURA])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let gideon = s.find_on_battlefield(P1, &GIDEON_JURA).unwrap();
    let s = apply(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: bear,
                target: AttackTarget::Planeswalker(gideon),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(s.object(bear).unwrap().is_attacking());
}

#[test]
fn angelic_chorus_does_not_trigger_when_a_permanent_becomes_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[ANGELIC_CHORUS, GIDEON_JURA])
        .build();
    let gideon = s.find_on_battlefield(P0, &GIDEON_JURA).unwrap();
    let index = ability_index(&s, gideon, "becomes a 6/6");
    let s = resolve_top(&activate(&s, P0, gideon, index, vec![], Payment::default()).unwrap());
    assert!(s.is_creature(gideon));
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn angelic_chorus_does_not_trigger_when_you_gain_control_of_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[ANGELIC_CHORUS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[MIND_CONTROL])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MIND_CONTROL,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn condemn_gains_life_from_the_toughness_the_creature_last_had() {
    // Ruling: last known information; a pumped attacker counts its pump.
    let (s, lions) = lions_attack_p0(
        Scenario::new()
            .hand(P0, &[CONDEMN])
            .hand(P1, &[GIANT_GROWTH])
            .mana(P0, ManaType::White, 1)
            .mana(P1, ManaType::Green, 1),
    );
    let s = cast(
        &s,
        P0,
        &CONDEMN,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &GIANT_GROWTH,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 24);
}

#[test]
fn loyal_sentry_still_destroys_the_attacker_after_it_left() {
    // Ruling: the blocked creature is destroyed even if the Sentry left.
    let (s, sentry, _) = p0_blocks_lions(
        Scenario::new()
            .battlefield(P0, &[LOYAL_SENTRY, ISLAND])
            .hand(P0, &[UNSUMMON]),
        &LOYAL_SENTRY,
    );
    let s = act(&s, GameAction::pass(P1));
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let s = cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(sentry)],
        Payment::tap(&[island]),
    );
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert!(s.find_on_battlefield(P0, &LOYAL_SENTRY).is_none());
}

#[test]
fn true_believer_gives_you_shroud_but_not_your_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[TRUE_BELIEVER])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .active_player(P1)
        .build();
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
    // Shroud is on you, not on their creature or on the other player.
    let bear = Scenario::new()
        .battlefield(P0, &[TRUE_BELIEVER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let true_believer = bear.find_on_battlefield(P0, &TRUE_BELIEVER).unwrap();
    let hit = resolve_top(&cast(
        &bear,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(hit.player(P1).life, 17);
    let creature = try_cast(
        &bear,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(true_believer)],
        Payment::from_pool(),
    );
    assert!(creature.is_ok(), "the creature itself can be targeted");
}

#[test]
fn swift_reckoning_cast_from_the_graveyard_needs_two_other_cards_for_flash() {
    // Ruling: cast from a graveyard (here by Lier's flashback), Swift
    // Reckoning itself doesn't count toward the two instant and/or sorcery
    // cards that give it flash.
    let position = |graveyard: &[OracleId]| {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[LIER_DISCIPLE_OF_THE_DROWNED])
            .battlefield_tapped(P1, &[HILL_GIANT])
            .graveyard(P0, graveyard)
            .mana(P0, ManaType::White, 2)
            .build();
        act(&s, GameAction::pass(P1))
    };
    let flashback = || Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    let s = position(&[SWIFT_RECKONING, LIGHTNING_BOLT]);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let reckoning = s.find_in_graveyard(P0, &SWIFT_RECKONING).unwrap();
    assert!(
        cast_from(&s, P0, reckoning, vec![Target::Object(giant)], flashback()).is_err(),
        "only one other instant or sorcery card"
    );
    let s = position(&[SWIFT_RECKONING, LIGHTNING_BOLT, SHOCK]);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let reckoning = s.find_in_graveyard(P0, &SWIFT_RECKONING).unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, reckoning, vec![Target::Object(giant)], flashback()).unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Remedy: "Prevent the next 5 damage that would be dealt this turn to any
/// number of targets, divided as you choose." Rules 107.1c / 115.6 / 601.2d: "any number" includes zero, whatever the total: it may be cast with no
/// targets.
#[test]
fn remedy_may_have_no_targets() {
    let s = Scenario::new()
        .hand(P0, &[REMEDY])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &REMEDY, vec![], Payment::from_pool()));
    assert!(s.find_in_graveyard(P0, &REMEDY).is_some(), "it resolved");
}

// ----- Each player sacrifices at once (rule 101.4) ------------------------------

/// P0's "Whenever one or more creatures die, you gain 1 life.": a group of
/// creatures dying at the same time is one event, so one life.
fn sweep_mourner() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-mourner"), "Mourner", "{0}").with_ability(
        Ability::triggered(
            Trigger::OneOrMore(EventFilter::dies(ObjectFilter::creature())),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever one or more creatures die, you gain 1 life."),
    )
}

/// Resolves the stack, answering each sacrifice with creatures first and
/// declining each payment.
fn sweep_drive(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..60 {
        s = match s.pending.clone() {
            Some(Decision::EffectChoice {
                player,
                choice:
                    EffectChoice::Sacrifice {
                        count, candidates, ..
                    },
                ..
            }) => {
                let mut picks = candidates.clone();
                picks.sort_by_key(|id| !s.object(*id).is_some_and(|o| o.card.is_creature()));
                picks.truncate(count);
                choose(&s, player, picks)
            }
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::PayCost { .. },
                ..
            }) => pay(&s, player, None),
            Some(_) => break,
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    s
}

/// Tariff (ruling): each player in turn order decides about their creature,
/// then all the creatures not paid for are sacrificed at the same time: one
/// event.
#[test]
fn tariff_sacrifices_are_one_event() {
    let s = Scenario::new()
        .hand(P0, &[TARIFF])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .permanent(P0, sweep_mourner())
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &TARIFF, vec![], Payment::from_pool()));
    let s = sweep_drive(&s);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(s.player(P0).life, 21, "one event");
}
