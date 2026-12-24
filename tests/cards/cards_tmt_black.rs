//! Behaviour tests for the black Teenage Mutant Ninja Turtles (TMT) cards:
//! each test casts, activates, triggers or attacks with the card and checks
//! the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Stomped by the Foot: "Kicker—Sacrifice an artifact or creature. Target
/// creature gets -2/-2 until end of turn. If this spell was kicked, that
/// creature gets -5/-5 until end of turn instead."
#[test]
fn stomped_by_the_foot_kicked_by_a_sacrifice() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, SWAMP, SAVANNAH_LIONS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[STOMPED_BY_THE_FOOT])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let kicked = Payment {
        additional: vec![
            AdditionalCost::Kicker { times: 1 },
            AdditionalCost::Sacrifice(lions),
        ],
        ..Payment::tap(&swamps)
    };
    let k = resolve_top(&cast(
        &s,
        P0,
        &STOMPED_BY_THE_FOOT,
        vec![Target::Object(angel)],
        kicked,
    ));
    assert!(k.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    assert!(
        k.find_in_graveyard(P1, &SERRA_ANGEL).is_some(),
        "-5/-5 kills a 4/4"
    );
    let n = resolve_top(&cast(
        &s,
        P0,
        &STOMPED_BY_THE_FOOT,
        vec![Target::Object(angel)],
        Payment::tap(&swamps),
    ));
    assert_eq!(n.toughness(angel), Some(2), "-2/-2");
    assert!(n.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
}

/// Shredder's Armor: "Equipped creature gets +2/+1"; "When this Equipment
/// enters, attach it to target creature you control"; "Equip—Sacrifice
/// another nonland permanent. Activate only once each turn."
#[test]
fn shredders_armor_equips_by_sacrificing_a_nonland_permanent() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                SHREDDERS_ARMOR,
                SAVANNAH_LIONS,
                BEAR_CUB,
                SERRA_ANGEL,
                SWAMP,
            ],
        )
        .build();
    let armor = s.find_on_battlefield(P0, &SHREDDERS_ARMOR).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let equip = s
        .abilities_of(armor)
        .iter()
        .position(mtg_engine::mechanics::equip::is_equip)
        .unwrap();
    let sacrificing = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::default()
    };
    assert!(
        activate(
            &s,
            P0,
            armor,
            equip,
            vec![Target::Object(lions)],
            sacrificing(swamp)
        )
        .is_err(),
        "a land can't pay"
    );
    assert!(
        activate(
            &s,
            P0,
            armor,
            equip,
            vec![Target::Object(lions)],
            sacrificing(armor)
        )
        .is_err(),
        "another permanent"
    );
    let s = activate(
        &s,
        P0,
        armor,
        equip,
        vec![Target::Object(lions)],
        sacrificing(cub),
    )
    .unwrap();
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.power(lions), Some(4));
    assert_eq!(s.toughness(lions), Some(2));
    assert!(
        activate(
            &s,
            P0,
            armor,
            equip,
            vec![Target::Object(angel)],
            sacrificing(lions)
        )
        .is_err(),
        "only once each turn"
    );
}

/// Shredder's Armor: "When this Equipment enters, attach it to target
/// creature you control."
#[test]
fn shredders_armor_attaches_as_it_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, SWAMP, SWAMP])
        .hand(P0, &[SHREDDERS_ARMOR])
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHREDDERS_ARMOR,
        vec![],
        Payment::tap(&s.find_all_on_battlefield(P0, &SWAMP)),
    ));
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(lions)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(s.power(lions), Some(4));
}

/// Rat King, Verminister: "{T}, Sacrifice three Rats: Return target creature
/// card and all other cards with the same name as that card from your
/// graveyard to the battlefield tapped." Three different Rats (rule 118.3).
/// Disappear: a permanent left the battlefield under your control this
/// turn, so at the end step a Rat is made and Rat King grows.
#[test]
fn rat_king_returns_a_card_and_its_namesakes_and_disappears() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[RAT_KING_VERMINISTER, BURGLAR_RAT, BURGLAR_RAT, BURGLAR_RAT],
        )
        .graveyard(P0, &[BEAR_CUB, BEAR_CUB, SERRA_ANGEL])
        .build();
    let king = s.find_on_battlefield(P0, &RAT_KING_VERMINISTER).unwrap();
    let rats = s.find_all_on_battlefield(P0, &BURGLAR_RAT);
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, king, "Sacrifice three Rats");
    let same_rat = Payment {
        additional: vec![AdditionalCost::Sacrifice(rats[0]); 3],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, king, index, vec![Target::Object(cub)], same_rat).is_err(),
        "three different Rats"
    );
    let three = Payment {
        additional: rats.iter().map(|r| AdditionalCost::Sacrifice(*r)).collect(),
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, king, index, vec![Target::Object(cub)], three).unwrap());
    let cubs = s.find_all_on_battlefield(P0, &BEAR_CUB);
    assert_eq!(cubs.len(), 2, "both Bear Cubs return");
    assert!(cubs.iter().all(|c| s.object(*c).unwrap().tapped));
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_none());
    // Disappear: the Rats left the battlefield this turn.
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(
        s.object(king)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert!(s.find_on_battlefield_named(P0, "Rat Token").is_some());
}

/// Madame Null, Power Broker: "Whenever another creature you control
/// enters, you may pay life equal to its power. If you do, put that many
/// +1/+1 counters on it."
#[test]
fn madame_null_sells_counters_for_life() {
    let s = Scenario::new()
        .battlefield(P0, &[MADAME_NULL_POWER_BROKER, FOREST, FOREST])
        .hand(P0, &[BEAR_CUB])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::tap(&forests)));
    assert_eq!(s.stack.len(), 1, "Madame Null's trigger");
    let s = resolve_top(&s);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::PayCost { life: 2, .. },
            ..
        })
    ));
    let paid = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(paid.player(P0).life, 18);
    assert_eq!(
        paid.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
    let declined = pay(&s, P0, None);
    assert_eq!(declined.player(P0).life, 20);
    assert_eq!(
        declined
            .object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
}

/// A Food token for P0 (a permanent to sacrifice for disappear).
fn tmt_black_food() -> CardDefinition {
    cards::token(&cards::token_ids::FOOD).unwrap()
}

/// Sacrifices P0's Food token (paying its {2} from the pool) and resolves
/// the ability, so a permanent left the battlefield under P0's control.
fn tmt_black_eat_food(s: &GameState) -> GameState {
    let food = s.find_on_battlefield_named(P0, "Food Token").unwrap();
    let index = ability_index(s, food, "Sacrifice this token");
    resolve_top(&activate(s, P0, food, index, vec![], Payment::from_pool()).unwrap())
}

/// Casts `card` from P0's hand for its sneak cost during the declare
/// blockers step, returning the unblocked `attacker`; `lands` pay.
fn tmt_black_sneak(
    s: &GameState,
    card: &OracleId,
    attacker: ObjectId,
    lands: &[ObjectId],
    targets: Vec<Target>,
) -> GameState {
    let payment = Payment {
        additional: vec![AdditionalCost::Return(attacker)],
        alternative: Some(AlternativeCost::Sneak),
        ..Payment::tap(lands)
    };
    cast(s, P0, card, targets, payment)
}

/// Attacks P1 with P0's `attackers` and moves on to the declare blockers
/// step, with no blocks declared.
fn tmt_black_attack_unblocked(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = attack(s, P0, attackers, P1);
    advance_until(&s, |s| {
        s.turn.step == Step::DeclareBlockers && s.pending.is_none()
    })
}

/// Anchovy & Banana Pizza: "When this artifact enters, destroy target
/// creature"; "{2}, {T}, Sacrifice this artifact: You gain 3 life."
#[test]
fn anchovy_banana_pizza_destroys_then_feeds() {
    let s = Scenario::new()
        .hand(P0, &[ANCHOVY_BANANA_PIZZA])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANCHOVY_BANANA_PIZZA,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    let pizza = s.find_on_battlefield(P0, &ANCHOVY_BANANA_PIZZA).unwrap();
    let index = ability_index(&s, pizza, "You gain 3 life");
    let s = resolve_top(&activate(&s, P0, pizza, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 23);
    assert!(s.find_in_graveyard(P0, &ANCHOVY_BANANA_PIZZA).is_some());
}

/// Armaggon, Future Shark: "Flash"; "When Armaggon enters, destroy up to
/// three target creatures."
#[test]
fn armaggon_destroys_up_to_three_creatures_at_instant_speed() {
    let s = Scenario::new()
        .hand(P0, &[ARMAGGON_FUTURE_SHARK])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB, SAVANNAH_LIONS, BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 6)
        .step(Step::BeginningOfCombat)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let cubs = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARMAGGON_FUTURE_SHARK,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![
            Target::Object(angel),
            Target::Object(lions),
            Target::Object(cubs[0]),
        ],
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert_eq!(s.find_all_on_battlefield(P1, &BEAR_CUB).len(), 1);
    assert!(s.find_on_battlefield(P0, &ARMAGGON_FUTURE_SHARK).is_some());
}

/// Bebop, Warthog Warrior: "Menace"; "Rhinos you control have menace";
/// "Swampcycling {2}".
#[test]
fn bebop_gives_rhinos_menace_and_swampcycles() {
    let rhino = CardDefinition::creature(
        OracleId::new("test-rhino"),
        "Rhino",
        "{0}",
        &["Rhino"],
        3,
        3,
    );
    let s = Scenario::new()
        .battlefield(P0, &[BEBOP_WARTHOG_WARRIOR])
        .permanent(P0, rhino.clone())
        .permanent(P1, rhino)
        .build();
    let bebop = s.find_on_battlefield(P0, &BEBOP_WARTHOG_WARRIOR).unwrap();
    let mine = s.find_on_battlefield_named(P0, "Rhino").unwrap();
    let theirs = s.find_on_battlefield_named(P1, "Rhino").unwrap();
    assert!(s.has_keyword(bebop, Keyword::Menace));
    assert!(s.has_keyword(mine, Keyword::Menace));
    assert!(!s.has_keyword(theirs, Keyword::Menace));

    let s = Scenario::new()
        .hand(P0, &[BEBOP_WARTHOG_WARRIOR])
        .library(P0, &[FOREST, SWAMP])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bebop = s.find_in_hand(P0, &BEBOP_WARTHOG_WARRIOR).unwrap();
    let index = s
        .abilities_of(bebop)
        .iter()
        .position(|a| matches!(a, Ability::Cycling { .. }))
        .unwrap();
    let s = resolve_top(&activate(&s, P0, bebop, index, vec![], Payment::from_pool()).unwrap());
    let s = if s.pending.is_some() {
        let swamp = s
            .player(P0)
            .library
            .iter()
            .copied()
            .find(|id| s.object(*id).unwrap().card.name == "Swamp")
            .unwrap();
        choose(&s, P0, vec![swamp])
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_none());
}

/// The Cloning of Shredder: "I — Exile target creature card from your
/// graveyard. Create a token that's a copy of it, except it isn't
/// legendary and is a Mutant in addition to its other types." "II, III —
/// Create a token that's a copy of a card exiled with this Saga, except
/// ..."
#[test]
fn the_cloning_of_shredder_clones_an_exiled_legend() {
    let legend = CardDefinition::creature(
        OracleId::new("test-legend"),
        "Test Legend",
        "{3}",
        &["Human", "Ninja"],
        3,
        3,
    )
    .legendary();
    let s = Scenario::new()
        .hand(P0, &[THE_CLONING_OF_SHREDDER])
        .card_in_graveyard(P0, legend)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let card = s.find_in_graveyard_named(P0, "Test Legend").unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_CLONING_OF_SHREDDER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(card)]));
    assert!(s.find_in_graveyard_named(P0, "Test Legend").is_none());
    assert_eq!(s.exile.len(), 1, "exiled with the Saga");
    let clones = |s: &GameState| -> Vec<ObjectId> {
        s.permanents()
            .filter(|o| o.card.name == "Test Legend")
            .map(|o| o.id)
            .collect()
    };
    let first = clones(&s);
    assert_eq!(first.len(), 1);
    let c = s.characteristics(first[0]).unwrap();
    assert!(!c.supertypes.contains(&Supertype::Legendary));
    assert!(c.subtypes.iter().any(|t| t == "Mutant"));
    assert!(c.subtypes.iter().any(|t| t == "Ninja"));
    // Chapter II on P0's next turn: another copy, so two non-legendary
    // copies stay (no legend rule).
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(clones(&s).len(), 2);
}

/// Death in the Family: "Exile target creature with mana value 3 or less."
#[test]
fn death_in_the_family_exiles_a_small_creature() {
    let s = Scenario::new()
        .hand(P0, &[DEATH_IN_THE_FAMILY])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 2)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DEATH_IN_THE_FAMILY,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err(),
        "mana value 5"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEATH_IN_THE_FAMILY,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    exiled(&s, &BEAR_CUB);
}

/// Dream Beavers: "Flying"; "When this creature enters, each opponent
/// loses 1 life and you gain 1 life. Scry 1."
#[test]
fn dream_beavers_drain_and_scry() {
    let s = Scenario::new()
        .hand(P0, &[DREAM_BEAVERS])
        .library(P0, &[FOREST, SWAMP])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &DREAM_BEAVERS, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(s.player(P1).life, 19);
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(
        s.player(P0).library.last(),
        Some(&top),
        "scried to the bottom"
    );
    let beavers = s.find_on_battlefield(P0, &DREAM_BEAVERS).unwrap();
    assert!(s.has_keyword(beavers, Keyword::Flying));
}

/// Foot Mystic: "Lifelink"; "Disappear — When this creature enters, if a
/// permanent left the battlefield under your control this turn, create a
/// 1/1 black Ninja creature token."
#[test]
fn foot_mystic_makes_a_ninja_only_after_a_disappearance() {
    let base = Scenario::new()
        .hand(P0, &[FOOT_MYSTIC])
        .permanent(P0, tmt_black_food())
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = resolve_top(&cast(&base, P0, &FOOT_MYSTIC, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty(), "no permanent left: no trigger");
    assert!(s.find_on_battlefield_named(P0, "Ninja Token").is_none());
    let mystic = s.find_on_battlefield(P0, &FOOT_MYSTIC).unwrap();
    assert!(s.has_keyword(mystic, Keyword::Lifelink));

    let s = tmt_black_eat_food(&base);
    let s = resolve_top(&cast(&s, P0, &FOOT_MYSTIC, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let ninja = s.find_on_battlefield_named(P0, "Ninja Token").unwrap();
    assert_eq!(s.power(ninja), Some(1));
}

/// Insectoid Exterminator: "Disappear — At the beginning of your end step,
/// if a permanent left the battlefield under your control this turn, scry
/// 1."
#[test]
fn insectoid_exterminator_scries_after_a_disappearance() {
    let base = Scenario::new()
        .battlefield(P0, &[INSECTOID_EXTERMINATOR])
        .permanent(P0, tmt_black_food())
        .library(P0, &[FOREST, SWAMP])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let quiet = advance_until(&base, |s| s.turn.step == Step::End);
    assert!(quiet.stack.is_empty(), "nothing left: no trigger");

    let s = tmt_black_eat_food(&base);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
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

/// Lord Dregg, Insect Invader: "Disappear — At the beginning of your end
/// step, if a permanent left the battlefield under your control this turn,
/// create a 1/1 black Insect Warrior creature token with flying"; "{3}{G},
/// Sacrifice a token: Draw a card."
#[test]
fn lord_dregg_eats_a_token_and_breeds_insects() {
    let s = Scenario::new()
        .battlefield(P0, &[LORD_DREGG_INSECT_INVADER, SAVANNAH_LIONS])
        .permanent(P0, tmt_black_food())
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let dregg = s
        .find_on_battlefield(P0, &LORD_DREGG_INSECT_INVADER)
        .unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let food = s.find_on_battlefield_named(P0, "Food Token").unwrap();
    let index = ability_index(&s, dregg, "Sacrifice a token");
    let with = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, dregg, index, vec![], with(lions)).is_err(),
        "only a token"
    );
    let s = resolve_top(&activate(&s, P0, dregg, index, vec![], with(food)).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let insect = s
        .find_on_battlefield_named(P0, "Insect Warrior Token")
        .unwrap();
    assert!(s.has_keyword(insect, Keyword::Flying));
}

/// A free instant for these tests: "Destroy target creature."
fn tmt_black_test_kill() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-tmt-black-kill"), "Test Kill", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    )
}

/// Casts P0's free "Test Kill" on `target` and resolves it.
fn tmt_black_kill(s: &GameState, target: ObjectId) -> GameState {
    let kill = s.find_in_hand_named(P0, "Test Kill").unwrap();
    resolve_top(
        &cast_from(
            s,
            P0,
            kill,
            vec![Target::Object(target)],
            Payment::from_pool(),
        )
        .unwrap(),
    )
}

/// Ninja Teen level 1: "Whenever a creature you control leaves the
/// battlefield, each opponent loses 1 life" (not for a noncreature).
#[test]
fn ninja_teen_drains_as_creatures_leave() {
    let s = Scenario::new()
        .battlefield(P0, &[NINJA_TEEN, BEAR_CUB])
        .permanent(P0, tmt_black_food())
        .card_in_hand(P0, tmt_black_test_kill())
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = tmt_black_eat_food(&s);
    assert!(s.stack.is_empty(), "a Food isn't a creature");
    assert_eq!(s.player(P1).life, 20);
    let s = tmt_black_kill(&s, cub);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
}

/// Ninja Teen level 2: "Creatures you control get +1/+0 and have menace."
#[test]
fn ninja_teen_level_two_sharpens_the_team() {
    let s = Scenario::new()
        .battlefield(P0, &[NINJA_TEEN, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .class_level(P0, &NINJA_TEEN, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert_eq!(s.power(cub), Some(3));
    assert_eq!(s.toughness(cub), Some(2));
    assert!(s.has_keyword(cub, Keyword::Menace));
    assert_eq!(s.power(lions), Some(2));
    assert!(!s.has_keyword(lions, Keyword::Menace));
}

/// Ninja Teen level 3: "Creature cards in your graveyard have sneak
/// {3}{B}. You may cast creature spells from your graveyard using their
/// sneak abilities." A vanilla creature card is cast for the granted
/// {3}{B}; a card with its own sneak (Oroku Saki, {1}{B}) for its printed
/// one; nothing is cast from the graveyard below level 3.
#[test]
fn ninja_teen_level_three_sneaks_from_the_graveyard() {
    let position = |level: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[NINJA_TEEN, SAVANNAH_LIONS])
            .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP])
            .graveyard(P0, &[SERRA_ANGEL, OROKU_SAKI_SHREDDER_RISING])
            .class_level(P0, &NINJA_TEEN, level)
            .step(Step::DeclareAttackers)
            .build();
        let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
        (tmt_black_attack_unblocked(&s, &[lions]), lions)
    };
    let sneak_from_graveyard = |s: &GameState, card: &OracleId, returned, lands: &[ObjectId]| {
        let id = s.find_in_graveyard(P0, card).unwrap();
        let payment = Payment {
            additional: vec![AdditionalCost::Return(returned)],
            alternative: Some(AlternativeCost::Sneak),
            ..Payment::tap(lands)
        };
        cast_from(s, P0, id, vec![], payment)
    };
    let (s, lions) = position(2);
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    assert!(sneak_from_graveyard(&s, &SERRA_ANGEL, lions, &swamps).is_err());

    let (s, lions) = position(3);
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    // The returned Lions leaving triggers level 1 above the spell.
    let angel = resolve_top(&resolve_top(
        &sneak_from_graveyard(&s, &SERRA_ANGEL, lions, &swamps).unwrap(),
    ));
    assert_eq!(angel.player(P1).life, 19);
    let id = angel.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert_eq!(
        angel.object(id).unwrap().attacking,
        Some(AttackTarget::Player(P1))
    );

    let saki = resolve_top(&resolve_top(
        &sneak_from_graveyard(&s, &OROKU_SAKI_SHREDDER_RISING, lions, &swamps[..2]).unwrap(),
    ));
    let id = saki
        .find_on_battlefield(P0, &OROKU_SAKI_SHREDDER_RISING)
        .unwrap();
    assert!(saki.object(id).unwrap().is_attacking());
}

/// Oroku Saki, Shredder Rising: "Sneak {1}{B}"; "Whenever Oroku Saki deals
/// combat damage to a player, you draw a card and lose 1 life."
#[test]
fn oroku_saki_sneaks_in_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, SWAMP, SWAMP])
        .hand(P0, &[OROKU_SAKI_SHREDDER_RISING])
        .library(P0, &[FOREST])
        .step(Step::DeclareAttackers)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = tmt_black_attack_unblocked(&s, &[lions]);
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = resolve_top(&tmt_black_sneak(
        &s,
        &OROKU_SAKI_SHREDDER_RISING,
        lions,
        &swamps,
        vec![],
    ));
    let saki = s
        .find_on_battlefield(P0, &OROKU_SAKI_SHREDDER_RISING)
        .unwrap();
    assert!(s.object(saki).unwrap().tapped);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 19);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Pain 101: "Until end of turn, target creature gains deathtouch and
/// 'When this creature dies, return it to the battlefield tapped under its
/// owner's control.'"
#[test]
fn pain_101_brings_the_creature_back_tapped() {
    let s = Scenario::new()
        .hand(P0, &[PAIN_101])
        .card_in_hand(P0, tmt_black_test_kill())
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PAIN_101,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(cub, Keyword::Deathtouch));
    let s = tmt_black_kill(&s, cub);
    assert_eq!(s.stack.len(), 1, "the granted dies trigger");
    let s = resolve_top(&s);
    let back = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(s.object(back).unwrap().tapped);
    assert!(!s.has_keyword(back, Keyword::Deathtouch), "a new object");
}

/// Paramecia Coloniex: "When this creature enters, mill three cards";
/// "When this creature dies, you may exile it. When you do, put target
/// creature card from your graveyard on top of your library."
#[test]
fn paramecia_coloniex_mills_then_stacks_the_deck() {
    let s = Scenario::new()
        .hand(P0, &[PARAMECIA_COLONIEX])
        .card_in_hand(P0, tmt_black_test_kill())
        .library(P0, &[BEAR_CUB, FOREST, FOREST, SWAMP])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PARAMECIA_COLONIEX,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).library.len(), 1, "milled three");
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let worm = s.find_on_battlefield(P0, &PARAMECIA_COLONIEX).unwrap();
    let s = resolve_top(&tmt_black_kill(&s, worm));

    let declined = option(&s, P0, 0);
    assert!(declined.stack.is_empty());
    assert!(
        declined
            .find_in_graveyard(P0, &PARAMECIA_COLONIEX)
            .is_some()
    );

    let s = option(&s, P0, 1);
    exiled(&s, &PARAMECIA_COLONIEX);
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.oracle_id, Some(BEAR_CUB));
}

/// Savanti Romero, Time's Exile: "At the beginning of combat on your turn,
/// put a +1/+1 counter on Savanti Romero. Then you draw X cards and lose X
/// life, where X is the number of counters on Savanti Romero."
#[test]
fn savanti_romero_counts_every_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANTI_ROMERO_TIMES_EXILE])
        .counters(
            P0,
            &SAVANTI_ROMERO_TIMES_EXILE,
            CounterKind::PlusOnePlusOne,
            1,
        )
        .counters(
            P0,
            &SAVANTI_ROMERO_TIMES_EXILE,
            CounterKind::Named("charge".into()),
            1,
        )
        .unknown_library(P0, 5)
        .build();
    let savanti = s
        .find_on_battlefield(P0, &SAVANTI_ROMERO_TIMES_EXILE)
        .unwrap();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let s = resolve_top(&s);
    assert_eq!(s.power(savanti), Some(6));
    assert_eq!(s.player(P0).hand.len(), 3, "three counters");
    assert_eq!(s.player(P0).life, 17);
    assert!(s.has_keyword(savanti, Keyword::Trample));
}

/// Shark Shredder, Killer Clone: "Sneak {3}{B}{B}"; "First strike";
/// "Whenever Shark Shredder deals combat damage to a player, put up to one
/// target creature card from that player's graveyard onto the battlefield
/// under your control. It enters tapped and attacking that player."
#[test]
fn shark_shredder_steals_an_attacker_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[SHARK_SHREDDER_KILLER_CLONE])
        .graveyard(P0, &[BEAR_CUB])
        .graveyard(P1, &[SERRA_ANGEL])
        .step(Step::DeclareAttackers)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = tmt_black_attack_unblocked(&s, &[lions]);
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = resolve_top(&tmt_black_sneak(
        &s,
        &SHARK_SHREDDER_KILLER_CLONE,
        lions,
        &swamps,
        vec![],
    ));
    let s = advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::FirstStrikeCombatDamage);
    assert_eq!(s.player(P1).life, 16);
    let mine = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(mine)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only from that player's graveyard"
    );
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let o = s.object(angel).unwrap();
    assert!(o.tapped);
    assert_eq!(o.attacking, Some(AttackTarget::Player(P1)));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 12, "the Angel deals regular damage");
}

/// Shredder, Unrelenting: "Deathtouch"; "Whenever Shredder enters or
/// attacks, another target creature you control gains deathtouch until end
/// of turn."
#[test]
fn shredder_unrelenting_spreads_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[SHREDDER_UNRELENTING])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHREDDER_UNRELENTING,
        vec![],
        Payment::tap(&swamps),
    ));
    let shredder = s.find_on_battlefield(P0, &SHREDDER_UNRELENTING).unwrap();
    assert!(s.has_keyword(shredder, Keyword::Deathtouch));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert!(s.has_keyword(cub, Keyword::Deathtouch));

    let s = Scenario::new()
        .battlefield(P0, &[SHREDDER_UNRELENTING, SAVANNAH_LIONS])
        .step(Step::DeclareAttackers)
        .build();
    let shredder = s.find_on_battlefield(P0, &SHREDDER_UNRELENTING).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = attack(&s, P0, &[shredder], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(lions)]));
    assert!(s.has_keyword(lions, Keyword::Deathtouch));
}

/// Shredder's Revenge: "Choose one — • Target player discards two cards.
/// • Target player draws two cards and loses 2 life."
#[test]
fn shredders_revenge_discards_or_draws() {
    let s = Scenario::new()
        .hand(P0, &[SHREDDERS_REVENGE])
        .hand(P1, &[FOREST, SWAMP, BEAR_CUB])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let discard = resolve_top(&cast_mode(
        &s,
        P0,
        &SHREDDERS_REVENGE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(0),
    ));
    let forest = discard.find_in_hand(P1, &FOREST).unwrap();
    let swamp = discard.find_in_hand(P1, &SWAMP).unwrap();
    let discard = choose(&discard, P1, vec![forest, swamp]);
    assert_eq!(discard.player(P1).hand.len(), 1);
    assert_eq!(discard.player(P1).graveyard.len(), 2);

    let draw = resolve_top(&cast_mode(
        &s,
        P0,
        &SHREDDERS_REVENGE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(draw.player(P1).hand.len(), 5);
    assert_eq!(draw.player(P1).life, 18);
}

/// Shredder's Technique: "Destroy target creature or enchantment. If an
/// enchantment was destroyed this way, you lose 2 life"; "Sneak {B}".
#[test]
fn shredders_technique_costs_life_only_for_an_enchantment() {
    let s = Scenario::new()
        .hand(P0, &[SHREDDERS_TECHNIQUE])
        .battlefield(P1, &[BEAR_CUB, NINJA_TEEN])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let teen = s.find_on_battlefield(P1, &NINJA_TEEN).unwrap();
    let creature = resolve_top(&cast(
        &s,
        P0,
        &SHREDDERS_TECHNIQUE,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(creature.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(creature.player(P0).life, 20);
    let enchantment = resolve_top(&cast(
        &s,
        P0,
        &SHREDDERS_TECHNIQUE,
        vec![Target::Object(teen)],
        Payment::from_pool(),
    ));
    assert!(enchantment.find_in_graveyard(P1, &NINJA_TEEN).is_some());
    assert_eq!(enchantment.player(P0).life, 18);

    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, SWAMP])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[SHREDDERS_TECHNIQUE])
        .step(Step::DeclareAttackers)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = tmt_black_attack_unblocked(&s, &[lions]);
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = resolve_top(&tmt_black_sneak(
        &s,
        &SHREDDERS_TECHNIQUE,
        lions,
        &swamps,
        vec![Target::Object(cub)],
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
}

/// South Wind Avatar: "Whenever another creature you control dies, you
/// gain life equal to its toughness"; "Whenever you gain life, each
/// opponent loses 1 life."
#[test]
fn south_wind_avatar_turns_deaths_into_drain() {
    let s = Scenario::new()
        .battlefield(P0, &[SOUTH_WIND_AVATAR, SERRA_ANGEL])
        .card_in_hand(P0, tmt_black_test_kill())
        .build();
    let avatar = s.find_on_battlefield(P0, &SOUTH_WIND_AVATAR).unwrap();
    assert!(s.has_keyword(avatar, Keyword::Deathtouch));
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = tmt_black_kill(&s, angel);
    assert_eq!(s.stack.len(), 1, "the death trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 24, "the Angel's toughness");
    assert_eq!(s.stack.len(), 1, "the life gain trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
}

/// Splinter, Hamato Yoshi: "Menace"; "Other Ninjas you control get
/// +1/+1"; "Sneak {B}".
#[test]
fn splinter_trains_other_ninjas_and_sneaks_in() {
    let s = Scenario::new()
        .battlefield(P0, &[SPLINTER_HAMATO_YOSHI, FOOT_MYSTIC, BEAR_CUB])
        .battlefield(P1, &[FOOT_MYSTIC])
        .build();
    let splinter = s.find_on_battlefield(P0, &SPLINTER_HAMATO_YOSHI).unwrap();
    let mine = s.find_on_battlefield(P0, &FOOT_MYSTIC).unwrap();
    let theirs = s.find_on_battlefield(P1, &FOOT_MYSTIC).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(splinter), Some(1), "other Ninjas only");
    assert!(s.has_keyword(splinter, Keyword::Menace));
    assert_eq!(s.power(mine), Some(3));
    assert_eq!(s.toughness(mine), Some(5));
    assert_eq!(s.power(theirs), Some(2));
    assert_eq!(s.power(cub), Some(2));

    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, SWAMP])
        .hand(P0, &[SPLINTER_HAMATO_YOSHI])
        .step(Step::DeclareAttackers)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = tmt_black_attack_unblocked(&s, &[lions]);
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = resolve_top(&tmt_black_sneak(
        &s,
        &SPLINTER_HAMATO_YOSHI,
        lions,
        &swamps,
        vec![],
    ));
    let splinter = s.find_on_battlefield(P0, &SPLINTER_HAMATO_YOSHI).unwrap();
    assert_eq!(
        s.object(splinter).unwrap().attacking,
        Some(AttackTarget::Player(P1))
    );
}

/// Splinter's Technique: "Search your library for a card, put that card
/// into your hand, then shuffle."
#[test]
fn splinters_technique_tutors_any_card() {
    let s = Scenario::new()
        .hand(P0, &[SPLINTERS_TECHNIQUE])
        .library(P0, &[FOREST, SERRA_ANGEL, SWAMP])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPLINTERS_TECHNIQUE,
        vec![],
        Payment::from_pool(),
    ));
    let angel = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Serra Angel")
        .unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Squirrelanoids: "Deathtouch".
#[test]
fn squirrelanoids_has_deathtouch() {
    let s = Scenario::new().battlefield(P0, &[SQUIRRELANOIDS]).build();
    let squirrel = s.find_on_battlefield(P0, &SQUIRRELANOIDS).unwrap();
    assert!(s.has_keyword(squirrel, Keyword::Deathtouch));
    assert_eq!(s.power(squirrel), Some(1));
}

/// Super Shredder: "Menace"; "Whenever another permanent leaves the
/// battlefield, put a +1/+1 counter on Super Shredder" (any controller's,
/// noncreatures included).
#[test]
fn super_shredder_grows_as_permanents_leave() {
    let s = Scenario::new()
        .battlefield(P0, &[SUPER_SHREDDER])
        .battlefield(P1, &[BEAR_CUB])
        .permanent(P0, tmt_black_food())
        .card_in_hand(P0, tmt_black_test_kill())
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let shredder = s.find_on_battlefield(P0, &SUPER_SHREDDER).unwrap();
    assert!(s.has_keyword(shredder, Keyword::Menace));
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = tmt_black_eat_food(&s);
    let s = resolve_top(&s);
    assert_eq!(s.power(shredder), Some(2));
    let s = resolve_top(&tmt_black_kill(&s, cub));
    assert_eq!(s.power(shredder), Some(3));
}

/// Tunnel Rats: "{4}{B}: Return this card from your graveyard to the
/// battlefield tapped."
#[test]
fn tunnel_rats_crawl_back_tapped() {
    let s = Scenario::new()
        .graveyard(P0, &[TUNNEL_RATS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let rats = s.find_in_graveyard(P0, &TUNNEL_RATS).unwrap();
    let index = ability_index(&s, rats, "Return this card");
    let s = resolve_top(&activate(&s, P0, rats, index, vec![], Payment::from_pool()).unwrap());
    let rats = s.find_on_battlefield(P0, &TUNNEL_RATS).unwrap();
    assert!(s.object(rats).unwrap().tapped);
}
