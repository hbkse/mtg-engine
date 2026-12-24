//! Behaviour tests for the black Amonkhet (AKH) cards, each checked against
//! its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Resolves everything on the stack, stopping at a pending decision.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn stats(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn minus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::MinusOneMinusOne)
}

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

fn cycle(s: &GameState, player: PlayerId, card: ObjectId) -> GameState {
    let i = ability_index(s, card, "Cycling");
    settle(&activate(s, player, card, i, vec![], Payment::from_pool()).unwrap())
}

/// Cycles `card` (a card with a cycling ability) with `mana` in the pool.
fn cycle_card(s: &GameState, card: &OracleId) -> GameState {
    let id = s.find_in_hand(P0, card).unwrap();
    let i = ability_index(s, id, "Cycling");
    activate(s, P0, id, i, vec![], Payment::from_pool()).unwrap()
}

/// A test instant putting two -1/-1 counters on target creature.
fn counter_spell() -> CardDefinition {
    CardDefinition::instant(OracleId::new("akh-b-wither"), "Test Wither", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::MinusOneMinusOne,
            count: Amount::Fixed(2),
        },
    )
}

fn cant_declare(s: &GameState, player: PlayerId, attacker: ObjectId) -> bool {
    apply(
        s,
        GameAction::declare_attackers(
            player,
            vec![AttackDeclaration {
                attacker,
                target: AttackTarget::Player(if player == P0 { P1 } else { P0 }),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .is_err()
}

// ----- Archfiend of Ifnir ------------------------------------------------------------------

/// Archfiend of Ifnir: whenever you cycle or discard another card, a -1/-1
/// counter on each creature your opponents control.
#[test]
fn archfiend_of_ifnir_shrinks_opposing_creatures_on_cycling() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCHFIEND_OF_IFNIR, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS, SERRA_ANGEL])
        .hand(P0, &[WINGED_SHEPHERD])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let card = s.find_in_hand(P0, &WINGED_SHEPHERD).unwrap();
    let s = cycle(&s, P0, card);
    assert_eq!(minus(&s, angel), 1);
    assert_eq!(minus(&s, bears), 0);
    assert!(
        s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none(),
        "a 2/1 dies"
    );
}

#[test]
fn archfiend_of_ifnir_flies_and_cycles_without_its_own_trigger() {
    let s = Scenario::new()
        .hand(P0, &[ARCHFIEND_OF_IFNIR])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let card = s.find_in_hand(P0, &ARCHFIEND_OF_IFNIR).unwrap();
    let s = cycle(&s, P0, card);
    assert_eq!(minus(&s, angel), 0);
    let s = Scenario::new()
        .battlefield(P0, &[ARCHFIEND_OF_IFNIR])
        .build();
    let id = s.find_on_battlefield(P0, &ARCHFIEND_OF_IFNIR).unwrap();
    assert!(s.has_keyword(id, Keyword::Flying));
}

// ----- Baleful Ammit -----------------------------------------------------------------------

#[test]
fn baleful_ammit_puts_a_counter_on_a_creature_you_control() {
    let s = Scenario::new()
        .hand(P0, &[BALEFUL_AMMIT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &BALEFUL_AMMIT, vec![], Payment::from_pool()));
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(lions)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature you control"
    );
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(minus(&s, bears), 1);
    let ammit = s.find_on_battlefield(P0, &BALEFUL_AMMIT).unwrap();
    assert!(s.has_keyword(ammit, Keyword::Lifelink));
    assert_eq!(stats(&s, ammit), (Some(4), Some(3)));
}

// ----- Blighted Bat ------------------------------------------------------------------------

#[test]
fn blighted_bat_gains_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[BLIGHTED_BAT])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bat = s.find_on_battlefield(P0, &BLIGHTED_BAT).unwrap();
    assert!(s.has_keyword(bat, Keyword::Flying));
    assert!(!s.has_keyword(bat, Keyword::Haste));
    let i = ability_index(&s, bat, "gains haste");
    let s = settle(&activate(&s, P0, bat, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(bat, Keyword::Haste));
}

// ----- Bone Picker -------------------------------------------------------------------------

/// Bone Picker: costs {3} less if a creature died this turn.
#[test]
fn bone_picker_costs_less_after_a_creature_died() {
    let s = Scenario::new()
        .hand(P0, &[BONE_PICKER])
        .mana(P0, ManaType::Black, 1)
        .build();
    assert!(try_cast(&s, P0, &BONE_PICKER, vec![], Payment::from_pool()).is_err());
    let s = Scenario::new()
        .hand(P0, &[BONE_PICKER, MURDER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = settle(&cast(&s, P0, &BONE_PICKER, vec![], Payment::from_pool()));
    let picker = s.find_on_battlefield(P0, &BONE_PICKER).unwrap();
    assert!(s.has_keyword(picker, Keyword::Flying) && s.has_keyword(picker, Keyword::Deathtouch));
}

// ----- Bontu the Glorified -----------------------------------------------------------------

/// Bontu can't attack or block unless a creature died under your control
/// this turn.
#[test]
fn bontu_attacks_only_after_your_creature_died() {
    let build = |victim: PlayerId| {
        let s = Scenario::new()
            .hand(P0, &[MURDER])
            .battlefield(P0, &[BONTU_THE_GLORIFIED])
            .battlefield(victim, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Black, 3)
            .build();
        let bears = s.find_on_battlefield(victim, &GRIZZLY_BEARS).unwrap();
        let bontu = s.find_on_battlefield(P0, &BONTU_THE_GLORIFIED).unwrap();
        assert!(s.has_keyword(bontu, Keyword::Menace));
        assert!(s.has_keyword(bontu, Keyword::Indestructible));
        let s = settle(&cast(
            &s,
            P0,
            &MURDER,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        ));
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        (s, bontu)
    };
    let (s, bontu) = build(P0);
    assert!(!cant_declare(&s, P0, bontu));
    let (s, bontu) = build(P1);
    assert!(cant_declare(&s, P0, bontu), "their creature died");
}

#[test]
fn bontu_sacrifices_another_creature_to_drain() {
    let s = Scenario::new()
        .battlefield(P0, &[BONTU_THE_GLORIFIED, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Black, 2)
        .build();
    let bontu = s.find_on_battlefield(P0, &BONTU_THE_GLORIFIED).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, bontu, "Sacrifice another creature");
    assert!(
        activate(
            &s,
            P0,
            bontu,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bontu)],
                ..Payment::from_pool()
            }
        )
        .is_err()
    );
    let s = activate(
        &s,
        P0,
        bontu,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bears)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = settle(&s);
    let s = if s.pending.is_some() { keep_all(&s) } else { s };
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

// ----- Cartouche of Ambition ---------------------------------------------------------------

#[test]
fn cartouche_of_ambition_buffs_gives_lifelink_and_may_shrink() {
    for (answer, counters) in [(1, 1), (0, 0)] {
        let s = Scenario::new()
            .hand(P0, &[CARTOUCHE_OF_AMBITION])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Black, 3)
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &CARTOUCHE_OF_AMBITION,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        ));
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
        let s = option(&s, P0, answer);
        assert_eq!(minus(&s, angel), counters);
        assert_eq!(stats(&s, bears), (Some(3), Some(3)));
        assert!(s.has_keyword(bears, Keyword::Lifelink));
    }
}

// ----- Cruel Reality -----------------------------------------------------------------------

/// Cruel Reality: at the enchanted player's upkeep they sacrifice a creature
/// or planeswalker; if they can't, they lose 5 life.
#[test]
fn cruel_reality_sacrifices_or_costs_five_life() {
    let run = |creature: bool| {
        let mut sc = Scenario::new()
            .hand(P0, &[CRUEL_REALITY])
            .mana(P0, ManaType::Black, 7)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10);
        if creature {
            sc = sc.battlefield(P1, &[GRIZZLY_BEARS]);
        }
        let s = sc.build();
        let s = settle(&cast(
            &s,
            P0,
            &CRUEL_REALITY,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ));
        let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
        settle(&s)
    };
    let s = run(true);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P1).life, 20);
    let s = run(false);
    assert_eq!(s.player(P1).life, 15);
}

// ----- Cursed Minotaur ---------------------------------------------------------------------

#[test]
fn cursed_minotaur_has_menace() {
    let s = Scenario::new().battlefield(P0, &[CURSED_MINOTAUR]).build();
    let id = s.find_on_battlefield(P0, &CURSED_MINOTAUR).unwrap();
    assert!(s.has_keyword(id, Keyword::Menace));
    assert_eq!(stats(&s, id), (Some(3), Some(2)));
}

// ----- Dread Wanderer ----------------------------------------------------------------------

#[test]
fn dread_wanderer_enters_tapped_and_returns_from_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[DREAD_WANDERER])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = settle(&cast(&s, P0, &DREAD_WANDERER, vec![], Payment::from_pool()));
    let id = s.find_on_battlefield(P0, &DREAD_WANDERER).unwrap();
    assert!(s.object(id).unwrap().tapped);

    // One or fewer cards in hand: it returns; with two, it can't.
    let build = |hand: &[OracleId]| {
        Scenario::new()
            .graveyard(P0, &[DREAD_WANDERER])
            .hand(P0, hand)
            .mana(P0, ManaType::Black, 3)
            .build()
    };
    let s = build(&[FOREST]);
    let card = s.find_in_graveyard(P0, &DREAD_WANDERER).unwrap();
    let i = ability_index(&s, card, "Return this card");
    let s = settle(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &DREAD_WANDERER).is_some());
    let s = build(&[FOREST, MOUNTAIN]);
    let card = s.find_in_graveyard(P0, &DREAD_WANDERER).unwrap();
    assert!(activate(&s, P0, card, i, vec![], Payment::from_pool()).is_err());
}

// ----- Dune Beetle -------------------------------------------------------------------------

#[test]
fn dune_beetle_is_a_one_four() {
    let s = Scenario::new().battlefield(P0, &[DUNE_BEETLE]).build();
    let id = s.find_on_battlefield(P0, &DUNE_BEETLE).unwrap();
    assert_eq!(stats(&s, id), (Some(1), Some(4)));
}

// ----- Faith of the Devoted ----------------------------------------------------------------

#[test]
fn faith_of_the_devoted_drains_when_you_pay() {
    for pays in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[FAITH_OF_THE_DEVOTED])
            .hand(P0, &[WINGED_SHEPHERD])
            .unknown_library(P0, 3)
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Black, 1)
            .build();
        let s = cycle_card(&s, &WINGED_SHEPHERD);
        let s = resolve_top(&s);
        let s = pay(&s, P0, pays.then(Payment::from_pool));
        let s = settle(&s);
        assert_eq!(s.player(P1).life, if pays { 18 } else { 20 });
        assert_eq!(s.player(P0).life, if pays { 22 } else { 20 });
    }
}

// ----- Festering Mummy ---------------------------------------------------------------------

#[test]
fn festering_mummy_may_put_a_counter_when_it_dies() {
    for (answer, counters) in [(1, 1), (0, 0)] {
        let s = Scenario::new()
            .battlefield(P0, &[FESTERING_MUMMY])
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[MURDER])
            .mana(P0, ManaType::Black, 3)
            .build();
        let mummy = s.find_on_battlefield(P0, &FESTERING_MUMMY).unwrap();
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let s = cast(
            &s,
            P0,
            &MURDER,
            vec![Target::Object(mummy)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
        let s = resolve_top(&s);
        let s = option(&s, P0, answer);
        assert_eq!(minus(&s, angel), counters);
    }
}

// ----- Final Reward ------------------------------------------------------------------------

#[test]
fn final_reward_exiles_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[FINAL_REWARD])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &FINAL_REWARD,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_none());
}

// ----- Grim Strider ------------------------------------------------------------------------

#[test]
fn grim_strider_shrinks_for_each_card_in_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIM_STRIDER])
        .hand(P0, &[FOREST, MOUNTAIN])
        .hand(P1, &[PLAINS])
        .build();
    let id = s.find_on_battlefield(P0, &GRIM_STRIDER).unwrap();
    assert_eq!(stats(&s, id), (Some(4), Some(4)));
    let s = Scenario::new().battlefield(P0, &[GRIM_STRIDER]).build();
    let id = s.find_on_battlefield(P0, &GRIM_STRIDER).unwrap();
    assert_eq!(stats(&s, id), (Some(6), Some(6)));
}

// ----- Horror of the Broken Lands ----------------------------------------------------------

#[test]
fn horror_of_the_broken_lands_grows_when_you_cycle_another_card() {
    let s = Scenario::new()
        .battlefield(P0, &[HORROR_OF_THE_BROKEN_LANDS])
        .hand(P0, &[WINGED_SHEPHERD])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 1)
        .build();
    let horror = s
        .find_on_battlefield(P0, &HORROR_OF_THE_BROKEN_LANDS)
        .unwrap();
    let card = s.find_in_hand(P0, &WINGED_SHEPHERD).unwrap();
    let s = cycle(&s, P0, card);
    assert_eq!(stats(&s, horror), (Some(6), Some(5)));
    let s = Scenario::new()
        .hand(P0, &[HORROR_OF_THE_BROKEN_LANDS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Black, 1)
        .build();
    let card = s.find_in_hand(P0, &HORROR_OF_THE_BROKEN_LANDS).unwrap();
    let s = cycle(&s, P0, card);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Lay Bare the Heart ------------------------------------------------------------------

/// Lay Bare the Heart: you choose a nonlegendary, nonland card from the
/// opponent's revealed hand; they discard it.
#[test]
fn lay_bare_the_heart_takes_a_nonlegendary_nonland_card() {
    let s = Scenario::new()
        .hand(P0, &[LAY_BARE_THE_HEART])
        .hand(
            P1,
            &[GRIZZLY_BEARS, SAVANNAH_LIONS, FOREST, KEFNET_THE_MINDFUL],
        )
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &LAY_BARE_THE_HEART,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let kefnet = s.find_in_hand(P1, &KEFNET_THE_MINDFUL).unwrap();
    let lions = s.find_in_hand(P1, &SAVANNAH_LIONS).unwrap();
    for bad in [forest, kefnet] {
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![bad]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "a land or a legendary card"
        );
    }
    let s = choose(&s, P0, vec![lions]);
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.player(P1).hand.len(), 3);
}

// ----- Liliana, Death's Majesty ------------------------------------------------------------

#[test]
fn liliana_plus_one_makes_a_zombie_and_mills_two() {
    let s = Scenario::new()
        .battlefield(P0, &[LILIANA_DEATHS_MAJESTY])
        .unknown_library(P0, 6)
        .build();
    let lili = s.find_on_battlefield(P0, &LILIANA_DEATHS_MAJESTY).unwrap();
    let i = ability_index(&s, lili, "Create a 2/2");
    let s = settle(&activate(&s, P0, lili, i, vec![], Payment::default()).unwrap());
    assert_eq!(count_named(&s, P0, "Zombie Token"), 1);
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(s.object(lili).unwrap().counter(&CounterKind::Loyalty), 6);
}

#[test]
fn liliana_minus_three_reanimates_a_black_zombie() {
    let s = Scenario::new()
        .battlefield(P0, &[LILIANA_DEATHS_MAJESTY])
        .graveyard(P0, &[SERRA_ANGEL, FOREST])
        .build();
    let lili = s.find_on_battlefield(P0, &LILIANA_DEATHS_MAJESTY).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let i = ability_index(&s, lili, "Return target creature");
    assert!(
        activate(
            &s,
            P0,
            lili,
            i,
            vec![Target::Object(forest)],
            Payment::default()
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            lili,
            i,
            vec![Target::Object(angel)],
            Payment::default(),
        )
        .unwrap(),
    );
    let back = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let c = s.characteristics(back).unwrap();
    assert!(c.has_subtype("Zombie") && c.has_subtype("Angel"));
    assert!(c.colors.contains(&Color::Black) && c.colors.contains(&Color::White));
}

#[test]
fn liliana_ultimate_destroys_non_zombie_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[LILIANA_DEATHS_MAJESTY, GRIZZLY_BEARS, CURSED_MINOTAUR],
        )
        .counters(P0, &LILIANA_DEATHS_MAJESTY, CounterKind::Loyalty, 2)
        .battlefield(P1, &[SAVANNAH_LIONS, DUTIFUL_SERVANTS])
        .build();
    let lili = s.find_on_battlefield(P0, &LILIANA_DEATHS_MAJESTY).unwrap();
    let i = ability_index(&s, lili, "Destroy all non-Zombie");
    let s = settle(&activate(&s, P0, lili, i, vec![], Payment::default()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert!(s.find_on_battlefield(P0, &CURSED_MINOTAUR).is_some());
    assert!(s.find_on_battlefield(P1, &DUTIFUL_SERVANTS).is_some());
}

// ----- Liliana's Mastery -------------------------------------------------------------------

#[test]
fn lilianas_mastery_makes_two_three_three_zombies() {
    let s = Scenario::new()
        .hand(P0, &[LILIANAS_MASTERY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[DUTIFUL_SERVANTS])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let servants = s.find_on_battlefield(P1, &DUTIFUL_SERVANTS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &LILIANAS_MASTERY,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(count_named(&s, P0, "Zombie Token"), 2);
    let zombie = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Zombie Token")
        .unwrap()
        .id;
    assert_eq!(stats(&s, zombie), (Some(3), Some(3)));
    assert_eq!(stats(&s, bears), (Some(2), Some(2)));
    assert_eq!(stats(&s, servants), (Some(2), Some(5)));
}

// ----- Lord of the Accursed ----------------------------------------------------------------

#[test]
fn lord_of_the_accursed_pumps_other_zombies_and_gives_all_zombies_menace() {
    let s = Scenario::new()
        .battlefield(P0, &[LORD_OF_THE_ACCURSED, CURSED_MINOTAUR, GRIZZLY_BEARS])
        .battlefield(P1, &[DUTIFUL_SERVANTS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let lord = s.find_on_battlefield(P0, &LORD_OF_THE_ACCURSED).unwrap();
    let minotaur = s.find_on_battlefield(P0, &CURSED_MINOTAUR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let servants = s.find_on_battlefield(P1, &DUTIFUL_SERVANTS).unwrap();
    assert_eq!(stats(&s, lord), (Some(2), Some(3)));
    assert_eq!(stats(&s, minotaur), (Some(4), Some(3)));
    assert_eq!(stats(&s, bears), (Some(2), Some(2)));
    assert_eq!(stats(&s, servants), (Some(2), Some(5)), "only your Zombies");
    let i = ability_index(&s, lord, "All Zombies gain menace");
    let s = settle(&activate(&s, P0, lord, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(lord, Keyword::Menace));
    assert!(s.has_keyword(servants, Keyword::Menace), "all Zombies");
    assert!(!s.has_keyword(bears, Keyword::Menace));
}

// ----- Miasmic Mummy -----------------------------------------------------------------------

#[test]
fn miasmic_mummy_makes_each_player_discard() {
    let s = Scenario::new()
        .hand(P0, &[MIASMIC_MUMMY, FOREST])
        .hand(P1, &[MOUNTAIN])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &MIASMIC_MUMMY, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        let c = s.player(P0).hand[0];
        choose(&s, P0, vec![c])
    } else {
        s
    };
    let s = if s.pending.is_some() {
        let c = s.player(P1).hand[0];
        choose(&s, P1, vec![c])
    } else {
        s
    };
    assert!(s.player(P0).hand.is_empty());
    assert!(s.player(P1).hand.is_empty());
}

// ----- Nest of Scarabs ---------------------------------------------------------------------

/// Nest of Scarabs: whenever you put one or more -1/-1 counters on a
/// creature, create that many 1/1 black Insect tokens.
#[test]
fn nest_of_scarabs_makes_insects_for_counters_you_put() {
    let s = Scenario::new()
        .battlefield(P0, &[NEST_OF_SCARABS])
        .battlefield(P1, &[SERRA_ANGEL])
        .card_in_hand(P0, counter_spell())
        .card_in_hand(P1, counter_spell())
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let id = OracleId::new("akh-b-wither");
    let s = settle(&cast(
        &s,
        P0,
        &id,
        vec![Target::Object(angel)],
        Payment::default(),
    ));
    assert_eq!(count_named(&s, P0, "Insect Token"), 2);
    let insect = s
        .permanents()
        .find(|o| o.card.name == "Insect Token")
        .unwrap()
        .id;
    assert_eq!(stats(&s, insect), (Some(1), Some(1)));
    // The opponent putting counters doesn't count.
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&cast(
        &s,
        P1,
        &id,
        vec![Target::Object(angel)],
        Payment::default(),
    ));
    assert_eq!(count_named(&s, P0, "Insect Token"), 2);
}

// ----- Painful Lesson ----------------------------------------------------------------------

#[test]
fn painful_lesson_draws_two_and_loses_two() {
    let s = Scenario::new()
        .hand(P0, &[PAINFUL_LESSON])
        .library(P1, &[FOREST, MOUNTAIN])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &PAINFUL_LESSON,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).hand.len(), 2);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
}

// ----- Pitiless Vizier ---------------------------------------------------------------------

#[test]
fn pitiless_vizier_becomes_indestructible_when_you_cycle() {
    let s = Scenario::new()
        .battlefield(P0, &[PITILESS_VIZIER])
        .hand(P0, &[WINGED_SHEPHERD, MURDER])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 3)
        .build();
    let vizier = s.find_on_battlefield(P0, &PITILESS_VIZIER).unwrap();
    assert!(!s.has_keyword(vizier, Keyword::Indestructible));
    let card = s.find_in_hand(P0, &WINGED_SHEPHERD).unwrap();
    let s = cycle(&s, P0, card);
    assert!(s.has_keyword(vizier, Keyword::Indestructible));
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(vizier)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &PITILESS_VIZIER).is_some());
}

// ----- Plague Belcher ----------------------------------------------------------------------

#[test]
fn plague_belcher_puts_counters_on_a_creature_you_control_and_drains_for_zombies() {
    let s = Scenario::new()
        .hand(P0, &[PLAGUE_BELCHER, MURDER])
        .battlefield(P0, &[DUTIFUL_SERVANTS])
        .mana(P0, ManaType::Black, 6)
        .build();
    let servants = s.find_on_battlefield(P0, &DUTIFUL_SERVANTS).unwrap();
    let s = resolve_top(&cast(&s, P0, &PLAGUE_BELCHER, vec![], Payment::from_pool()));
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(servants)]));
    assert_eq!(minus(&s, servants), 2);
    // Another Zombie dying: each opponent loses 1 life.
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(servants)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 19);
    let belcher = s.find_on_battlefield(P0, &PLAGUE_BELCHER).unwrap();
    assert!(s.has_keyword(belcher, Keyword::Menace));
}

// ----- Ruthless Sniper ---------------------------------------------------------------------

#[test]
fn ruthless_sniper_pays_to_shrink_a_creature_on_a_discard() {
    for pays in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[RUTHLESS_SNIPER])
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[WINGED_SHEPHERD])
            .library(P0, &[FOREST])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Black, 1)
            .build();
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let s = cycle_card(&s, &WINGED_SHEPHERD);
        let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
        let s = resolve_top(&s);
        let s = pay(&s, P0, pays.then(Payment::from_pool));
        assert_eq!(minus(&s, angel), u32::from(pays));
    }
}

// ----- Scarab Feast ------------------------------------------------------------------------

#[test]
fn scarab_feast_exiles_up_to_three_cards_from_one_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[SCARAB_FEAST])
        .graveyard(P1, &[FOREST, MOUNTAIN, PLAINS, SWAMP])
        .graveyard(P0, &[ISLAND])
        .mana(P0, ManaType::Black, 1)
        .build();
    let theirs: Vec<ObjectId> = [FOREST, MOUNTAIN, PLAINS]
        .iter()
        .map(|c| s.find_in_graveyard(P1, c).unwrap())
        .collect();
    let mine = s.find_in_graveyard(P0, &ISLAND).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SCARAB_FEAST,
            vec![Target::Object(theirs[0]), Target::Object(mine)],
            Payment::from_pool()
        )
        .is_err(),
        "a single graveyard"
    );
    let s = settle(&cast(
        &s,
        P0,
        &SCARAB_FEAST,
        theirs.iter().map(|t| Target::Object(*t)).collect(),
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).graveyard.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 2, "the Feast and the Island");
}

#[test]
fn scarab_feast_cycles() {
    let s = Scenario::new()
        .hand(P0, &[SCARAB_FEAST])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Black, 1)
        .build();
    let card = s.find_in_hand(P0, &SCARAB_FEAST).unwrap();
    let s = cycle(&s, P0, card);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Shadow of the Grave -----------------------------------------------------------------

/// Shadow of the Grave: return to your hand all cards in your graveyard that
/// you cycled or discarded this turn.
#[test]
fn shadow_of_the_grave_returns_only_cards_cycled_or_discarded_this_turn() {
    let s = Scenario::new()
        .hand(P0, &[SHADOW_OF_THE_GRAVE, WINGED_SHEPHERD])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 2)
        .build();
    let card = s.find_in_hand(P0, &WINGED_SHEPHERD).unwrap();
    let s = cycle(&s, P0, card);
    let s = settle(&cast(
        &s,
        P0,
        &SHADOW_OF_THE_GRAVE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &WINGED_SHEPHERD).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

// ----- Soulstinger -------------------------------------------------------------------------

#[test]
fn soulstinger_puts_counters_on_a_creature_you_control_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[SOULSTINGER])
        .battlefield(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 4)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(&s, P0, &SOULSTINGER, vec![], Payment::from_pool()));
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert_eq!(minus(&s, angel), 2);
}

/// "When this creature dies, you may put a -1/-1 counter on target creature
/// for each -1/-1 counter on this creature."
#[test]
fn soulstinger_passes_its_counters_on_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[SOULSTINGER])
        .counters(P0, &SOULSTINGER, CounterKind::MinusOneMinusOne, 2)
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let stinger = s.find_on_battlefield(P0, &SOULSTINGER).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(stinger)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(minus(&s, angel), 2);
}

// ----- Splendid Agony ----------------------------------------------------------------------

#[test]
fn splendid_agony_distributes_two_counters() {
    let s = Scenario::new()
        .hand(P0, &[SPLENDID_AGONY])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SPLENDID_AGONY,
        vec![Target::Object(angel), Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(minus(&s, angel), 1);
    assert_eq!(minus(&s, bears), 1);
}

#[test]
fn splendid_agony_can_put_both_on_one_creature() {
    let s = Scenario::new()
        .hand(P0, &[SPLENDID_AGONY])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SPLENDID_AGONY,
        vec![Target::Object(angel), Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(minus(&s, angel), 2);
}

// ----- Stir the Sands ----------------------------------------------------------------------

#[test]
fn stir_the_sands_makes_three_zombies_and_one_when_cycled() {
    let s = Scenario::new()
        .hand(P0, &[STIR_THE_SANDS])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = settle(&cast(&s, P0, &STIR_THE_SANDS, vec![], Payment::from_pool()));
    assert_eq!(count_named(&s, P0, "Zombie Token"), 3);
    let s = Scenario::new()
        .hand(P0, &[STIR_THE_SANDS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Black, 4)
        .build();
    let card = s.find_in_hand(P0, &STIR_THE_SANDS).unwrap();
    let s = cycle(&s, P0, card);
    assert_eq!(count_named(&s, P0, "Zombie Token"), 1);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Supernatural Stamina ----------------------------------------------------------------

/// Supernatural Stamina: +2/+0 and "when this creature dies, return it to the
/// battlefield tapped under its owner's control": it works only once.
#[test]
fn supernatural_stamina_brings_the_creature_back_once() {
    let s = Scenario::new()
        .hand(P0, &[SUPERNATURAL_STAMINA, MURDER, MURDER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 7)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SUPERNATURAL_STAMINA,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(4));
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let back = s.find_on_battlefield(P0, &GRIZZLY_BEARS).expect("returned");
    assert!(s.object(back).unwrap().tapped);
    assert_eq!(s.power(back), Some(2), "a new object without the boost");
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(back)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

// ----- Trespasser's Curse ------------------------------------------------------------------

/// Trespasser's Curse: whenever a creature enchanted player controls enters,
/// that player loses 1 life and you gain 1 life.
#[test]
fn trespassers_curse_drains_for_the_enchanted_players_creatures() {
    let s = Scenario::new()
        .hand(P0, &[TRESPASSERS_CURSE, GRIZZLY_BEARS])
        .hand(P1, &[AVEN_REEDSTALKER])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Blue, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &TRESPASSERS_CURSE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    // Your own creature: nothing.
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P1).life, 20);
    // Theirs, with flash on your turn.
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&cast(
        &s,
        P1,
        &AVEN_REEDSTALKER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

// ----- Trial of Ambition -------------------------------------------------------------------

#[test]
fn trial_of_ambition_makes_the_opponent_sacrifice_a_creature_of_their_choice() {
    let s = Scenario::new()
        .hand(P0, &[TRIAL_OF_AMBITION])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TRIAL_OF_AMBITION,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P1, vec![bears]);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

#[test]
fn trial_of_ambition_returns_when_your_cartouche_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[TRIAL_OF_AMBITION, BEAR_CUB])
        .hand(P0, &[CARTOUCHE_OF_SOLIDARITY])
        .mana(P0, ManaType::White, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &CARTOUCHE_OF_SOLIDARITY,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &TRIAL_OF_AMBITION).is_some());
}

// ----- Unburden ----------------------------------------------------------------------------

#[test]
fn unburden_makes_a_player_discard_two_and_cycles() {
    let s = Scenario::new()
        .hand(P0, &[UNBURDEN])
        .hand(P1, &[FOREST, MOUNTAIN, PLAINS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNBURDEN,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let two: Vec<ObjectId> = s.player(P1).hand[..2].to_vec();
    let s = choose(&s, P1, two);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 2);
    let s = Scenario::new()
        .hand(P0, &[UNBURDEN])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &UNBURDEN).unwrap();
    let s = cycle(&s, P0, card);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Wander in Death ---------------------------------------------------------------------

#[test]
fn wander_in_death_returns_up_to_two_creature_cards() {
    let s = Scenario::new()
        .hand(P0, &[WANDER_IN_DEATH])
        .graveyard(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS, SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &WANDER_IN_DEATH,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P0,
            &WANDER_IN_DEATH,
            vec![
                Target::Object(bears),
                Target::Object(lions),
                Target::Object(angel)
            ],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &WANDER_IN_DEATH,
        vec![Target::Object(bears), Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
}

// ----- Wasteland Scorpion ------------------------------------------------------------------

#[test]
fn wasteland_scorpion_has_deathtouch_and_cycles() {
    let s = Scenario::new()
        .battlefield(P0, &[WASTELAND_SCORPION])
        .build();
    let id = s.find_on_battlefield(P0, &WASTELAND_SCORPION).unwrap();
    assert!(s.has_keyword(id, Keyword::Deathtouch));
    let s = Scenario::new()
        .hand(P0, &[WASTELAND_SCORPION])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &WASTELAND_SCORPION).unwrap();
    let s = cycle(&s, P0, card);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Liliana, Death Wielder --------------------------------------------------------------

#[test]
fn liliana_death_wielder_plus_two_and_minus_three() {
    let s = Scenario::new()
        .battlefield(P0, &[LILIANA_DEATH_WIELDER])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .build();
    let lili = s.find_on_battlefield(P0, &LILIANA_DEATH_WIELDER).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let plus = ability_index(&s, lili, "Put a -1/-1 counter");
    let destroy = ability_index(&s, lili, "Destroy target creature");
    // -3 needs a creature with a -1/-1 counter.
    assert!(
        activate(
            &s,
            P0,
            lili,
            destroy,
            vec![Target::Object(angel)],
            Payment::default()
        )
        .is_err()
    );
    // +2 with no target ("up to one").
    let none = settle(&activate(&s, P0, lili, plus, vec![], Payment::default()).unwrap());
    assert_eq!(minus(&none, angel), 0);
    let s = settle(
        &activate(
            &s,
            P0,
            lili,
            plus,
            vec![Target::Object(angel)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(minus(&s, angel), 1);
    assert_eq!(s.object(lili).unwrap().counter(&CounterKind::Loyalty), 7);
}

#[test]
fn liliana_death_wielder_destroys_a_marked_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[LILIANA_DEATH_WIELDER])
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P1, &SERRA_ANGEL, CounterKind::MinusOneMinusOne, 1)
        .build();
    let lili = s.find_on_battlefield(P0, &LILIANA_DEATH_WIELDER).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let destroy = ability_index(&s, lili, "Destroy target creature");
    let s = settle(
        &activate(
            &s,
            P0,
            lili,
            destroy,
            vec![Target::Object(angel)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

#[test]
fn liliana_death_wielder_ultimate_returns_every_creature_card() {
    let s = Scenario::new()
        .battlefield(P0, &[LILIANA_DEATH_WIELDER])
        .counters(P0, &LILIANA_DEATH_WIELDER, CounterKind::Loyalty, 5)
        .graveyard(P0, &[GRIZZLY_BEARS, SERRA_ANGEL, FOREST])
        .graveyard(P1, &[SAVANNAH_LIONS])
        .build();
    let lili = s.find_on_battlefield(P0, &LILIANA_DEATH_WIELDER).unwrap();
    let i = ability_index(&s, lili, "Return all creature cards");
    let s = settle(&activate(&s, P0, lili, i, vec![], Payment::default()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
}

// ----- Desiccated Naga ---------------------------------------------------------------------

#[test]
fn desiccated_naga_drains_only_with_a_liliana() {
    let build = |lili: bool| {
        let mut sc =
            Scenario::new()
                .battlefield(P0, &[DESICCATED_NAGA])
                .mana(P0, ManaType::Black, 4);
        if lili {
            sc = sc.battlefield(P0, &[LILIANA_DEATH_WIELDER]);
        }
        sc.build()
    };
    let s = build(false);
    let naga = s.find_on_battlefield(P0, &DESICCATED_NAGA).unwrap();
    let i = ability_index(&s, naga, "loses 2 life");
    assert!(
        activate(
            &s,
            P0,
            naga,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = build(true);
    let s = settle(
        &activate(
            &s,
            P0,
            naga,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
}

// ----- Liliana's Influence -----------------------------------------------------------------

#[test]
fn lilianas_influence_shrinks_their_creatures_and_may_fetch_liliana() {
    let s = Scenario::new()
        .hand(P0, &[LILIANAS_INFLUENCE])
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .library(P0, &[FOREST, LILIANA_DEATH_WIELDER])
        .mana(P0, ManaType::Black, 6)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LILIANAS_INFLUENCE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(minus(&s, bears), 1);
    assert_eq!(minus(&s, angel), 0);
    let mut s = option(&s, P0, 1);
    for _ in 0..3 {
        let is_cards = matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { .. },
                ..
            })
        );
        if is_cards || s.pending.is_none() {
            break;
        }
        s = option(&s, P0, 0);
    }
    let lili = find_in_library(&s, P0, &LILIANA_DEATH_WIELDER).unwrap();
    let s = choose(&s, P0, vec![lili]);
    let s = settle(&s);
    assert!(
        s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none(),
        "a 2/1 with a -1/-1 counter dies"
    );
    let s = act(&s, GameAction::pass(P0));
    assert!(
        s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none(),
        "a 2/1 dies"
    );
    assert!(s.find_in_hand(P0, &LILIANA_DEATH_WIELDER).is_some());
}

// ----- Aftermath, exert, eternalize, afflict and cards with a mechanic of their own -----

/// Never destroys a creature; Return (aftermath) exiles a card from a
/// graveyard and makes a 2/2 black Zombie.
#[test]
fn never_return_destroys_then_exiles_it_for_a_zombie() {
    let s = Scenario::new()
        .hand(P0, &[NEVER_RETURN])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 7)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast_first_half(
        &s,
        P0,
        &NEVER_RETURN,
        vec![Target::Object(angel)],
    ));
    let dead = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast_aftermath(
        &s,
        P0,
        &NEVER_RETURN,
        vec![Target::Object(dead)],
        0,
    ));
    exiled(&s, &SERRA_ANGEL);
    exiled(&s, &NEVER_RETURN);
    let zombie = s.find_on_battlefield_named(P0, "Zombie Token").unwrap();
    assert_eq!((s.power(zombie), s.toughness(zombie)), (Some(2), Some(2)));
}

/// Dispossess: choose an artifact card name (not a creature's); exile any
/// number of cards with it from the opponent's graveyard, hand and
/// library.
#[test]
fn dispossess_exiles_the_named_artifact_everywhere() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 3)
        .hand(P0, &[DISPOSSESS])
        .hand(P1, &[ORNITHOPTER, BEAR_CUB])
        .graveyard(P1, &[ORNITHOPTER])
        .library(P1, &[FOREST, ORNITHOPTER])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISPOSSESS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let refused = apply(
        &s,
        GameAction::ChooseName {
            player: P0,
            name: "Bear Cub".into(),
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err(), "not an artifact card name");
    let s = name(&s, P0, "Ornithopter");
    let thopters: Vec<ObjectId> = s
        .objects
        .values()
        .filter(|o| o.owner == P1 && o.card.oracle_id.as_ref() == Some(&ORNITHOPTER))
        .map(|o| o.id)
        .collect();
    let s = choose(&s, P0, thopters);
    assert_eq!(s.exile.len(), 3);
    assert_eq!(s.player(P1).hand.len(), 1);
}

#[test]
fn liliana_brings_in_a_zombie() {
    // Rule 611.2e: "that creature is a black Zombie" applies as it enters,
    // so Wayward Servant sees a Zombie enter.
    let s = Scenario::new()
        .battlefield(P0, &[LILIANA_DEATHS_MAJESTY, WAYWARD_SERVANT])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .build();
    let lili = s.find_on_battlefield(P0, &LILIANA_DEATHS_MAJESTY).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, lili, "Return target creature card");
    let targets = vec![Target::Object(bears)];
    let s = resolve_stack(&activate(&s, P0, lili, i, targets, Payment::default()).unwrap());
    assert_eq!(s.player(P1).life, 19);
}
