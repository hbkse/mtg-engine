//! Behaviour tests for the black Avacyn Restored (AVR) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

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

fn stats(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn count_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

fn murder(s: &GameState, caster: PlayerId, target: ObjectId) -> GameState {
    settle(&cast(
        s,
        caster,
        &MURDER,
        vec![Target::Object(target)],
        Payment::from_pool(),
    ))
}

/// Barter in Blood: each player sacrifices two creatures.
#[test]
fn barter_in_blood_makes_each_player_sacrifice_two() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB, THRABEN_HERETIC])
        .battlefield(P1, &[DOOMED_TRAVELER])
        .hand(P0, &[BARTER_IN_BLOOD])
        .mana(P0, ManaType::Black, 4)
        .build();
    let heretic = bf(&s, P0, &THRABEN_HERETIC);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast(&s, P0, &BARTER_IN_BLOOD, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![bears, bf(&s, P0, &BEAR_CUB)]);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &THRABEN_HERETIC).is_some());
    assert_eq!(
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.types.contains(&CardType::Creature))
            .count(),
        1
    );
    assert!(
        s.find_on_battlefield(P1, &DOOMED_TRAVELER).is_none(),
        "the lone creature is sacrificed"
    );
    let _ = heretic;
}

/// Blood Artist: whenever it or another creature dies, target player loses 1
/// life and you gain 1.
#[test]
fn blood_artist_drains_when_creatures_die() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOOD_ARTIST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

/// Bloodflow Connoisseur: sacrifice a creature for a +1/+1 counter (itself
/// too, to no effect).
#[test]
fn bloodflow_connoisseur_eats_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODFLOW_CONNOISSEUR, GRIZZLY_BEARS])
        .build();
    let c = bf(&s, P0, &BLOODFLOW_CONNOISSEUR);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, c, "Sacrifice a creature");
    let pay = |v| Payment {
        additional: vec![AdditionalCost::Sacrifice(v)],
        ..Payment::default()
    };
    let s = settle(&activate(&s, P0, c, i, vec![], pay(bears)).unwrap());
    assert_eq!(plus(&s, c), 1);
    let s = settle(&activate(&s, P0, c, i, vec![], pay(c)).unwrap());
    assert!(s.find_on_battlefield(P0, &BLOODFLOW_CONNOISSEUR).is_none());
}

/// Butcher Ghoul and Evernight Shade: undying; the Shade's pump isn't a
/// counter, so it still returns after it.
#[test]
fn undying_ghouls_and_shades() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BUTCHER_GHOUL, EVERNIGHT_SHADE])
        .hand(P1, &[MURDER, MURDER])
        .mana(P1, ManaType::Black, 6)
        .mana(P0, ManaType::Black, 1)
        .build();
    let g = bf(&s, P0, &BUTCHER_GHOUL);
    let sh = bf(&s, P0, &EVERNIGHT_SHADE);
    let i = ability_index(&s, sh, "gets +1/+1");
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&activate(&s, P0, sh, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(stats(&s, sh), (Some(2), Some(2)));
    let s = murder(&s, P1, g);
    assert_eq!(plus(&s, bf(&s, P0, &BUTCHER_GHOUL)), 1);
    let s = murder(&s, P1, sh);
    let sh = bf(&s, P0, &EVERNIGHT_SHADE);
    assert_eq!(stats(&s, sh), (Some(2), Some(2)), "returned with a counter");
}

/// Corpse Traders: {2}{B}, sacrifice a creature: look at their hand and make
/// them discard a card of your choice; only as a sorcery.
#[test]
fn corpse_traders_takes_a_card_from_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[CORPSE_TRADERS, GRIZZLY_BEARS])
        .hand(P1, &[MURDER, FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let t = bf(&s, P0, &CORPSE_TRADERS);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, t, "reveals their hand");
    let murder_card = s.find_in_hand(P1, &MURDER).unwrap();
    let s = activate(
        &s,
        P0,
        t,
        i,
        vec![Target::Player(P1)],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bears)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![murder_card]);
    assert!(s.find_in_graveyard(P1, &MURDER).is_some());
    assert!(s.find_in_hand(P1, &FOREST).is_some());
}

/// Crypt Creeper: sacrifice it to exile target card from a graveyard.
#[test]
fn crypt_creeper_exiles_a_graveyard_card() {
    let s = Scenario::new()
        .battlefield(P0, &[CRYPT_CREEPER])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .build();
    let c = bf(&s, P0, &CRYPT_CREEPER);
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, c, "Exile target card from a graveyard");
    let s = settle(
        &activate(
            &s,
            P0,
            c,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P0, &CRYPT_CREEPER).is_none());
}

/// Dark Impostor: exile a creature and grow; it gains the activated
/// abilities of the creature cards it exiled.
#[test]
fn dark_impostor_gains_exiled_creatures_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[DARK_IMPOSTOR])
        .battlefield(P1, &[FALKENRATH_TORTURER])
        .mana(P0, ManaType::Black, 6)
        .build();
    let d = bf(&s, P0, &DARK_IMPOSTOR);
    let t = bf(&s, P1, &FALKENRATH_TORTURER);
    let i = ability_index(&s, d, "Exile target creature");
    let s = settle(&activate(&s, P0, d, i, vec![Target::Object(t)], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P1, &FALKENRATH_TORTURER).is_none());
    assert_eq!(plus(&s, d), 1);
    let _ = ability_index(&s, d, "Sacrifice a creature");
}

/// Demonic Rising: a 5/5 flying Demon at your end step if you control
/// exactly one creature.
#[test]
fn demonic_rising_needs_exactly_one_creature() {
    for (creatures, demons) in [(vec![GRIZZLY_BEARS], 1), (vec![GRIZZLY_BEARS, BEAR_CUB], 0)] {
        let s = Scenario::new()
            .battlefield(P0, &[DEMONIC_RISING])
            .battlefield(P0, &creatures)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let s = advance_until(&s, |s| {
            s.turn.step == Step::End && (!s.stack.is_empty() || s.priority.is_some())
        });
        let s = settle(&s);
        assert_eq!(count_named(&s, P0, "Demon Token"), demons);
    }
}

/// Demonic Taskmaster: sacrifice another creature each upkeep.
#[test]
fn demonic_taskmaster_sacrifices_another_creature() {
    let build = |others: bool| {
        let sc = Scenario::new()
            .turn(3)
            .step(Step::Untap)
            .battlefield(P0, &[DEMONIC_TASKMASTER])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5);
        if others {
            sc.battlefield(P0, &[GRIZZLY_BEARS]).build()
        } else {
            sc.build()
        }
    };
    let s = advance_until(&build(true), |s| !s.stack.is_empty() || s.pending.is_some());
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P0, &DEMONIC_TASKMASTER).is_some());
    let s = advance_until(&build(false), |s| s.turn.step == Step::Draw);
    assert!(s.find_on_battlefield(P0, &DEMONIC_TASKMASTER).is_some());
}

/// Demonlord of Ashmouth: exile it unless you sacrifice another creature.
#[test]
fn demonlord_of_ashmouth_needs_a_sacrifice() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[DEMONLORD_OF_ASHMOUTH])
            .mana(P0, ManaType::Black, 4)
            .build()
    };
    let s = build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast(&s, P0, &DEMONLORD_OF_ASHMOUTH, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_on_battlefield(P0, &DEMONLORD_OF_ASHMOUTH).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let s = build();
    let s = cast(&s, P0, &DEMONLORD_OF_ASHMOUTH, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &DEMONLORD_OF_ASHMOUTH).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Descent into Madness: at your upkeep a despair counter, then each player
/// exiles X permanents and/or cards from their hand.
#[test]
fn descent_into_madness_exiles_x_from_each_player() {
    let s = Scenario::new()
        .turn(3)
        .step(Step::Untap)
        .battlefield(P0, &[DESCENT_INTO_MADNESS])
        .battlefield(P1, &[BEAR_CUB, THRABEN_HERETIC])
        .hand(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    // P0 chooses first, then P1.
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = choose(&s, P1, vec![cub]);
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
}

/// Dread Slaver: a creature it dealt damage to this turn that dies returns
/// under your control as a black Zombie.
#[test]
fn dread_slaver_steals_what_it_killed() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DREAD_SLAVER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let d = bf(&s, P0, &DREAD_SLAVER);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[d], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, bears, d);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    let s = settle(&s);
    let b = bf(&s, P0, &GRIZZLY_BEARS);
    let c = s.characteristics(b).unwrap();
    assert!(c.has_subtype("Zombie") && c.has_subtype("Bear"));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
}

/// Essence Harvest: X is the greatest power among your creatures.
#[test]
fn essence_harvest_drains_for_the_greatest_power() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, THRABEN_PUREBLOODS])
        .hand(P0, &[ESSENCE_HARVEST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &ESSENCE_HARVEST,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23);
}

/// Exquisite Blood: whenever an opponent loses life, you gain that much.
#[test]
fn exquisite_blood_mirrors_opponent_life_loss() {
    let s = Scenario::new()
        .battlefield(P0, &[EXQUISITE_BLOOD])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23);
}

/// Ghoulflesh: -1/-1 and a black Zombie in addition to its other types.
#[test]
fn ghoulflesh_makes_a_black_zombie() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[GHOULFLESH])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &GHOULFLESH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(stats(&s, bears), (Some(1), Some(1)));
    let c = s.characteristics(bears).unwrap();
    assert!(c.has_subtype("Zombie") && c.has_subtype("Bear"));
    assert!(c.colors.contains(&Color::Black) && c.colors.contains(&Color::Green));
}

/// Gloom Surgeon: combat damage to it is prevented and that many cards are
/// exiled from the top of your library; other damage isn't.
#[test]
fn gloom_surgeon_exiles_cards_instead_of_combat_damage() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GLOOM_SURGEON])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .build();
    let g = bf(&s, P0, &GLOOM_SURGEON);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, g, bears);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(s.find_on_battlefield(P0, &GLOOM_SURGEON).is_some());
    assert_eq!(s.player(P0).library.len(), 8);
    assert_eq!(exiled_owned_by(&s, P0).len(), 2);
}

/// Grave Exchange: return a creature card from your graveyard to hand; target
/// player sacrifices a creature.
#[test]
fn grave_exchange_returns_a_card_and_forces_a_sacrifice() {
    let s = Scenario::new()
        .graveyard(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[GRAVE_EXCHANGE])
        .mana(P0, ManaType::Black, 6)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &GRAVE_EXCHANGE,
        vec![Target::Object(bears), Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

/// Griselbrand: flying, lifelink; pay 7 life: draw seven cards (not with 6
/// or less life).
#[test]
fn griselbrand_pays_life_to_draw() {
    let build = |life| {
        Scenario::new()
            .battlefield(P0, &[GRISELBRAND])
            .unknown_library(P0, 10)
            .life(P0, life)
            .build()
    };
    let s = build(20);
    let g = bf(&s, P0, &GRISELBRAND);
    assert!(s.has_keyword(g, Keyword::Flying) && s.has_keyword(g, Keyword::Lifelink));
    let i = ability_index(&s, g, "Pay 7 life");
    let s = settle(&activate(&s, P0, g, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 7);
    assert_eq!(s.player(P0).life, 13);
    let s = build(6);
    let g = bf(&s, P0, &GRISELBRAND);
    assert!(activate(&s, P0, g, i, vec![], Payment::default()).is_err());
}

/// Harvester of Souls: whenever another nontoken creature dies, you may draw.
#[test]
fn harvester_of_souls_draws_for_nontoken_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[HARVESTER_OF_SOULS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MURDER])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Homicidal Seclusion: with exactly one creature, +3/+1 and lifelink.
#[test]
fn homicidal_seclusion_needs_exactly_one_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[HOMICIDAL_SECLUSION, GRIZZLY_BEARS])
        .build();
    let b = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(stats(&s, b), (Some(5), Some(3)));
    assert!(s.has_keyword(b, Keyword::Lifelink));
    let s = Scenario::new()
        .battlefield(P0, &[HOMICIDAL_SECLUSION, GRIZZLY_BEARS, BEAR_CUB])
        .build();
    let b = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(stats(&s, b), (Some(2), Some(2)));
    assert!(!s.has_keyword(b, Keyword::Lifelink));
}

/// Human Frailty: destroy target Human creature.
#[test]
fn human_frailty_destroys_only_humans() {
    let s = Scenario::new()
        .battlefield(P1, &[DOOMED_TRAVELER, GRIZZLY_BEARS])
        .hand(P0, &[HUMAN_FRAILTY])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let human = bf(&s, P1, &DOOMED_TRAVELER);
    assert!(
        try_cast(
            &s,
            P0,
            &HUMAN_FRAILTY,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &HUMAN_FRAILTY,
        vec![Target::Object(human)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &DOOMED_TRAVELER).is_none());
}

/// Hunted Ghoul: can't block Humans.
#[test]
fn hunted_ghoul_cant_block_humans() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DOOMED_TRAVELER, GRIZZLY_BEARS])
        .battlefield(P1, &[HUNTED_GHOUL])
        .build();
    let human = bf(&s, P0, &DOOMED_TRAVELER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let g = bf(&s, P1, &HUNTED_GHOUL);
    let s = attack(&s, P0, &[human, bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P1, &[(g, human)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(g, bears)]).is_ok());
}

/// Marrow Bats: flying; pay 4 life: regenerate.
#[test]
fn marrow_bats_regenerates_for_life() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MARROW_BATS])
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 3)
        .build();
    let b = bf(&s, P0, &MARROW_BATS);
    let i = ability_index(&s, b, "Regenerate");
    let s = cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(b)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&activate(&s, P0, b, i, vec![], Payment::default()).unwrap());
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &MARROW_BATS).is_some());
    assert_eq!(s.player(P0).life, 16);
}

/// Mental Agony: target player discards two cards and loses 2 life.
#[test]
fn mental_agony_discards_and_drains() {
    let s = Scenario::new()
        .hand(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MENTAL_AGONY])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &MENTAL_AGONY,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Polluted Dead: when it dies, destroy target land.
#[test]
fn polluted_dead_destroys_a_land_when_it_dies() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[POLLUTED_DEAD])
        .battlefield(P1, &[FOREST])
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 3)
        .build();
    let p = bf(&s, P0, &POLLUTED_DEAD);
    let forest = bf(&s, P1, &FOREST);
    let s = cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(p)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(forest)]);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &FOREST).is_none());
}

/// Predator's Gambit: +2/+1; intimidate while its controller controls no
/// other creatures.
#[test]
fn predators_gambit_grants_intimidate_when_alone() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &PREDATORS_GAMBIT, P0, &GRIZZLY_BEARS)
        .build();
    let b = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(stats(&s, b), (Some(4), Some(3)));
    assert!(s.has_keyword(b, Keyword::Intimidate));
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .attached(P0, &PREDATORS_GAMBIT, P0, &GRIZZLY_BEARS)
        .build();
    assert!(!s.has_keyword(bf(&s, P0, &GRIZZLY_BEARS), Keyword::Intimidate));
    // Enchanting an opponent's creature: it checks its controller's creatures.
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &PREDATORS_GAMBIT, P1, &GRIZZLY_BEARS)
        .battlefield(P0, &[BEAR_CUB])
        .build();
    assert!(s.has_keyword(bf(&s, P1, &GRIZZLY_BEARS), Keyword::Intimidate));
}

/// Renegade Demon and Searchlight Geist: statistics, flying, deathtouch.
#[test]
fn renegade_demon_and_searchlight_geist() {
    let s = Scenario::new()
        .battlefield(P0, &[RENEGADE_DEMON, SEARCHLIGHT_GEIST])
        .mana(P0, ManaType::Black, 4)
        .build();
    let d = bf(&s, P0, &RENEGADE_DEMON);
    let g = bf(&s, P0, &SEARCHLIGHT_GEIST);
    assert_eq!(stats(&s, d), (Some(5), Some(3)));
    assert!(s.has_keyword(g, Keyword::Flying));
    assert!(!s.has_keyword(g, Keyword::Deathtouch));
    let i = ability_index(&s, g, "gains deathtouch");
    let s = settle(&activate(&s, P0, g, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(g, Keyword::Deathtouch));
}

/// Appetite for Brains: exile a card with mana value 4 or greater from the
/// opponent's hand.
#[test]
fn appetite_for_brains_exiles_a_big_card() {
    let s = Scenario::new()
        .hand(P1, &[GRIZZLY_BEARS, ARCHANGELS_LIGHT, FOREST])
        .hand(P0, &[APPETITE_FOR_BRAINS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let light = s.find_in_hand(P1, &ARCHANGELS_LIGHT).unwrap();
    let s = cast(
        &s,
        P0,
        &APPETITE_FOR_BRAINS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![light]);
    assert!(s.find_in_hand(P1, &ARCHANGELS_LIGHT).is_none());
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
}

/// Killing Wave: each player, the active player first, keeps the creatures
/// they pay X life for; the rest are sacrificed.
#[test]
fn killing_wave_sacrifices_unless_life_is_paid() {
    let s = Scenario::new()
        .hand(P0, &[KILLING_WAVE])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &KILLING_WAVE,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![]);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P1, vec![bears]);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
}

/// P1's end step of turn 2, so the next upkeep is P0's.
fn before_p0_upkeep() -> Scenario {
    Scenario::new()
        .active_player(P1)
        .turn(2)
        .step(Step::End)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
}

/// Soulcage Fiend: each player loses 3 when it dies.
#[test]
fn soulcage_fiend_drains_everyone_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[SOULCAGE_FIEND])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let f = bf(&s, P0, &SOULCAGE_FIEND);
    let s = settle(&murder(&s, P0, f));
    assert_eq!((s.player(P0).life, s.player(P1).life), (17, 17));
}

/// Treacherous Pit-Dweller: undying; when it enters from a graveyard the
/// opponent gains control of it.
#[test]
fn treacherous_pit_dweller_goes_to_the_opponent_when_it_returns() {
    let s = Scenario::new()
        .battlefield(P0, &[TREACHEROUS_PIT_DWELLER])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let d = bf(&s, P0, &TREACHEROUS_PIT_DWELLER);
    let s = settle(&murder(&s, P0, d));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    let d = bf(&s, P1, &TREACHEROUS_PIT_DWELLER);
    assert_eq!(plus(&s, d), 1, "returned with a +1/+1 counter");
    // Cast from hand it stays with its caster.
    let s = Scenario::new()
        .hand(P0, &[TREACHEROUS_PIT_DWELLER])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &TREACHEROUS_PIT_DWELLER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &TREACHEROUS_PIT_DWELLER)
            .is_some()
    );
}

/// Triumph of Cruelty: discard only with the greatest power (or tied).
#[test]
fn triumph_of_cruelty_needs_the_greatest_power() {
    for (opposing, discards) in [(GRIZZLY_BEARS, true), (SERRA_ANGEL, false)] {
        let s = before_p0_upkeep()
            .battlefield(P0, &[TRIUMPH_OF_CRUELTY, GRIZZLY_BEARS])
            .battlefield(P1, std::slice::from_ref(&opposing))
            .hand(P1, &[SHOCK])
            .build();
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::TriggerTargets { .. }))
        });
        let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
        let s = settle(&s);
        let s = if s.pending.is_some() {
            let c = s.find_in_hand(P1, &SHOCK).unwrap();
            choose(&s, P1, vec![c])
        } else {
            s
        };
        assert_eq!(s.player(P1).hand.is_empty(), discards, "{opposing:?}");
    }
}

/// Undead Executioner: when it dies, you may give a creature -2/-2.
#[test]
fn undead_executioner_shrinks_a_creature_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[UNDEAD_EXECUTIONER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let e = bf(&s, P0, &UNDEAD_EXECUTIONER);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(e)],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Unhallowed Pact: the enchanted creature returns under your control.
#[test]
fn unhallowed_pact_returns_the_creature_under_your_control() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &UNHALLOWED_PACT, P1, &GRIZZLY_BEARS)
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let b = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&murder(&s, P0, b));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Dread Slaver: a melded permanent it damaged is two cards once it dies
/// (731.3c): both return.
#[test]
fn dread_slaver_returns_both_cards_of_a_melded_creature() {
    let (s, melded) = with_hanweir_melded(
        Scenario::new()
            .battlefield(P1, &[DREAD_SLAVER])
            .attached(P1, &DARKSTEEL_PLATE, P1, &DREAD_SLAVER)
            .attached(P1, &VULSHOK_MORNINGSTAR, P1, &DREAD_SLAVER)
            .hand(P0, &[PREY_UPON]),
    );
    let slaver = bf(&s, P1, &DREAD_SLAVER);
    let on = vec![Target::Object(melded), Target::Object(slaver)];
    let s = resolve_stack(&play(&s, P0, &PREY_UPON, on));
    for card in [HANWEIR_GARRISON, HANWEIR_BATTLEMENTS] {
        let now = s.characteristics_arc(bf(&s, P1, &card)).unwrap();
        assert!(now.colors.contains(&Color::Black));
        // Rule 205.3d: no creature type on what isn't a creature.
        assert_eq!(now.has_subtype("Zombie"), now.is_creature());
    }
}
