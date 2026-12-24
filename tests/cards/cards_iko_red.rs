//! Behaviour tests for the red Ikoria: Lair of Behemoths (IKO) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn count(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

fn cycle_card(s: &GameState, card: &OracleId) -> GameState {
    let id = s.find_in_hand(P0, card).unwrap();
    let i = ability_index(s, id, "cycling");
    let s = activate(s, P0, id, i, vec![], Payment::from_pool()).unwrap();
    settle(&s)
}

/// Blazing Volley: 1 damage to each creature your opponents control.
#[test]
fn blazing_volley_hits_only_the_opposing_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .hand(P0, &[BLAZING_VOLLEY])
        .mana(P0, ManaType::Red, 1)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &BLAZING_VOLLEY, vec![], Payment::from_pool()));
    assert_eq!(s.object(theirs).unwrap().damage, 1);
    assert_eq!(s.object(mine).unwrap().damage, 0);
}

/// Blisterspit Gremlin: {1},{T}: 1 damage to each opponent; untaps on a noncreature spell.
#[test]
fn blisterspit_gremlin_pings_and_untaps() {
    let s = Scenario::new()
        .battlefield(P0, &[BLISTERSPIT_GREMLIN])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let g = s.find_on_battlefield(P0, &BLISTERSPIT_GREMLIN).unwrap();
    let i = ability_index(&s, g, "deals 1 damage to each opponent");
    let s = resolve_top(&activate(&s, P0, g, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, 19);
    assert!(s.object(g).unwrap().tapped);
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(!s.object(g).unwrap().tapped);
}

/// Blitz of the Thunder-Raptor: damage equal to your instants and sorceries; exiles what it kills.
#[test]
fn blitz_of_the_thunder_raptor_counts_your_spells() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P0, &[SHOCK, SHOCK, GRIZZLY_BEARS])
        .hand(P0, &[BLITZ_OF_THE_THUNDER_RAPTOR])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLITZ_OF_THE_THUNDER_RAPTOR,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Grizzly Bears")
    );
}

/// Cathartic Reunion: discard two cards as a cost, then draw three.
#[test]
fn cathartic_reunion_needs_two_other_cards() {
    let s = Scenario::new()
        .hand(P0, &[CATHARTIC_REUNION, FOREST, MOUNTAIN])
        .library(P0, &[PLAINS, PLAINS, PLAINS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let card = s.find_in_hand(P0, &CATHARTIC_REUNION).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let mountain = s.find_in_hand(P0, &MOUNTAIN).unwrap();
    let go = |discards: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .payment(Payment {
                    additional: discards.into_iter().map(AdditionalCost::Discard).collect(),
                    ..Payment::from_pool()
                })
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(go(vec![forest]).is_err());
    assert!(go(vec![forest, forest]).is_err(), "two distinct cards");
    let s = resolve_top(&go(vec![forest, mountain]).unwrap());
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P0).graveyard.len(), 3);
}

/// Clash of Titans: one creature fights another.
#[test]
fn clash_of_titans_fights_two_different_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[AKOUM_WARRIOR_AKOUM_TEETH])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[CLASH_OF_TITANS])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let w = s
        .find_on_battlefield(P0, &AKOUM_WARRIOR_AKOUM_TEETH)
        .unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &CLASH_OF_TITANS,
            vec![Target::Object(w), Target::Object(w)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLASH_OF_TITANS,
        vec![Target::Object(w), Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.object(w).unwrap().damage, 2);
}

/// Drannith Stinger: 1 damage to each opponent when you cycle another card.
#[test]
fn drannith_stinger_pings_when_you_cycle() {
    let s = Scenario::new()
        .battlefield(P0, &[DRANNITH_STINGER])
        .hand(P0, &[LAVA_SERPENT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cycle_card(&s, &LAVA_SERPENT);
    assert_eq!(s.player(P1).life, 19);
}

/// Fire Prophecy: 3 damage; optionally bottom a card from hand to draw.
#[test]
fn fire_prophecy_can_cycle_a_card() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FIRE_PROPHECY, FOREST])
        .library(P0, &[MOUNTAIN])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FIRE_PROPHECY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_none());
}

/// Flame Spill: 4 damage; the excess goes to the creature's controller.
#[test]
fn flame_spill_sends_the_excess_to_the_controller() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FLAME_SPILL])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FLAME_SPILL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P1).life, 18, "4 minus 2 lethal");
}

/// Footfall Crater: the enchanted land gives a creature trample and haste; cycling {1}.
#[test]
fn footfall_crater_grants_trample_and_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, GRIZZLY_BEARS])
        .hand(P0, &[FOOTFALL_CRATER])
        .mana(P0, ManaType::Red, 1)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &FOOTFALL_CRATER,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &FOOTFALL_CRATER,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    let i = ability_index(&s, forest, "Target creature gains trample");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            forest,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bears, Keyword::Trample) && s.has_keyword(bears, Keyword::Haste));
}

/// Forbidden Friendship: a hasty Dinosaur and a Human Soldier.
#[test]
fn forbidden_friendship_makes_two_tokens() {
    let s = Scenario::new()
        .hand(P0, &[FORBIDDEN_FRIENDSHIP])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FORBIDDEN_FRIENDSHIP,
        vec![],
        Payment::from_pool(),
    ));
    let dino = s.find_on_battlefield_named(P0, "Dinosaur Token").unwrap();
    assert!(s.has_keyword(dino, Keyword::Haste));
    assert_eq!(count(&s, P0, "Human Soldier Token"), 1);
}

/// Frenzied Raptor: a 4/2.
#[test]
fn frenzied_raptor_is_a_four_two() {
    let s = Scenario::new().battlefield(P0, &[FRENZIED_RAPTOR]).build();
    let r = s.find_on_battlefield(P0, &FRENZIED_RAPTOR).unwrap();
    assert_eq!((s.power(r), s.toughness(r)), (Some(4), Some(2)));
}

/// Frillscare Mentor: menace counter on a non-Human; counters on creatures with menace.
#[test]
fn frillscare_mentor_grants_and_rewards_menace() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, CHECKPOINT_OFFICER])
        .hand(P0, &[FRILLSCARE_MENTOR])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let human = s.find_on_battlefield(P0, &CHECKPOINT_OFFICER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FRILLSCARE_MENTOR,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(human)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = settle(&s);
    assert!(s.has_keyword(bears, Keyword::Menace));
    let s = Scenario::new()
        .battlefield(P0, &[FRILLSCARE_MENTOR, GRIZZLY_BEARS, CHECKPOINT_OFFICER])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::Named("menace".into()), 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let m = s.find_on_battlefield(P0, &FRILLSCARE_MENTOR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let human = s.find_on_battlefield(P0, &CHECKPOINT_OFFICER).unwrap();
    let i = ability_index(&s, m, "Put a +1/+1 counter");
    let s = resolve_top(&activate(&s, P0, m, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.power(human), Some(1));
}

/// Go for Blood: a creature you control fights one you don't; cycling {1}.
#[test]
fn go_for_blood_fights() {
    let s = Scenario::new()
        .battlefield(P0, &[AKOUM_WARRIOR_AKOUM_TEETH, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[GO_FOR_BLOOD])
        .mana(P0, ManaType::Red, 2)
        .build();
    let mine = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS)[0];
    let w = s
        .find_on_battlefield(P0, &AKOUM_WARRIOR_AKOUM_TEETH)
        .unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &GO_FOR_BLOOD,
            vec![Target::Object(w), Target::Object(mine)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &GO_FOR_BLOOD,
        vec![Target::Object(w), Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Heightened Reflexes: +1/+0 and a first strike counter.
#[test]
fn heightened_reflexes_adds_a_first_strike_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[HEIGHTENED_REFLEXES])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HEIGHTENED_REFLEXES,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
}

/// Lava Serpent: haste; cycling {2}.
#[test]
fn lava_serpent_has_haste_and_cycles() {
    let s = Scenario::new().battlefield(P0, &[LAVA_SERPENT]).build();
    let l = s.find_on_battlefield(P0, &LAVA_SERPENT).unwrap();
    assert!(s.has_keyword(l, Keyword::Haste));
    let c = Scenario::new()
        .hand(P0, &[LAVA_SERPENT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    assert!(
        cycle_card(&c, &LAVA_SERPENT)
            .find_in_hand(P0, &FOREST)
            .is_some()
    );
}

/// Lukka, Coppercoat Outcast: +1 exiles three and lets you cast the creature cards while you control a Lukka.
#[test]
fn lukka_plus_one_exiles_three_and_allows_casting_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[LUKKA_COPPERCOAT_OUTCAST])
        .library(P0, &[GRIZZLY_BEARS, FOREST, SHOCK, MOUNTAIN])
        .mana(P0, ManaType::Green, 2)
        .build();
    let l = s
        .find_on_battlefield(P0, &LUKKA_COPPERCOAT_OUTCAST)
        .unwrap();
    let i = ability_index(&s, l, "Exile the top three");
    let s = resolve_top(&activate(&s, P0, l, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.exile.len(), 3);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let shock = exiled(&s, &SHOCK);
    assert!(
        cast_from(
            &s,
            P0,
            shock,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn lukka_minus_two_swaps_a_creature_for_a_bigger_one() {
    let s = Scenario::new()
        .battlefield(P0, &[LUKKA_COPPERCOAT_OUTCAST, GRIZZLY_BEARS])
        .library(
            P0,
            &[
                FOREST,
                CHECKPOINT_OFFICER,
                AKOUM_WARRIOR_AKOUM_TEETH,
                MOUNTAIN,
            ],
        )
        .build();
    let l = s
        .find_on_battlefield(P0, &LUKKA_COPPERCOAT_OUTCAST)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, l, "Exile target creature you control");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            l,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    // The Officer has mana value 2, not greater than the Bears' 2: it goes to the bottom.
    assert!(
        s.find_on_battlefield(P0, &AKOUM_WARRIOR_AKOUM_TEETH)
            .is_some()
    );
    assert!(s.find_on_battlefield(P0, &CHECKPOINT_OFFICER).is_none());
    assert_eq!(s.player(P0).library.len(), 3);
}

#[test]
fn lukka_minus_seven_hits_for_each_creatures_power() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                LUKKA_COPPERCOAT_OUTCAST,
                GRIZZLY_BEARS,
                AKOUM_WARRIOR_AKOUM_TEETH,
            ],
        )
        .counters(P0, &LUKKA_COPPERCOAT_OUTCAST, CounterKind::Loyalty, 2)
        .build();
    let l = s
        .find_on_battlefield(P0, &LUKKA_COPPERCOAT_OUTCAST)
        .unwrap();
    let i = ability_index(&s, l, "Each creature you control deals damage");
    let s = resolve_top(&activate(&s, P0, l, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P1).life, 14);
}

/// Momentum Rumbler: a first strike counter on the first attack, double strike on later ones.
#[test]
fn momentum_rumbler_gains_first_then_double_strike() {
    let s = Scenario::new().battlefield(P0, &[MOMENTUM_RUMBLER]).build();
    let m = s.find_on_battlefield(P0, &MOMENTUM_RUMBLER).unwrap();
    assert!(!s.has_keyword(m, Keyword::FirstStrike));
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = settle(&attack(&s, P0, &[m], P1));
    assert!(s.has_keyword(m, Keyword::FirstStrike));
    assert!(!s.has_keyword(m, Keyword::DoubleStrike));
    let with_counter = Scenario::new()
        .battlefield(P0, &[MOMENTUM_RUMBLER])
        .counters(
            P0,
            &MOMENTUM_RUMBLER,
            CounterKind::Named("first strike".into()),
            1,
        )
        .build();
    let m = with_counter
        .find_on_battlefield(P0, &MOMENTUM_RUMBLER)
        .unwrap();
    let s = advance_until(&with_counter, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = settle(&attack(&s, P0, &[m], P1));
    assert!(s.has_keyword(m, Keyword::DoubleStrike));
}

/// Mythos of Vadrok: 5 damage divided; with {W}{U} the damaged permanents are locked down.
#[test]
fn mythos_of_vadrok_divides_five_damage() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, AKOUM_WARRIOR_AKOUM_TEETH])
        .hand(P0, &[MYTHOS_OF_VADROK])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let w = s
        .find_on_battlefield(P1, &AKOUM_WARRIOR_AKOUM_TEETH)
        .unwrap();
    let targets = vec![bears, bears, w, w, w]
        .into_iter()
        .map(Target::Object)
        .collect::<Vec<_>>();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MYTHOS_OF_VADROK,
        targets,
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.object(w).unwrap().damage, 3);
}

#[test]
fn mythos_of_vadrok_with_white_and_blue_locks_them_down() {
    for locked in [true, false] {
        let mut b = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[TITANOTH_REX])
            .hand(P0, &[MYTHOS_OF_VADROK])
            .mana(P0, ManaType::Red, 2);
        b = if locked {
            b.mana(P0, ManaType::White, 1).mana(P0, ManaType::Blue, 1)
        } else {
            b.mana(P0, ManaType::Colorless, 2)
        };
        let s = b.build();
        let rex = s.find_on_battlefield(P1, &TITANOTH_REX).unwrap();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let targets = vec![Target::Object(rex); 5];
        let s = resolve_top(&cast(
            &s,
            P0,
            &MYTHOS_OF_VADROK,
            targets,
            Payment::from_pool(),
        ));
        assert_eq!(s.object(rex).unwrap().damage, 5);
        let s = advance_until(&s, |n| {
            matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[bears], P1);
        let s = advance_until(&s, |n| {
            matches!(n.pending, Some(Decision::DeclareBlockers { .. }))
        });
        let r = apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: rex,
                    attacker: bears,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        );
        assert_eq!(r.is_ok(), !locked, "locked: {locked}");
    }
}

/// Prickly Marmoset: first strike; +2/+0 whenever you cycle a card.
#[test]
fn prickly_marmoset_grows_when_you_cycle() {
    let s = Scenario::new()
        .battlefield(P0, &[PRICKLY_MARMOSET])
        .hand(P0, &[LAVA_SERPENT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let m = s.find_on_battlefield(P0, &PRICKLY_MARMOSET).unwrap();
    assert!(s.has_keyword(m, Keyword::FirstStrike));
    let s = cycle_card(&s, &LAVA_SERPENT);
    assert_eq!(s.power(m), Some(4));
}

/// Pyroceratops: trample; a counter for each noncreature spell.
#[test]
fn pyroceratops_grows_on_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[PYROCERATOPS])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let p = s.find_on_battlefield(P0, &PYROCERATOPS).unwrap();
    assert!(s.has_keyword(p, Keyword::Trample));
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(p), Some(3));
}

/// Raking Claws: double strike until end of turn; cycling {2}.
#[test]
fn raking_claws_grants_double_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[RAKING_CLAWS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAKING_CLAWS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bears, Keyword::DoubleStrike));
}

/// Reptilian Reflection: cycling may animate it into a 5/4 Dinosaur with trample and haste.
#[test]
fn reptilian_reflection_animates_when_you_cycle() {
    let s = Scenario::new()
        .battlefield(P0, &[REPTILIAN_REFLECTION])
        .hand(P0, &[LAVA_SERPENT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let r = s.find_on_battlefield(P0, &REPTILIAN_REFLECTION).unwrap();
    let id = s.find_in_hand(P0, &LAVA_SERPENT).unwrap();
    let i = ability_index(&s, id, "cycling");
    let s = activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!((s.power(r), s.toughness(r)), (Some(5), Some(4)));
    assert!(s.has_keyword(r, Keyword::Trample) && s.has_keyword(r, Keyword::Haste));
    assert!(s.characteristics(r).unwrap().has_subtype("Dinosaur"));
}

/// Sanctuary Smasher: first strike; cycling gives a first strike counter.
#[test]
fn sanctuary_smasher_gives_a_first_strike_counter_when_cycled() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SANCTUARY_SMASHER])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let id = s.find_in_hand(P0, &SANCTUARY_SMASHER).unwrap();
    let i = ability_index(&s, id, "cycling");
    let s = activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = settle(&s);
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
}

/// Shredded Sails: destroy an artifact or 4 damage to a flier.
#[test]
fn shredded_sails_modes() {
    let s = Scenario::new()
        .battlefield(P1, &[SPARE_SUPPLIES, AVIAN_ODDITY, GRIZZLY_BEARS])
        .hand(P0, &[SHREDDED_SAILS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let supplies = s.find_on_battlefield(P1, &SPARE_SUPPLIES).unwrap();
    let bird = s.find_on_battlefield(P1, &AVIAN_ODDITY).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let art = resolve_top(&cast_mode(
        &s,
        P0,
        &SHREDDED_SAILS,
        vec![Target::Object(supplies)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(art.find_on_battlefield(P1, &SPARE_SUPPLIES).is_none());
    assert!(
        try_cast(
            &s,
            P0,
            &SHREDDED_SAILS,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let hit = resolve_top(&cast_mode(
        &s,
        P0,
        &SHREDDED_SAILS,
        vec![Target::Object(bird)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(hit.find_on_battlefield(P1, &AVIAN_ODDITY).is_none());
}

/// Spelleater Wolverine: double strike with three instants and/or sorceries in your graveyard.
#[test]
fn spelleater_wolverine_needs_three_spells_in_the_graveyard() {
    let two = Scenario::new()
        .battlefield(P0, &[SPELLEATER_WOLVERINE])
        .graveyard(P0, &[SHOCK, SHOCK, GRIZZLY_BEARS])
        .build();
    let w = two.find_on_battlefield(P0, &SPELLEATER_WOLVERINE).unwrap();
    assert!(!two.has_keyword(w, Keyword::DoubleStrike));
    let three = Scenario::new()
        .battlefield(P0, &[SPELLEATER_WOLVERINE])
        .graveyard(P0, &[SHOCK, SHOCK, LIGHTNING_BOLT])
        .build();
    let w = three
        .find_on_battlefield(P0, &SPELLEATER_WOLVERINE)
        .unwrap();
    assert!(three.has_keyword(w, Keyword::DoubleStrike));
}

/// Tentative Connection: costs {3} less with a menace creature; steals a creature for the turn.
#[test]
fn tentative_connection_is_cheaper_with_menace() {
    let build = |menace: bool| {
        let mut b = Scenario::new()
            .battlefield_tapped(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[TENTATIVE_CONNECTION])
            .mana(P0, ManaType::Red, 1);
        if menace {
            b = b.battlefield(P0, &[FRILLSCARE_MENTOR]).counters(
                P0,
                &FRILLSCARE_MENTOR,
                CounterKind::Named("menace".into()),
                1,
            );
        }
        b.build()
    };
    let s = build(false);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &TENTATIVE_CONNECTION,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = build(true);
    let s = resolve_top(&cast(
        &s,
        P0,
        &TENTATIVE_CONNECTION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let stolen = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!s.object(stolen).unwrap().tapped);
    assert!(s.has_keyword(stolen, Keyword::Haste));
}

/// Weaponize the Monsters: {2}, sacrifice a creature: 2 damage to any target.
#[test]
fn weaponize_the_monsters_sacrifices_for_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[WEAPONIZE_THE_MONSTERS, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let w = s.find_on_battlefield(P0, &WEAPONIZE_THE_MONSTERS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, w, "Sacrifice a creature");
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, w, i, vec![Target::Player(P1)], pay).unwrap());
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// "This creature enters with your choice of ..." (rules 614.1c, 614.12).
#[test]
fn ferocious_tigorilla_enters_with_the_chosen_counter() {
    let s = Scenario::new()
        .hand(P0, &[FEROCIOUS_TIGORILLA])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FEROCIOUS_TIGORILLA,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    assert!(s.pending.is_none());
    let id = s.find_on_battlefield(P0, &FEROCIOUS_TIGORILLA).unwrap();
    assert!(s.has_keyword(id, Keyword::Trample));
    assert!(!s.has_keyword(id, Keyword::Menace));
}

/// Yidaro, Wandering Monster: shuffled into the library when cycled, until
/// a card named Yidaro has been cycled four times this game.
#[test]
fn yidaro_comes_back_on_the_fourth_cycle() {
    let mut s = Scenario::new()
        .hand(P0, &[YIDARO_WANDERING_MONSTER; 4])
        .library(P0, &[FOREST; 10])
        .mana(P0, ManaType::Red, 8)
        .build();
    for i in 0..4 {
        let card = s.find_in_hand(P0, &YIDARO_WANDERING_MONSTER).unwrap();
        let index = ability_index(&s, card, "Cycling");
        s = activate(&s, P0, card, index, vec![], Payment::from_pool()).unwrap();
        while !s.stack.is_empty() && s.pending.is_none() {
            s = resolve_top(&s);
        }
        let on_battlefield = s
            .find_on_battlefield(P0, &YIDARO_WANDERING_MONSTER)
            .is_some();
        assert_eq!(on_battlefield, i == 3, "cycle {}", i + 1);
        assert!(s.find_in_graveyard(P0, &YIDARO_WANDERING_MONSTER).is_none());
    }
}

/// Unpredictable Cyclone: "If a cycling ability of another nonland card
/// would cause you to draw a card, instead exile cards from the top of
/// your library until you exile a card that shares a card type with the
/// cycled card. You may cast that card without paying its mana cost."
#[test]
fn unpredictable_cyclone_replaces_the_cycling_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[UNPREDICTABLE_CYCLONE])
        .hand(P0, &[MARAUDING_MAKO])
        .library(P0, &[GRIZZLY_BEARS, FOREST, FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let serpent = s.find_in_hand(P0, &MARAUDING_MAKO).unwrap();
    let index = ability_index(&s, serpent, "Cycling");
    let mut s = activate(&s, P0, serpent, index, vec![], Payment::from_pool()).unwrap();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    // The Forests are exiled until the creature card; cast it for free.
    if let Some(Decision::EffectChoice {
        choice: EffectChoice::CastIfAble { card, .. },
        ..
    }) = s.pending.clone()
    {
        s = cast_from(&s, P0, card, vec![], free()).unwrap();
    }
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    assert!(s.player(P0).hand.is_empty(), "no card drawn");
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "cast free"
    );
    assert_eq!(s.player(P0).library.len(), 2, "the Forests on the bottom");
}

/// Rooting Moloch: "exile target card with a cycling ability from your
/// graveyard. Until the end of your next turn, you may play that card."
#[test]
fn rooting_moloch_exiles_a_card_with_cycling_to_play() {
    let s = Scenario::new()
        .hand(P0, &[ROOTING_MOLOCH])
        .graveyard(P0, &[MARAUDING_MAKO, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 5)
        .build();
    let serpent = s.find_in_graveyard(P0, &MARAUDING_MAKO).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &ROOTING_MOLOCH, vec![], Payment::from_pool()));
    // Only the card with cycling may be targeted.
    let bad = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(bears)],
        },
        &ApplyFlags::NONE,
    );
    assert!(bad.is_err());
    let s = choose_targets(&s, P0, vec![Target::Object(serpent)]);
    let s = resolve_top(&s);
    assert!(s.player(P0).graveyard.iter().all(|id| *id != serpent));
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Marauding Mako")
    );
}

/// Cloudpiercer: "you may discard a card. If you do, draw a card."
#[test]
fn cloudpiercer_may_rummage() {
    let sc = Scenario::new()
        .hand(P0, &[FOREST])
        .library(P0, &[SHOCK, SHOCK]);
    let (s, id) = mutate_onto_bear(sc, &CLOUDPIERCER, &GRIZZLY_BEARS, true);
    assert!(s.has_keyword(id, Keyword::Reach));
    let asked = settle(&s);
    let s = settle(&option(&asked, P0, 1));
    assert!(s.find_in_hand(P0, &SHOCK).is_some() && s.find_in_hand(P0, &FOREST).is_none());
    let s = settle(&option(&asked, P0, 0));
    assert!(s.find_in_hand(P0, &SHOCK).is_none() && s.find_in_hand(P0, &FOREST).is_some());
}

/// Everquill Phoenix makes a red artifact token named Feather, which returns
/// a Phoenix card, tapped.
#[test]
fn everquill_phoenix_makes_a_feather_that_returns_it() {
    let sc = Scenario::new().graveyard(P0, &[EVERQUILL_PHOENIX, SERRA_ANGEL]);
    let (s, _) = mutate_onto_bear(sc, &EVERQUILL_PHOENIX, &GRIZZLY_BEARS, false);
    let s = settle(&s);
    let feather = s.find_on_battlefield_named(P0, "Feather").unwrap();
    let c = s.characteristics(feather).unwrap();
    assert_eq!(c.colors, vec![Color::Red]);
    assert!(c.types.contains(&CardType::Artifact) && c.subtypes.is_empty());
    let i = ability_index(&s, feather, "Phoenix card");
    let use_on = |card: &OracleId| {
        let target = vec![Target::Object(s.find_in_graveyard(P0, card).unwrap())];
        activate(&s, P0, feather, i, target, Payment::from_pool())
    };
    assert!(use_on(&SERRA_ANGEL).is_err());
    let s = settle(&use_on(&EVERQUILL_PHOENIX).unwrap());
    let phoenix = s.find_on_battlefield(P0, &EVERQUILL_PHOENIX).unwrap();
    assert!(s.object(phoenix).unwrap().tapped);
    assert_eq!(count(&s, P0, "Feather"), 0);
}

/// Porcuparrot deals as much damage as the times it has mutated: none until
/// it has.
#[test]
fn porcuparrot_shoots_for_its_mutations() {
    let shoot = |s: &GameState, id: ObjectId| {
        let i = ability_index(s, id, "deals X damage");
        let target = vec![Target::Player(P1)];
        settle(&activate(s, P0, id, i, target, Payment::default()).unwrap())
    };
    let s = Scenario::new().battlefield(P0, &[PORCUPARROT]).build();
    let s = shoot(&s, bf(&s, P0, &PORCUPARROT));
    assert_eq!(s.player(P1).life, 20);
    let sc = Scenario::new().hand(P0, &[PORCUPARROT]);
    let (s, id) = mutate_onto_bear(sc, &CLOUDPIERCER, &GRIZZLY_BEARS, false);
    let s = settle(&option(&settle(&s), P0, 0));
    let s = mutate(&s, P0, &PORCUPARROT, id, false);
    let s = settle(&option(&settle(&s), P0, 0));
    assert_eq!(shoot(&s, id).player(P1).life, 18);
}
