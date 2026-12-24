//! Modern Horizons 3 (MH3) red cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::cards::token_ids;
use mtg_engine::*;

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn with_energy(mut s: GameState, n: u32) -> GameState {
    s.player_mut(P0).set_energy(n);
    s
}

/// Attacks P1 with these creatures of P0's, from the main phase.
fn swing(s: &GameState, attackers: &[ObjectId]) -> GameState {
    attack(&to_declare_attackers(s), P0, attackers, P1)
}

fn printed(additional: Vec<AdditionalCost>) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        additional,
        ..Payment::from_pool()
    }
}

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && s.characteristics(o.id).unwrap().name == name)
        .count()
}

fn is_exiled(s: &GameState, name: &str) -> bool {
    s.exile
        .iter()
        .any(|id| s.object(*id).unwrap().card.name == name)
}

fn asks_optional(s: &GameState, player: PlayerId) -> bool {
    matches!(
        &s.pending,
        Some(Decision::EffectChoice {
            player: p,
            choice: EffectChoice::Optional { .. },
            ..
        }) if *p == player
    )
}

/// Aether Revolt: noncombat damage is 2 more only once a permanent left
/// under your control this turn, and only against the opponent's side.
#[test]
fn aether_revolt_boosts_noncombat_damage_after_a_permanent_left() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[AETHER_REVOLT, MOGG_MOB, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .build();
    let (angel, giant) = (bf(&s, P1, &SERRA_ANGEL), bf(&s, P0, &HILL_GIANT));
    let before = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert_eq!(before.player(P1).life, 17);
    // Mogg Mob is sacrificed as a cost, so its own damage is boosted: the
    // 3 is divided first, then 2 is added to each part (ruling).
    let s = resolve_top(
        &use_ability(
            &before,
            P0,
            &MOGG_MOB,
            "divided as you choose",
            vec![
                Target::Player(P1),
                Target::Object(angel),
                Target::Object(giant),
            ],
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 14);
    assert_eq!(s.object(angel).unwrap().damage, 3);
    assert_eq!(s.object(giant).unwrap().damage, 1, "it's yours");
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 9);
}

/// Aether Revolt doesn't touch combat damage.
#[test]
fn aether_revolt_ignores_combat_damage() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[AETHER_REVOLT, MOGG_MOB, HILL_GIANT])
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = resolve_top(
        &use_ability(&s, P0, &MOGG_MOB, "divided", vec![Target::Object(giant); 1])
            .err()
            .map(|_| {
                use_ability(&s, P0, &MOGG_MOB, "divided", vec![Target::Player(P1); 3]).unwrap()
            })
            .expect("one entry per point of damage"),
    );
    assert_eq!(s.player(P1).life, 15);
    let s = hit_unblocked(&to_declare_attackers(&s), giant);
    assert_eq!(s.player(P1).life, 12);
}

/// Aether Revolt triggers once for {E}{E}{E}, for 3, however much is spent.
#[test]
fn aether_revolt_deals_the_energy_you_got() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[AETHER_REVOLT])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[GALVANIC_DISCHARGE])
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = play(&s, P0, &GALVANIC_DISCHARGE, vec![Target::Object(angel)]);
    let s = option(&s, P0, 0);
    assert_eq!(s.object(angel).unwrap().damage, 1);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
}

/// Ashling: each resolution rummages; the second also deals 2 to the
/// opponent and their creatures, the third adds {R}{R}{R}{R}, which stays.
#[test]
fn ashling_escalates_with_each_resolution() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ASHLING_FLAME_DANCER, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(
            P0,
            &[
                LIGHTNING_BOLT,
                LIGHTNING_BOLT,
                LIGHTNING_BOLT,
                ISLAND,
                ISLAND,
                ISLAND,
            ],
        )
        .unknown_library(P0, 10)
        .build();
    let (angel, giant) = (bf(&s, P1, &SERRA_ANGEL), bf(&s, P0, &HILL_GIANT));
    let bolt = |s: &GameState| {
        let hand = s.player(P0).hand.len();
        let s = resolve_top(&cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ));
        let island = s.find_in_hand(P0, &ISLAND).unwrap();
        let s = choose(&s, P0, vec![island]);
        // The Bolt left the hand; one discarded, one drawn.
        assert_eq!(s.player(P0).hand.len(), hand - 1);
        s
    };
    let s = bolt(&s);
    assert_eq!(s.player(P1).life, 20);
    let s = bolt(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 15);
    assert_eq!(s.object(angel).unwrap().damage, 2);
    assert_eq!(s.object(giant).unwrap().damage, 0);
    let s = resolve_top(&s);
    let red = |s: &GameState| s.player(P0).mana_pool.get(ManaType::Red);
    let had = red(&s);
    let s = bolt(&s);
    assert_eq!(red(&s), had - 1 + 4);
    assert_eq!(s.object(angel).unwrap().damage, 2);
    let s = resolve_top(&s);
    // Red mana stays as steps and phases end; the rest is lost.
    let kept = to_declare_attackers(&s);
    assert_eq!(red(&kept), red(&s));
    assert_eq!(kept.player(P0).mana_pool.get(ManaType::Blue), 0);
}

/// Flare of Duplication: a nontoken red creature pays for it, nothing else;
/// the copy may be aimed elsewhere.
#[test]
fn flare_of_duplication_copies_for_a_red_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT, FLARE_OF_DUPLICATION])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = Target::Object(spell_at(&s, 0));
    let (giant, bears) = (bf(&s, P0, &HILL_GIANT), bf(&s, P0, &GRIZZLY_BEARS));
    let flare = |paid| try_cast(&s, P0, &FLARE_OF_DUPLICATION, vec![bolt], paid);
    assert!(flare(Payment::from_pool()).is_err());
    assert!(flare(printed(vec![])).is_err());
    assert!(flare(printed(vec![AdditionalCost::Sacrifice(bears)])).is_err());
    let s = resolve_top(&flare(printed(vec![AdditionalCost::Sacrifice(giant)])).unwrap());
    assert!(s.pending.is_some(), "new targets may be chosen");
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Flare of Duplication refuses a red creature token.
#[test]
fn flare_of_duplication_refuses_a_token() {
    let s = Scenario::new()
        .permanent(
            P0,
            CardDefinition::creature_token("Goblin", &[mana::Color::Red], &["Goblin"], 1, 1),
        )
        .hand(P0, &[LIGHTNING_BOLT, FLARE_OF_DUPLICATION])
        .mana(P0, ManaType::Red, 1)
        .build();
    let goblin = s.battlefield[0];
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = Target::Object(spell_at(&s, 0));
    let paid = printed(vec![AdditionalCost::Sacrifice(goblin)]);
    assert!(try_cast(&s, P0, &FLARE_OF_DUPLICATION, vec![bolt], paid).is_err());
}

/// Furnace Hellkite costs {1} less for each artifact you control, colored
/// mana excepted.
#[test]
fn furnace_hellkite_has_affinity_for_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[SOL_RING, SOL_RING, SOL_RING, SOL_RING])
        .battlefield(P1, &[SOL_RING])
        .hand(P0, &[FURNACE_HELLKITE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = play(&s, P0, &FURNACE_HELLKITE, vec![]);
    let dragon = bf(&s, P0, &FURNACE_HELLKITE);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = plenty(Scenario::new(), P0).add_to(&s);
    let s = resolve_top(&use_ability(&s, P0, &FURNACE_HELLKITE, "{R}", vec![]).unwrap());
    assert_eq!(pt(&s, dragon), (6, 5));
}

/// Galvanic Discharge: any amount of the {E} you have, none included, at a
/// planeswalker too.
#[test]
fn galvanic_discharge_deals_the_energy_paid() {
    let s = with_energy(
        Scenario::new()
            .battlefield(P1, &[JACE_BELEREN])
            .hand(P0, &[GALVANIC_DISCHARGE])
            .mana(P0, ManaType::Red, 1)
            .build(),
        1,
    );
    let jace = bf(&s, P1, &JACE_BELEREN);
    let s = play(&s, P0, &GALVANIC_DISCHARGE, vec![Target::Object(jace)]);
    assert_eq!(s.player(P0).energy(), 4);
    let two = option(&s, P0, 1);
    let loyalty = |s: &GameState| s.object(jace).unwrap().counter(&CounterKind::Loyalty);
    assert_eq!((loyalty(&two), two.player(P0).energy()), (1, 2));
    let none = option(&s, P0, 4);
    assert_eq!((loyalty(&none), none.player(P0).energy()), (3, 4));
}

/// Glimpse the Impossible: the cards not played by the next end step go to
/// the graveyard, an Eldrazi Spawn for each.
#[test]
fn glimpse_the_impossible_makes_spawn_for_the_cards_left() {
    let s = Scenario::new()
        .hand(P0, &[GLIMPSE_THE_IMPOSSIBLE])
        .library(P0, &[MOUNTAIN, LIGHTNING_BOLT, SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = play(&s, P0, &GLIMPSE_THE_IMPOSSIBLE, vec![]);
    assert_eq!(s.exile.len(), 3);
    let s = act(&s, GameAction::play_land(P0, exiled(&s, &MOUNTAIN)).build());
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = resolve_top(
        &cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.stack.len() == 1);
    let s = resolve_top(&s);
    assert!(s.exile.is_empty());
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    let spawn: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.oracle_id.as_ref() == Some(&token_ids::ELDRAZI_SPAWN))
        .map(|o| o.id)
        .collect();
    assert_eq!(spawn.len(), 1);
    assert_eq!(pt(&s, spawn[0]), (0, 1));
}

/// Glimpse the Impossible: a card exiled instead of reaching the graveyard
/// (Rest in Peace) makes no Spawn.
#[test]
fn glimpse_the_impossible_makes_nothing_for_cards_that_miss_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P1, &[REST_IN_PEACE])
        .hand(P0, &[GLIMPSE_THE_IMPOSSIBLE])
        .library(P0, &[MOUNTAIN, LIGHTNING_BOLT, SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = play(&s, P0, &GLIMPSE_THE_IMPOSSIBLE, vec![]);
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.stack.len() == 1);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_none());
    assert!(
        !s.permanents()
            .any(|o| o.card.oracle_id.as_ref() == Some(&token_ids::ELDRAZI_SPAWN))
    );
}

/// Infernal Captor: exploiting (itself, even) takes an artifact or creature
/// for the turn, untapped, with haste.
#[test]
fn infernal_captor_borrows_what_it_exploits_for() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[INFERNAL_CAPTOR])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .unknown_library(P1, 3)
        .build();
    let (bears, angel) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &SERRA_ANGEL));
    let s = resolve_top(&play(&s, P0, &INFERNAL_CAPTOR, vec![]));
    let declined = choose(&s, P0, vec![]);
    assert!(declined.stack.is_empty() && declined.pending.is_none());
    let captor = bf(&s, P0, &INFERNAL_CAPTOR);
    for food in [bears, captor] {
        let s = choose(&s, P0, vec![food]);
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
        let taken = s.object(angel).unwrap();
        assert_eq!((taken.controller, taken.tapped), (P0, false));
        assert!(s.has_keyword(angel, Keyword::Haste));
        let s = advance_until(&s, |s| s.turn.number == 2);
        assert_eq!(s.object(angel).unwrap().controller, P1);
    }
}

/// Inventor's Axe: two separate triggers; {E}{E} equips it.
#[test]
fn inventors_axe_attaches_and_equips_for_energy() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[INVENTORS_AXE])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let s = play(&s, P0, &INVENTORS_AXE, vec![]);
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, bears), (4, 2));
    assert_eq!(s.player(P0).energy(), 2);
    let axe = bf(&s, P0, &INVENTORS_AXE);
    let i = s
        .abilities_of(axe)
        .iter()
        .position(|a| matches!(a, Ability::EquipWith(_)))
        .unwrap();
    let equip = |s: &GameState| {
        activate(
            s,
            P0,
            axe,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
    };
    let s = resolve_top(&equip(&s).unwrap());
    assert_eq!((pt(&s, bears), pt(&s, giant)), ((2, 2), (5, 3)));
    assert_eq!(s.player(P0).energy(), 0);
    assert!(equip(&s).is_err(), "no {{E}} left");
}

/// Inventor's Axe can be cast with no creature: it stays unattached.
#[test]
fn inventors_axe_needs_no_creature() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[INVENTORS_AXE])
        .build();
    let s = resolve_stack(&play(&s, P0, &INVENTORS_AXE, vec![]));
    assert!(s.find_on_battlefield(P0, &INVENTORS_AXE).is_some());
    assert_eq!(s.player(P0).energy(), 2);
}

/// Mogg Mob: 3 damage divided; the part of a target that became illegal is
/// lost (ruling).
#[test]
fn mogg_mob_divides_its_damage() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MOGG_MOB])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let (bears, angel) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &SERRA_ANGEL));
    let go = |targets| use_ability(&s, P0, &MOGG_MOB, "divided", targets);
    assert!(go(vec![Target::Player(P1); 2]).is_err());
    assert!(go(vec![Target::Player(P1); 4]).is_err());
    let s = go(vec![
        Target::Object(bears),
        Target::Object(bears),
        Target::Object(angel),
    ])
    .unwrap();
    assert!(s.find_on_battlefield(P0, &MOGG_MOB).is_none(), "a cost");
    let hit = resolve_top(&s);
    assert!(
        hit.object(bears)
            .is_none_or(|o| o.zone != Zone::Battlefield)
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.object(angel).unwrap().damage, 1);
}

/// Molten Gatekeeper pings for another creature of yours, not itself or an
/// opponent's, and is unearthed for {R}.
#[test]
fn molten_gatekeeper_pings_and_is_unearthed() {
    let s = plenty(Scenario::new(), P0)
        .graveyard(P0, &[MOLTEN_GATEKEEPER])
        .hand(P0, &[GRIZZLY_BEARS])
        .unknown_library(P1, 3)
        .build();
    let s = activate_from_graveyard(&s, P0, &MOLTEN_GATEKEEPER, "Unearth", Payment::from_pool());
    let gatekeeper = bf(&s, P0, &MOLTEN_GATEKEEPER);
    assert!(s.has_keyword(gatekeeper, Keyword::Haste));
    assert!(s.stack.is_empty(), "not for itself");
    let s = resolve_top(&play(&s, P0, &GRIZZLY_BEARS, vec![]));
    assert_eq!(s.player(P1).life, 19);
    let s = resolve_top(&advance_until(&s, |s| {
        s.turn.step == Step::End && s.stack.len() == 1
    }));
    assert!(is_exiled(&s, "Molten Gatekeeper"));
}

fn convoking(creatures: Vec<ObjectId>) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Convoke(creatures)],
        ..Payment::from_pool()
    }
}

/// Party Thrasher: discard to exile two and play the one you choose this
/// turn, convoking a noncreature spell with your creatures.
#[test]
fn party_thrasher_convokes_the_card_it_exiled() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .turn(2)
        .battlefield(P0, &[PARTY_THRASHER])
        .hand(P0, &[ISLAND, FOREST])
        .library(P0, &[SWAMP, LIGHTNING_BOLT, GRIZZLY_BEARS, SWAMP])
        .build();
    let thrasher = bf(&s, P0, &PARTY_THRASHER);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && s.stack.len() == 1
    });
    let s = resolve_top(&s);
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let ask = s.clone();
    let s = choose(&s, P0, vec![island]);
    let (bolt, bears) = (exiled(&s, &LIGHTNING_BOLT), exiled(&s, &GRIZZLY_BEARS));
    let s = choose(&s, P0, vec![bolt]);
    // Only the chosen card may be played.
    assert!(cast_from(&s, P0, bears, vec![], convoking(vec![thrasher])).is_err());
    let cast_it = |paid| cast_from(&s, P0, bolt, vec![Target::Player(P1)], paid);
    assert!(cast_it(Payment::from_pool()).is_err());
    let s = resolve_top(&cast_it(convoking(vec![thrasher])).unwrap());
    assert_eq!(s.player(P1).life, 17);
    assert!(s.object(thrasher).unwrap().tapped);
    // Discarding is optional.
    let declined = choose(&ask, P0, vec![]);
    assert!(declined.exile.is_empty() && declined.pending.is_none());
    assert_eq!(declined.player(P0).hand.len(), 3);
}

/// Party Thrasher gives convoke to no creature spell cast from exile, and
/// to nothing cast from hand.
#[test]
fn party_thrasher_gives_convoke_only_to_noncreature_spells_from_exile() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .turn(2)
        .battlefield(P0, &[PARTY_THRASHER, HILL_GIANT])
        .hand(P0, &[ISLAND, LIGHTNING_BOLT])
        .library(P0, &[SWAMP, MOGG_FANATIC, SWAMP])
        .build();
    let thrasher = bf(&s, P0, &PARTY_THRASHER);
    let s = resolve_top(&advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && s.stack.len() == 1
    }));
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    let fanatic = exiled(&s, &MOGG_FANATIC);
    let s = choose(&s, P0, vec![fanatic]);
    assert!(cast_from(&s, P0, fanatic, vec![], convoking(vec![thrasher])).is_err());
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let paid = convoking(vec![thrasher]);
    assert!(cast_from(&s, P0, bolt, vec![Target::Player(P1)], paid).is_err());
}

/// Phyrexian Ironworks: {E} once per attack, however many attack; three
/// make a Golem, at sorcery speed.
#[test]
fn phyrexian_ironworks_turns_attacks_into_golems() {
    let s = Scenario::new()
        .battlefield(P0, &[PHYREXIAN_IRONWORKS, GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let golem = |s: &GameState| use_ability(s, P0, &PHYREXIAN_IRONWORKS, "Create a 3/3", vec![]);
    assert!(golem(&with_energy(s.clone(), 2)).is_err());
    let made = resolve_top(&golem(&with_energy(s.clone(), 3)).unwrap());
    assert_eq!(made.player(P0).energy(), 0);
    let token = made
        .find_on_battlefield(P0, &token_ids::PHYREXIAN_GOLEM)
        .unwrap();
    assert_eq!(pt(&made, token), (3, 3));
    let attacking = swing(&with_energy(s, 3), &[bears, giant]);
    assert!(golem(&attacking).is_err());
    assert_eq!(resolve_stack(&attacking).player(P0).energy(), 4);
}

/// Powerbalance: a spell of the same mana value may be cast free from the
/// top of the library; any other card stays there.
#[test]
fn powerbalance_casts_a_card_of_the_same_mana_value() {
    let go = |top: OracleId| {
        let s = plenty(Scenario::new().active_player(P1), P1)
            .battlefield(P0, &[POWERBALANCE])
            .library(P0, &[top.clone(), FOREST])
            .hand(P1, &[GRIZZLY_BEARS])
            .build();
        let s = resolve_top(&cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
        assert!(asks_optional(&s, P0));
        let hidden = option(&s, P0, 0);
        assert!(hidden.pending.is_none());
        assert_eq!(hidden.player(P0).library.len(), 2);
        option(&s, P0, 1)
    };
    let s = go(BEAR_CUB);
    let card = s.player(P0).library[0];
    let declined = option(&s, P0, 0);
    assert_eq!(declined.player(P0).library.len(), 2);
    let s = cast_from(&s, P0, card, vec![], free()).unwrap();
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    for other in [LIGHTNING_BOLT, HILL_GIANT, ISLAND] {
        let s = go(other);
        assert!(s.pending.is_none(), "no spell of mana value 2");
        assert_eq!(s.player(P0).library.len(), 2);
    }
}

/// Powerbalance: a prototyped spell's mana value is what counts (ruling).
#[test]
fn powerbalance_counts_the_spell_not_the_card() {
    let s = plenty(Scenario::new().active_player(P1), P1)
        .battlefield(P0, &[POWERBALANCE])
        .library(P0, &[FROGMYR_ENFORCER, FOREST])
        .hand(P1, &[HILL_GIANT])
        .build();
    let s = resolve_top(&cast(&s, P1, &HILL_GIANT, vec![], Payment::from_pool()));
    let s = option(&s, P0, 1);
    let card = s.player(P0).library[0];
    assert!(
        cast_from(&s, P0, card, vec![], free()).is_err(),
        "mana value 7"
    );
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .prototyped()
            .payment(free())
            .build(),
    );
    let s = resolve_top(&s);
    assert_eq!(pt(&s, bf(&s, P0, &FROGMYR_ENFORCER)), (2, 2));
}

/// Ral and the Implicit Maze: chapter I hits only the opponent's creatures
/// and planeswalkers.
#[test]
fn ral_and_the_implicit_maze_burns_the_other_side() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[RAL_AND_THE_IMPLICIT_MAZE])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL, JACE_BELEREN])
        .build();
    let s = resolve_top(&play(&s, P0, &RAL_AND_THE_IMPLICIT_MAZE, vec![]));
    assert_eq!(s.object(bf(&s, P0, &HILL_GIANT)).unwrap().damage, 0);
    assert_eq!(s.object(bf(&s, P1, &SERRA_ANGEL)).unwrap().damage, 2);
    let jace = s.object(bf(&s, P1, &JACE_BELEREN)).unwrap();
    assert_eq!(jace.counter(&CounterKind::Loyalty), 1);
    assert_eq!(s.player(P1).life, 20);
}

/// Ral and the Implicit Maze: chapter II is optional and lasts through your
/// next turn; chapter III makes the Spellgorger Weird card's copy.
#[test]
fn ral_and_the_implicit_maze_digs_then_makes_a_weird() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .battlefield(P0, &[RAL_AND_THE_IMPLICIT_MAZE])
        .hand(P0, &[ISLAND])
        .library(P0, &[FOREST, MOUNTAIN, LIGHTNING_BOLT, SWAMP, SWAMP])
        .unknown_library(P1, 3)
        .build();
    let s = resolve_top(&advance_until(&s, |s| s.stack.len() == 1));
    let declined = choose(&s, P0, vec![]);
    assert!(declined.exile.is_empty());
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(is_exiled(&s, "Mountain") && is_exiled(&s, "Lightning Bolt"));
    let s = advance_until(&s, |s| s.turn.number == 4 && s.stack.len() == 1);
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P0, &RAL_AND_THE_IMPLICIT_MAZE)
            .is_none()
    );
    assert_eq!(count_named(&s, P0, "Spellgorger Weird"), 1);
    let weird = s
        .find_on_battlefield_named(P0, "Spellgorger Weird")
        .unwrap();
    assert!(s.object(weird).unwrap().card.is_token);
    assert_eq!(s.characteristics(weird).unwrap().mana_value(), 3);
    // Still playable on this turn, the next of yours.
    let s = act(&s, GameAction::play_land(P0, exiled(&s, &MOUNTAIN)).build());
    let mountain = bf(&s, P0, &MOUNTAIN);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = cast_from(
        &s,
        P0,
        bolt,
        vec![Target::Player(P1)],
        Payment::tap(&[mountain]),
    )
    .unwrap();
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, weird), (3, 3));
}

/// Reckless Pyrosurfer: each landfall gives another battle cry this turn.
#[test]
fn reckless_pyrosurfer_cries_once_per_land() {
    let s = Scenario::new()
        .battlefield(P0, &[RECKLESS_PYROSURFER, GRIZZLY_BEARS])
        .hand(P0, &[MOUNTAIN])
        .build();
    let (surfer, bears) = (bf(&s, P0, &RECKLESS_PYROSURFER), bf(&s, P0, &GRIZZLY_BEARS));
    let quiet = swing(&s, &[surfer, bears]);
    assert!(quiet.stack.is_empty());
    let s = resolve_top(&play_land(&s, P0, &MOUNTAIN));
    let s = resolve_stack(&swing(&s, &[surfer, bears]));
    assert_eq!((pt(&s, surfer), pt(&s, bears)), ((2, 2), (3, 2)));
}

/// Sarpadian Simulacrum: {3}{R} and itself for 4 damage to a creature.
#[test]
fn sarpadian_simulacrum_shoots_a_creature() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SARPADIAN_SIMULACRUM])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let go = |t| use_ability(&s, P0, &SARPADIAN_SIMULACRUM, "4 damage", vec![t]);
    assert!(go(Target::Player(P1)).is_err());
    let s = go(Target::Object(angel)).unwrap();
    assert!(s.find_on_battlefield(P0, &SARPADIAN_SIMULACRUM).is_none());
    assert!(
        resolve_top(&s)
            .find_on_battlefield(P1, &SERRA_ANGEL)
            .is_none()
    );
}

/// Siege Smash: both modes; nobody answers it.
#[test]
fn siege_smash_has_split_second_and_two_modes() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SOL_RING])
        .hand(P0, &[SIEGE_SMASH])
        .hand(P1, &[LIGHTNING_BOLT])
        .build();
    let (ring, bears) = (bf(&s, P1, &SOL_RING), bf(&s, P0, &GRIZZLY_BEARS));
    let smash = s.find_in_hand(P0, &SIEGE_SMASH).unwrap();
    let mode = |m: usize, target| {
        act(
            &s,
            GameAction::cast(P0, smash)
                .targets(vec![Target::Object(target)])
                .mode(Some(m))
                .payment(Payment::from_pool())
                .build(),
        )
    };
    let on_stack = act(&mode(0, ring), GameAction::pass(P0));
    let bolt = vec![Target::Player(P0)];
    assert!(try_cast(&on_stack, P1, &LIGHTNING_BOLT, bolt, Payment::from_pool()).is_err());
    let destroyed = act(&on_stack, GameAction::pass(P1));
    assert!(destroyed.find_on_battlefield(P1, &SOL_RING).is_none());
    let pumped = resolve_top(&mode(1, bears));
    assert_eq!(pt(&pumped, bears), (5, 4));
    assert!(pumped.has_keyword(bears, Keyword::Trample));
}

/// Skoa, Embermage: 4 damage entering, and again for another Skoa and two
/// Mountains.
#[test]
fn skoa_embermage_has_grandeur() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SKOA_EMBERMAGE, SKOA_EMBERMAGE])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, FOREST])
        .build();
    let s = play(&s, P0, &SKOA_EMBERMAGE, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 16);
    let other = s.find_in_hand(P0, &SKOA_EMBERMAGE).unwrap();
    let forest = bf(&s, P0, &FOREST);
    let mountains: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Mountain")
        .map(|o| o.id)
        .collect();
    let skoa = bf(&s, P0, &SKOA_EMBERMAGE);
    let index = ability_index(&s, skoa, "Grandeur");
    let go = |lands: &[ObjectId]| {
        let mut additional = vec![AdditionalCost::Discard(other)];
        additional.extend(lands.iter().map(|l| AdditionalCost::Sacrifice(*l)));
        let paid = Payment {
            additional,
            ..Payment::from_pool()
        };
        activate(&s, P0, skoa, index, vec![Target::Player(P1)], paid)
    };
    assert!(go(&mountains[..1]).is_err());
    assert!(go(&[mountains[0], mountains[0]]).is_err());
    assert!(go(&[mountains[0], forest]).is_err());
    let s = resolve_top(&go(&mountains).unwrap());
    assert_eq!(s.player(P1).life, 12);
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_none());
    assert!(s.find_in_graveyard(P0, &SKOA_EMBERMAGE).is_some());
}

/// Smelted Chargebug: attacking, {E} gives another attacker +1/+0 and
/// menace.
#[test]
fn smelted_chargebug_charges_another_attacker() {
    let s = with_energy(
        Scenario::new()
            .battlefield(P0, &[SMELTED_CHARGEBUG, GRIZZLY_BEARS, HILL_GIANT])
            .build(),
        1,
    );
    let (bug, bears) = (bf(&s, P0, &SMELTED_CHARGEBUG), bf(&s, P0, &GRIZZLY_BEARS));
    let s = swing(&s, &[bug, bears]);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(bears)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let paid = option(&s, P0, 0);
    assert_eq!(pt(&paid, bears), (3, 2));
    assert!(paid.has_keyword(bears, Keyword::Menace));
    assert_eq!(paid.player(P0).energy(), 0);
    let declined = option(&s, P0, 1);
    assert_eq!(pt(&declined, bears), (2, 2));
}

/// Thriving Skyclaw: three {E} entering; attacking, three for a counter.
#[test]
fn thriving_skyclaw_grows_for_energy() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[THRIVING_SKYCLAW])
        .build();
    let s = resolve_top(&play(&s, P0, &THRIVING_SKYCLAW, vec![]));
    assert_eq!(s.player(P0).energy(), 3);
    let s = Scenario::new().battlefield(P0, &[THRIVING_SKYCLAW]).build();
    let skyclaw = bf(&s, P0, &THRIVING_SKYCLAW);
    let poor = resolve_stack(&swing(&with_energy(s.clone(), 2), &[skyclaw]));
    assert_eq!(plus(&poor, skyclaw), 0);
    let s = resolve_top(&swing(&with_energy(s, 3), &[skyclaw]));
    let s = option(&s, P0, 0);
    assert_eq!((plus(&s, skyclaw), s.player(P0).energy()), (1, 0));
}

/// Unstable Amulet: the card stays playable until the Amulet exiles
/// another, on later turns too; casting it from exile deals 1.
#[test]
fn unstable_amulet_lets_you_play_the_last_card_it_exiled() {
    let s = with_energy(
        Scenario::new()
            .battlefield(P0, &[UNSTABLE_AMULET, UNSTABLE_AMULET, MOUNTAIN])
            .hand(P0, &[LIGHTNING_BOLT])
            .library(P0, &[LIGHTNING_BOLT, SHOCK, FOREST, FOREST])
            .unknown_library(P1, 3)
            .build(),
        8,
    );
    let amulets: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Unstable Amulet")
        .map(|o| o.id)
        .collect();
    let mountain = bf(&s, P0, &MOUNTAIN);
    let index = ability_index(&s, amulets[0], "Exile the top card");
    let dig = |s: &GameState, amulet| {
        resolve_top(&activate(s, P0, amulet, index, vec![], Payment::from_pool()).unwrap())
    };
    let s = dig(&s, amulets[0]);
    assert_eq!(s.player(P0).energy(), 6);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let fire = |s: &GameState, card| {
        cast_from(
            s,
            P0,
            card,
            vec![Target::Player(P1)],
            Payment::tap(&[mountain]),
        )
    };
    // Another Amulet's exiling doesn't end it.
    let both = dig(&s, amulets[1]);
    assert!(fire(&both, bolt).is_ok());
    let shock = exiled(&both, &SHOCK);
    let next = advance_until(&both, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let shot = fire(&next, bolt).unwrap();
    assert_eq!(shot.stack.len(), 3, "both Amulets trigger");
    let shot = resolve_stack(&shot);
    assert_eq!(shot.player(P1).life, 15);
    // The first Amulet exiling another card ends the Bolt's permission
    // alone.
    let again = dig(&next, amulets[0]);
    assert!(fire(&again, bolt).is_err());
    assert!(fire(&again, shock).is_ok());
    // A spell from hand doesn't trigger it.
    let from_hand = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    assert_eq!(fire(&s, from_hand).unwrap().stack.len(), 1);
}

fn wheel(energy: u32) -> GameState {
    with_energy(
        Scenario::new()
            .hand(P0, &[WHEEL_OF_POTENTIAL, LIGHTNING_BOLT, MOUNTAIN])
            .hand(P1, &[SHOCK])
            .unknown_library(P0, 12)
            .unknown_library(P1, 12)
            .mana(P0, ManaType::Red, 4)
            .build(),
        energy,
    )
}

/// Wheel of Potential: each player decides before anyone exiles (ruling),
/// and each who does draws as many cards as {E} was paid.
#[test]
fn wheel_of_potential_asks_everyone_first() {
    let s = play(&wheel(0), P0, &WHEEL_OF_POTENTIAL, vec![]);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).energy(), 1);
    assert!(asks_optional(&s, P0));
    assert_prompt_readable("Wheel of Potential", &s);
    let s = option(&s, P0, 1);
    assert!(asks_optional(&s, P1));
    assert_eq!(s.player(P0).hand.len(), 2, "nothing exiled yet");
    let both = option(&s, P1, 1);
    assert_eq!(both.player(P0).hand.len(), 2);
    assert_eq!(both.player(P1).hand.len(), 2);
    assert_eq!(both.exile.len(), 3);
    // Fewer than seven paid: no playing them.
    let bolt = exiled(&both, &LIGHTNING_BOLT);
    let shoot = |s: &GameState, card| {
        cast_from(s, P0, card, vec![Target::Player(P1)], Payment::from_pool())
    };
    assert!(shoot(&both, bolt).is_err());
    let one = option(&s, P1, 0);
    assert_eq!(one.player(P1).hand.len(), 1);
    assert!(one.find_in_hand(P1, &SHOCK).is_some());
    assert_eq!(one.exile.len(), 2);
}

/// Wheel of Potential: with seven paid, you may play your own exiled cards
/// until the end of your next turn, and no one else's.
#[test]
fn wheel_of_potential_with_seven_energy_plays_your_cards() {
    let s = play(&wheel(5), P0, &WHEEL_OF_POTENTIAL, vec![]);
    let s = option(&option(&option(&s, P0, 6), P0, 1), P1, 1);
    assert_eq!(s.player(P0).hand.len(), 7);
    assert_eq!(s.player(P1).hand.len(), 7);
    let (bolt, shock) = (exiled(&s, &LIGHTNING_BOLT), exiled(&s, &SHOCK));
    let shoot = |s: &GameState, player, card, paid| {
        cast_from(s, player, card, vec![Target::Player(P1)], paid)
    };
    assert!(shoot(&s, P0, bolt, Payment::from_pool()).is_ok());
    assert!(shoot(&s, P0, shock, Payment::from_pool()).is_err());
    let s = act(&s, GameAction::play_land(P0, exiled(&s, &MOUNTAIN)).build());
    let mountain = Payment::tap(&[bf(&s, P0, &MOUNTAIN)]);
    // Eight cards in hand at each cleanup: one is discarded.
    let discard = |s: &GameState, player: PlayerId| {
        let s = advance_until(s, |s| matches!(s.pending, Some(Decision::Discard { .. })));
        choose(&s, player, vec![s.player(player).hand[0]])
    };
    let s = advance_until(&discard(&s, P1), |s| s.turn.number == 3);
    assert!(shoot(&s, P0, bolt, mountain.clone()).is_ok());
    let s = discard(&discard(&s, P0), P1);
    let s = advance_until(&s, |s| s.turn.number == 5 && s.turn.step == Step::Upkeep);
    assert!(shoot(&s, P0, bolt, mountain).is_err());
}

/// Wheel of Potential: paying nothing, a player may still exile their hand,
/// and draws nothing.
#[test]
fn wheel_of_potential_for_nothing() {
    let s = play(&wheel(0), P0, &WHEEL_OF_POTENTIAL, vec![]);
    let s = option(&s, P0, 3);
    assert_eq!(s.player(P0).energy(), 3);
    let s = option(&option(&s, P0, 1), P1, 0);
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P1).hand.len(), 1);
}

/// Wheel of Potential: a player with no hand may still choose to draw.
#[test]
fn wheel_of_potential_draws_with_an_empty_hand() {
    let s = with_energy(
        Scenario::new()
            .hand(P0, &[WHEEL_OF_POTENTIAL])
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Red, 3)
            .build(),
        0,
    );
    let s = play(&s, P0, &WHEEL_OF_POTENTIAL, vec![]);
    let s = option(&option(&option(&s, P0, 2), P0, 1), P1, 0);
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Pinnacle Monk returns an instant or sorcery card; Mystic Peak enters
/// untapped for 3 life.
#[test]
fn pinnacle_monk_and_mystic_peak() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[PINNACLE_MONK_MYSTIC_PEAK])
        .graveyard(P0, &[LIGHTNING_BOLT, SHOCK, GRIZZLY_BEARS])
        .build();
    let (bolt, bears) = (
        s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap(),
        s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap(),
    );
    let monk = play(&s, P0, &PINNACLE_MONK_MYSTIC_PEAK, vec![]);
    let bad = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(bears)],
    };
    assert!(apply(&monk, bad, &ApplyFlags::NONE).is_err());
    let monk = resolve_top(&choose_targets(&monk, P0, vec![Target::Object(bolt)]));
    assert!(monk.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    let card = s.find_in_hand(P0, &PINNACLE_MONK_MYSTIC_PEAK).unwrap();
    let s = act(&s, GameAction::play_land(P0, card).back_face(true).build());
    for (answer, life, tapped) in [(1, 17, false), (0, 20, true)] {
        let s = option(&s, P0, answer);
        let peak = bf(&s, P0, &PINNACLE_MONK_MYSTIC_PEAK);
        assert_eq!(face_name(&s, peak), "Mystic Peak");
        assert_eq!(s.player(P0).life, life);
        assert_eq!(s.object(peak).unwrap().tapped, tapped);
    }
}

/// P0 casts a Bolt with Ral out and his trigger resolves: the flip won
/// (asked whether to exile him) or lost.
fn ral_flip(won: bool) -> GameState {
    (0..60)
        .map(|seed| {
            let s = Scenario::new()
                .seed(seed)
                .battlefield(P0, &[RAL_MONSOON_MAGE_RAL_LEYLINE_PRODIGY])
                .hand(P0, &[LIGHTNING_BOLT, LAVA_SPIKE])
                .mana(P0, ManaType::Red, 2)
                .unknown_library(P0, 10)
                .unknown_library(P1, 10)
                .build();
            let s = cast(
                &s,
                P0,
                &LIGHTNING_BOLT,
                vec![Target::Player(P1)],
                Payment::from_pool(),
            );
            resolve_top(&s)
        })
        .find(|s| s.pending.is_some() == won)
        .unwrap()
}

/// Ral, Monsoon Mage: lose the flip and take 1; win it and he may come back
/// as a planeswalker with a loyalty counter for each spell this turn.
#[test]
fn ral_monsoon_mage_flips_for_his_spark() {
    let ral = RAL_MONSOON_MAGE_RAL_LEYLINE_PRODIGY;
    let lost = ral_flip(false);
    assert_eq!(lost.player(P0).life, 19);
    assert_eq!(face_name(&lost, bf(&lost, P0, &ral)), "Ral, Monsoon Mage");
    let won = ral_flip(true);
    assert_eq!(won.player(P0).life, 20);
    let stays = option(&won, P0, 0);
    assert_eq!(face_name(&stays, bf(&stays, P0, &ral)), "Ral, Monsoon Mage");
    let s = option(&won, P0, 1);
    let walker = bf(&s, P0, &ral);
    assert_eq!(face_name(&s, walker), "Ral, Leyline Prodigy");
    // The Bolt still on the stack counts (ruling).
    assert_eq!(s.object(walker).unwrap().counter(&CounterKind::Loyalty), 3);
}

/// Ral's trigger is only for spells cast during your turn.
#[test]
fn ral_monsoon_mage_flips_only_on_your_turn() {
    let s = plenty(Scenario::new().active_player(P1), P0)
        .battlefield(P0, &[RAL_MONSOON_MAGE_RAL_LEYLINE_PRODIGY])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let s = act(&s, GameAction::pass(P1));
    let bolt = vec![Target::Player(P1)];
    let s = cast(&s, P0, &LIGHTNING_BOLT, bolt, Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

fn walker_ral(scenario: Scenario, loyalty: u32) -> (GameState, ObjectId) {
    let ral = RAL_MONSOON_MAGE_RAL_LEYLINE_PRODIGY;
    let s = scenario
        .battlefield_transformed(P0, std::slice::from_ref(&ral))
        .counters(P0, &ral, CounterKind::Loyalty, loyalty)
        .build();
    let id = bf(&s, P0, &ral);
    (s, id)
}

/// Ral, Leyline Prodigy: +1 makes instants and sorceries cost {1} less
/// until your next turn, the opponent's turn included.
#[test]
fn ral_leyline_prodigy_makes_spells_cheaper() {
    let (s, ral) = walker_ral(
        Scenario::new()
            .battlefield(P0, &[MOUNTAIN])
            .hand(P0, &[INCINERATE])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
        0,
    );
    let up = ability_index(&s, ral, "+1");
    let burn = |s: &GameState| {
        let mountain = Payment::tap(&[bf(s, P0, &MOUNTAIN)]);
        try_cast(s, P0, &INCINERATE, vec![Target::Player(P1)], mountain)
    };
    assert!(burn(&s).is_err());
    let s = resolve_top(&activate(&s, P0, ral, up, vec![], Payment::from_pool()).unwrap());
    assert!(burn(&s).is_ok());
    let theirs = advance_until(&s, |s| s.turn.number == 2 && s.priority == Some(P0));
    assert!(burn(&theirs).is_ok());
    let mine = advance_until(&s, |s| s.turn.number == 3 && s.priority == Some(P0));
    assert!(burn(&mine).is_err());
}

/// Ral, Leyline Prodigy: −2 divides 2 damage and draws only with another
/// blue permanent (he's blue himself).
#[test]
fn ral_leyline_prodigy_draws_with_another_blue_permanent() {
    for blue in [false, true] {
        let friend = if blue { AIR_ELEMENTAL } else { HILL_GIANT };
        let (s, ral) = walker_ral(
            Scenario::new()
                .battlefield(P0, &[friend])
                .battlefield(P1, &[SERRA_ANGEL])
                .unknown_library(P0, 5),
            0,
        );
        let angel = bf(&s, P1, &SERRA_ANGEL);
        let i = ability_index(&s, ral, "divided");
        let targets = vec![Target::Player(P1), Target::Object(angel)];
        let s = resolve_top(&activate(&s, P0, ral, i, targets, Payment::from_pool()).unwrap());
        assert_eq!(s.player(P1).life, 19);
        assert_eq!(s.object(angel).unwrap().damage, 1);
        assert_eq!(s.player(P0).hand.len(), usize::from(blue));
    }
}

/// Ral, Leyline Prodigy: −8 lets you cast the instants and sorceries among
/// eight cards free this turn, at their normal times; nothing else.
#[test]
fn ral_leyline_prodigy_casts_from_eight_cards_free() {
    let (s, ral) = walker_ral(
        Scenario::new().library(
            P0,
            &[
                LIGHTNING_BOLT,
                LAVA_SPIKE,
                GRIZZLY_BEARS,
                MOUNTAIN,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                SHOCK,
            ],
        ),
        6,
    );
    let i = ability_index(&s, ral, "eight cards");
    let s = resolve_top(&activate(&s, P0, ral, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.exile.len(), 8);
    let at_you = |s: &GameState, card: &OracleId| {
        cast_from(s, P0, exiled(s, card), vec![Target::Player(P1)], free())
    };
    let shot = at_you(&s, &LIGHTNING_BOLT).unwrap();
    assert!(at_you(&shot, &LAVA_SPIKE).is_err(), "a sorcery");
    let shot = resolve_top(&shot);
    assert_eq!(
        resolve_top(&at_you(&shot, &LAVA_SPIKE).unwrap())
            .player(P1)
            .life,
        14
    );
    let bears = exiled(&s, &GRIZZLY_BEARS);
    assert!(cast_from(&s, P0, bears, vec![], free()).is_err());
    let mountain = GameAction::play_land(P0, exiled(&s, &MOUNTAIN)).build();
    assert!(apply(&s, mountain, &ApplyFlags::NONE).is_err());
}

/// Sundering Eruption: the land's controller may search; creatures without
/// flying can't block, one that arrives later too.
#[test]
fn sundering_eruption_opens_the_way() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .hand(P0, &[SUNDERING_ERUPTION_VOLCANIC_FISSURE])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[DARKSTEEL_CITADEL, GRIZZLY_BEARS, SERRA_ANGEL])
        .library(P1, &[ISLAND, SHOCK])
        .build();
    let (land, giant) = (bf(&s, P1, &DARKSTEEL_CITADEL), bf(&s, P0, &HILL_GIANT));
    let (bears, angel) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &SERRA_ANGEL));
    let s = play(
        &s,
        P0,
        &SUNDERING_ERUPTION_VOLCANIC_FISSURE,
        vec![Target::Object(land)],
    );
    // Indestructible: it stays, and its controller searches all the same
    // (ruling).
    assert!(asks_optional(&s, P1));
    let declined = option(&s, P1, 0);
    assert!(declined.pending.is_none());
    let s = option(&s, P1, 1);
    let island = find_in_library(&s, P1, &ISLAND).unwrap();
    let s = choose(&s, P1, vec![island]);
    assert!(s.find_on_battlefield(P1, &DARKSTEEL_CITADEL).is_some());
    assert!(s.object(bf(&s, P1, &ISLAND)).unwrap().tapped);
    for s in [s, declined] {
        let s = to_declare_blockers(&swing(&s, &[giant]));
        assert!(try_declare_blocks(&s, P1, &[(bears, giant)]).is_err());
        assert!(try_declare_blocks(&s, P1, &[(angel, giant)]).is_ok());
    }
}

/// Cursed Mirror: a hasty copy until end of turn, with the creature's
/// enters abilities; a red-mana artifact again afterwards.
#[test]
fn cursed_mirror_is_a_creature_for_the_turn() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[CURSED_MIRROR])
        .battlefield(P1, &[SKOA_EMBERMAGE])
        .unknown_library(P1, 3)
        .build();
    let skoa = bf(&s, P1, &SKOA_EMBERMAGE);
    let asked = play(&s, P0, &CURSED_MIRROR, vec![]);
    let s = choose(&asked, P0, vec![skoa]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 16);
    let mirror = s.find_on_battlefield_named(P0, "Skoa, Embermage").unwrap();
    assert_eq!(pt(&s, mirror), (4, 4));
    assert!(s.has_keyword(mirror, Keyword::Haste));
    let taps_for_mana = |s: &GameState| {
        s.abilities_of(mirror)
            .iter()
            .any(|a| *a == Ability::tap_for_mana(ManaType::Red))
    };
    assert!(!taps_for_mana(&s));
    let s = hit_unblocked(&to_declare_attackers(&s), mirror);
    assert_eq!(s.player(P1).life, 12);
    let s = advance_until(&s, |s| s.turn.number == 2);
    let after = s.characteristics(mirror).unwrap();
    assert_eq!(after.name, "Cursed Mirror");
    assert!(!after.types.contains(&CardType::Creature) && taps_for_mana(&s));
    // Or not.
    let plain = choose(&asked, P0, vec![]);
    assert!(
        plain
            .find_on_battlefield_named(P0, "Cursed Mirror")
            .is_some()
    );
    assert!(plain.stack.is_empty() && plain.pending.is_none());
}

/// Cursed Mirror: the copied creature's "enters with" and "as this enters"
/// abilities work (ruling).
#[test]
fn cursed_mirror_enters_as_the_creature_does() {
    let mirror = |of: OracleId| {
        let s = plenty(Scenario::new(), P0)
            .hand(P0, &[CURSED_MIRROR])
            .unknown_library(P1, 3)
            .battlefield(P1, std::slice::from_ref(&of))
            .build();
        let original = bf(&s, P1, &of);
        choose(&play(&s, P0, &CURSED_MIRROR, vec![]), P0, vec![original])
    };
    let s = mirror(TRISKELION);
    let copy = s.find_on_battlefield_named(P0, "Triskelion").unwrap();
    assert_eq!((plus(&s, copy), pt(&s, copy)), (3, (4, 4)));
    // Its counters stay when it stops being a creature.
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(plus(&s, copy), 3);
    // "As this creature enters, choose a creature type."
    let s = mirror(ADAPTIVE_AUTOMATON);
    assert!(matches!(s.pending, Some(Decision::EnterChoice { .. })));
    let s = name(&s, P0, "Goblin");
    let copy = s
        .find_on_battlefield_named(P0, "Adaptive Automaton")
        .unwrap();
    assert!(s.characteristics(copy).unwrap().has_subtype("Goblin"));
    // "This creature enters tapped."
    let s = mirror(DIREGRAF_GHOUL);
    let copy = s.find_on_battlefield_named(P0, "Diregraf Ghoul").unwrap();
    assert!(s.object(copy).unwrap().tapped);
}

/// Laelia grows once for each time cards leave your library or graveyard
/// for exile, and plays what her attack exiled.
#[test]
fn laelia_grows_with_each_exile() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[LAELIA_THE_BLADE_REFORGED])
        .library(P0, &[LIGHTNING_BOLT, FOREST])
        .build();
    let laelia = bf(&s, P0, &LAELIA_THE_BLADE_REFORGED);
    let s = resolve_top(&swing(&s, &[laelia]));
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = resolve_top(&s);
    assert_eq!(plus(&s, laelia), 1);
    let s = Scenario::new().mana(P0, ManaType::Red, 1).add_to(&s);
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    assert_eq!(resolve_top(&s).player(P1).life, 17);
}

/// Laelia: several cards at once are one trigger, whoever exiles them;
/// an opponent's cards, and those from your hand or the battlefield, none.
#[test]
fn laelia_counts_your_cards_once_per_exiling() {
    let exiling = |what: ObjectFilter| {
        CardDefinition::instant(OracleId::new("test-exiling"), "Test Exiling", "{0}")
            .spell(vec![], Effect::exile(Objects::Matching(what)))
    };
    let go = |what: ObjectFilter| {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[LAELIA_THE_BLADE_REFORGED, GRIZZLY_BEARS])
            .graveyard(P0, &[SHOCK, FOREST])
            .library(P0, &[ISLAND, ISLAND])
            .hand(P0, &[SWAMP, SWAMP])
            .graveyard(P1, &[SHOCK, FOREST])
            .card_in_hand(P1, exiling(what))
            .build();
        let laelia = bf(&s, P0, &LAELIA_THE_BLADE_REFORGED);
        let spell = *s
            .player(P1)
            .hand
            .iter()
            .find(|id| s.object(**id).unwrap().card.name == "Test Exiling")
            .unwrap();
        let s = cast_from(&s, P1, spell, vec![], Payment::from_pool()).unwrap();
        plus(&resolve_stack(&s), laelia)
    };
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    let mine = |f: ObjectFilter| f.owned_by(ControllerFilter::Opponent);
    assert_eq!(go(mine(ObjectFilter::card_in_graveyard())), 1);
    assert_eq!(go(mine(ObjectFilter::card_in_library())), 1);
    assert_eq!(
        go(any().any_of(vec![
            mine(ObjectFilter::card_in_graveyard()),
            mine(ObjectFilter::card_in_library()),
        ])),
        1,
        "library and graveyard together"
    );
    assert_eq!(go(mine(ObjectFilter::card_in_hand())), 0);
    assert_eq!(
        go(ObjectFilter::creature().max_power(2).named("Grizzly Bears")),
        0
    );
    assert_eq!(go(ObjectFilter::card_in_graveyard().you_own()), 0);
}

/// Meteoric Mace cascades, even countered, and equips for {4}.
#[test]
fn meteoric_mace_cascades_and_equips() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[METEORIC_MACE])
        .library(P0, &[FOREST, HILL_GIANT, ISLAND])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(&s, P0, &METEORIC_MACE, vec![], Payment::from_pool()));
    let giant = exiled(&s, &HILL_GIANT);
    let s = cast_from(&s, P0, giant, vec![], free()).unwrap();
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    let s = resolve_top(
        &use_ability(&s, P0, &METEORIC_MACE, "Equip", vec![Target::Object(bears)]).unwrap(),
    );
    assert_eq!(pt(&s, bears), (6, 2));
    assert!(s.has_keyword(bears, Keyword::Trample));
}

/// Cursed Mirror makes the copied creature's own "as this enters" choices
/// (rules 614.12a, 707.6).
#[test]
fn cursed_mirror_as_a_scheming_fence_chooses_a_permanent() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[CURSED_MIRROR])
        .battlefield(P1, &[SCHEMING_FENCE, PRODIGAL_SORCERER])
        .build();
    let (fence, tim) = (bf(&s, P1, &SCHEMING_FENCE), bf(&s, P1, &PRODIGAL_SORCERER));
    let s = choose(&play(&s, P0, &CURSED_MIRROR, vec![]), P0, vec![fence]);
    assert!(
        matches!(s.pending, Some(Decision::EnterChooseObject { .. })),
        "{:?}",
        s.pending
    );
    let s = choose(&s, P0, vec![tim]);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    let mirror = bf(&s, P0, &SCHEMING_FENCE);
    assert!(s.has_keyword(mirror, Keyword::Haste));
    // It has the Sorcerer's ability, whose own can't be activated.
    let s = resolve_top(
        &use_ability(
            &s,
            P0,
            &SCHEMING_FENCE,
            "1 damage",
            vec![Target::Player(P1)],
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
}

/// Cursed Mirror as a Clone may enter as a copy of something else.
#[test]
fn cursed_mirror_as_a_clone_enters_as_a_copy() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[CURSED_MIRROR])
        .battlefield(P1, &[SERRA_ANGEL, CLONE])
        // A Clone that copied nothing, kept alive.
        .counters(P1, &CLONE, CounterKind::PlusOnePlusOne, 1)
        .build();
    let clone = bf(&s, P1, &CLONE);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = choose(&play(&s, P0, &CURSED_MIRROR, vec![]), P0, vec![clone]);
    assert!(
        matches!(s.pending, Some(Decision::EnterAsCopy { .. })),
        "{:?}",
        s.pending
    );
    let s = choose(&s, P0, vec![angel]);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(pt(&s, bf(&s, P0, &SERRA_ANGEL)), (4, 4));
}

/// Amped Raptor cast from hand: two energy, and the first nonland card for
/// its mana value in energy.
#[test]
fn amped_raptor_casts_for_energy() {
    let raptor = |from_hand: bool, card: &OracleId| {
        let scenario = Scenario::new().library(P0, &[FOREST, card.clone(), HILL_GIANT]);
        let s = if from_hand {
            scenario
                .hand(P0, &[AMPED_RAPTOR])
                .mana(P0, ManaType::Red, 2)
                .build()
        } else {
            let s = scenario
                .hand(P0, &[UNEARTH])
                .graveyard(P0, &[AMPED_RAPTOR])
                .mana(P0, ManaType::Black, 1)
                .build();
            let target = vec![Target::Object(
                s.find_in_graveyard(P0, &AMPED_RAPTOR).unwrap(),
            )];
            return resolve_top(&resolve_top(&cast(
                &s,
                P0,
                &UNEARTH,
                target,
                Payment::from_pool(),
            )));
        };
        let s = resolve_top(&cast(&s, P0, &AMPED_RAPTOR, vec![], Payment::from_pool()));
        resolve_top(&s)
    };
    let by_energy = Payment {
        alternative: Some(AlternativeCost::Offered),
        ..Payment::default()
    };
    let s = raptor(true, &GRIZZLY_BEARS);
    assert_eq!(s.player(P0).energy(), 2);
    assert!(is_exiled(&s, "Forest"));
    let bears = exiled(&s, &GRIZZLY_BEARS);
    assert_eq!(queries::pending_cast(&s).unwrap().castable, vec![bears]);
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], by_energy.clone()).unwrap());
    assert_eq!(s.player(P0).energy(), 0);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());

    // Four mana, two energy: it stays exiled.
    let s = raptor(true, &HILL_GIANT);
    let giant = exiled(&s, &HILL_GIANT);
    assert!(cast_from(&s, P0, giant, vec![], by_energy).is_err());

    let s = raptor(false, &GRIZZLY_BEARS);
    assert_eq!(s.player(P0).energy(), 2, "not cast from the hand");
    assert!(s.pending.is_none());
    assert!(!is_exiled(&s, "Forest"));
}

/// Reiterating Bolt, replicated once for three energy.
#[test]
fn reiterating_bolt_replicates_for_energy() {
    let s = with_energy(
        Scenario::new()
            .hand(P0, &[REITERATING_BOLT])
            .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
            .mana(P0, ManaType::Red, 2)
            .build(),
        5,
    );
    let giant = vec![Target::Object(bf(&s, P1, &HILL_GIANT))];
    let bolt = |times| {
        let payment = Payment {
            additional: vec![AdditionalCost::Replicate { instance: 0, times }],
            ..Payment::from_pool()
        };
        try_cast(&s, P0, &REITERATING_BOLT, giant.clone(), payment)
    };
    assert!(bolt(2).is_err(), "six energy");
    let once = bolt(1).unwrap();
    assert_eq!(once.player(P0).energy(), 2);
    assert_eq!(once.stack.len(), 2);
    let copied = resolve_top(&once);
    let copied = if copied.pending.is_some() {
        choose_targets(
            &copied,
            P0,
            vec![Target::Object(bf(&copied, P1, &SERRA_ANGEL))],
        )
    } else {
        copied
    };
    let s = resolve_stack(&copied);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert_eq!(s.object(angel).unwrap().damage, 3);
}

/// Detective's Phoenix from the graveyard, only bestowed, exiling cards
/// with total mana value 6; it stays as a creature once unattached.
#[test]
fn detectives_phoenix_returns_bestowed() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &[DETECTIVES_PHOENIX, SERRA_ANGEL, SHOCK])
        .mana(P0, ManaType::Red, 3)
        .build();
    let phoenix = s.find_in_graveyard(P0, &DETECTIVES_PHOENIX).unwrap();
    let card = |id: &OracleId| s.find_in_graveyard(P0, id).unwrap();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let bestow = |cards: Vec<ObjectId>| {
        let payment = Payment {
            alternative: Some(AlternativeCost::Bestow),
            additional: vec![AdditionalCost::CollectEvidence(cards)],
            ..Payment::from_pool()
        };
        cast_from(&s, P0, phoenix, vec![Target::Object(bears)], payment)
    };
    assert!(cast_from(&s, P0, phoenix, vec![], Payment::from_pool()).is_err());
    assert!(bestow(vec![card(&SERRA_ANGEL)]).is_err(), "five");
    let s = bestow(vec![card(&SERRA_ANGEL), card(&SHOCK)]).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, bears), (4, 4));
    assert!(s.has_keyword(bears, Keyword::Flying) && s.has_keyword(bears, Keyword::Haste));

    let s = Scenario::new()
        .hand(P0, &[DETECTIVES_PHOENIX])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DETECTIVES_PHOENIX,
        vec![],
        Payment::from_pool(),
    ));
    let phoenix = bf(&s, P0, &DETECTIVES_PHOENIX);
    assert_eq!(pt(&s, phoenix), (2, 2));
    assert!(s.has_keyword(phoenix, Keyword::Flying) && s.has_keyword(phoenix, Keyword::Haste));
}
