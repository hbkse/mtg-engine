//! Behaviour tests for the green Marvel Super Heroes Commander (MSC)
//! cards, each checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn green_creature(name: &str, subtypes: &[&str], power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-msc-green-{name}")),
        name,
        "{0}",
        subtypes,
        power,
        toughness,
    )
}

/// A free sorcery with these targets and this effect.
fn green_sorcery(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new(format!("test-msc-green-{name}")), name, "{0}")
        .spell(targets, effect)
}

/// A free instant that destroys target permanent.
fn green_kill() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-msc-green-kill"), "Kill", "{0}").spell(
        vec![TargetSpec::permanent()],
        Effect::Destroy(Objects::Target(0)),
    )
}

/// The turn of `player` after this one, in its precombat main phase.
fn green_next_main(s: &GameState, player: PlayerId) -> GameState {
    let now = s.turn.number;
    advance_until(s, |s| {
        s.turn.number > now
            && s.turn.active_player == player
            && s.turn.step == Step::PrecombatMain
            && s.priority == Some(player)
    })
}

fn green_artifact(name: &str, cost: &str) -> CardDefinition {
    CardDefinition::artifact(OracleId::new(format!("test-msc-green-{name}")), name, cost)
}

fn green_named(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(player, name)
        .unwrap_or_else(|| panic!("{name} isn't on {player:?}'s battlefield"))
}

/// Casts the card with this name from hand, paying from the pool; on the stack.
fn green_cast(s: &GameState, player: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    let card = s
        .find_in_hand_named(player, name)
        .unwrap_or_else(|| panic!("{name} isn't in hand"));
    cast_from(s, player, card, targets, Payment::from_pool()).unwrap_or_else(|e| panic!("{e}"))
}

fn green_play(s: &GameState, player: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    resolve_top(&green_cast(s, player, name, targets))
}

fn green_plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn green_count(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == name)
        .count()
}

/// Gains `player` 3 life by a Food of theirs.
fn green_eat(s: &GameState, player: PlayerId) -> GameState {
    let food = green_named(s, player, "Food Token");
    let i = ability_index(s, food, "gain 3 life");
    let s = Scenario::new()
        .mana(player, ManaType::Colorless, 2)
        .add_to(s);
    resolve_top(&activate(&s, player, food, i, vec![], Payment::from_pool()).unwrap())
}

fn green_food() -> CardDefinition {
    cards::token(&cards::token_ids::FOOD).unwrap()
}

fn green_plus_one() -> CounterKind {
    CounterKind::PlusOnePlusOne
}

// ----- Abomination, Irradiated Brute ------------------------------------------

#[test]
fn abomination_grows_by_a_gammas_or_villains_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[ABOMINATION_IRRADIATED_BRUTE])
        .permanent(P0, green_creature("Gam", &["Gamma"], 3, 3))
        .permanent(P0, green_creature("Vil", &["Villain"], 2, 2))
        .permanent(P0, green_creature("Her", &["Hero"], 5, 5))
        .build();
    let abom = bf(&s, P0, &ABOMINATION_IRRADIATED_BRUTE);
    let expected = [("Gam", 3), ("Vil", 2), ("Her", 0)];
    for (name, n) in expected {
        let s = resolve_stack(&hit_unblocked(&s, green_named(&s, P0, name)));
        assert_eq!(green_plus(&s, abom), n, "{name}");
    }
    let s = resolve_stack(&hit_unblocked(&s, abom));
    assert_eq!(green_plus(&s, abom), 4, "itself");
}

#[test]
fn abomination_ignores_the_opponents_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ABOMINATION_IRRADIATED_BRUTE])
        .permanent(P1, green_creature("Gam", &["Gamma"], 3, 3))
        .build();
    let s = attack(&s, P1, &[green_named(&s, P1, "Gam")], P0);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.player(P0).life, 17);
    assert!(s.stack.is_empty());
}

/// Each creature's damage is its own trigger.
#[test]
fn abomination_triggers_for_each_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ABOMINATION_IRRADIATED_BRUTE])
        .permanent(P0, green_creature("Both", &["Gamma", "Villain"], 3, 3))
        .permanent(P0, green_creature("Vil", &["Villain"], 2, 2))
        .build();
    let both = green_named(&s, P0, "Both");
    let villain = green_named(&s, P0, "Vil");
    let s = attack(&s, P0, &[both, villain], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert_eq!(green_plus(&s, bf(&s, P0, &ABOMINATION_IRRADIATED_BRUTE)), 5);
}

// ----- Accelerated Evolution --------------------------------------------------

#[test]
fn accelerated_evolution_protects_at_instant_speed() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[ACCELERATED_EVOLUTION])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 3)
        .mana(P1, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = act(&s, GameAction::pass(P1));
    assert!(
        try_cast(
            &s,
            P0,
            &ACCELERATED_EVOLUTION,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "enchant creature you control"
    );
    let s = play(&s, P0, &ACCELERATED_EVOLUTION, vec![Target::Object(bear)]);
    assert_eq!(pt(&s, bear), (4, 4));
    let s = resolve_top(&s);
    assert!(s.has_keyword(bear, Keyword::Hexproof));
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = advance_until(&s, |s| s.turn.active_player == P0 && s.priority.is_some());
    assert!(!s.has_keyword(bear, Keyword::Hexproof));
    assert_eq!(pt(&s, bear), (4, 4));
}

/// Rule 608.2h: "enchanted creature" is the one it last enchanted.
#[test]
fn accelerated_evolution_destroyed_in_response_still_protects() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[ACCELERATED_EVOLUTION])
        .card_in_hand(P0, green_kill())
        .mana(P0, ManaType::Green, 3)
        .build();
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &ACCELERATED_EVOLUTION, vec![Target::Object(bear)]);
    let aura = bf(&s, P0, &ACCELERATED_EVOLUTION);
    let s = green_play(&s, P0, "Kill", vec![Target::Object(aura)]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.has_keyword(bear, Keyword::Hexproof));
    assert_eq!(pt(&s, bear), (2, 2));
}

// ----- Advancing the Spirit ---------------------------------------------------

fn green_free_power_up() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Allowed),
        ..Payment::default()
    }
}

#[test]
fn advancing_the_spirit_draws_and_makes_the_first_power_up_free() {
    let s = Scenario::new()
        .battlefield(P0, &[GAMMA_GROTESQUE, GOLIATH_MASS_MANIPULATOR])
        .hand(P0, &[ADVANCING_THE_SPIRIT])
        .mana(P0, ManaType::Green, 3)
        .library(P0, &[FOREST, ISLAND, SWAMP, PLAINS])
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &ADVANCING_THE_SPIRIT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 1);
    let gro = bf(&s, P0, &GAMMA_GROTESQUE);
    let gol = bf(&s, P0, &GOLIATH_MASS_MANIPULATOR);
    let (i, j) = (
        ability_index(&s, gro, "Power-up"),
        ability_index(&s, gol, "Power-up"),
    );
    assert!(activate(&s, P0, gro, i, vec![], Payment::default()).is_err());
    let s = resolve_top(&activate(&s, P0, gro, i, vec![], green_free_power_up()).unwrap());
    assert_eq!(green_plus(&s, gro), 3);
    assert!(
        activate(&s, P0, gol, j, vec![], green_free_power_up()).is_err(),
        "only the first each turn"
    );
}

#[test]
fn advancing_the_spirit_only_on_your_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ADVANCING_THE_SPIRIT, GAMMA_GROTESQUE])
        .build();
    let s = act(&s, GameAction::pass(P1));
    let gro = bf(&s, P0, &GAMMA_GROTESQUE);
    let i = ability_index(&s, gro, "Power-up");
    assert!(activate(&s, P0, gro, i, vec![], green_free_power_up()).is_err());
}

/// The first one this turn is the first, free or not, and whether or not
/// the enchantment was there yet; the next of your turns has its own.
#[test]
fn advancing_the_spirit_only_the_first_even_if_it_was_paid_for() {
    let s = Scenario::new()
        .battlefield(P0, &[GAMMA_GROTESQUE, GOLIATH_MASS_MANIPULATOR])
        .hand(P0, &[ADVANCING_THE_SPIRIT])
        .mana(P0, ManaType::Green, 8)
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let gro = bf(&s, P0, &GAMMA_GROTESQUE);
    let i = ability_index(&s, gro, "Power-up");
    assert!(
        activate(&s, P0, gro, i, vec![], green_free_power_up()).is_err(),
        "the enchantment isn't there"
    );
    let gol = bf(&s, P0, &GOLIATH_MASS_MANIPULATOR);
    let j = ability_index(&s, gol, "Power-up");
    let s = resolve_top(&activate(&s, P0, gol, j, vec![], Payment::from_pool()).unwrap());
    let s = resolve_stack(&play(&s, P0, &ADVANCING_THE_SPIRIT, vec![]));
    assert!(activate(&s, P0, gro, i, vec![], green_free_power_up()).is_err());
    let s = green_next_main(&s, P0);
    let s = resolve_top(&activate(&s, P0, gro, i, vec![], green_free_power_up()).unwrap());
    assert_eq!(green_plus(&s, gro), 3);
    assert!(
        activate(&s, P0, gro, i, vec![], Payment::from_pool()).is_err(),
        "each power-up ability only once"
    );
}

// ----- Ancestral Communion ----------------------------------------------------

#[test]
fn ancestral_communion_returns_a_permanent_card() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &[FOREST, LIGHTNING_BOLT])
        .graveyard(P1, &[ISLAND])
        .hand(P0, &[ANCESTRAL_COMMUNION])
        .mana(P0, ManaType::Green, 2)
        .build();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let island = s.find_in_graveyard(P1, &ISLAND).unwrap();
    for wrong in [bolt, island] {
        assert!(
            try_cast(
                &s,
                P0,
                &ANCESTRAL_COMMUNION,
                vec![Target::Object(wrong)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = cast(
        &s,
        P0,
        &ANCESTRAL_COMMUNION,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "no commander, so no copy");
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn ancestral_communion_is_copied_while_you_control_your_commander() {
    let position = |commander: bool| {
        let mut sc = Scenario::new()
            .card_in_hand(P0, with_commanders(&ANCESTRAL_COMMUNION))
            .card_in_hand(P0, green_kill())
            .graveyard(P0, &[FOREST, SOL_RING])
            .mana(P0, ManaType::Green, 2);
        if commander {
            sc = sc.battlefield(P0, &[GRIZZLY_BEARS]);
        } else {
            sc = sc.battlefield(P1, &[GRIZZLY_BEARS]);
        }
        let s = sc.build();
        let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
        cast(
            &s,
            P0,
            &ANCESTRAL_COMMUNION,
            vec![Target::Object(forest)],
            Payment::from_pool(),
        )
    };
    assert_eq!(position(false).stack.len(), 1);

    let s = position(true);
    assert_eq!(s.stack.len(), 2);
    // Rule 603.2: only as it's cast, not again as the trigger resolves.
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let s = green_play(&s, P0, "Kill", vec![Target::Object(bear)]);
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let s = resolve_top(&s);
    assert!(s.pending.is_some(), "a new target for the copy");
    let s = choose_targets(&s, P0, vec![Target::Object(ring)]);
    let s = resolve_stack(&s);
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Beast Mode -------------------------------------------------------------

#[test]
fn beast_mode_adds_a_counter_with_teamwork() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .hand(P0, &[BEAST_MODE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let alone = play(&s, P0, &BEAST_MODE, vec![Target::Object(bear)]);
    assert_eq!(pt(&alone, bear), (4, 4));
    assert!(alone.has_keyword(bear, Keyword::Trample));
    assert_eq!(green_plus(&alone, bear), 0);
    let payment = Payment {
        additional: vec![AdditionalCost::Teamwork(vec![elves])],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(
        &s,
        P0,
        &BEAST_MODE,
        vec![Target::Object(bear)],
        payment,
    ));
    assert_eq!(pt(&s, bear), (5, 5));
    assert_eq!(green_plus(&s, bear), 1);
    assert!(s.object(elves).unwrap().tapped);
}

#[test]
fn beast_mode_teamwork_needs_power_1_and_may_tap_the_target() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .permanent(P0, green_creature("Zero", &[], 0, 3))
        .hand(P0, &[BEAST_MODE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let with = |id| {
        try_cast(
            &s,
            P0,
            &BEAST_MODE,
            vec![Target::Object(bear)],
            Payment {
                additional: vec![AdditionalCost::Teamwork(vec![id])],
                ..Payment::from_pool()
            },
        )
    };
    assert!(with(green_named(&s, P0, "Zero")).is_err());
    let s = resolve_top(&with(bear).unwrap());
    assert_eq!(pt(&s, bear), (5, 5));
    assert!(s.object(bear).unwrap().tapped);
}

// ----- Big Bertha -------------------------------------------------------------

#[test]
fn big_bertha_enters_with_x_counters_and_grows() {
    let s = Scenario::new()
        .hand(P0, &[BIG_BERTHA])
        .mana(P0, ManaType::Green, 4)
        .build();
    let entered = resolve_top(&cast_x(
        &s,
        P0,
        &BIG_BERTHA,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let bertha = bf(&entered, P0, &BIG_BERTHA);
    assert_eq!(pt(&entered, bertha), (4, 4));
    let zero = resolve_top(&cast_x(
        &s,
        P0,
        &BIG_BERTHA,
        vec![],
        0,
        Payment::from_pool(),
    ));
    assert_eq!(pt(&zero, bf(&zero, P0, &BIG_BERTHA)), (1, 1));

    let s = Scenario::new()
        .battlefield(P0, &[BIG_BERTHA])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &BIG_BERTHA, "+1/+1 counter", vec![]).unwrap());
    let bertha = bf(&s, P0, &BIG_BERTHA);
    assert_eq!(pt(&s, bertha), (2, 2));
    assert!(
        use_ability(&s, P0, &BIG_BERTHA, "+1/+1 counter", vec![]).is_err(),
        "tapped"
    );
}

// ----- Black Tom Cassidy ------------------------------------------------------

#[test]
fn black_tom_cassidy_gains_life_with_another_mutant() {
    let tap = |mine: bool, theirs: bool| {
        let mut sc = Scenario::new().battlefield(P0, &[BLACK_TOM_CASSIDY]);
        if mine {
            sc = sc.permanent(P0, green_creature("Mut", &["Mutant"], 1, 1));
        }
        if theirs {
            sc = sc.permanent(P1, green_creature("Mut", &["Mutant"], 1, 1));
        }
        let s = sc.build();
        let tom = bf(&s, P0, &BLACK_TOM_CASSIDY);
        let s = activate(&s, P0, tom, 0, vec![], Payment::default()).unwrap();
        assert!(s.stack.is_empty(), "a mana ability");
        assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
        s.player(P0).life
    };
    assert_eq!(tap(false, false), 20);
    assert_eq!(tap(false, true), 20);
    assert_eq!(tap(true, false), 21);
}

#[test]
fn black_tom_cassidy_gains_life_while_paying_for_a_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[BLACK_TOM_CASSIDY, FOREST, FOREST])
        .permanent(P0, green_creature("Mut", &["Mutant"], 1, 1))
        .hand(P0, &[MEDUSA_INHUMAN_QUEEN])
        .build();
    let tom = bf(&s, P0, &BLACK_TOM_CASSIDY);
    let mut sources = vec![tom];
    sources.extend(
        s.permanents_controlled_by(P0)
            .into_iter()
            .filter(|id| s.object(*id).unwrap().card.name == "Forest"),
    );
    let s = cast(
        &s,
        P0,
        &MEDUSA_INHUMAN_QUEEN,
        vec![],
        Payment::tap(&sources),
    );
    assert_eq!(s.stack.len(), 1);
    assert_eq!(s.player(P0).life, 21);
}

// ----- Bushmaster, Coiled Henchman --------------------------------------------

#[test]
fn bushmaster_gives_deathtouch_to_creatures_with_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[BUSHMASTER_COILED_HENCHMAN, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .counters(P0, &GRIZZLY_BEARS, green_plus_one(), 1)
        .counters(P1, &SAVANNAH_LIONS, green_plus_one(), 1)
        .build();
    let deathtouch = |p, card: &OracleId| s.has_keyword(bf(&s, p, card), Keyword::Deathtouch);
    assert!(deathtouch(P0, &BUSHMASTER_COILED_HENCHMAN));
    assert!(deathtouch(P0, &GRIZZLY_BEARS));
    assert!(!deathtouch(P0, &HILL_GIANT));
    assert!(!deathtouch(P1, &SAVANNAH_LIONS));
}

// ----- Colossal Collision -----------------------------------------------------

#[test]
fn colossal_collision_grows_then_hits() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[COLOSSAL_COLLISION])
        .mana(P0, ManaType::Green, 4)
        .build();
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(
        &s,
        P0,
        &COLOSSAL_COLLISION,
        vec![Target::Object(bear), Target::Object(giant)],
    );
    assert_eq!(pt(&s, bear), (3, 3));
    assert_eq!(s.object(bear).unwrap().damage, 0, "it isn't a fight");
    assert!(s.object(giant).is_none(), "3 damage, the counter included");
}

#[test]
fn colossal_collision_basic_landcycles() {
    let s = Scenario::new()
        .hand(P0, &[COLOSSAL_COLLISION])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &COLOSSAL_COLLISION).unwrap();
    let i = s
        .abilities_of(card)
        .iter()
        .position(|a| matches!(a, Ability::Cycling { .. }))
        .unwrap();
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &COLOSSAL_COLLISION).is_some());
}

#[test]
fn colossal_collision_with_one_target_gone() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[COLOSSAL_COLLISION])
        .card_in_hand(P0, green_kill())
        .mana(P0, ManaType::Green, 4)
        .build();
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = cast(
        &s,
        P0,
        &COLOSSAL_COLLISION,
        vec![Target::Object(bear), Target::Object(giant)],
        Payment::from_pool(),
    );
    let no_giant = resolve_top(&green_play(&s, P0, "Kill", vec![Target::Object(giant)]));
    assert_eq!(green_plus(&no_giant, bear), 1);
    let no_bear = resolve_top(&green_play(&s, P0, "Kill", vec![Target::Object(bear)]));
    assert_eq!(no_bear.object(giant).unwrap().damage, 0);
}

// ----- Colossus, Steel Stalwart -----------------------------------------------

#[test]
fn colossus_is_indestructible_on_your_turn_and_leads_mutants() {
    for (turn, indestructible) in [(P0, true), (P1, false)] {
        let s = Scenario::new()
            .active_player(turn)
            .battlefield(P0, &[COLOSSUS_STEEL_STALWART, GRIZZLY_BEARS])
            .permanent(P0, green_creature("Mut", &["Mutant"], 1, 1))
            .permanent(P1, green_creature("Mut", &["Mutant"], 1, 1))
            .build();
        let colossus = bf(&s, P0, &COLOSSUS_STEEL_STALWART);
        assert_eq!(
            s.has_keyword(colossus, Keyword::Indestructible),
            indestructible
        );
        assert_eq!(pt(&s, colossus), (4, 5));
        assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
        assert_eq!(pt(&s, green_named(&s, P0, "Mut")), (2, 2));
        assert_eq!(pt(&s, green_named(&s, P1, "Mut")), (1, 1));
    }
}

// ----- Darwin, Adaptive Mutant ------------------------------------------------

#[test]
fn darwin_evolves_and_trades_two_counters_for_indestructible() {
    let s = Scenario::new()
        .battlefield(P0, &[DARWIN_ADAPTIVE_MUTANT])
        .card_in_hand(P0, green_creature("Big", &[], 3, 3))
        .card_in_hand(P0, green_creature("Bigger", &[], 4, 4))
        .build();
    let darwin = bf(&s, P0, &DARWIN_ADAPTIVE_MUTANT);
    let s = resolve_stack(&green_play(&s, P0, "Big", vec![]));
    assert_eq!(green_plus(&s, darwin), 1);
    let ability = "Remove two";
    assert!(
        use_ability(&s, P0, &DARWIN_ADAPTIVE_MUTANT, ability, vec![]).is_err(),
        "only one counter"
    );
    let s = resolve_stack(&green_play(&s, P0, "Bigger", vec![]));
    assert_eq!(green_plus(&s, darwin), 2);
    let s = resolve_top(&use_ability(&s, P0, &DARWIN_ADAPTIVE_MUTANT, ability, vec![]).unwrap());
    assert_eq!(pt(&s, darwin), (2, 1));
    assert!(s.has_keyword(darwin, Keyword::Indestructible));
}

#[test]
fn darwin_evolves_for_toughness_and_loses_indestructible_at_end_of_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[DARWIN_ADAPTIVE_MUTANT])
        .counters(P0, &DARWIN_ADAPTIVE_MUTANT, green_plus_one(), 2)
        .card_in_hand(P0, green_creature("Wide", &[], 0, 4))
        .card_in_hand(P0, green_creature("Small", &[], 1, 3))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let darwin = bf(&s, P0, &DARWIN_ADAPTIVE_MUTANT);
    let small = green_play(&s, P0, "Small", vec![]);
    assert!(small.stack.is_empty(), "4/3: neither is greater");
    let wide = resolve_stack(&green_play(&s, P0, "Wide", vec![]));
    assert_eq!(green_plus(&wide, darwin), 3);
    let s =
        resolve_top(&use_ability(&s, P0, &DARWIN_ADAPTIVE_MUTANT, "Remove two", vec![]).unwrap());
    assert!(s.has_keyword(darwin, Keyword::Indestructible));
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority.is_some());
    assert!(!s.has_keyword(darwin, Keyword::Indestructible));
}

// ----- Devil Dinosaur ---------------------------------------------------------

#[test]
fn devil_dinosaur_leads_other_dinosaurs() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DEVIL_DINOSAUR, GRIZZLY_BEARS])
        .permanent(P0, green_creature("Dino", &["Dinosaur"], 1, 1))
        .permanent(P1, green_creature("Dino", &["Dinosaur"], 1, 1))
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let devil = bf(&s, P0, &DEVIL_DINOSAUR);
    let dino = green_named(&s, P0, "Dino");
    assert_eq!(pt(&s, devil), (5, 5));
    assert_eq!(pt(&s, dino), (2, 2));
    assert_eq!(pt(&s, green_named(&s, P1, "Dino")), (1, 1));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
    let bolt = |target| {
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(target)],
            Payment::from_pool(),
        )
    };
    assert!(bolt(dino).is_err(), "hexproof");
    assert!(bolt(devil).is_ok(), "only the others");
}

// ----- Doorman ----------------------------------------------------------------

#[test]
fn doorman_stops_small_creatures_and_walls_from_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[DOORMAN, HILL_GIANT])
        .permanent(P1, green_creature("Small", &[], 2, 5))
        .permanent(P1, green_creature("Large", &[], 3, 3))
        .permanent(P1, green_creature("Rampart", &["Wall"], 4, 4))
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let blocks = |s: &GameState| {
        let s = attack(&at_declare_attackers(s), P0, &[giant], P1);
        let s = to_declare_blockers(&s);
        ["Small", "Large", "Rampart"]
            .map(|n| try_declare_blocks(&s, P1, &[(green_named(&s, P1, n), giant)]).is_ok())
    };
    assert_eq!(blocks(&s), [true, true, true]);
    let s = resolve_top(
        &use_ability(
            &s,
            P0,
            &DOORMAN,
            "can't be blocked",
            vec![Target::Object(giant)],
        )
        .unwrap(),
    );
    assert_eq!(blocks(&s), [false, true, false]);
}

/// The creature's power is looked at as it would block, and the effect ends
/// with the turn.
#[test]
fn doorman_looks_at_power_as_blocks_are_declared() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DOORMAN, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .card_in_hand(
            P0,
            CardDefinition::instant(OracleId::new("test-msc-green-grow"), "Grow", "{0}")
                .spell(vec![TargetSpec::creature()], Effect::pump(0, 1, 1)),
        )
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(
        &use_ability(
            &s,
            P0,
            &DOORMAN,
            "can't be blocked",
            vec![Target::Object(giant)],
        )
        .unwrap(),
    );
    let attacking = |s: &GameState| attack(&at_declare_attackers(s), P1, &[giant], P0);
    let small = to_declare_blockers(&attacking(&s));
    assert!(try_declare_blocks(&small, P0, &[(bear, giant)]).is_err());
    let grown = act(&attacking(&s), GameAction::pass(P1));
    let grown = to_declare_blockers(&green_play(&grown, P0, "Grow", vec![Target::Object(bear)]));
    assert!(try_declare_blocks(&grown, P0, &[(bear, giant)]).is_ok());
    let later = green_next_main(&s, P1);
    let later = to_declare_blockers(&attacking(&later));
    assert!(try_declare_blocks(&later, P0, &[(bear, giant)]).is_ok());
}

// ----- Feral Ferocity ---------------------------------------------------------

#[test]
fn feral_ferocity_pumps_any_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FERAL_FEROCITY])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    let s = play(&s, P0, &FERAL_FEROCITY, vec![Target::Object(bear)]);
    assert_eq!(pt(&s, bear), (6, 6));
}

// ----- Flatman ----------------------------------------------------------------

#[test]
fn flatman_switches_and_switches_back() {
    let s = Scenario::new()
        .battlefield(P0, &[FLATMAN])
        .mana(P0, ManaType::Green, 6)
        .build();
    let flatman = bf(&s, P0, &FLATMAN);
    assert_eq!(pt(&s, flatman), (1, 10));
    let s = resolve_top(&use_ability(&s, P0, &FLATMAN, "Switch", vec![]).unwrap());
    assert_eq!(pt(&s, flatman), (10, 1));
    let s = resolve_top(&use_ability(&s, P0, &FLATMAN, "Switch", vec![]).unwrap());
    assert_eq!(pt(&s, flatman), (1, 10));
}

#[test]
fn flatman_unfolds_at_end_of_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[FLATMAN])
        .mana(P0, ManaType::Green, 3)
        .unknown_library(P1, 5)
        .build();
    let flatman = bf(&s, P0, &FLATMAN);
    let s = resolve_top(&use_ability(&s, P0, &FLATMAN, "Switch", vec![]).unwrap());
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority.is_some());
    assert_eq!(pt(&s, flatman), (1, 10));
}

// ----- Flora Colossus ---------------------------------------------------------

#[test]
fn flora_colossus_counts_your_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[FLORA_COLOSSUS, FOREST, ISLAND, FOREST])
        .battlefield(P1, &[FOREST])
        .build();
    let flora = bf(&s, P0, &FLORA_COLOSSUS);
    assert_eq!(pt(&s, flora), (3, 3));
    assert!(s.has_keyword(flora, Keyword::Hexproof));
}

/// Rule 604.3: it works in every zone.
#[test]
fn flora_colossus_counts_lands_in_hand_too() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST])
        .hand(P0, &[FLORA_COLOSSUS])
        .build();
    let card = s.find_in_hand(P0, &FLORA_COLOSSUS).unwrap();
    assert_eq!((s.power(card), s.toughness(card)), (Some(2), Some(2)));
}

// ----- Gamma Grotesque --------------------------------------------------------

#[test]
fn gamma_grotesque_draws_for_each_creature_with_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[GAMMA_GROTESQUE, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[SAVANNAH_LIONS])
        // Any counter counts, not only +1/+1 counters.
        .counters(P0, &GRIZZLY_BEARS, CounterKind::Named("stun".into()), 1)
        .counters(P1, &SAVANNAH_LIONS, green_plus_one(), 1)
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Green, 12)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &GAMMA_GROTESQUE, "Power-up", vec![]).unwrap());
    assert_eq!(pt(&s, bf(&s, P0, &GAMMA_GROTESQUE)), (6, 6));
    assert_eq!(s.player(P0).hand.len(), 2, "itself and the Bears");
    assert_eq!(s.player(P0).mana_pool.total(), 6);
    assert!(
        use_ability(&s, P0, &GAMMA_GROTESQUE, "Power-up", vec![]).is_err(),
        "only once"
    );
}

#[test]
fn gamma_grotesque_powers_up_cheaper_the_turn_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[GAMMA_GROTESQUE])
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = play(&s, P0, &GAMMA_GROTESQUE, vec![]);
    assert_eq!(s.player(P0).mana_pool.total(), 3);
    let s = resolve_top(&use_ability(&s, P0, &GAMMA_GROTESQUE, "Power-up", vec![]).unwrap());
    assert_eq!(green_plus(&s, bf(&s, P0, &GAMMA_GROTESQUE)), 3);
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Giant-Man, Gargantuan Genius -------------------------------------------

#[test]
fn giant_man_adds_mana_for_creatures_with_power_4() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Draw)
        .battlefield(P0, &[GIANT_MAN_GARGANTUAN_GENIUS, HILL_GIANT])
        .permanent(P0, green_creature("Four", &[], 4, 1))
        .permanent(P1, green_creature("Five", &[], 5, 1))
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 2);
}

#[test]
fn giant_man_adds_nothing_in_other_main_phases() {
    let s = Scenario::new()
        .battlefield(P0, &[GIANT_MAN_GARGANTUAN_GENIUS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.stack.is_empty());
    let s = green_next_main(&s, P1);
    assert!(s.stack.is_empty());
}

// ----- Goliath, Mass Manipulator ----------------------------------------------

#[test]
fn goliath_grows_before_counting() {
    let s = Scenario::new()
        .battlefield(P0, &[GOLIATH_MASS_MANIPULATOR, HILL_GIANT, SERRA_ANGEL])
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Green, 5)
        .build();
    let s =
        resolve_top(&use_ability(&s, P0, &GOLIATH_MASS_MANIPULATOR, "Power-up", vec![]).unwrap());
    assert_eq!(pt(&s, bf(&s, P0, &GOLIATH_MASS_MANIPULATOR)), (4, 4));
    assert_eq!(s.player(P0).hand.len(), 2, "itself and the Angel");
}

// ----- Hit-Monkey -------------------------------------------------------------

#[test]
fn hit_monkey_cant_be_countered() {
    let s = Scenario::new()
        .hand(P0, &[HIT_MONKEY])
        .hand(P1, &[COUNTERSPELL])
        .mana(P0, ManaType::Green, 4)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &HIT_MONKEY, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = play(&s, P1, &COUNTERSPELL, vec![Target::Object(spell)]);
    let s = resolve_top(&s);
    let monkey = bf(&s, P0, &HIT_MONKEY);
    for k in [
        Keyword::Reach,
        Keyword::Vigilance,
        Keyword::Deathtouch,
        Keyword::Hexproof,
        Keyword::Haste,
    ] {
        assert!(s.has_keyword(monkey, k), "{k:?}");
    }
}

// ----- Hulk's Thunderclap -----------------------------------------------------

fn green_beholding(id: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::OptionalCost, AdditionalCost::Behold(id)],
        ..Payment::from_pool()
    }
}

#[test]
fn hulks_thunderclap_destroys_only_when_a_gamma_creature_is_beheld() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, SOL_RING, ORNITHOPTER])
        .hand(
            P0,
            &[HULKS_THUNDERCLAP, HULK_BRUTAL_BRAWLER, SAVANNAH_LIONS],
        )
        .mana(P0, ManaType::Green, 2)
        .build();
    let id = |p, card: &OracleId| Target::Object(bf(&s, p, card));
    let (giant, bear) = (id(P0, &HILL_GIANT), id(P1, &GRIZZLY_BEARS));
    let (ring, thopter) = (id(P1, &SOL_RING), id(P1, &ORNITHOPTER));
    let hulk = s.find_in_hand(P0, &HULK_BRUTAL_BRAWLER).unwrap();
    let lions = s.find_in_hand(P0, &SAVANNAH_LIONS).unwrap();
    let go = |targets: Vec<Target>, payment| try_cast(&s, P0, &HULKS_THUNDERCLAP, targets, payment);

    let plain = resolve_top(&go(vec![giant, bear], Payment::from_pool()).unwrap());
    assert!(plain.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(plain.find_on_battlefield(P1, &SOL_RING).is_some());
    assert!(
        go(vec![giant, bear, ring], Payment::from_pool()).is_err(),
        "no third target without the cost"
    );
    assert!(
        go(vec![giant, giant], Payment::from_pool()).is_err(),
        "another target creature"
    );
    assert!(
        go(vec![giant, bear, ring], green_beholding(lions)).is_err(),
        "not a Gamma creature"
    );
    assert!(
        go(vec![giant, bear, thopter], green_beholding(hulk)).is_err(),
        "a creature"
    );
    let beheld = resolve_top(&go(vec![giant, bear, ring], green_beholding(hulk)).unwrap());
    assert!(beheld.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(beheld.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(beheld.find_in_hand(P0, &HULK_BRUTAL_BRAWLER).is_some());
}

#[test]
fn hulks_thunderclap_beholds_only_your_gamma_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, ABOMINATION_IRRADIATED_BRUTE])
        .battlefield(P1, &[GRIZZLY_BEARS, GLORIOUS_ANTHEM, HULK_BRUTAL_BRAWLER])
        .graveyard(P0, &[GAMMA_GROTESQUE])
        .hand(P0, &[HULKS_THUNDERCLAP])
        .card_in_hand(P0, green_kill())
        .mana(P0, ManaType::Green, 2)
        .build();
    let giant = Target::Object(bf(&s, P0, &HILL_GIANT));
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    let anthem = Target::Object(bf(&s, P1, &GLORIOUS_ANTHEM));
    let mine = bf(&s, P0, &ABOMINATION_IRRADIATED_BRUTE);
    let theirs = bf(&s, P1, &HULK_BRUTAL_BRAWLER);
    let dead = s.find_in_graveyard(P0, &GAMMA_GROTESQUE).unwrap();
    let go =
        |targets, beheld| try_cast(&s, P0, &HULKS_THUNDERCLAP, targets, green_beholding(beheld));
    let all = vec![giant, Target::Object(bear), anthem];
    assert!(go(all.clone(), theirs).is_err());
    assert!(go(all.clone(), dead).is_err());
    assert!(
        go(vec![giant, Target::Object(bear)], mine).is_err(),
        "the last target is required once the cost is paid"
    );
    let s = go(all, mine).unwrap();
    // The other instructions still happen without one target (608.2b).
    let s = green_play(&s, P0, "Kill", vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &GLORIOUS_ANTHEM).is_some());
}

// ----- Hulk, Brutal Brawler ---------------------------------------------------

#[test]
fn hulk_brutal_brawler_must_attack_and_grows_the_others() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HULK_BRUTAL_BRAWLER, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let hulk = bf(&s, P0, &HULK_BRUTAL_BRAWLER);
    assert!(try_declare_attack(&s, P0, &[], P1).is_err());
    let s = resolve_top(&attack(&s, P0, &[hulk], P1));
    assert_eq!(green_plus(&s, hulk), 0);
    assert_eq!(green_plus(&s, bf(&s, P0, &GRIZZLY_BEARS)), 1);
    assert_eq!(green_plus(&s, bf(&s, P1, &HILL_GIANT)), 0);
}

// ----- Hulk, Strongest There Is -----------------------------------------------

#[test]
fn hulk_strongest_there_is_doubles_gamma_counters() {
    let (s, hulk) = cast_creature(&HULK_STRONGEST_THERE_IS, "{2}{G}{G}");
    assert_eq!(pt(&s, hulk), (4, 4));

    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(
                P0,
                &[HULK_STRONGEST_THERE_IS, GAMMA_GROTESQUE, GRIZZLY_BEARS],
            )
            .battlefield(P1, &[ABOMINATION_IRRADIATED_BRUTE])
            .counters(P0, &HULK_STRONGEST_THERE_IS, green_plus_one(), 3)
            .counters(P0, &GRIZZLY_BEARS, green_plus_one(), 1)
            .counters(P1, &ABOMINATION_IRRADIATED_BRUTE, green_plus_one(), 1),
        P0,
    );
    let s = resolve_top(&s);
    let n = |p, card: &OracleId| green_plus(&s, bf(&s, p, card));
    assert_eq!(n(P0, &HULK_STRONGEST_THERE_IS), 6);
    assert_eq!(n(P0, &GAMMA_GROTESQUE), 0);
    assert_eq!(n(P0, &GRIZZLY_BEARS), 1, "not a Gamma");
    assert_eq!(n(P1, &ABOMINATION_IRRADIATED_BRUTE), 1);
}

// ----- It's Clobberin' Time! --------------------------------------------------

#[test]
fn its_clobberin_time_has_two_modes_and_rebounds() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, SOL_RING])
        .hand(P0, &[ITS_CLOBBERIN_TIME])
        .mana(P0, ManaType::Green, 3)
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let id = |p, card: &OracleId| Target::Object(bf(&s, p, card));
    let hit = cast_mode(
        &s,
        P0,
        &ITS_CLOBBERIN_TIME,
        vec![id(P0, &HILL_GIANT), id(P1, &GRIZZLY_BEARS)],
        Payment::from_pool(),
        Some(0),
    );
    let hit = resolve_top(&hit);
    assert!(hit.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &ITS_CLOBBERIN_TIME,
        vec![id(P1, &SOL_RING)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    exiled(&s, &ITS_CLOBBERIN_TIME);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && s.pending.is_some()
    });
    let card = exiled(&s, &ITS_CLOBBERIN_TIME);
    let (giant, bear) = (bf(&s, P0, &HILL_GIANT), bf(&s, P1, &GRIZZLY_BEARS));
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(giant), Target::Object(bear)])
            .payment(free())
            .mode(Some(0))
            .build(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P0, &ITS_CLOBBERIN_TIME).is_some());
}

#[test]
fn its_clobberin_time_isnt_a_fight_and_checks_its_targets() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS, SOL_RING])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[ITS_CLOBBERIN_TIME])
        .mana(P0, ManaType::Green, 3)
        .build();
    let id = |p, card: &OracleId| Target::Object(bf(&s, p, card));
    let (giant, bear, angel) = (
        id(P0, &HILL_GIANT),
        id(P0, &GRIZZLY_BEARS),
        id(P1, &SERRA_ANGEL),
    );
    let card = s.find_in_hand(P0, &ITS_CLOBBERIN_TIME).unwrap();
    let go = |mode, targets| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(targets)
                .payment(Payment::from_pool())
                .mode(Some(mode))
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(go(0, vec![giant, bear]).is_err());
    assert!(go(0, vec![angel, giant]).is_err());
    assert!(go(1, vec![angel]).is_err());
    let hit = resolve_top(&go(0, vec![giant, angel]).unwrap());
    assert_eq!(hit.object(bf(&s, P1, &SERRA_ANGEL)).unwrap().damage, 3);
    assert_eq!(hit.object(bf(&s, P0, &HILL_GIANT)).unwrap().damage, 0);
    let broken = resolve_top(&go(1, vec![id(P0, &SOL_RING)]).unwrap());
    assert!(broken.find_in_graveyard(P0, &SOL_RING).is_some());
}

// ----- Lucky the Pizza Dog ----------------------------------------------------

#[test]
fn lucky_the_pizza_dog_fetches_food() {
    let s = Scenario::new()
        .battlefield(P0, &[LUCKY_THE_PIZZA_DOG])
        .card_in_hand(P0, green_creature("Felix", &["Cat"], 1, 1))
        .card_in_hand(P0, green_creature("Rex", &["Dog", "Hero"], 1, 1))
        .card_in_hand(P0, green_creature("Hera", &["Hero"], 1, 1))
        .card_in_hand(P0, green_creature("Bo", &["Bear"], 1, 1))
        .build();
    let mut state = s;
    for (name, foods) in [("Felix", 1), ("Rex", 2), ("Hera", 3), ("Bo", 3)] {
        state = resolve_stack(&green_cast(&state, P0, name, vec![]));
        assert_eq!(green_count(&state, P0, "Food Token"), foods, "{name}");
    }
}

#[test]
fn lucky_the_pizza_dog_grows_at_each_end_step_if_you_gained_life() {
    for turn in [P0, P1] {
        for eat in [true, false] {
            let s = Scenario::new()
                .active_player(turn)
                .battlefield(P0, &[LUCKY_THE_PIZZA_DOG])
                .permanent(P0, green_food())
                .build();
            let mut s = s;
            if eat {
                if turn == P1 {
                    s = act(&s, GameAction::pass(P1));
                }
                s = green_eat(&s, P0);
            }
            let s = through_end_step(&s);
            let lucky = bf(&s, P0, &LUCKY_THE_PIZZA_DOG);
            assert_eq!(green_plus(&s, lucky), eat as u32, "{turn:?} {eat}");
        }
    }
}

#[test]
fn lucky_the_pizza_dog_minds_only_you() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[LUCKY_THE_PIZZA_DOG])
        .permanent(P1, green_food())
        .card_in_hand(P1, green_creature("Rex", &["Dog"], 1, 1))
        .build();
    let s = resolve_stack(&green_cast(&s, P1, "Rex", vec![]));
    assert_eq!(green_count(&s, P0, "Food Token"), 0);
    let s = through_end_step(&green_eat(&s, P1));
    assert_eq!(green_plus(&s, bf(&s, P0, &LUCKY_THE_PIZZA_DOG)), 0);
}

// ----- Medusa, Inhuman Queen --------------------------------------------------

#[test]
fn medusa_grows_for_any_players_noncreature_spell() {
    let nothing = || green_sorcery("Nothing", vec![], Effect::seq(vec![]));
    for (caster, name, n) in [(P0, "Nothing", 1), (P1, "Nothing", 1), (P0, "Bo", 0)] {
        let s = Scenario::new()
            .active_player(caster)
            .battlefield(P0, &[MEDUSA_INHUMAN_QUEEN])
            .card_in_hand(caster, nothing())
            .card_in_hand(caster, green_creature("Bo", &[], 1, 1))
            .build();
        let s = resolve_stack(&green_cast(&s, caster, name, vec![]));
        assert_eq!(green_plus(&s, bf(&s, P0, &MEDUSA_INHUMAN_QUEEN)), n);
    }
}

// ----- Mister Immortal --------------------------------------------------------

/// Mister Immortal's ability that works where he is now, if one does.
fn green_immortal(s: &GameState, player: PlayerId, id: ObjectId) -> Option<GameState> {
    (0..s.abilities_of(id).len())
        .find_map(|i| activate(s, player, id, i, vec![], Payment::from_pool()).ok())
}

#[test]
fn mister_immortal_returns_from_the_graveyard_or_exile() {
    let mana = |sc: Scenario| {
        sc.mana(P0, ManaType::Green, 6)
            .mana(P1, ManaType::Green, 3)
            .build()
    };
    let s = mana(Scenario::new().graveyard(P0, &[MISTER_IMMORTAL]));
    let id = s.find_in_graveyard(P0, &MISTER_IMMORTAL).unwrap();
    assert_eq!(s.abilities_of(id).len(), 1, "one ability for both zones");
    let s = resolve_top(&green_immortal(&s, P0, id).unwrap());
    assert!(s.object(bf(&s, P0, &MISTER_IMMORTAL)).unwrap().tapped);

    let s = mana(Scenario::new().exile(P0, &[MISTER_IMMORTAL]));
    let id = exiled(&s, &MISTER_IMMORTAL);
    let back = resolve_top(&green_immortal(&s, P0, id).unwrap());
    assert!(back.object(bf(&back, P0, &MISTER_IMMORTAL)).unwrap().tapped);
    let passed = act(&s, GameAction::pass(P0));
    assert!(green_immortal(&passed, P1, id).is_none(), "only its owner");

    let s = mana(Scenario::new().battlefield(P0, &[MISTER_IMMORTAL]));
    let id = bf(&s, P0, &MISTER_IMMORTAL);
    assert!(green_immortal(&s, P0, id).is_none(), "on the battlefield");
    let s = mana(Scenario::new().hand(P0, &[MISTER_IMMORTAL]));
    let id = s.find_in_hand(P0, &MISTER_IMMORTAL).unwrap();
    assert!(green_immortal(&s, P0, id).is_none(), "in hand");
}

/// Rule 400.7: activated in the graveyard, then exiled in response, he's a
/// new object the ability doesn't find; but he can be brought back from
/// exile.
#[test]
fn mister_immortal_exiled_in_response() {
    let exile_it =
        CardDefinition::instant(OracleId::new("test-msc-green-exile"), "Exile It", "{0}").spell(
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().for_any_player(),
            )],
            Effect::exile(Objects::Target(0)),
        );
    let s = Scenario::new()
        .graveyard(P0, &[MISTER_IMMORTAL])
        .card_in_hand(P0, exile_it)
        .mana(P0, ManaType::Green, 6)
        .build();
    let id = s.find_in_graveyard(P0, &MISTER_IMMORTAL).unwrap();
    let s = green_immortal(&s, P0, id).unwrap();
    let s = green_play(&s, P0, "Exile It", vec![Target::Object(id)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &MISTER_IMMORTAL).is_none());
    let id = exiled(&s, &MISTER_IMMORTAL);
    let s = resolve_top(&green_immortal(&s, P0, id).unwrap());
    assert!(s.find_on_battlefield(P0, &MISTER_IMMORTAL).is_some());
}

// ----- Moon-Boy, Dino Rider ---------------------------------------------------

#[test]
fn moon_boy_makes_dinosaurs_cheaper() {
    let s = Scenario::new()
        .battlefield(P0, &[MOON_BOY_DINO_RIDER])
        .hand(P0, &[DEVIL_DINOSAUR, HULK_BRUTAL_BRAWLER])
        .mana(P0, ManaType::Green, 3)
        .build();
    assert!(try_cast(&s, P0, &DEVIL_DINOSAUR, vec![], Payment::from_pool()).is_ok());
    assert!(try_cast(&s, P0, &HULK_BRUTAL_BRAWLER, vec![], Payment::from_pool()).is_err());
}

#[test]
fn moon_boy_rides_with_a_dinosaur() {
    for (dino, power) in [(true, 3), (false, 2)] {
        let mut sc = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[MOON_BOY_DINO_RIDER])
            .battlefield(P1, &[DEVIL_DINOSAUR]);
        if dino {
            sc = sc.battlefield(P0, &[DEVIL_DINOSAUR]);
        }
        let s = sc.build();
        let boy = bf(&s, P0, &MOON_BOY_DINO_RIDER);
        let s = attack(&s, P0, &[boy], P1);
        assert_eq!(s.stack.len(), dino as usize);
        let s = resolve_stack(&s);
        assert_eq!(pt(&s, boy), (power, power));
    }
}

#[test]
fn moon_boy_helps_only_you() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MOON_BOY_DINO_RIDER])
        .hand(P1, &[DEVIL_DINOSAUR])
        .mana(P1, ManaType::Green, 3)
        .build();
    assert!(try_cast(&s, P1, &DEVIL_DINOSAUR, vec![], Payment::from_pool()).is_err());
}

/// Rule 603.2: "while you control a Dinosaur" is looked at only as he
/// attacks.
#[test]
fn moon_boy_keeps_going_when_the_dinosaur_dies() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MOON_BOY_DINO_RIDER, DEVIL_DINOSAUR])
        .card_in_hand(P0, green_kill())
        .build();
    let boy = bf(&s, P0, &MOON_BOY_DINO_RIDER);
    let dino = bf(&s, P0, &DEVIL_DINOSAUR);
    let s = attack(&s, P0, &[boy], P1);
    let s = green_play(&s, P0, "Kill", vec![Target::Object(dino)]);
    assert_eq!(pt(&resolve_top(&s), boy), (3, 3));
}

// ----- Origin of the Hulk -----------------------------------------------------

#[test]
fn origin_of_the_hulk_makes_a_citizen() {
    let s = Scenario::new()
        .hand(P0, &[ORIGIN_OF_THE_HULK])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &ORIGIN_OF_THE_HULK,
        vec![],
        Payment::from_pool(),
    ));
    let citizen = green_named(&s, P0, "Citizen Token");
    assert_eq!(pt(&s, citizen), (1, 1));
    let colors = s.characteristics(citizen).unwrap().colors.clone();
    assert!(colors.contains(&Color::Green) && colors.contains(&Color::White));
}

#[test]
fn origin_of_the_hulk_grows_a_creature() {
    let chapter = |lore: u32| {
        let s = Scenario::new()
            .turn(2)
            .step(Step::Draw)
            .battlefield(P0, &[ORIGIN_OF_THE_HULK, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .counters(P0, &ORIGIN_OF_THE_HULK, CounterKind::lore(), lore)
            .build();
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::TriggerTargets { .. })) || !s.stack.is_empty()
        });
        let bear = bf(&s, P0, &GRIZZLY_BEARS);
        let s = if s.pending.is_some() {
            choose_targets(&s, P0, vec![Target::Object(bear)])
        } else {
            s
        };
        (resolve_top(&s), bear)
    };
    let (s, bear) = chapter(0);
    assert_eq!(green_plus(&s, bear), 2);
    assert!(s.find_on_battlefield(P0, &ORIGIN_OF_THE_HULK).is_some());
    let (s, bear) = chapter(1);
    assert_eq!(green_plus(&s, bear), 0);
    assert_eq!(pt(&s, bear), (5, 5));
    assert!(s.has_keyword(bear, Keyword::Trample));
    assert!(s.find_in_graveyard(P0, &ORIGIN_OF_THE_HULK).is_some());
}

// ----- Return of the Mole Man -------------------------------------------------

#[test]
fn return_of_the_mole_man_may_mill_two() {
    let s = Scenario::new()
        .battlefield(P0, &[RETURN_OF_THE_MOLE_MAN])
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND, SWAMP, PLAINS])
        .build();
    let s = resolve_top(&play_land(&s, P0, &FOREST));
    assert!(option(&s, P0, 0).player(P0).graveyard.is_empty());
    assert_eq!(option(&s, P0, 1).player(P0).graveyard.len(), 2);
}

#[test]
fn return_of_the_mole_man_makes_a_moloid_for_each_permanent_card() {
    let s = Scenario::new()
        .battlefield(P0, &[RETURN_OF_THE_MOLE_MAN])
        .graveyard(P0, &[FOREST, GRIZZLY_BEARS, LIGHTNING_BOLT])
        .graveyard(P1, &[FOREST])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = use_ability(&s, P0, &RETURN_OF_THE_MOLE_MAN, "Sacrifice", vec![]).unwrap();
    assert!(
        s.find_in_graveyard(P0, &RETURN_OF_THE_MOLE_MAN).is_some(),
        "sacrificed as a cost"
    );
    let s = resolve_top(&s);
    let moloids = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name.starts_with("Moloid"))
        .count();
    assert_eq!(
        moloids, 3,
        "the Forest, the Bears and the enchantment itself"
    );
}

#[test]
fn return_of_the_mole_man_only_as_a_sorcery() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .battlefield(P0, &[RETURN_OF_THE_MOLE_MAN])
        .mana(P0, ManaType::Green, 6)
        .build();
    assert!(use_ability(&s, P0, &RETURN_OF_THE_MOLE_MAN, "Sacrifice", vec![]).is_err());
}

#[test]
fn return_of_the_mole_man_ignores_the_opponents_lands() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[RETURN_OF_THE_MOLE_MAN])
        .hand(P1, &[FOREST])
        .build();
    assert!(play_land(&s, P1, &FOREST).stack.is_empty());
}

#[test]
fn return_of_the_mole_mans_moloids_mill_as_they_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[RETURN_OF_THE_MOLE_MAN])
        .mana(P0, ManaType::Green, 6)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s =
        resolve_top(&use_ability(&s, P0, &RETURN_OF_THE_MOLE_MAN, "Sacrifice", vec![]).unwrap());
    let moloid = s.permanents_controlled_by(P0)[0];
    let now = s.characteristics(moloid).unwrap();
    assert_eq!(now.colors, vec![Color::Green]);
    assert!(now.has_subtype("Minion"));
    assert_eq!(pt(&s, moloid), (1, 1));
    let s = green_next_main(&s, P0);
    let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[moloid], P1));
    assert_eq!(option(&s, P0, 1).player(P0).graveyard.len(), 2);
    assert_eq!(option(&s, P0, 0).player(P0).graveyard.len(), 1);
}

// ----- Rhino, Terrible Trampler -----------------------------------------------

/// Rhino has just entered, his trigger's targets to be chosen.
fn green_rhino(sc: Scenario) -> GameState {
    let s = sc
        .hand(P0, &[RHINO_TERRIBLE_TRAMPLER])
        .mana(P0, ManaType::Green, 6)
        .build();
    play(&s, P0, &RHINO_TERRIBLE_TRAMPLER, vec![])
}

fn green_try_targets(s: &GameState, targets: Vec<Target>) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets,
        },
        &ApplyFlags::NONE,
    )
}

#[test]
fn rhino_destroys_and_distributes_three_counters() {
    let s = green_rhino(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT, FOREST]),
    );
    let forest = Target::Object(bf(&s, P1, &FOREST));
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let rhino = bf(&s, P0, &RHINO_TERRIBLE_TRAMPLER);
    let (b, g, r) = (
        Target::Object(bear),
        Target::Object(giant),
        Target::Object(rhino),
    );
    assert!(
        green_try_targets(&s, vec![forest, r, r, r]).is_err(),
        "other"
    );
    assert!(
        green_try_targets(&s, vec![forest, b, b]).is_err(),
        "all three are distributed"
    );
    let split = resolve_top(&choose_targets(&s, P0, vec![forest, b, b, g]));
    assert!(split.find_on_battlefield(P1, &FOREST).is_none());
    assert_eq!(green_plus(&split, bear), 2);
    assert_eq!(green_plus(&split, giant), 1);
    assert!(split.has_keyword(bear, Keyword::Trample));
    assert!(split.has_keyword(giant, Keyword::Trample));
    let none = resolve_top(&choose_targets(&s, P0, vec![forest]));
    assert!(none.find_on_battlefield(P1, &FOREST).is_none());
    assert_eq!(green_plus(&none, bear), 0);
}

/// An indestructible artifact creature stays, and gets neither counters nor
/// trample.
#[test]
fn rhino_gives_the_artifact_nothing() {
    let golem = green_creature("Golem", &["Golem"], 1, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Indestructible]);
    let s = green_rhino(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .permanent(P1, golem),
    );
    let golem = green_named(&s, P1, "Golem");
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let (g, b) = (Target::Object(golem), Target::Object(bear));
    assert!(green_try_targets(&s, vec![g, g, b, b]).is_err(), "other");
    let s = resolve_top(&choose_targets(&s, P0, vec![g, b, b, b]));
    assert_eq!(green_plus(&s, bear), 3);
    assert!(s.has_keyword(bear, Keyword::Trample));
    assert_eq!(green_plus(&s, golem), 0);
    assert!(!s.has_keyword(golem, Keyword::Trample));
}

/// Rule 608.2b: what was meant for a target that's gone is lost, and the
/// rest happens; and rule 601.2d: the division is as it was announced.
#[test]
fn rhino_with_targets_gone() {
    let s = green_rhino(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT, FOREST])
            .card_in_hand(P0, green_kill()),
    );
    let forest = bf(&s, P1, &FOREST);
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let on = Target::Object;
    let s = choose_targets(&s, P0, vec![on(forest), on(bear), on(giant), on(giant)]);
    let no_giant = resolve_top(&green_play(&s, P0, "Kill", vec![on(giant)]));
    assert_eq!(green_plus(&no_giant, bear), 1);
    assert!(no_giant.object(forest).is_none());
    let no_forest = resolve_top(&green_play(&s, P0, "Kill", vec![on(forest)]));
    assert_eq!(green_plus(&no_forest, bear), 1);
    assert_eq!(green_plus(&no_forest, giant), 2);
    assert!(no_forest.has_keyword(giant, Keyword::Trample));
}

// ----- Sauron, Dino Devotee ---------------------------------------------------

#[test]
fn sauron_gains_life_or_makes_a_dinosaur() {
    let remove = green_sorcery(
        "Cure",
        vec![TargetSpec::creature()],
        Effect::RemoveAllCounters(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(
            P1,
            green_creature("Angelo", &["Angel"], 1, 1).with_keywords(&[Keyword::Flying]),
        )
        .hand(P0, &[SAURON_DINO_DEVOTEE])
        .card_in_hand(P0, remove)
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = play(&s, P0, &SAURON_DINO_DEVOTEE, vec![]);
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    let cured = resolve_top(&option(&s, P0, 0));
    assert_eq!(cured.player(P0).life, 23);
    let s = option(&s, P0, 1);
    let sauron = bf(&s, P0, &SAURON_DINO_DEVOTEE);
    assert!(green_try_targets(&s, vec![Target::Object(sauron)]).is_err());
    let angelo = green_named(&s, P1, "Angelo");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angelo)]));
    assert_eq!(pt(&s, angelo), (5, 5));
    let now = s.characteristics(angelo).unwrap();
    assert_eq!(now.colors, vec![Color::Green]);
    assert!(now.has_subtype("Dinosaur") && !now.has_subtype("Angel"));
    assert!(s.has_keyword(angelo, Keyword::Flying), "it keeps abilities");
    let s = green_play(&s, P0, "Cure", vec![Target::Object(angelo)]);
    assert_eq!(pt(&s, angelo), (1, 1));
    assert!(s.characteristics(angelo).unwrap().has_subtype("Angel"));
}

#[test]
fn sauron_alone_can_only_gain_life_as_he_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SAURON_DINO_DEVOTEE])
        .build();
    let sauron = bf(&s, P0, &SAURON_DINO_DEVOTEE);
    let s = attack(&s, P0, &[sauron], P1);
    let s = match &s.pending {
        Some(Decision::TriggerMode { available, .. }) => {
            assert_eq!(available, &[0]);
            option(&s, P0, 0)
        }
        _ => s,
    };
    assert_eq!(resolve_top(&s).player(P0).life, 23);
}

#[test]
fn saurons_dinosaur_outlasts_him_but_not_its_counter() {
    let saurian = || CounterKind::Named("saurian".into());
    let one = |name: &str, effect| green_sorcery(name, vec![TargetSpec::creature()], effect);
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .permanent(
            P0,
            green_creature("Car", &["Robot", "Vehicle"], 1, 1).also_type(CardType::Artifact),
        )
        .hand(P0, &[SAURON_DINO_DEVOTEE])
        .card_in_hand(P0, green_kill())
        .card_in_hand(
            P0,
            one("Cure", Effect::RemoveAllCounters(Objects::Target(0))),
        )
        .card_in_hand(
            P0,
            one(
                "Relapse",
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: saurian(),
                    count: Amount::Fixed(1),
                },
            ),
        )
        .mana(P0, ManaType::Green, 5)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = option(&play(&s, P0, &SAURON_DINO_DEVOTEE, vec![]), P0, 1);
    let car = green_named(&s, P0, "Car");
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(car)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let now = s.characteristics(car).unwrap();
    // Rule 205.1a: only the creature types are replaced.
    assert!(now.has_subtype("Vehicle") && !now.has_subtype("Robot"));
    assert!(s.object(car).unwrap().card.is_creature());
    let sauron = Target::Object(bf(&s, P0, &SAURON_DINO_DEVOTEE));
    let s = green_play(&s, P0, "Kill", vec![sauron]);
    let s = green_next_main(&s, P0);
    assert_eq!(pt(&s, car), (5, 5));
    // Rule 611.2b: once it has ended, another counter doesn't start it again.
    let s = green_play(&s, P0, "Cure", vec![Target::Object(car)]);
    assert_eq!(pt(&s, car), (1, 1));
    let s = green_play(&s, P0, "Relapse", vec![Target::Object(car)]);
    assert_eq!(pt(&s, car), (1, 1));
}

// ----- Shang-Chi, Martial Mentor ----------------------------------------------

#[test]
fn shang_chi_martial_mentor_doubles_plus_one_counters() {
    let grow = |name: &str, counter: CounterKind| {
        green_sorcery(
            name,
            vec![TargetSpec::creature()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter,
                count: Amount::Fixed(2),
            },
        )
    };
    let s = Scenario::new()
        .battlefield(P0, &[SHANG_CHI_MARTIAL_MENTOR, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .card_in_hand(P0, grow("Grow", green_plus_one()))
        .card_in_hand(P0, grow("Charge", CounterKind::Named("charge".into())))
        .mana(P0, ManaType::Green, 7)
        .build();
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let grown = green_play(&s, P0, "Grow", vec![Target::Object(bear)]);
    assert_eq!(green_plus(&grown, bear), 4);
    let theirs = green_play(&s, P0, "Grow", vec![Target::Object(giant)]);
    assert_eq!(green_plus(&theirs, giant), 2);
    let other = green_play(&s, P0, "Charge", vec![Target::Object(bear)]);
    assert_eq!(
        other
            .object(bear)
            .unwrap()
            .counter(&CounterKind::Named("charge".into())),
        2
    );
    let s =
        resolve_top(&use_ability(&s, P0, &SHANG_CHI_MARTIAL_MENTOR, "Power-up", vec![]).unwrap());
    assert_eq!(pt(&s, bf(&s, P0, &SHANG_CHI_MARTIAL_MENTOR)), (10, 10));
}

/// Rule 614.12: a creature entering under your control with counters gets
/// twice as many; and it doesn't matter who puts them.
#[test]
fn shang_chi_martial_mentor_doubles_entering_and_opponents_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[SHANG_CHI_MARTIAL_MENTOR])
        .hand(P0, &[BIG_BERTHA])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &BIG_BERTHA,
        vec![],
        2,
        Payment::from_pool(),
    ));
    assert_eq!(green_plus(&s, bf(&s, P0, &BIG_BERTHA)), 4);

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SHANG_CHI_MARTIAL_MENTOR])
        .card_in_hand(
            P1,
            green_sorcery(
                "Gift",
                vec![TargetSpec::creature()],
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: green_plus_one(),
                    count: Amount::Fixed(1),
                },
            ),
        )
        .build();
    let shang = bf(&s, P0, &SHANG_CHI_MARTIAL_MENTOR);
    let s = green_play(&s, P1, "Gift", vec![Target::Object(shang)]);
    assert_eq!(green_plus(&s, shang), 2);
}

// ----- Storm, Shaker of Skies -------------------------------------------------

#[test]
fn storm_destroys_up_to_one_artifact_enchantment_or_flier() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL, SOL_RING, GLORIOUS_ANTHEM])
        .hand(P0, &[STORM_SHAKER_OF_SKIES])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = play(&s, P0, &STORM_SHAKER_OF_SKIES, vec![]);
    let bear = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    assert!(green_try_targets(&s, vec![bear]).is_err());
    for card in [SERRA_ANGEL, SOL_RING, GLORIOUS_ANTHEM] {
        let id = Target::Object(bf(&s, P1, &card));
        let s = resolve_top(&choose_targets(&s, P0, vec![id]));
        assert!(s.find_in_graveyard(P1, &card).is_some());
    }
    let s = resolve_stack(&choose_targets(&s, P0, vec![]));
    assert!(s.player(P1).graveyard.is_empty());
}

#[test]
fn storm_may_target_herself() {
    let s = Scenario::new()
        .hand(P0, &[STORM_SHAKER_OF_SKIES])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = play(&s, P0, &STORM_SHAKER_OF_SKIES, vec![]);
    let storm = Target::Object(bf(&s, P0, &STORM_SHAKER_OF_SKIES));
    let s = resolve_top(&choose_targets(&s, P0, vec![storm]));
    assert!(s.find_in_graveyard(P0, &STORM_SHAKER_OF_SKIES).is_some());
}

// ----- The Thing --------------------------------------------------------------

#[test]
fn the_thing_grows_after_a_noncreature_spell() {
    for (name, n) in [("Nothing", 4), ("Bo", 0)] {
        let s = Scenario::new()
            .battlefield(P0, &[THE_THING])
            .card_in_hand(P0, green_sorcery("Nothing", vec![], Effect::seq(vec![])))
            .card_in_hand(P0, green_creature("Bo", &[], 1, 1))
            .build();
        let s = green_play(&s, P0, name, vec![]);
        let s = advance_until(&s, |s| {
            s.turn.step == Step::BeginningOfCombat && s.priority.is_some()
                || s.turn.step == Step::DeclareAttackers
        });
        let s = resolve_stack(&s);
        assert_eq!(green_plus(&s, bf(&s, P0, &THE_THING)), n, "{name}");
    }
}

#[test]
fn the_thing_doubles_counters_when_you_pay() {
    let charge = || CounterKind::Named("charge".into());
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[THE_THING, GRIZZLY_BEARS, SOL_RING])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &THE_THING, green_plus_one(), 4)
        .counters(P0, &GRIZZLY_BEARS, green_plus_one(), 1)
        .counters(P0, &GRIZZLY_BEARS, charge(), 3)
        .counters(P0, &SOL_RING, charge(), 1)
        .counters(P1, &HILL_GIANT, green_plus_one(), 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let thing = bf(&s, P0, &THE_THING);
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let ring = bf(&s, P0, &SOL_RING);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&attack(&s, P0, &[thing], P1));
    let declined = pay(&s, P0, None);
    assert!(declined.pending.is_none() && declined.stack.is_empty());
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        green_try_targets(&s, vec![Target::Object(giant)]).is_err(),
        "permanents you control"
    );
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(thing), Target::Object(bear)],
    ));
    assert_eq!(green_plus(&s, thing), 8);
    assert_eq!(green_plus(&s, bear), 2);
    assert_eq!(s.object(bear).unwrap().counter(&charge()), 6);
    assert_eq!(s.object(ring).unwrap().counter(&charge()), 1);
}

#[test]
fn the_thing_wants_your_spell_on_your_turn() {
    // The opponent's noncreature spell, on your turn.
    let instant = || {
        CardDefinition::instant(OracleId::new("test-msc-green-shout"), "Shout", "{0}")
            .spell(vec![], Effect::seq(vec![]))
    };
    let to_combat = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.step == Step::BeginningOfCombat && s.priority.is_some()
                || s.turn.step == Step::DeclareAttackers
                || s.turn.step == Step::EndOfCombat
        })
    };
    let s = Scenario::new()
        .battlefield(P0, &[THE_THING])
        .card_in_hand(P1, instant())
        .build();
    let s = act(&s, GameAction::pass(P0));
    let s = to_combat(&green_play(&s, P1, "Shout", vec![]));
    assert!(s.stack.is_empty());
    // Yours, on the opponent's turn.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[THE_THING])
        .card_in_hand(P0, instant())
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = to_combat(&green_play(&s, P0, "Shout", vec![]));
    assert!(s.stack.is_empty());
}

#[test]
fn the_thing_may_pay_and_choose_no_targets() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[THE_THING])
        .counters(P0, &THE_THING, green_plus_one(), 4)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let thing = bf(&s, P0, &THE_THING);
    let s = resolve_top(&attack(&s, P0, &[thing], P1));
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = resolve_stack(&choose_targets(&s, P0, vec![]));
    assert_eq!(green_plus(&s, thing), 4);
}

// ----- Thing Swing ------------------------------------------------------------

#[test]
fn thing_swing_is_cheaper_with_a_hero() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .permanent(P0, green_creature("Her", &["Hero"], 2, 2))
        .battlefield(P1, &[SERRA_ANGEL])
        .permanent(P1, green_creature("Her", &["Hero"], 1, 1))
        .hand(P0, &[THING_SWING])
        .mana(P0, ManaType::Green, 2)
        .build();
    let hero = Target::Object(green_named(&s, P0, "Her"));
    let bear = Target::Object(bf(&s, P0, &GRIZZLY_BEARS));
    let angel = Target::Object(bf(&s, P1, &SERRA_ANGEL));
    let theirs = Target::Object(green_named(&s, P1, "Her"));
    let swing = |targets| try_cast(&s, P0, &THING_SWING, targets, Payment::from_pool());
    assert!(swing(vec![bear, angel]).is_err());
    assert!(swing(vec![bear, theirs]).is_err(), "not a Hero you control");
    let s = resolve_top(&swing(vec![hero, angel]).unwrap());
    assert!(
        s.find_in_graveyard(P1, &SERRA_ANGEL).is_some(),
        "4 damage, twice 2"
    );
}

#[test]
fn thing_swing_without_a_hero_or_its_puncher() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[THING_SWING])
        .card_in_hand(P0, green_kill())
        .mana(P0, ManaType::Green, 4)
        .build();
    let bear = Target::Object(bf(&s, P0, &GRIZZLY_BEARS));
    let angel = Target::Object(bf(&s, P1, &SERRA_ANGEL));
    let s = cast(
        &s,
        P0,
        &THING_SWING,
        vec![bear, angel],
        Payment::from_pool(),
    );
    assert_eq!(s.player(P0).mana_pool.total(), 0, "the full cost");
    let gone = resolve_top(&green_play(&s, P0, "Kill", vec![bear]));
    let angel = bf(&gone, P1, &SERRA_ANGEL);
    assert_eq!(gone.object(angel).unwrap().damage, 0);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

// ----- Voracious Brood --------------------------------------------------------

#[test]
fn voracious_brood_counts_creature_cards_in_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[VORACIOUS_BROOD])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = play(&s, P0, &VORACIOUS_BROOD, vec![]);
    assert_eq!(green_plus(&s, bf(&s, P0, &VORACIOUS_BROOD)), 2);
}

#[test]
fn voracious_brood_grows_as_creature_cards_are_put_into_your_graveyard() {
    let mill = |name: &str| {
        green_sorcery(
            name,
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(4),
            },
        )
    };
    let kill = green_sorcery(
        "Kill",
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[VORACIOUS_BROOD, SAVANNAH_LIONS])
        .permanent(P0, cards::token(&cards::token_ids::RHINO).unwrap())
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[GRIZZLY_BEARS, FOREST, HILL_GIANT, SERRA_ANGEL])
        .library(P1, &[GRIZZLY_BEARS, FOREST, HILL_GIANT, SERRA_ANGEL])
        .card_in_hand(P0, mill("Mill"))
        .card_in_hand(P0, kill)
        .build();
    let brood = bf(&s, P0, &VORACIOUS_BROOD);
    let milled = green_play(&s, P0, "Mill", vec![Target::Player(P0)]);
    assert_eq!(milled.stack.len(), 1, "one trigger for all three");
    assert_eq!(green_plus(&resolve_stack(&milled), brood), 3);
    let theirs = green_play(&s, P0, "Mill", vec![Target::Player(P1)]);
    assert!(theirs.stack.is_empty());
    let dies = |id| {
        let s = green_play(&s, P0, "Kill", vec![Target::Object(id)]);
        green_plus(&resolve_stack(&s), brood)
    };
    assert_eq!(dies(bf(&s, P0, &SAVANNAH_LIONS)), 1);
    assert_eq!(dies(green_named(&s, P0, "Rhino Token")), 0, "not a card");
    assert_eq!(dies(bf(&s, P1, &HILL_GIANT)), 0);
}

/// It's still in the graveyard as its counters are counted (614.12).
#[test]
fn voracious_brood_returning_from_your_graveyard_counts_itself() {
    let raise = green_sorcery(
        "Raise",
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
        Effect::PutOntoBattlefield {
            what: Objects::Target(0),
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: false,
            counters: vec![],
        },
    );
    let s = Scenario::new()
        .graveyard(P0, &[VORACIOUS_BROOD, GRIZZLY_BEARS])
        .card_in_hand(P0, raise)
        .build();
    let card = s.find_in_graveyard(P0, &VORACIOUS_BROOD).unwrap();
    let s = green_play(&s, P0, "Raise", vec![Target::Object(card)]);
    assert_eq!(green_plus(&s, bf(&s, P0, &VORACIOUS_BROOD)), 2);
}

/// Rules 603.6c / 603.10: "from anywhere" isn't a leaves-the-battlefield
/// trigger, so the card is judged as it is in the graveyard, not as the
/// permanent it was. The card becomes a permanent of these types, then dies.
fn green_brood_after(card: &OracleId, types: Vec<CardType>) -> u32 {
    let change = green_sorcery(
        "Change",
        vec![TargetSpec::permanent()],
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                set_types: Some(types),
                set_base_pt: Some((3, 3)),
                ..Default::default()
            }),
        ),
    );
    let s = Scenario::new()
        .battlefield(P0, &[VORACIOUS_BROOD])
        .battlefield(P0, std::slice::from_ref(card))
        .card_in_hand(P0, change)
        .card_in_hand(P0, green_kill())
        .build();
    let id = bf(&s, P0, card);
    let s = green_play(&s, P0, "Change", vec![Target::Object(id)]);
    let s = green_play(&s, P0, "Kill", vec![Target::Object(id)]);
    assert!(s.find_in_graveyard(P0, card).is_some());
    let s = resolve_stack(&s);
    green_plus(&s, bf(&s, P0, &VORACIOUS_BROOD))
}

#[test]
fn voracious_brood_ignores_an_animated_noncreature_card() {
    assert_eq!(green_brood_after(&SOL_RING, vec![CardType::Artifact]), 0);
    assert_eq!(green_brood_after(&SOL_RING, vec![CardType::Creature]), 0);
}

#[test]
fn voracious_brood_counts_a_creature_card_that_wasnt_a_creature() {
    assert_eq!(green_brood_after(&HILL_GIANT, vec![CardType::Creature]), 1);
    assert_eq!(
        green_brood_after(&HILL_GIANT, vec![CardType::Enchantment]),
        1
    );
}

// ----- W'Kabi, Shield of the Nation -------------------------------------------

#[test]
fn wkabi_does_nothing_without_a_commander() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WKABI_SHIELD_OF_THE_NATION])
        .permanent(P0, green_artifact("Big Thing", "{4}"))
        .build();
    let wkabi = bf(&s, P0, &WKABI_SHIELD_OF_THE_NATION);
    let s = attack(&s, P0, &[wkabi], P1);
    assert!(s.stack.is_empty());
    assert!(!s.object(wkabi).unwrap().tapped, "vigilance");
}

#[test]
fn wkabi_with_a_commander() {
    let position = |cost: &str| {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .permanent(P0, with_commanders(&WKABI_SHIELD_OF_THE_NATION))
            .battlefield(P0, &[GRIZZLY_BEARS])
            .permanent(P0, green_artifact("Thing", cost))
            .card_in_hand(P0, green_kill())
            .build()
    };
    let attack_all = |s: &GameState| {
        let wkabi = bf(s, P0, &WKABI_SHIELD_OF_THE_NATION);
        let bear = bf(s, P0, &GRIZZLY_BEARS);
        attack(s, P0, &[wkabi, bear], P1)
    };
    assert!(attack_all(&position("{3}")).stack.is_empty());
    let s = attack_all(&position("{4}"));
    assert_eq!(s.stack.len(), 1, "once however many attack");
    let done = resolve_top(&s);
    let rhino = green_named(&done, P0, "Rhino Token");
    assert_eq!(pt(&done, rhino), (4, 4));
    assert!(done.has_keyword(rhino, Keyword::Trample));
    // Rule 603.4: the artifact is looked for again.
    let thing = green_named(&s, P0, "Thing");
    let s = green_play(&s, P0, "Kill", vec![Target::Object(thing)]);
    assert_eq!(green_count(&resolve_top(&s), P0, "Rhino Token"), 0);
}

// ----- Wakanda Forever! -------------------------------------------------------

fn green_wakanda() -> GameState {
    let s = Scenario::new()
        .hand(P0, &[WAKANDA_FOREVER])
        .library(
            P0,
            &[
                LIGHTNING_BOLT,
                GRIZZLY_BEARS,
                FOREST,
                HILL_GIANT,
                COUNTERSPELL,
                SOL_RING,
                ISLAND,
            ],
        )
        .mana(P0, ManaType::Green, 6)
        .build();
    play(&s, P0, &WAKANDA_FOREVER, vec![])
}

#[test]
fn wakanda_forever_puts_one_onto_the_battlefield_and_one_into_your_hand() {
    let s = green_wakanda();
    let card = |s: &GameState, c| find_in_library(s, P0, &c).unwrap();
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending)
    };
    let mut expected = [GRIZZLY_BEARS, FOREST, HILL_GIANT, SOL_RING]
        .map(|c| card(&s, c))
        .to_vec();
    let mut found = candidates.clone();
    expected.sort();
    found.sort();
    assert_eq!(found, expected, "permanent cards among the top six");
    let s = choose(&s, P0, vec![card(&s, HILL_GIANT)]);
    let giant = bf(&s, P0, &HILL_GIANT);
    let indestructible = CounterKind::Named("indestructible".into());
    assert_eq!(s.object(giant).unwrap().counter(&indestructible), 1);
    assert!(s.has_keyword(giant, Keyword::Indestructible));
    let s = choose(&s, P0, vec![card(&s, FOREST)]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    for c in [
        LIGHTNING_BOLT,
        GRIZZLY_BEARS,
        COUNTERSPELL,
        SOL_RING,
        WAKANDA_FOREVER,
    ] {
        assert!(s.find_in_graveyard(P0, &c).is_some(), "{c}");
    }
    assert_eq!(s.player(P0).library.len(), 1, "the seventh card stays");
    assert_eq!(s.player(P0).graveyard.len(), 5);
}

#[test]
fn wakanda_forever_may_take_nothing() {
    let s = choose(&green_wakanda(), P0, vec![]);
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.player(P0).graveyard.len(), 7, "all six and itself");
    assert!(s.player(P0).hand.is_empty());
    assert!(s.permanents_controlled_by(P0).is_empty());
}

#[test]
fn wakanda_forever_offers_only_permanent_cards_and_may_skip_the_first() {
    let s = green_wakanda();
    let bolt = find_in_library(&s, P0, &LIGHTNING_BOLT).unwrap();
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    for refused in [bolt, island] {
        let answer = GameAction::ChooseObjects {
            player: P0,
            objects: vec![refused],
        };
        assert!(apply(&s, answer, &ApplyFlags::NONE).is_err());
    }
    let s = choose(&s, P0, vec![]);
    let bear = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 6);
}

#[test]
fn wakanda_forever_with_a_short_library() {
    let s = Scenario::new()
        .hand(P0, &[WAKANDA_FOREVER])
        .library(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = play(&s, P0, &WAKANDA_FOREVER, vec![]);
    let bear = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bear]);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![])
    } else {
        s
    };
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    assert!(s.player(P0).library.is_empty());
}

// ----- White Tiger, Amulet Keeper ---------------------------------------------

#[test]
fn white_tiger_amulet_keeper_draws_and_drops_a_land() {
    let s = Scenario::new()
        .graveyard(P0, &[WHITE_TIGER_AMULET_KEEPER])
        .library(P0, &[FOREST, ISLAND])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = activate_from_graveyard(
        &s,
        P0,
        &WHITE_TIGER_AMULET_KEEPER,
        "Draw a card",
        Payment::from_pool(),
    );
    exiled(&s, &WHITE_TIGER_AMULET_KEEPER);
    let forest = s.find_in_hand(P0, &FOREST).expect("drawn first");
    let kept = choose(&s, P0, vec![]);
    assert!(kept.find_in_hand(P0, &FOREST).is_some());
    let s = choose(&s, P0, vec![forest]);
    assert!(!s.object(bf(&s, P0, &FOREST)).unwrap().tapped);
}

// ----- Wolfsbane, Highland Hero -----------------------------------------------

#[test]
fn wolfsbane_pumps_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[WOLFSBANE_HIGHLAND_HERO])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &WOLFSBANE_HIGHLAND_HERO, "+2/+2", vec![]).unwrap());
    assert_eq!(pt(&s, bf(&s, P0, &WOLFSBANE_HIGHLAND_HERO)), (4, 4));
    assert!(use_ability(&s, P0, &WOLFSBANE_HIGHLAND_HERO, "+2/+2", vec![]).is_err());
}

#[test]
fn wolfsbane_pumps_again_on_the_next_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[WOLFSBANE_HIGHLAND_HERO])
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Green, 3)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &WOLFSBANE_HIGHLAND_HERO, "+2/+2", vec![]).unwrap());
    let s = act(&green_next_main(&s, P1), GameAction::pass(P1));
    let wolf = bf(&s, P0, &WOLFSBANE_HIGHLAND_HERO);
    assert_eq!(pt(&s, wolf), (2, 2));
    let forests: Vec<_> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| *id != wolf)
        .collect();
    let i = ability_index(&s, wolf, "+2/+2");
    let s = activate(&s, P0, wolf, i, vec![], Payment::tap(&forests)).unwrap();
    assert_eq!(pt(&resolve_top(&s), wolf), (4, 4));
}

// ----- Wolverine, Claws Out ---------------------------------------------------

#[test]
fn wolverine_doubles_each_attacking_mutants_power() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WOLVERINE_CLAWS_OUT, HILL_GIANT])
        .permanent(P0, green_creature("Mut", &["Mutant"], 3, 1))
        .permanent(P0, green_creature("Home", &["Mutant"], 3, 1))
        .build();
    let wolverine = bf(&s, P0, &WOLVERINE_CLAWS_OUT);
    let mutant = green_named(&s, P0, "Mut");
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = resolve_stack(&attack(&s, P0, &[wolverine, mutant, giant], P1));
    assert_eq!(pt(&s, wolverine), (4, 5));
    assert_eq!(pt(&s, mutant), (6, 1));
    assert_eq!(pt(&s, giant), (3, 3));
    assert_eq!(pt(&s, green_named(&s, P0, "Home")), (3, 1));
}

#[test]
fn wolverine_assigns_damage_as_though_unblocked() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WOLVERINE_CLAWS_OUT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let wolverine = bf(&s, P0, &WOLVERINE_CLAWS_OUT);
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_stack(&attack(&s, P0, &[wolverine], P1));
    let s = block(&to_declare_blockers(&s), P1, bear, wolverine);
    let s = advance_until(&s, |s| s.pending.is_some());
    let Some(Decision::AssignCombatDamage {
        amount,
        as_though_unblocked: Some(to),
        ..
    }) = s.pending.clone()
    else {
        panic!("{:?}", s.pending);
    };
    let s = act(
        &s,
        GameAction::AssignCombatDamage {
            player: P0,
            assignment: vec![DamageAssignment { target: to, amount }],
        },
    );
    assert_eq!(s.player(P1).life, 16);
    assert!(s.object(bear).is_some());
}

// ----- X-23, Deadly Weapon ----------------------------------------------------

#[test]
fn x_23_grows_with_each_other_mutant() {
    let s = Scenario::new()
        .battlefield(P0, &[X_23_DEADLY_WEAPON])
        .card_in_hand(P0, green_creature("Mut", &["Mutant"], 1, 1))
        .card_in_hand(P0, green_creature("Bo", &[], 1, 1))
        .build();
    let x23 = bf(&s, P0, &X_23_DEADLY_WEAPON);
    let plain = resolve_stack(&green_play(&s, P0, "Bo", vec![]));
    assert_eq!(green_plus(&plain, x23), 0);
    let s = resolve_stack(&green_play(&s, P0, "Mut", vec![]));
    assert_eq!(green_plus(&s, x23), 1);
    assert_eq!(green_plus(&s, green_named(&s, P0, "Mut")), 1);
    let (s, x23) = cast_creature(&X_23_DEADLY_WEAPON, "{2}{G}");
    assert_eq!(green_plus(&s, x23), 0, "another");
}

#[test]
fn x_23_with_the_opponents_a_dead_one_and_two_at_once() {
    let crowd = || {
        green_sorcery(
            "Crowd",
            vec![],
            Effect::create_tokens(green_creature("Mut", &["Mutant"], 1, 1), 2),
        )
    };
    let s = Scenario::new()
        .battlefield(P0, &[X_23_DEADLY_WEAPON])
        .card_in_hand(P0, crowd())
        .card_in_hand(P0, green_creature("Solo", &["Mutant"], 1, 1))
        .card_in_hand(P0, green_kill())
        .build();
    let x23 = bf(&s, P0, &X_23_DEADLY_WEAPON);
    let two = resolve_stack(&green_play(&s, P0, "Crowd", vec![]));
    assert_eq!(green_plus(&two, x23), 2);
    assert!(
        two.permanents_controlled_by(P0)
            .into_iter()
            .all(|id| id == x23 || green_plus(&two, id) == 1)
    );
    let s = green_play(&s, P0, "Solo", vec![]);
    let solo = green_named(&s, P0, "Solo");
    let s = resolve_stack(&green_play(&s, P0, "Kill", vec![Target::Object(solo)]));
    assert_eq!(green_plus(&s, x23), 1);

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[X_23_DEADLY_WEAPON])
        .card_in_hand(P1, crowd())
        .build();
    assert!(green_play(&s, P1, "Crowd", vec![]).stack.is_empty());
}

// ----- Zuri, Warrior of Wakanda -----------------------------------------------

#[test]
fn zuri_grows_the_team_for_big_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[ZURI_WARRIOR_OF_WAKANDA, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .card_in_hand(P0, green_artifact("Four", "{4}"))
        .card_in_hand(P0, green_artifact("Three", "{3}"))
        .mana(P0, ManaType::Green, 4)
        .build();
    let small = resolve_stack(&green_cast(&s, P0, "Three", vec![]));
    assert_eq!(green_plus(&small, bf(&s, P0, &GRIZZLY_BEARS)), 0);
    let s = green_cast(&s, P0, "Four", vec![]);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(green_plus(&s, bf(&s, P0, &ZURI_WARRIOR_OF_WAKANDA)), 1);
    assert_eq!(green_plus(&s, bf(&s, P0, &GRIZZLY_BEARS)), 1);
    assert_eq!(green_plus(&s, bf(&s, P1, &HILL_GIANT)), 0);
}

/// Rule 202.3e: X counts on the stack.
#[test]
fn zuri_counts_x_and_only_your_spells() {
    let big = || green_artifact("Exes", "{X}{X}");
    let s = Scenario::new()
        .battlefield(P0, &[ZURI_WARRIOR_OF_WAKANDA])
        .card_in_hand(P0, big())
        .mana(P0, ManaType::Green, 4)
        .build();
    let card = s.find_in_hand_named(P0, "Exes").unwrap();
    let go = |x| {
        let action = GameAction::cast(P0, card)
            .x(x)
            .payment(Payment::from_pool())
            .build();
        act(&s, action).stack.len()
    };
    assert_eq!((go(1), go(2)), (1, 2));
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ZURI_WARRIOR_OF_WAKANDA])
        .card_in_hand(P1, green_artifact("Four", "{4}"))
        .mana(P1, ManaType::Green, 4)
        .build();
    assert_eq!(green_cast(&s, P1, "Four", vec![]).stack.len(), 1);
}

// ----- Tippy-Toe, Terrific Partner --------------------------------------------

#[test]
fn tippy_toe_adds_a_food_to_the_tokens_you_create() {
    let make = |name: &str, card: CardDefinition| {
        green_sorcery(name, vec![], Effect::create_tokens(card, 2))
    };
    let citizen = || cards::token(&cards::token_ids::CITIZEN_1_1_WHITE_GREEN).unwrap();
    let position = |player| {
        Scenario::new()
            .active_player(player)
            .battlefield(P0, &[TIPPY_TOE_TERRIFIC_PARTNER])
            .card_in_hand(player, make("Crowd", citizen()))
            .card_in_hand(player, make("Lunch", green_food()))
            .build()
    };
    let s = position(P0);
    let crowd = green_play(&s, P0, "Crowd", vec![]);
    assert_eq!(green_count(&crowd, P0, "Citizen Token"), 2);
    assert_eq!(green_count(&crowd, P0, "Food Token"), 1);
    let lunch = green_play(&s, P0, "Lunch", vec![]);
    assert_eq!(green_count(&lunch, P0, "Food Token"), 3);
    let theirs = green_play(&position(P1), P1, "Crowd", vec![]);
    assert_eq!(green_count(&theirs, P0, "Food Token"), 0);
    assert_eq!(green_count(&theirs, P1, "Food Token"), 0);
}

#[test]
fn tippy_toe_draws_if_you_gained_life() {
    let s = Scenario::new()
        .battlefield(P0, &[TIPPY_TOE_TERRIFIC_PARTNER])
        .permanent(P0, green_food())
        .unknown_library(P0, 5)
        .build();
    assert_eq!(through_end_step(&s).player(P0).hand.len(), 0);
    let s = through_end_step(&green_eat(&s, P0));
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- The monarch (rule 726) --------------------------------------------------

fn green_monarchy(scenario: Scenario, monarch: Option<PlayerId>) -> GameState {
    let scenario = plenty(scenario, P0)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9);
    match monarch {
        Some(player) => scenario.monarch(player).build(),
        None => scenario.build(),
    }
}

/// Fight for the Throne on Hill Giant and `theirs`, resolved with its
/// triggers, every permanent being its owner's commander.
fn green_throne(theirs: &OracleId) -> GameState {
    // Every object is a commander to that card: yours is a creature you own.
    let sc = Scenario::new()
        .card_in_hand(P0, with_commanders(&FIGHT_FOR_THE_THRONE))
        .card_in_hand(P0, green_kill())
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, std::slice::from_ref(theirs));
    let s = green_monarchy(sc, None);
    let ours = bf(&s, P0, &HILL_GIANT);
    let target = bf(&s, P1, theirs);
    resolve_stack(&cast(
        &s,
        P0,
        &FIGHT_FOR_THE_THRONE,
        vec![Target::Object(ours), Target::Object(target)],
        Payment::from_pool(),
    ))
}

#[test]
fn fight_for_the_throne_crowns_you_when_their_creature_dies() {
    let s = green_throne(&GRIZZLY_BEARS);
    assert_eq!(green_plus(&s, bf(&s, P0, &HILL_GIANT)), 1);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.monarch, Some(P0));
}

/// It isn't yours without a commander, and the creatures are yours and an
/// opponent's, in that order.
#[test]
fn fight_for_the_throne_needs_your_commander() {
    let s = green_monarchy(
        Scenario::new()
            .hand(P0, &[FIGHT_FOR_THE_THRONE])
            .battlefield(P0, &[HILL_GIANT])
            .battlefield(P1, &[GRIZZLY_BEARS]),
        None,
    );
    let ours = Target::Object(bf(&s, P0, &HILL_GIANT));
    let theirs = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    let cast_on = |targets| try_cast(&s, P0, &FIGHT_FOR_THE_THRONE, targets, Payment::from_pool());
    assert!(cast_on(vec![theirs, ours]).is_err());
    let s = resolve_stack(&cast_on(vec![ours, theirs]).unwrap());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.monarch, None);
}

/// The creature may die later, but this turn.
#[test]
fn fight_for_the_throne_waits_for_the_creature_to_die_this_turn() {
    let s = green_throne(&WALL_OF_STONE);
    let wall = Target::Object(bf(&s, P1, &WALL_OF_STONE));
    assert_eq!(s.monarch, None);
    let killed = resolve_stack(&green_cast(&s, P0, "Kill", vec![wall]));
    assert_eq!(killed.monarch, Some(P0));
    let later = green_next_main(&s, P0);
    let later = resolve_stack(&green_cast(&later, P0, "Kill", vec![wall]));
    assert!(later.find_in_graveyard(P1, &WALL_OF_STONE).is_some());
    assert_eq!(later.monarch, None);
}

#[test]
fn mbaku_crowns_an_opponent_at_your_end_step() {
    let at_end = |monarch: Option<PlayerId>, active: PlayerId| {
        let s = green_monarchy(
            Scenario::new()
                .active_player(active)
                .step(Step::PostcombatMain)
                .battlefield(P0, &[MBAKU_JABARI_CHIEFTAIN]),
            monarch,
        );
        let s = advance_until(&s, |s| {
            s.turn.step == Step::End || matches!(s.pending, Some(Decision::TriggerTargets { .. }))
        });
        if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            return resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)])).monarch;
        }
        resolve_stack(&s).monarch
    };
    assert_eq!(at_end(None, P0), Some(P1));
    assert_eq!(at_end(None, P1), None, "your end step only");
    assert_eq!(at_end(Some(P0), P0), Some(P0));
}

#[test]
fn mbaku_strengthens_creatures_attacking_a_monarch_opponent() {
    let fighting = |monarch: Option<PlayerId>| {
        let s = green_monarchy(
            Scenario::new()
                .step(Step::DeclareAttackers)
                .battlefield(P0, &[MBAKU_JABARI_CHIEFTAIN, GRIZZLY_BEARS]),
            monarch,
        );
        let both = [
            bf(&s, P0, &MBAKU_JABARI_CHIEFTAIN),
            bf(&s, P0, &GRIZZLY_BEARS),
        ];
        (attack(&s, P0, &both, P1), both)
    };
    let (s, [mbaku, bears]) = fighting(Some(P1));
    assert_eq!(s.stack.len(), 2, "each attacker");
    // Rule 603.4: checked again as it resolves.
    let mut lost = s.clone();
    lost.monarch = Some(P0);
    assert_eq!(pt(&resolve_stack(&lost), bears), (2, 2));
    let s = resolve_stack(&s);
    assert_eq!((pt(&s, mbaku), pt(&s, bears)), ((5, 4), (3, 3)));
    assert!(s.has_keyword(bears, Keyword::Trample));
    for monarch in [None, Some(P0)] {
        assert!(fighting(monarch).0.stack.is_empty());
    }
}

#[test]
fn nakia_crowns_you_when_your_commander_enters() {
    let enters = |nakia: CardDefinition| {
        let s = green_monarchy(
            Scenario::new()
                .permanent(P0, nakia)
                .hand(P0, &[GRIZZLY_BEARS]),
            None,
        );
        resolve_stack(&play(&s, P0, &GRIZZLY_BEARS, vec![])).monarch
    };
    assert_eq!(enters(with_commanders(&NAKIA_WAKANDAN_OPERATIVE)), Some(P0));
    assert_eq!(
        enters(cards::card(&NAKIA_WAKANDAN_OPERATIVE).unwrap()),
        None
    );
}

#[test]
fn nakia_counters_a_creature_or_vehicle_at_sorcery_speed() {
    let s = green_monarchy(
        Scenario::new()
            .battlefield(P0, &[NAKIA_WAKANDAN_OPERATIVE, SOL_RING])
            .battlefield(P1, &[SMUGGLERS_COPTER, GRIZZLY_BEARS]),
        None,
    );
    let nakia = bf(&s, P0, &NAKIA_WAKANDAN_OPERATIVE);
    assert!(s.has_keyword(nakia, Keyword::Reach));
    let on = |s: &GameState, id: ObjectId| {
        activate(
            s,
            P0,
            nakia,
            2,
            vec![Target::Object(id)],
            Payment::from_pool(),
        )
    };
    assert!(on(&s, bf(&s, P0, &SOL_RING)).is_err());
    for card in [SMUGGLERS_COPTER, GRIZZLY_BEARS] {
        let id = bf(&s, P1, &card);
        assert_eq!(green_plus(&resolve_top(&on(&s, id).unwrap()), id), 2);
    }
    let theirs = green_monarchy(
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[NAKIA_WAKANDAN_OPERATIVE]),
        None,
    );
    let theirs = act(&theirs, GameAction::pass(P1));
    assert!(on(&theirs, bf(&theirs, P0, &NAKIA_WAKANDAN_OPERATIVE)).is_err());
}
